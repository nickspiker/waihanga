//! LLM provider abstraction. WIP.
//!
//! Today this module only contains the minimum needed to prove a connection to Anthropic works. No trait, no abstraction — that arrives with ticket 0003.

pub mod anthropic {
    use anyhow::{anyhow, Context, Result};
    use serde_json::{json, Value};

    const API_URL: &str = "https://api.anthropic.com/v1/messages";
    const API_VERSION: &str = "2023-06-01";
    const PING_MODEL: &str = "claude-haiku-4-5-20251001";

    /// Send a single user message to Claude and return the assistant's text.
    ///
    /// Minimal round-trip: no streaming, no tools, no system prompt. Used today as a login / connectivity check; the provider abstraction
    /// (ticket 0003) will replace it.
    pub async fn send(api_key: &str, prompt: &str) -> Result<String> {
        let client = reqwest::Client::new();
        let body = json!({
            "model": PING_MODEL,
            "max_tokens": 64,
            "messages": [{"role": "user", "content": prompt}],
        });

        let resp = client
            .post(API_URL)
            .header("x-api-key", api_key)
            .header("anthropic-version", API_VERSION)
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .context("sending request to Anthropic")?;

        let status = resp.status();
        let parsed: Value = resp.json().await.context("parsing response JSON")?;

        if !status.is_success() {
            return Err(anyhow!("Anthropic API returned {}: {}", status, parsed));
        }

        parsed["content"][0]["text"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| anyhow!("no text in response: {}", parsed))
    }
}
