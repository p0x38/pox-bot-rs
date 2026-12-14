use std::{
    env,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use config::{Config as RawConfig, File};
use serde::Serialize;
use serde_json::{Map, Value};

use super::{property::VALID_PROPERTIES, settings::Config, validation};

/// Loads application configuration from multiple sources.
#[derive(Debug, Default)]
pub(crate) struct ConfigLoader {
    config_file: Option<(PathBuf, bool)>,
    overrides: Map<String, Value>,
}

impl ConfigLoader {
    /// Creates a loader and discovers the default configuration file.
    ///
    /// `POX_BOT_CONFIG` takes precedence over automatic discovery.
    /// Otherwise, `config.toml` is checked before `config.json`.
    pub(crate) fn new() -> Self {
        let config_file = env::var_os("POX_BOT_CONFIG")
            .map(|path| (PathBuf::from(path), true))
            .or_else(|| {
                ["config.toml", "config.json"]
                    .into_iter()
                    .map(PathBuf::from)
                    .find(|path| path.is_file())
                    .map(|path| (path, false))
            });

        Self {
            config_file,
            overrides: Map::new(),
        }
    }

    /// Sets an explicit configuration file.
    ///
    /// The file must exist and use a supported format.
    pub(crate) fn file(mut self, path: impl AsRef<Path>) -> Self {
        self.config_file = Some((path.as_ref().to_path_buf(), true));
        self
    }

    /// Adds a programmatic configuration override.
    ///
    /// Overrides have the highest configuration priority.
    pub(crate) fn set_override(
        mut self,
        name: impl Into<String>,
        value: impl Serialize,
    ) -> Result<Self> {
        let value = serde_json::to_value(value)?;
        self.overrides.insert(name.into(), value);

        Ok(self)
    }

    /// Loads, merges, validates, and deserializes configuration.
    pub(crate) fn load(self) -> Result<Config> {
        let mut values = Self::load_defaults()?;

        if let Some((path, required)) = self.config_file {
            Self::merge_file(&mut values, &path, required)?;
        }

        Self::merge_environment(&mut values)?;
        Self::merge_overrides(&mut values, self.overrides);

        validation::validate(&values)?;

        Config::from_value(Value::Object(values))
            .context("Failed to deserialize application configuration")
    }

    /// Loads registered default values.
    fn load_defaults() -> Result<Map<String, Value>> {
        let mut values = Map::new();

        for property in VALID_PROPERTIES {
            if let Some(value) = property.parsed_default()? {
                values.insert(property.name.to_owned(), value);
            }
        }

        Ok(values)
    }

    /// Loads and merges a configuration file.
    fn merge_file(values: &mut Map<String, Value>, path: &Path, required: bool) -> Result<()> {
        let source = File::from(path.to_path_buf()).required(required);

        let file_config = RawConfig::builder()
            .add_source(source)
            .build()
            .with_context(|| format!("Failed to load configuration file '{}'", path.display()))?;

        let file_values: Value = file_config
            .try_deserialize()
            .context("Failed to deserialize configuration file")?;

        let Some(file_values) = file_values.as_object() else {
            bail!("Configuration file must contain an object at its root");
        };

        values.extend(file_values.clone());

        Ok(())
    }

    /// Loads environment variables registered in `VALID_PROPERTIES`.
    fn merge_environment(values: &mut Map<String, Value>) -> Result<()> {
        for property in VALID_PROPERTIES {
            let Some(value) = env::var_os(property.env_name) else {
                continue;
            };

            let value = value.into_string().map_err(|_| {
                anyhow::anyhow!(
                    "Environment variable '{}' is not valid UTF-8",
                    property.env_name
                )
            })?;

            let parsed = property
                .value_type
                .parse(&value)
                .with_context(|| format!("Invalid environment variable '{}'", property.env_name))?;

            values.insert(property.name.to_owned(), parsed);
        }

        Ok(())
    }

    /// Applies programmatic overrides.
    fn merge_overrides(values: &mut Map<String, Value>, overrides: Map<String, Value>) {
        values.extend(overrides);
    }
}
