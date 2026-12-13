use std::env;

use anyhow::{Context, Result, ensure};

pub(crate) struct Config {
    pub(crate) discord_token: String,
}

impl Config {
    pub(crate) fn from_env() -> Result<Self> {
        let discord_token =
            env::var("DISCORD_TOKEN").context("DISCORD_TOKEN is not set")?;

        ensure!(
            !discord_token.trim().is_empty(),
            "DISCORD_TOKEN must not be empty"
        );

        Ok(Self { discord_token })
    }
}
