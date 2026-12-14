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

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::validate;

    #[test]
    fn accepts_valid_configuration() {
        let values = Map::from_iter([
            ("discord_token".to_owned(), json!("test-token")),
            ("log_level".to_owned(), json!("info")),
        ]);

        assert!(validate(&values).is_ok());
    }

    #[test]
    fn rejects_unknown_properties() {
        let values = Map::from_iter([
            ("discord_token".to_owned(), json!("test-token")),
            ("unknown_property".to_owned(), json!(true)),
        ]);

        let error = validate(&values).unwrap_err();

        assert!(error.to_string().contains("Unknown configuration property"));
    }

    #[test]
    fn rejects_missing_required_properties() {
        let values = Map::from_iter([("log_level".to_owned(), json!("info"))]);

        let error = validate(&values).unwrap_err();

        assert!(
            error
                .to_string()
                .contains("Required configuration property")
        );
    }

    #[test]
    fn rejects_incompatible_property_types() {
        let values = Map::from_iter([("discord_token".to_owned(), json!(12345))]);

        let error = validate(&values).unwrap_err();

        assert!(error.to_string().contains("Invalid type"));
    }

    #[test]
    fn accepts_configuration_without_optional_properties() {
        let values = Map::from_iter([("discord_token".to_owned(), json!("test-token"))]);

        assert!(validate(&values).is_ok());
    }
}
