//! Credential lookup for LLM providers.
//!
//! Reads `{PROVIDER}_API_KEY` from the environment and returns the value.
//! That's it. File-based fallback will be added alongside VSF support
//! (ticket 0007).

use anyhow::{anyhow, Result};

/// Load the API key for a named provider from its env var.
///
/// The env var name is `{PROVIDER}_API_KEY` with the provider name uppercased — e.g. `anthropic` → `ANTHROPIC_API_KEY`.
pub fn api_key(provider: &str) -> Result<String> {
    let var = format!("{}_API_KEY", provider.to_uppercase());
    std::env::var(&var).map_err(|_| anyhow!("{} is not set", var))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_provider_env_var() {
        std::env::set_var("TESTPROV_API_KEY", "xyz");
        assert_eq!(api_key("testprov").unwrap(), "xyz");
        std::env::remove_var("TESTPROV_API_KEY");
    }

    #[test]
    fn errors_when_missing() {
        std::env::remove_var("MISSING_API_KEY");
        assert!(api_key("missing").is_err());
    }
}
