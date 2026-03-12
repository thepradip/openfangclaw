//! Types for the tunnel system (adapted from ZeroClaw).
//!
//! Provides pluggable public URL exposure via Cloudflare, Tailscale, ngrok, or custom tunnels.

use serde::{Deserialize, Serialize};

/// Tunnel provider type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TunnelProvider {
    Cloudflare,
    Tailscale,
    Ngrok,
    Custom,
    None,
}

impl std::fmt::Display for TunnelProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cloudflare => write!(f, "cloudflare"),
            Self::Tailscale => write!(f, "tailscale"),
            Self::Ngrok => write!(f, "ngrok"),
            Self::Custom => write!(f, "custom"),
            Self::None => write!(f, "none"),
        }
    }
}

/// Configuration for the tunnel system.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TunnelConfig {
    pub provider: TunnelProvider,
    #[serde(default)]
    pub cloudflare: CloudflareTunnelConfig,
    #[serde(default)]
    pub tailscale: TailscaleTunnelConfig,
    #[serde(default)]
    pub ngrok: NgrokTunnelConfig,
    #[serde(default)]
    pub custom: CustomTunnelConfig,
}

impl Default for TunnelConfig {
    fn default() -> Self {
        Self {
            provider: TunnelProvider::None,
            cloudflare: CloudflareTunnelConfig::default(),
            tailscale: TailscaleTunnelConfig::default(),
            ngrok: NgrokTunnelConfig::default(),
            custom: CustomTunnelConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CloudflareTunnelConfig {
    pub token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TailscaleTunnelConfig {
    pub funnel: bool,
    pub hostname: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct NgrokTunnelConfig {
    pub auth_token: Option<String>,
    pub domain: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomTunnelConfig {
    pub start_command: Option<String>,
    pub health_url: Option<String>,
    pub url_pattern: Option<String>,
}

/// Runtime status of the tunnel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelStatus {
    pub provider: TunnelProvider,
    pub active: bool,
    pub public_url: Option<String>,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunnel_config_defaults() {
        let cfg = TunnelConfig::default();
        assert_eq!(cfg.provider, TunnelProvider::None);
    }

    #[test]
    fn tunnel_provider_display() {
        assert_eq!(TunnelProvider::Cloudflare.to_string(), "cloudflare");
        assert_eq!(TunnelProvider::Ngrok.to_string(), "ngrok");
    }
}
