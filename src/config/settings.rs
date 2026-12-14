use anyhow::Result;
use serde::Deserialize;
use serde_json::Value;

/// Application definition.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    /// Discord bot authentication token.
    pub(crate) discord_token: String,

    /// Application logging verbosity.
    pub(crate) log_level: String,
}

impl Config {
    /// Creates a configuration instance from validated values.
    pub(crate) fn from_value(value: Value) -> Result<Self> {
        Ok(serde_json::from_value(value)?)
    }
}
