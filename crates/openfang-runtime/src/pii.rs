//! PII (Personally Identifiable Information) detection and redaction engine.
//!
//! Scans text for common PII patterns and replaces them with redaction markers.
//! Used to prevent agents from leaking sensitive data in responses.

use regex_lite::Regex;
use std::sync::LazyLock;

/// PII detection pattern with its redaction label.
struct PiiPattern {
    regex: Regex,
    label: &'static str,
}

/// All PII patterns to scan for.
static PII_PATTERNS: LazyLock<Vec<PiiPattern>> = LazyLock::new(|| {
    vec![
        // US Social Security Number (XXX-XX-XXXX)
        PiiPattern {
            regex: Regex::new(r"\b\d{3}-\d{2}-\d{4}\b").unwrap(),
            label: "[SSN_REDACTED]",
        },
        // Credit card numbers (13-19 digits, with optional spaces/dashes)
        PiiPattern {
            regex: Regex::new(r"\b(?:\d[ -]*?){13,19}\b").unwrap(),
            label: "[CARD_REDACTED]",
        },
        // Email addresses
        PiiPattern {
            regex: Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b").unwrap(),
            label: "[EMAIL_REDACTED]",
        },
        // US Phone numbers
        PiiPattern {
            regex: Regex::new(r"\b(?:\+?1[-.\s]?)?\(?\d{3}\)?[-.\s]?\d{3}[-.\s]?\d{4}\b")
                .unwrap(),
            label: "[PHONE_REDACTED]",
        },
        // IP addresses (IPv4)
        PiiPattern {
            regex: Regex::new(
                r"\b(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b",
            )
            .unwrap(),
            label: "[IP_REDACTED]",
        },
        // Date of birth patterns (MM/DD/YYYY, YYYY-MM-DD)
        PiiPattern {
            regex: Regex::new(
                r"\b(?:0[1-9]|1[0-2])/(?:0[1-9]|[12]\d|3[01])/(?:19|20)\d{2}\b",
            )
            .unwrap(),
            label: "[DOB_REDACTED]",
        },
        // US Medical Record Numbers (MRN) — typically 6-10 digits prefixed with MRN
        PiiPattern {
            regex: Regex::new(r"(?i)\bMRN[:\s#]*\d{6,10}\b").unwrap(),
            label: "[MRN_REDACTED]",
        },
        // API keys / Bearer tokens (common patterns)
        PiiPattern {
            regex: Regex::new(r"\b(?:sk|pk|api|key|token|bearer)[_-][A-Za-z0-9_-]{20,}\b").unwrap(),
            label: "[API_KEY_REDACTED]",
        },
        // AWS Access Key IDs
        PiiPattern {
            regex: Regex::new(r"\bAKIA[0-9A-Z]{16}\b").unwrap(),
            label: "[AWS_KEY_REDACTED]",
        },
    ]
});

/// PII redaction configuration.
#[derive(Debug, Clone, Default)]
pub struct PiiConfig {
    /// Whether PII redaction is enabled.
    pub enabled: bool,
    /// Categories to redact (empty = all).
    pub categories: Vec<String>,
}

/// Result of a PII scan.
#[derive(Debug, Clone)]
pub struct PiiScanResult {
    /// The redacted text.
    pub redacted_text: String,
    /// Number of PII instances found and redacted.
    pub redaction_count: usize,
    /// Labels of PII types found.
    pub found_types: Vec<&'static str>,
}

/// Scan text for PII and return redacted version.
pub fn redact_pii(text: &str) -> PiiScanResult {
    let mut result = text.to_string();
    let mut count = 0usize;
    let mut found_types = Vec::new();

    for pattern in PII_PATTERNS.iter() {
        let matches: Vec<_> = pattern.regex.find_iter(&result).collect();
        if !matches.is_empty() {
            count += matches.len();
            if !found_types.contains(&pattern.label) {
                found_types.push(pattern.label);
            }
            result = pattern.regex.replace_all(&result, pattern.label).to_string();
        }
    }

    PiiScanResult {
        redacted_text: result,
        redaction_count: count,
        found_types,
    }
}

/// Check if text contains any PII (without redacting).
pub fn contains_pii(text: &str) -> bool {
    PII_PATTERNS.iter().any(|p| p.regex.is_match(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_ssn() {
        let result = redact_pii("Patient SSN is 123-45-6789");
        assert_eq!(result.redacted_text, "Patient SSN is [SSN_REDACTED]");
        assert_eq!(result.redaction_count, 1);
    }

    #[test]
    fn redact_email() {
        let result = redact_pii("Contact john@example.com for details");
        assert_eq!(
            result.redacted_text,
            "Contact [EMAIL_REDACTED] for details"
        );
        assert_eq!(result.redaction_count, 1);
    }

    #[test]
    fn redact_multiple() {
        let result = redact_pii("SSN: 123-45-6789, email: test@test.com");
        assert!(result.redacted_text.contains("[SSN_REDACTED]"));
        assert!(result.redacted_text.contains("[EMAIL_REDACTED]"));
        assert_eq!(result.redaction_count, 2);
    }

    #[test]
    fn no_pii() {
        let result = redact_pii("This is a normal message with no PII");
        assert_eq!(result.redaction_count, 0);
        assert_eq!(
            result.redacted_text,
            "This is a normal message with no PII"
        );
    }

    #[test]
    fn contains_pii_check() {
        assert!(contains_pii("My SSN is 123-45-6789"));
        assert!(!contains_pii("Hello world"));
    }

    #[test]
    fn redact_mrn() {
        let result = redact_pii("Medical record MRN: 12345678");
        assert!(result.redacted_text.contains("[MRN_REDACTED]"));
    }

    #[test]
    fn redact_api_key() {
        let result = redact_pii("Use key token_example_abc123def456ghi789jkl012mno");
        assert!(result.redacted_text.contains("[API_KEY_REDACTED]"));
    }

    #[test]
    fn redact_aws_key() {
        let result = redact_pii("AWS key: AKIAIOSFODNN7EXAMPLE");
        assert!(result.redacted_text.contains("[AWS_KEY_REDACTED]"));
    }

    #[test]
    fn redact_ip_address() {
        let result = redact_pii("Server at 192.168.1.100");
        assert!(result.redacted_text.contains("[IP_REDACTED]"));
    }
}
