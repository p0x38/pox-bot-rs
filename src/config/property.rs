use anyhow::{Result, bail};
use serde_json::Value;

/// Defines the expected data type of a configuration property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropertyType {
    String,
    Boolean,
    Integer,
    Number,
}

impl PropertyType {
    /// Returns the human-readable name of this property type.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Boolean => "boolean",
            Self::Integer => "integer",
            Self::Number => "number",
        }
    }

    /// Parses a textual value into its corresponding JSON value.
    pub(crate) fn parse(self, value: &str) -> Result<Value> {
        match self {
            Self::String => Ok(Value::String(value.to_owned())),
            Self::Boolean | Self::Integer | Self::Number => {
                let parsed: Value = serde_json::from_str(value)?;

                if self.matches(&parsed) {
                    Ok(parsed)
                } else {
                    bail!("Expected {}, received an incompatible value", self.name())
                }
            }
        }
    }

    /// Checks whether a JSON value matches this property type.
    pub(crate) fn matches(self, value: &Value) -> bool {
        match self {
            Self::String => value.is_string(),
            Self::Boolean => value.is_boolean(),
            Self::Integer => value.is_i64() || value.is_u64(),
            Self::Number => value.is_number(),
        }
    }
}

/// Describes a registered configuration property.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PropertyDefinition {
    /// Canonical configuration key.
    pub(crate) name: &'static str,

    /// Corresponding environment variable.
    pub(crate) env_name: &'static str,

    /// Human-readable property description.
    pub(crate) description: &'static str,

    /// Expected value type.
    pub(crate) value_type: PropertyType,

    /// Whether this property must be provided.
    pub(crate) required: bool,

    /// Default value represented as text.
    pub(crate) default_value: Option<&'static str>,
}

impl PropertyDefinition {
    /// Parses this property's default value.
    pub(crate) fn parsed_default(&self) -> Result<Option<Value>> {
        self.default_value
            .map(|value| self.value_type.parse(value))
            .transpose()
    }
}

/// Registry of all supported configuration properties.
///
/// Add new configuration properties here to make them available
/// to the configuration loader and validator.
pub(crate) const VALID_PROPERTIES: &[PropertyDefinition] = &[
    PropertyDefinition {
        name: "discord_token",
        env_name: "DISCORD_TOKEN",
        description: "Discord bot authentication token.",
        value_type: PropertyType::String,
        required: true,
        default_value: None,
    },
    PropertyDefinition {
        name: "log_level",
        env_name: "RUST_LOG_LEVEL",
        description: "Application logging verbosity.",
        value_type: PropertyType::String,
        required: false,
        default_value: Some("info"),
    },
];

/// Finds a property definition by its canonical configuration key.
pub(crate) fn find_property(name: &str) -> Option<&'static PropertyDefinition> {
    VALID_PROPERTIES
        .iter()
        .find(|property| property.name == name)
}
