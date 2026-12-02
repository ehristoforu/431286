use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;

/// Per-transport configuration. Kept as a JSON-shaped map so a new transport can
/// add a setting without changing the core ABI.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransportConfig {
    values: BTreeMap<String, Value>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ConfigError {
    #[error("missing required setting `{0}`")]
    Missing(String),
    #[error("setting `{0}` has the wrong type, expected {1}")]
    WrongType(String, &'static str),
    #[error("setting `{0}` is out of range")]
    OutOfRange(String),
    #[error("invalid value for `{0}`: {1}")]
    Invalid(String, String),
}

impl TransportConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_iter<I, K>(items: I) -> Self
    where
        I: IntoIterator<Item = (K, Value)>,
        K: Into<String>,
    {
        Self {
            values: items.into_iter().map(|(k, v)| (k.into(), v)).collect(),
        }
    }

    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<Value>) -> &mut Self {
        self.values.insert(key.into(), value.into());
        self
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &Value)> {
        self.values.iter()
    }

    pub fn required_str(&self, key: &str) -> Result<&str, ConfigError> {
        self.values
            .get(key)
            .ok_or_else(|| ConfigError::Missing(key.to_owned()))?
            .as_str()
            .ok_or_else(|| ConfigError::WrongType(key.to_owned(), "string"))
    }

    pub fn str(&self, key: &str, default: &'static str) -> Result<&str, ConfigError> {
        match self.values.get(key) {
            None => Ok(default),
            Some(value) => value
                .as_str()
                .ok_or_else(|| ConfigError::WrongType(key.to_owned(), "string")),
        }
    }

    pub fn bool(&self, key: &str, default: bool) -> Result<bool, ConfigError> {
        match self.values.get(key) {
            None => Ok(default),
            Some(value) => value
                .as_bool()
                .ok_or_else(|| ConfigError::WrongType(key.to_owned(), "boolean")),
        }
    }

    pub fn u16(&self, key: &str, default: u16) -> Result<u16, ConfigError> {
        match self.values.get(key) {
            None => Ok(default),
            Some(value) => value
                .as_u64()
                .and_then(|n| u16::try_from(n).ok())
                .ok_or_else(|| ConfigError::WrongType(key.to_owned(), "u16")),
        }
    }

    pub fn u32(&self, key: &str, default: u32) -> Result<u32, ConfigError> {
        match self.values.get(key) {
            None => Ok(default),
            Some(value) => value
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| ConfigError::WrongType(key.to_owned(), "u32")),
        }
    }

    pub fn string_list(&self, key: &str) -> Result<Vec<String>, ConfigError> {
        let Some(value) = self.values.get(key) else {
            return Ok(Vec::new());
        };
        let array = value
            .as_array()
            .ok_or_else(|| ConfigError::WrongType(key.to_owned(), "array of strings"))?;
        array
            .iter()
            .map(|item| {
                item.as_str()
                    .map(ToOwned::to_owned)
                    .ok_or_else(|| ConfigError::WrongType(key.to_owned(), "array of strings"))
            })
            .collect()
    }

    /// Reject unknown keys. Front ends call this after the transport validates
    /// its own schema, so a typo in a profile fails loudly instead of silently
    /// falling back to a default.
    pub fn deny_unknown(&self, allowed: &[&str]) -> Result<(), ConfigError> {
        for key in self.values.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(ConfigError::Invalid(
                    key.clone(),
                    "unknown setting; see the transport documentation".into(),
                ));
            }
        }
        Ok(())
    }
}

impl fmt::Display for TransportConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("{")?;
        for (index, (key, value)) in self.values.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            let shown = if crate::redact::is_secret_key(key) {
                "\"<redacted>\""
            } else {
                match value {
                    Value::String(_) => "\"…\"",
                    _ => "…",
                }
            };
            write!(f, "{key}: {shown}")?;
        }
        f.write_str("}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typed_reads_and_defaults() {
        let cfg = TransportConfig::from_iter([
            ("host", json!("127.0.0.1")),
            ("port", json!(1080)),
            ("enabled", json!(true)),
            ("names", json!(["a", "b"])),
        ]);
        assert_eq!(cfg.required_str("host").unwrap(), "127.0.0.1");
        assert_eq!(cfg.u16("port", 1).unwrap(), 1080);
        assert!(cfg.bool("enabled", false).unwrap());
        assert_eq!(cfg.string_list("names").unwrap(), ["a", "b"]);
        assert_eq!(cfg.u16("missing", 7).unwrap(), 7);
    }

    #[test]
    fn wrong_types_are_reported() {
        let cfg = TransportConfig::from_iter([("port", json!("nope"))]);
        assert_eq!(
            cfg.u16("port", 0).unwrap_err(),
            ConfigError::WrongType("port".into(), "u16")
        );
    }

    #[test]
    fn unknown_keys_are_rejected_after_validation() {
        let cfg = TransportConfig::from_iter([("host", json!("x")), ("typo", json!(1))]);
        assert!(cfg.deny_unknown(&["host"]).is_err());
    }

    #[test]
    fn display_redacts_secret_keys() {
        let cfg = TransportConfig::from_iter([("password", json!("hunter2")), ("port", json!(1))]);
        let shown = cfg.to_string();
        assert!(!shown.contains("hunter2"));
        assert!(shown.contains("<redacted>"));
    }
}
