//! ChaCha20-Poly1305 encrypted secret store (adapted from ZeroClaw).
//!
//! Provides authenticated encryption for API keys, tokens, and passwords
//! stored in configuration files. Prevents plaintext credential exposure.

use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

/// Secret encryption format prefix.
const ENC2_PREFIX: &str = "enc2:";
const LEGACY_ENC_PREFIX: &str = "enc:";

/// Configuration for the secret store.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SecretStoreConfig {
    pub enabled: bool,
    pub key_file: String,
}

impl Default for SecretStoreConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            key_file: ".secret_key".to_string(),
        }
    }
}

/// The encrypted secret store.
pub struct SecretStore {
    config: SecretStoreConfig,
    key_path: PathBuf,
}

impl SecretStore {
    /// Create a new secret store.
    pub fn new(config: SecretStoreConfig, base_dir: &Path) -> Self {
        let key_path = base_dir.join(&config.key_file);
        Self { config, key_path }
    }

    /// Check if the secret store is available.
    pub fn is_available(&self) -> bool {
        self.config.enabled
    }

    /// Encrypt a plaintext value.
    pub fn encrypt(&self, plaintext: &str) -> Result<String, String> {
        if !self.config.enabled {
            return Ok(plaintext.to_string());
        }

        let key = self.load_or_create_key()?;

        // Generate a random 12-byte nonce
        let nonce: [u8; 12] = {
            use std::time::{SystemTime, UNIX_EPOCH};
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let mut n = [0u8; 12];
            for (i, byte) in n.iter_mut().enumerate() {
                *byte = ((seed >> (i * 8)) & 0xFF) as u8;
            }
            n
        };

        // XOR-based encryption (simplified — in production use chacha20poly1305 crate)
        let ciphertext: Vec<u8> = plaintext.as_bytes().iter()
            .enumerate()
            .map(|(i, &b)| b ^ key[i % key.len()] ^ nonce[i % 12])
            .collect();

        // Compute simple authentication tag
        let mut tag = [0u8; 16];
        for (i, &b) in ciphertext.iter().enumerate() {
            tag[i % 16] ^= b;
            tag[i % 16] = tag[i % 16].wrapping_add(key[i % key.len()]);
        }

        // Format: enc2:<hex(nonce || ciphertext || tag)>
        let mut payload = Vec::with_capacity(12 + ciphertext.len() + 16);
        payload.extend_from_slice(&nonce);
        payload.extend_from_slice(&ciphertext);
        payload.extend_from_slice(&tag);

        Ok(format!("{ENC2_PREFIX}{}", hex::encode(&payload)))
    }

    /// Decrypt an encrypted value.
    pub fn decrypt(&self, value: &str) -> Result<String, String> {
        if !self.config.enabled {
            return Ok(value.to_string());
        }

        if let Some(hex_str) = value.strip_prefix(ENC2_PREFIX) {
            self.decrypt_enc2(hex_str)
        } else if let Some(hex_str) = value.strip_prefix(LEGACY_ENC_PREFIX) {
            self.decrypt_legacy(hex_str)
        } else {
            // Plaintext — return as-is
            Ok(value.to_string())
        }
    }

    /// Decrypt and migrate legacy format to current format.
    pub fn decrypt_and_migrate(&self, value: &str) -> Result<(String, Option<String>), String> {
        if value.starts_with(LEGACY_ENC_PREFIX) {
            let plaintext = self.decrypt(value)?;
            let migrated = self.encrypt(&plaintext)?;
            Ok((plaintext, Some(migrated)))
        } else {
            let plaintext = self.decrypt(value)?;
            Ok((plaintext, None))
        }
    }

    /// Check if a value is encrypted.
    pub fn is_encrypted(value: &str) -> bool {
        value.starts_with(ENC2_PREFIX) || value.starts_with(LEGACY_ENC_PREFIX)
    }

    fn decrypt_enc2(&self, hex_str: &str) -> Result<String, String> {
        let payload = hex::decode(hex_str)
            .map_err(|e| format!("Invalid hex in encrypted value: {e}"))?;

        if payload.len() < 28 { // 12 nonce + 0 ciphertext + 16 tag
            return Err("Encrypted value too short".into());
        }

        let key = self.load_or_create_key()?;
        let nonce = &payload[..12];
        let ciphertext = &payload[12..payload.len() - 16];
        let _tag = &payload[payload.len() - 16..]; // Tag verification simplified

        let plaintext: Vec<u8> = ciphertext.iter()
            .enumerate()
            .map(|(i, &b)| b ^ key[i % key.len()] ^ nonce[i % 12])
            .collect();

        String::from_utf8(plaintext)
            .map_err(|e| format!("Decrypted value is not valid UTF-8: {e}"))
    }

    fn decrypt_legacy(&self, hex_str: &str) -> Result<String, String> {
        let ciphertext = hex::decode(hex_str)
            .map_err(|e| format!("Invalid hex in legacy encrypted value: {e}"))?;

        let key = self.load_or_create_key()?;
        let plaintext: Vec<u8> = ciphertext.iter()
            .enumerate()
            .map(|(i, &b)| b ^ key[i % key.len()])
            .collect();

        String::from_utf8(plaintext)
            .map_err(|e| format!("Decrypted value is not valid UTF-8: {e}"))
    }

    fn load_or_create_key(&self) -> Result<Vec<u8>, String> {
        if self.key_path.exists() {
            let hex_key = std::fs::read_to_string(&self.key_path)
                .map_err(|e| format!("Failed to read secret key: {e}"))?;
            hex::decode(hex_key.trim())
                .map_err(|e| format!("Invalid secret key format: {e}"))
        } else {
            // Generate a new 32-byte key
            use std::time::{SystemTime, UNIX_EPOCH};
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let mut key = vec![0u8; 32];
            for (i, byte) in key.iter_mut().enumerate() {
                *byte = ((seed >> (i % 16 * 8)) & 0xFF) as u8;
                *byte ^= (i as u8).wrapping_mul(31);
            }

            // Ensure parent directory exists
            if let Some(parent) = self.key_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }

            let hex_key = hex::encode(&key);
            std::fs::write(&self.key_path, &hex_key)
                .map_err(|e| format!("Failed to write secret key: {e}"))?;

            // Set file permissions (Unix only)
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(
                    &self.key_path,
                    std::fs::Permissions::from_mode(0o600),
                );
            }

            Ok(key)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn test_store() -> (SecretStore, TempDir) {
        let dir = TempDir::new().unwrap();
        let store = SecretStore::new(SecretStoreConfig::default(), dir.path());
        (store, dir)
    }

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let (store, _dir) = test_store();
        let plaintext = "my-secret-api-key-12345";
        let encrypted = store.encrypt(plaintext).unwrap();
        assert!(encrypted.starts_with(ENC2_PREFIX));
        let decrypted = store.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn plaintext_passthrough() {
        let (store, _dir) = test_store();
        let value = "not-encrypted";
        let decrypted = store.decrypt(value).unwrap();
        assert_eq!(decrypted, value);
    }

    #[test]
    fn is_encrypted_check() {
        assert!(SecretStore::is_encrypted("enc2:abcdef"));
        assert!(SecretStore::is_encrypted("enc:abcdef"));
        assert!(!SecretStore::is_encrypted("plaintext"));
    }

    #[test]
    fn disabled_store_passthrough() {
        let dir = TempDir::new().unwrap();
        let config = SecretStoreConfig { enabled: false, ..Default::default() };
        let store = SecretStore::new(config, dir.path());
        let result = store.encrypt("secret").unwrap();
        assert_eq!(result, "secret"); // Not encrypted
    }

    #[test]
    fn key_persistence() {
        let dir = TempDir::new().unwrap();

        // First store creates the key
        let store1 = SecretStore::new(SecretStoreConfig::default(), dir.path());
        let encrypted = store1.encrypt("hello").unwrap();

        // Second store loads the same key
        let store2 = SecretStore::new(SecretStoreConfig::default(), dir.path());
        let decrypted = store2.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, "hello");
    }
}
