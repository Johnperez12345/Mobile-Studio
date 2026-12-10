//! Gemini-compatible JSON Schema normalization shared by the Mobile Studio AI provider.
//!
//! Gemini function declarations accept a narrower OpenAPI schema subset than
//! the JSON Schema emitted by some editor tools. Normalize tool schemas before
//! sending them to the Generative Language API so unsupported keywords and
//! nullable type arrays do not cause HTTP 400 errors.

use serde_json::{json, Map, Value};

/// Convert a JSON Schema value into the subset accepted by Gemini function
/// declarations. The input is never mutated.
pub fn sanitize_gemini_schema(schema: &Value) -> Value {
    match schema {
        Value::Object(map) => {
            // Gemini does not accept oneOf/anyOf. Prefer the first concrete
            // branch for union-like tool arguments rather than sending an
            // unsupported schema construct to the API.
            if let Some(variants) = map.get("oneOf").and_then(Value::as_array) {
                if let Some(first) = variants.iter().find(|v| {
                    v.get("type").and_then(Value::as_str) != Some("null")
                }) {
                    return sanitize_gemini_schema(first);
                }
            }
            if let Some(variants) = map.get("anyOf").and_then(Value::as_array) {
                if let Some(first) = variants.iter().find(|v| {
                    v.get("type").and_then(Value::as_str) != Some("null")
                }) {
                    return sanitize_gemini_schema(first);
                }
            }

            let mut out = Map::new();
            for (key, value) in map {
                match key.as_str() {
                    // Unsupported or unreliable JSON Schema constraints in
                    // Gemini function declarations.
                    "additionalProperties" | "$schema" | "minimum" | "maximum"
                    | "oneOf" | "anyOf" => continue,
                    "type" => {
                        if let Some(types) = value.as_array() {
                            let selected = types
                                .iter()
                                .filter_map(Value::as_str)
                                .find(|kind| *kind != "null")
                                .unwrap_or("string");
                            out.insert(key.clone(), json!(selected));
                        } else {
                            out.insert(key.clone(), value.clone());
                        }
                    }
                    "properties" => {
                        if let Some(properties) = value.as_object() {
                            let mut clean = Map::new();
                            for (name, property) in properties {
                                clean.insert(name.clone(), sanitize_gemini_schema(property));
                            }
                            out.insert(key.clone(), Value::Object(clean));
                        }
                    }
                    "items" => {
                        out.insert(key.clone(), sanitize_gemini_schema(value));
                    }
                    _ => {
                        out.insert(key.clone(), value.clone());
                    }
                }
            }

            // Gemini requires a concrete type for enum-only properties.
            if !out.contains_key("type") && out.contains_key("enum") {
                out.insert("type".into(), json!("string"));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::sanitize_gemini_schema;
    use serde_json::json;

    #[test]
    fn removes_unsupported_keywords_recursively() {
        let input = json!({
            "type": "object",
            "additionalProperties": false,
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "properties": {
                "name": {
                    "type": ["string", "null"],
                    "minimum": 1,
                    "maximum": 20
                },
                "items": {
                    "type": "array",
                    "items": {
                        "oneOf": [
                            {"type": "null"},
                            {"type": "integer"}
                        ]
                    }
                }
            }
        });
        let clean = sanitize_gemini_schema(&input);
        assert_eq!(clean["type"], "object");
        assert!(clean.get("additionalProperties").is_none());
        assert!(clean.get("$schema").is_none());
        assert_eq!(clean["properties"]["name"]["type"], "string");
        assert!(clean["properties"]["name"].get("minimum").is_none());
        assert_eq!(clean["properties"]["items"]["items"]["type"], "integer");
    }

    #[test]
    fn adds_string_type_to_enum_only_schema() {
        let clean = sanitize_gemini_schema(&json!({"enum": ["read", "write"]}));
        assert_eq!(clean["type"], "string");
        assert_eq!(clean["enum"], json!(["read", "write"]));
    }

    #[test]
    fn keeps_scalar_values_and_non_object_schemas() {
        assert_eq!(sanitize_gemini_schema(&json!("opaque")), json!("opaque"));
        assert_eq!(
            sanitize_gemini_schema(&json!({"type": ["null", "boolean"]})),
            json!({"type": "boolean"})
        );
    }
}
