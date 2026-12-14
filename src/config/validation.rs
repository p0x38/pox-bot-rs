use anyhow::{Result, bail};
use serde_json::{Map, Value};

use super::property::VALID_PROPERTIES;

pub(crate) fn validate(values: &Map<String, Value>) -> Result<()> {
    validate_unknown_properties(values)?;
    validate_required_properties(values)?;
    validate_property_types(values)?;

    Ok(())
}

/// Rejects configuration keys that are not registered.
fn validate_unknown_properties(values: &Map<String, Value>) -> Result<()> {
    for name in values.keys() {
        if !VALID_PROPERTIES
            .iter()
            .any(|property| property.name == name)
        {
            bail!("Unknown configuration property: {name}");
        }
    }

    Ok(())
}

/// Ensures all required properties have been provided.
fn validate_required_properties(values: &Map<String, Value>) -> Result<()> {
    for property in VALID_PROPERTIES {
        if property.required && !values.contains_key(property.name) {
            bail!(
                "Required configuration property '{}' is missing",
                property.name
            );
        }
    }

    Ok(())
}

/// Ensures all provided values match their registered types.
fn validate_property_types(values: &Map<String, Value>) -> Result<()> {
    for (name, value) in values {
        let Some(property) = VALID_PROPERTIES
            .iter()
            .find(|property| property.name == name)
        else {
            continue;
        };

        if !property.value_type.matches(value) {
            bail!(
                "Invalid type for configuration property '{}': expected {}",
                name,
                property.value_type.name()
            );
        }
    }

    Ok(())
}
