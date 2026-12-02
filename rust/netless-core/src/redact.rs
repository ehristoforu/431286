/// Key-name heuristic for redaction. Matches exactly the shapes used in
/// profiles: `password`, `secret`, `token`, `private_key`, `psk`, `uuid`.
pub fn is_secret_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    [
        "password",
        "secret",
        "token",
        "private_key",
        "psk",
        "uuid",
        "auth",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

/// Replace values of secret-looking keys inside a JSON object tree. Used before
/// writing diagnostics or crash reports.
pub fn redact_json(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map.iter_mut() {
                if is_secret_key(key) {
                    *child = serde_json::Value::String("<redacted>".into());
                } else {
                    redact_json(child);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(redact_json),
        _ => {}
    }
}

/// Redact user-info from a URL-like string, keeping scheme and host.
pub fn redact_url(input: &str) -> String {
    let Some((scheme, rest)) = input.split_once("://") else {
        return input.to_owned();
    };
    let Some((authority, tail)) = rest.split_once('/') else {
        return format!("{scheme}://{rest}");
    };
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    format!("{scheme}://{host}/{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn redacts_nested_secrets() {
        let mut value = json!({
            "server": {"host": "example.org", "password": "x"},
            "users": [{"token": "abc", "name": "alice"}]
        });
        redact_json(&mut value);
        let text = value.to_string();
        assert!(!text.contains("\"x\""));
        assert!(!text.contains("\"abc\""));
        assert!(text.contains("alice"));
        assert!(text.contains("example.org"));
    }

    #[test]
    fn redacts_url_credentials() {
        assert_eq!(
            redact_url("https://user:pass@example.org/path"),
            "https://example.org/path"
        );
        assert_eq!(redact_url("turn:example.org:443"), "turn:example.org:443");
    }
}
