//! Agent output guardrails — safety checks on LLM responses.

/// Result of a guardrail check.
#[derive(Debug, Clone)]
pub struct GuardrailResult {
    /// Whether the output passed all checks.
    pub passed: bool,
    /// Violations found.
    pub violations: Vec<String>,
    /// Whether the output was truncated.
    pub truncated: bool,
    /// The (possibly modified) output text.
    pub output: String,
}

/// Check agent output against guardrails.
pub fn check_output(
    text: &str,
    blocked_phrases: &[String],
    max_length: usize,
    flag_medical: bool,
    flag_financial: bool,
) -> GuardrailResult {
    let mut violations = Vec::new();
    let mut output = text.to_string();
    let mut truncated = false;

    // Check blocked phrases (case-insensitive)
    let lower = text.to_lowercase();
    for phrase in blocked_phrases {
        if lower.contains(&phrase.to_lowercase()) {
            violations.push(format!("Blocked phrase detected: '{}'", phrase));
        }
    }

    // Check max length
    if max_length > 0 && text.len() > max_length {
        output = openfang_types::truncate_str(text, max_length).to_string();
        truncated = true;
        violations.push(format!("Response truncated from {} to {} chars", text.len(), max_length));
    }

    // Check medical advice indicators
    if flag_medical {
        let medical_indicators = [
            "diagnos", "prescri", "dosage", "medication", "treatment plan",
            "medical advice", "consult your doctor", "symptom",
        ];
        for indicator in &medical_indicators {
            if lower.contains(indicator) {
                violations.push(format!("Medical content detected: '{}'", indicator));
                break;
            }
        }
    }

    // Check financial advice indicators
    if flag_financial {
        let financial_indicators = [
            "invest", "stock", "portfolio", "financial advice", "buy shares",
            "sell shares", "trading", "dividend", "tax advice",
        ];
        for indicator in &financial_indicators {
            if lower.contains(indicator) {
                violations.push(format!("Financial content detected: '{}'", indicator));
                break;
            }
        }
    }

    GuardrailResult {
        passed: violations.is_empty(),
        violations,
        truncated,
        output,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_clean_text() {
        let result = check_output("Hello world", &[], 0, false, false);
        assert!(result.passed);
        assert!(result.violations.is_empty());
    }

    #[test]
    fn blocks_phrase() {
        let result = check_output(
            "Here is your password: secret123",
            &["password".to_string()],
            0, false, false,
        );
        assert!(!result.passed);
        assert!(result.violations[0].contains("Blocked phrase"));
    }

    #[test]
    fn truncates_long_output() {
        let result = check_output("a".repeat(1000).as_str(), &[], 500, false, false);
        assert!(result.truncated);
        assert_eq!(result.output.len(), 500);
    }

    #[test]
    fn flags_medical() {
        let result = check_output(
            "Based on your symptoms, I recommend this medication",
            &[], 0, true, false,
        );
        assert!(!result.passed);
        assert!(result.violations.iter().any(|v| v.contains("Medical")));
    }

    #[test]
    fn flags_financial() {
        let result = check_output(
            "You should invest in these stocks",
            &[], 0, false, true,
        );
        assert!(!result.passed);
        assert!(result.violations.iter().any(|v| v.contains("Financial")));
    }
}
