//! Credential scrubbing for agent loop outputs (adapted from ZeroClaw).
//!
//! Automatically detects and redacts API keys, tokens, passwords, and other
//! sensitive values before they're fed back to the LLM, preventing exfiltration.

use regex_lite::Regex;
use std::sync::LazyLock;

/// Common credential patterns to scrub.
/// Note: Uses regex-lite which has limited escape support — place `-` at end of char classes.
static CREDENTIAL_PATTERNS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    vec![
        // API keys (generic long hex/base64 strings that look like keys)
        (Regex::new(r#"(?i)(api[_-]?key|apikey|api_secret)\s*[=:]\s*['"]*([a-zA-Z0-9_-]{20,})['"]*"#).unwrap(), "API_KEY"),
        // Bearer tokens
        (Regex::new(r#"(?i)bearer\s+([a-zA-Z0-9_.+/=-]{20,})"#).unwrap(), "BEARER_TOKEN"),
        // AWS access keys
        (Regex::new(r#"AKIA[0-9A-Z]{16}"#).unwrap(), "AWS_ACCESS_KEY"),
        // AWS secret keys
        (Regex::new(r#"(?i)(aws_secret_access_key|secret_key)\s*[=:]\s*['"]*([a-zA-Z0-9/+=]{30,})['"]*"#).unwrap(), "AWS_SECRET_KEY"),
        // GitHub tokens
        (Regex::new(r#"gh[pousr]_[A-Za-z0-9_]{36,}"#).unwrap(), "GITHUB_TOKEN"),
        // OpenAI API keys
        (Regex::new(r#"sk-[a-zA-Z0-9]{20,}"#).unwrap(), "OPENAI_KEY"),
        // Anthropic API keys
        (Regex::new(r#"sk-ant-[a-zA-Z0-9_-]{20,}"#).unwrap(), "ANTHROPIC_KEY"),
        // Slack tokens
        (Regex::new(r#"xox[baprs]-[a-zA-Z0-9-]{10,}"#).unwrap(), "SLACK_TOKEN"),
        // Discord tokens
        (Regex::new(r#"[MN][A-Za-z0-9]{23,}\.[A-Za-z0-9_-]{6}\.[A-Za-z0-9_-]{27,}"#).unwrap(), "DISCORD_TOKEN"),
        // Generic passwords in config
        (Regex::new(r#"(?i)(password|passwd|pwd|secret)\s*[=:]\s*["']([^"'\s]{8,})["']"#).unwrap(), "PASSWORD"),
        // Private keys (PEM)
        (Regex::new(r#"-----BEGIN\s+(RSA\s+)?PRIVATE\s+KEY-----"#).unwrap(), "PRIVATE_KEY"),
        // JWT tokens
        (Regex::new(r#"eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_.+/=-]{10,}"#).unwrap(), "JWT_TOKEN"),
        // Database connection strings
        (Regex::new(r#"(?i)(postgres|mysql|mongodb|redis)://[^\s]{10,}"#).unwrap(), "DATABASE_URL"),
        // Generic long hex secrets (32+ chars)
        (Regex::new(r#"(?i)(secret|token|key|auth)\s*[=:]\s*['"]*([0-9a-f]{32,})['"]*"#).unwrap(), "HEX_SECRET"),
    ]
});

/// Scrub credentials from a string, preserving the first 4 characters for context.
pub fn scrub_credentials(text: &str) -> String {
    let mut result = text.to_string();

    for (pattern, label) in CREDENTIAL_PATTERNS.iter() {
        result = pattern.replace_all(&result, |caps: &regex_lite::Captures| {
            let full_match = caps.get(0).map_or("", |m| m.as_str());
            // Preserve first 4 chars for debugging context
            let preview = if full_match.len() > 4 {
                &full_match[..4]
            } else {
                full_match
            };
            format!("{preview}...[REDACTED:{label}]")
        }).to_string();
    }

    result
}

/// Check if a string likely contains credentials (without modifying it).
pub fn contains_credentials(text: &str) -> bool {
    CREDENTIAL_PATTERNS.iter().any(|(pattern, _)| pattern.is_match(text))
}

/// Summary of what was scrubbed.
#[derive(Debug, Default)]
pub struct ScrubReport {
    pub total_redactions: usize,
    pub redaction_types: Vec<String>,
}

/// Scrub credentials and return a report of what was found.
pub fn scrub_with_report(text: &str) -> (String, ScrubReport) {
    let mut result = text.to_string();
    let mut report = ScrubReport::default();

    for (pattern, label) in CREDENTIAL_PATTERNS.iter() {
        let count = pattern.find_iter(&result).count();
        if count > 0 {
            report.total_redactions += count;
            report.redaction_types.push(label.to_string());
            result = pattern.replace_all(&result, |caps: &regex_lite::Captures| {
                let full_match = caps.get(0).map_or("", |m| m.as_str());
                let preview = if full_match.len() > 4 {
                    &full_match[..4]
                } else {
                    full_match
                };
                format!("{preview}...[REDACTED:{label}]")
            }).to_string();
        }
    }

    (result, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrub_openai_key() {
        let text = "Using API key: sk-abc123def456ghi789jkl012mno345";
        let scrubbed = scrub_credentials(text);
        assert!(!scrubbed.contains("sk-abc123def456ghi789jkl012mno345"));
        assert!(scrubbed.contains("[REDACTED:OPENAI_KEY]"));
    }

    #[test]
    fn scrub_bearer_token() {
        let text = "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.test";
        let scrubbed = scrub_credentials(text);
        assert!(scrubbed.contains("[REDACTED:"));
    }

    #[test]
    fn scrub_github_token() {
        let text = "token: ghp_abcdefghijklmnopqrstuvwxyz0123456789";
        let scrubbed = scrub_credentials(text);
        assert!(scrubbed.contains("[REDACTED:GITHUB_TOKEN]"));
    }

    #[test]
    fn no_false_positives_on_normal_text() {
        let text = "Hello world, this is a normal response with no secrets.";
        assert!(!contains_credentials(text));
        assert_eq!(scrub_credentials(text), text);
    }

    #[test]
    fn scrub_database_url() {
        let text = "DB: postgres://user:secretpassword@host:5432/dbname";
        let scrubbed = scrub_credentials(text);
        assert!(scrubbed.contains("[REDACTED:DATABASE_URL]"));
    }

    #[test]
    fn scrub_with_report_counts() {
        let text = "key1: sk-test123456789012345678901234 key2: ghp_abcdefghijklmnopqrstuvwxyz0123456789";
        let (scrubbed, report) = scrub_with_report(text);
        assert!(report.total_redactions >= 2);
        assert!(scrubbed.contains("[REDACTED:"));
    }

    #[test]
    fn scrub_private_key() {
        let text = "Found key:\n-----BEGIN PRIVATE KEY-----\nMIIE...";
        let scrubbed = scrub_credentials(text);
        assert!(scrubbed.contains("[REDACTED:PRIVATE_KEY]"));
    }

    #[test]
    fn scrub_aws_key() {
        let text = "aws_access_key_id = AKIAIOSFODNN7EXAMPLE";
        let scrubbed = scrub_credentials(text);
        assert!(scrubbed.contains("[REDACTED:AWS_ACCESS_KEY]"));
    }
}
