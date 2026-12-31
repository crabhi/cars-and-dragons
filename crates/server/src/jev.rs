//! Asks the decision model Jev over HTTPS, if there is a key for it.

use dm_core::{Error, Result};
use serde_json::Value;
use std::time::Duration;

/// A page is saved before it is checked, so a slow answer is not worth waiting for.
const PATIENCE: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub struct Jev {
    base: String,
    key: String,
}

impl Jev {
    pub fn new(base: &str, key: &str) -> Jev {
        Jev {
            base: base.trim_end_matches('/').into(),
            key: key.trim().into(),
        }
    }

    /// Settings under the names TypeSafe's own libraries use. None without a key.
    pub fn from_env() -> Option<Jev> {
        let key = std::env::var("TYPESAFE_API_KEY")
            .ok()
            .filter(|k| !k.trim().is_empty())?;
        let base = std::env::var("TYPESAFE_BASE_URL").unwrap_or_else(|_| "https://api.typesafe.ai".into());
        Some(Jev::new(&base, &key))
    }

    pub async fn ask(&self, question: &Value) -> Result<Value> {
        let (jev, body) = (self.clone(), question.to_string());
        let asked = tokio::task::spawn_blocking(move || jev.post(&body)).await;
        asked.map_err(|e| Error(format!("asking Jev: {e}")))?
    }

    fn post(&self, body: &str) -> Result<Value> {
        // Errors name the address and the cause, never the key.
        let failed = |e: ureq::Error| Error(format!("Jev did not answer: {e}"));
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(PATIENCE))
            .build()
            .into();
        let text = agent
            .post(format!("{}/v1/systemone", self.base))
            .header("Authorization", format!("Bearer {}", self.key))
            .header("Content-Type", "application/json")
            .send(body)
            .and_then(|mut r| r.body_mut().read_to_string())
            .map_err(failed)?;
        serde_json::from_str(&text).map_err(|e| Error(format!("Jev's answer is not JSON: {e}")))
    }
}
