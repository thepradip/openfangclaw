//! SkillForge — automated skill discovery and evaluation (adapted from ZeroClaw).
//!
//! Scouts community skill repositories, evaluates quality/compatibility,
//! and auto-integrates high-scoring skills into the registry.

use serde::{Deserialize, Serialize};

/// Configuration for SkillForge.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillForgeConfig {
    pub enabled: bool,
    pub auto_integrate: bool,
    pub sources: Vec<String>,
    pub scan_interval_hours: u64,
    pub min_score: f64,
    pub github_token: Option<String>,
    pub output_dir: String,
}

impl Default for SkillForgeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_integrate: false,
            sources: vec!["github".into(), "clawhub".into()],
            scan_interval_hours: 24,
            min_score: 0.7,
            github_token: None,
            output_dir: "skills/discovered".into(),
        }
    }
}

/// A discovered skill from scouting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutResult {
    pub url: String,
    pub name: String,
    pub description: Option<String>,
    pub stars: u32,
    pub language: String,
    pub source: String,
    pub last_updated: Option<String>,
}

/// Evaluation result for a discovered skill.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub skill: ScoutResult,
    pub score: f64,
    pub quality_score: f64,
    pub compatibility_score: f64,
    pub freshness_score: f64,
    pub popularity_score: f64,
    pub recommendation: Recommendation,
    pub notes: Vec<String>,
}

/// Recommendation for a discovered skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recommendation {
    /// Auto-integrate (high score + quality indicators).
    Auto,
    /// Manual review recommended (borderline score).
    Manual,
    /// Skip (too low score or incompatible).
    Skip,
}

/// Report from a full forge run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgeReport {
    pub scouted: usize,
    pub evaluated: usize,
    pub auto_integrated: usize,
    pub manual_review: usize,
    pub skipped: usize,
    pub results: Vec<EvaluationResult>,
}

/// The SkillForge engine.
pub struct SkillForge {
    config: SkillForgeConfig,
    http: reqwest::Client,
}

impl SkillForge {
    pub fn new(config: SkillForgeConfig) -> Self {
        Self {
            config,
            http: reqwest::Client::new(),
        }
    }

    /// Run the full forge pipeline: scout → evaluate → integrate.
    pub async fn forge(&self) -> Result<ForgeReport, String> {
        let mut report = ForgeReport {
            scouted: 0,
            evaluated: 0,
            auto_integrated: 0,
            manual_review: 0,
            skipped: 0,
            results: Vec::new(),
        };

        // Scout phase
        let mut candidates = Vec::new();
        for source in &self.config.sources {
            match source.as_str() {
                "github" => {
                    let mut results = self.scout_github().await?;
                    candidates.append(&mut results);
                }
                "clawhub" => {
                    let mut results = self.scout_clawhub().await?;
                    candidates.append(&mut results);
                }
                _ => {}
            }
        }
        report.scouted = candidates.len();

        // Evaluate phase
        for candidate in candidates {
            let evaluation = self.evaluate(&candidate);
            report.evaluated += 1;

            match evaluation.recommendation {
                Recommendation::Auto => report.auto_integrated += 1,
                Recommendation::Manual => report.manual_review += 1,
                Recommendation::Skip => report.skipped += 1,
            }

            report.results.push(evaluation);
        }

        Ok(report)
    }

    /// Scout GitHub for skill repositories.
    async fn scout_github(&self) -> Result<Vec<ScoutResult>, String> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("User-Agent", "openfang-skillforge/1.0".parse().unwrap());
        if let Some(ref token) = self.config.github_token {
            headers.insert(
                "Authorization",
                format!("Bearer {token}").parse().unwrap(),
            );
        }

        let resp = self.http
            .get("https://api.github.com/search/repositories")
            .query(&[
                ("q", "topic:openfang-skill OR topic:zeroclaw-skill"),
                ("sort", "stars"),
                ("per_page", "30"),
            ])
            .headers(headers)
            .send()
            .await
            .map_err(|e| format!("GitHub API error: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("GitHub API returned {}", resp.status()));
        }

        let body: serde_json::Value = resp.json().await
            .map_err(|e| format!("Failed to parse GitHub response: {e}"))?;

        let items = body["items"].as_array().cloned().unwrap_or_default();
        let results = items.iter().filter_map(|item| {
            Some(ScoutResult {
                url: item["html_url"].as_str()?.to_string(),
                name: item["name"].as_str()?.to_string(),
                description: item["description"].as_str().map(|s| s.to_string()),
                stars: item["stargazers_count"].as_u64().unwrap_or(0) as u32,
                language: item["language"].as_str().unwrap_or("unknown").to_string(),
                source: "github".to_string(),
                last_updated: item["pushed_at"].as_str().map(|s| s.to_string()),
            })
        }).collect();

        Ok(results)
    }

    /// Scout ClawHub for compatible skills.
    async fn scout_clawhub(&self) -> Result<Vec<ScoutResult>, String> {
        let resp = self.http
            .get("https://clawhub.dev/api/skills")
            .query(&[("compatible", "openfang"), ("limit", "30")])
            .send()
            .await
            .map_err(|e| format!("ClawHub API error: {e}"))?;

        if !resp.status().is_success() {
            return Ok(Vec::new()); // ClawHub may not be available
        }

        let items: Vec<serde_json::Value> = resp.json().await
            .unwrap_or_default();

        let results = items.iter().filter_map(|item| {
            Some(ScoutResult {
                url: item["url"].as_str()?.to_string(),
                name: item["name"].as_str()?.to_string(),
                description: item["description"].as_str().map(|s| s.to_string()),
                stars: item["downloads"].as_u64().unwrap_or(0) as u32,
                language: item["runtime"].as_str().unwrap_or("python").to_string(),
                source: "clawhub".to_string(),
                last_updated: item["updated_at"].as_str().map(|s| s.to_string()),
            })
        }).collect();

        Ok(results)
    }

    /// Evaluate a single skill candidate.
    pub fn evaluate(&self, skill: &ScoutResult) -> EvaluationResult {
        let quality_score = self.evaluate_quality(skill);
        let compatibility_score = self.evaluate_compatibility(skill);
        let freshness_score = self.evaluate_freshness(skill);
        let popularity_score = self.evaluate_popularity(skill);

        let score = quality_score * 0.3
            + compatibility_score * 0.3
            + freshness_score * 0.2
            + popularity_score * 0.2;

        let recommendation = if score >= self.config.min_score && quality_score >= 0.5 {
            Recommendation::Auto
        } else if score >= self.config.min_score * 0.8 {
            Recommendation::Manual
        } else {
            Recommendation::Skip
        };

        let mut notes = Vec::new();
        if quality_score < 0.5 {
            notes.push("Low quality score — missing README or tests".into());
        }
        if compatibility_score < 0.5 {
            notes.push("May not be compatible with OpenFang runtime".into());
        }

        EvaluationResult {
            skill: skill.clone(),
            score,
            quality_score,
            compatibility_score,
            freshness_score,
            popularity_score,
            recommendation,
            notes,
        }
    }

    fn evaluate_quality(&self, skill: &ScoutResult) -> f64 {
        let mut score: f64 = 0.5; // Base score
        if skill.description.is_some() {
            score += 0.2;
        }
        if skill.stars > 10 {
            score += 0.15;
        }
        if skill.stars > 100 {
            score += 0.15;
        }
        score.min(1.0)
    }

    fn evaluate_compatibility(&self, skill: &ScoutResult) -> f64 {
        match skill.language.to_lowercase().as_str() {
            "rust" => 1.0,
            "python" => 0.8,
            "javascript" | "typescript" => 0.7,
            "toml" => 0.9,
            _ => 0.4,
        }
    }

    fn evaluate_freshness(&self, skill: &ScoutResult) -> f64 {
        if let Some(ref updated) = skill.last_updated {
            if let Ok(date) = chrono::DateTime::parse_from_rfc3339(updated) {
                let days = chrono::Utc::now().signed_duration_since(date).num_days();
                if days < 30 { return 1.0; }
                if days < 90 { return 0.8; }
                if days < 365 { return 0.5; }
                return 0.2;
            }
        }
        0.3 // Unknown freshness
    }

    fn evaluate_popularity(&self, skill: &ScoutResult) -> f64 {
        match skill.stars {
            0..=5 => 0.2,
            6..=20 => 0.4,
            21..=50 => 0.6,
            51..=200 => 0.8,
            _ => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skillforge_config_defaults() {
        let cfg = SkillForgeConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.min_score, 0.7);
        assert_eq!(cfg.sources, vec!["github", "clawhub"]);
    }

    #[test]
    fn evaluate_high_quality_skill() {
        let forge = SkillForge::new(SkillForgeConfig::default());
        let skill = ScoutResult {
            url: "https://github.com/test/skill".into(),
            name: "great-skill".into(),
            description: Some("A great skill".into()),
            stars: 150,
            language: "Rust".into(),
            source: "github".into(),
            last_updated: Some(chrono::Utc::now().to_rfc3339()),
        };

        let result = forge.evaluate(&skill);
        assert!(result.score >= 0.7);
        assert_eq!(result.recommendation, Recommendation::Auto);
    }

    #[test]
    fn evaluate_low_quality_skill() {
        let forge = SkillForge::new(SkillForgeConfig::default());
        let skill = ScoutResult {
            url: "https://github.com/test/bad".into(),
            name: "bad-skill".into(),
            description: None,
            stars: 0,
            language: "unknown".into(),
            source: "github".into(),
            last_updated: None,
        };

        let result = forge.evaluate(&skill);
        assert!(result.score < 0.7);
        assert_eq!(result.recommendation, Recommendation::Skip);
    }

    #[test]
    fn recommendation_ordering() {
        let json = serde_json::to_string(&Recommendation::Auto).unwrap();
        assert_eq!(json, "\"auto\"");
    }
}
