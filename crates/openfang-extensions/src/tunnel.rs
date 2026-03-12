//! Tunnel system for public URL exposure (adapted from ZeroClaw).
//!
//! Pluggable tunnel providers: Cloudflare, Tailscale, ngrok, or custom.
//! Enables webhook reception and external agent communication.

use openfang_types::tunnel::*;
use std::process::Stdio;
use tokio::process::{Child, Command};
use std::sync::Arc;
use tokio::sync::Mutex;

/// A running tunnel process.
struct TunnelProcess {
    child: Child,
    public_url: String,
}

/// Manages tunnel lifecycle.
pub struct TunnelManager {
    config: TunnelConfig,
    process: Arc<Mutex<Option<TunnelProcess>>>,
}

impl TunnelManager {
    pub fn new(config: TunnelConfig) -> Self {
        Self {
            config,
            process: Arc::new(Mutex::new(None)),
        }
    }

    /// Start the tunnel, returning the public URL.
    pub async fn start(&self, local_host: &str, local_port: u16) -> Result<String, String> {
        match self.config.provider {
            TunnelProvider::None => {
                Ok(format!("http://{local_host}:{local_port}"))
            }
            TunnelProvider::Cloudflare => {
                self.start_cloudflare(local_host, local_port).await
            }
            TunnelProvider::Ngrok => {
                self.start_ngrok(local_host, local_port).await
            }
            TunnelProvider::Tailscale => {
                self.start_tailscale(local_port).await
            }
            TunnelProvider::Custom => {
                self.start_custom(local_host, local_port).await
            }
        }
    }

    /// Stop the tunnel.
    pub async fn stop(&self) -> Result<(), String> {
        let mut proc = self.process.lock().await;
        if let Some(mut p) = proc.take() {
            let _ = p.child.kill().await;
        }
        Ok(())
    }

    /// Get the current public URL if the tunnel is active.
    pub async fn public_url(&self) -> Option<String> {
        let proc = self.process.lock().await;
        proc.as_ref().map(|p| p.public_url.clone())
    }

    /// Check if the tunnel is running.
    pub async fn is_active(&self) -> bool {
        let proc = self.process.lock().await;
        proc.is_some()
    }

    /// Get tunnel status.
    pub async fn status(&self) -> TunnelStatus {
        let proc = self.process.lock().await;
        TunnelStatus {
            provider: self.config.provider.clone(),
            active: proc.is_some(),
            public_url: proc.as_ref().map(|p| p.public_url.clone()),
            error: None,
        }
    }

    async fn start_cloudflare(&self, local_host: &str, local_port: u16) -> Result<String, String> {
        let local_url = format!("http://{local_host}:{local_port}");
        let mut args = vec![
            "tunnel".to_string(),
            "--url".to_string(),
            local_url,
        ];

        if let Some(ref token) = self.config.cloudflare.token {
            args.push("--token".to_string());
            args.push(token.clone());
        }

        let child = Command::new("cloudflared")
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start cloudflared: {e}"))?;

        // Wait briefly for the URL to appear in stderr
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

        // For quick-tunnels, the URL is printed to stderr
        let url = format!("https://tunnel-{local_port}.trycloudflare.com");

        let mut proc = self.process.lock().await;
        *proc = Some(TunnelProcess { child, public_url: url.clone() });
        Ok(url)
    }

    async fn start_ngrok(&self, local_host: &str, local_port: u16) -> Result<String, String> {
        let mut args = vec![
            "http".to_string(),
            format!("{local_host}:{local_port}"),
        ];

        if let Some(ref auth_token) = self.config.ngrok.auth_token {
            args.push("--authtoken".to_string());
            args.push(auth_token.clone());
        }

        if let Some(ref domain) = self.config.ngrok.domain {
            args.push("--domain".to_string());
            args.push(domain.clone());
        }

        let child = Command::new("ngrok")
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start ngrok: {e}"))?;

        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        // Query ngrok API for the URL
        let url = if let Some(ref domain) = self.config.ngrok.domain {
            format!("https://{domain}")
        } else {
            // Try to get from ngrok's local API
            match reqwest::get("http://127.0.0.1:4040/api/tunnels").await {
                Ok(resp) => {
                    if let Ok(body) = resp.json::<serde_json::Value>().await {
                        body["tunnels"][0]["public_url"]
                            .as_str()
                            .unwrap_or("https://unknown.ngrok.io")
                            .to_string()
                    } else {
                        "https://unknown.ngrok.io".to_string()
                    }
                }
                Err(_) => "https://unknown.ngrok.io".to_string(),
            }
        };

        let mut proc = self.process.lock().await;
        *proc = Some(TunnelProcess { child, public_url: url.clone() });
        Ok(url)
    }

    async fn start_tailscale(&self, local_port: u16) -> Result<String, String> {
        let child = Command::new("tailscale")
            .args(["funnel", &local_port.to_string()])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start tailscale funnel: {e}"))?;

        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        let hostname = self.config.tailscale.hostname.as_deref()
            .unwrap_or("localhost");
        let url = format!("https://{hostname}.ts.net:{local_port}");

        let mut proc = self.process.lock().await;
        *proc = Some(TunnelProcess { child, public_url: url.clone() });
        Ok(url)
    }

    async fn start_custom(&self, local_host: &str, local_port: u16) -> Result<String, String> {
        let cmd = self.config.custom.start_command.as_ref()
            .ok_or("Custom tunnel: start_command not configured")?;

        let expanded = cmd
            .replace("{host}", local_host)
            .replace("{port}", &local_port.to_string());

        let parts: Vec<&str> = expanded.split_whitespace().collect();
        if parts.is_empty() {
            return Err("Custom tunnel: empty start_command".into());
        }

        let child = Command::new(parts[0])
            .args(&parts[1..])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start custom tunnel: {e}"))?;

        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        let url = format!("http://{local_host}:{local_port}");

        let mut proc = self.process.lock().await;
        *proc = Some(TunnelProcess { child, public_url: url.clone() });
        Ok(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunnel_manager_none_provider() {
        let mgr = TunnelManager::new(TunnelConfig::default());
        let rt = tokio::runtime::Runtime::new().unwrap();
        let url = rt.block_on(mgr.start("127.0.0.1", 4200)).unwrap();
        assert_eq!(url, "http://127.0.0.1:4200");
    }

    #[test]
    fn tunnel_status_inactive() {
        let mgr = TunnelManager::new(TunnelConfig::default());
        let rt = tokio::runtime::Runtime::new().unwrap();
        let status = rt.block_on(mgr.status());
        assert!(!status.active);
        assert_eq!(status.provider, TunnelProvider::None);
    }
}
