use anyhow::Result;
use serde_json::Value;
use std::fs;
use std::io::{self, Read};

/// Reads JSON from a file
pub fn read_json(file: &str) -> Result<Value> {
    let content = fs::read_to_string(file)?;
    let json: Value = serde_json::from_str(&content)?;
    Ok(json)
}

/// Reads JSON from stdin
pub fn read_json_from_stdin() -> Result<Value> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let json: Value = serde_json::from_str(&buffer)?;
    Ok(json)
}

/// Reads JSON from either a file or stdin
pub fn read_json_input(file: Option<&str>) -> Result<Value> {
    match file {
        Some(filename) => read_json(filename),
        None => read_json_from_stdin(),
    }
}

#[derive(Debug)]
enum ArraySelector {
    Index(usize),
    FilterEq { field: String, value: String },
}

/// Split a path like `.users[0].friends[?(@.name=="Bob")].age`
/// into top-level segments, respecting brackets/parentheses.
fn split_path_parts(path: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut bracket = 0usize;
    let mut paren = 0usize;

    for ch in path.trim_start_matches('.').chars() {
        match ch {
            '.' if bracket == 0 && paren == 0 => {
                if !cur.is_empty() {
                    parts.push(cur);
                    cur = String::new();
                }
            }
            '[' => {
                bracket += 1;
                cur.push(ch);
            }
            ']' => {
                if bracket > 0 {
                    bracket -= 1;
                }
                cur.push(ch);
            }
            '(' => {
                paren += 1;
                cur.push(ch);
            }
            ')' => {
                if paren > 0 {
                    paren -= 1;
                }
                cur.push(ch);
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
}

/// Parse a segment like `users[0][?(@.name=="Alice")]`
/// into the object key (`users`) and a list of array selectors.
fn parse_key_and_selectors(seg: &str) -> (String, Vec<ArraySelector>) {
    // key = chars before first '[' (or whole seg if none)
    let first_bracket = seg.find('[');
    let key = first_bracket
        .map(|i| seg[..i].to_string())
        .unwrap_or_else(|| seg.to_string());

    let mut selectors = Vec::new();
    let mut i = first_bracket.unwrap_or(seg.len());
    while i < seg.len() {
        // expect '[' ... ']'
        if seg.as_bytes()[i] != b'[' {
            break;
        }
        // find the matching ']'
        if let Some(end) = seg[i + 1..].find(']') {
            let content = &seg[i + 1..i + 1 + end]; // inside the brackets
            // Filter form: ?(@.field=="value")
            if content.trim_start().starts_with("?(") && content.trim_end().ends_with(')') {
                let mut cond = content.trim();
                // strip leading "?(" and trailing ")"
                cond = &cond[2..cond.len() - 1];
                let cond = cond.trim();

                // Expect "@.field==value"
                let cond = cond.strip_prefix("@.").unwrap_or(cond);
                // split on "=="
                if let Some(pos) = cond.find("==") {
                    let field = cond[..pos].trim().trim_start_matches('.');
                    let mut val = cond[pos + 2..].trim();

                    // strip optional quotes "..." or '...'
                    if (val.starts_with('"') && val.ends_with('"'))
                        || (val.starts_with('\'') && val.ends_with('\''))
                    {
                        val = &val[1..val.len() - 1];
                    }

                    selectors.push(ArraySelector::FilterEq {
                        field: field.to_string(),
                        value: val.to_string(),
                    });
                }
            } else {
                // Index form: number
                if let Ok(idx) = content.trim().parse::<usize>() {
                    selectors.push(ArraySelector::Index(idx));
                }
            }
            i = i + 1 + end + 1; // move past ']'
        } else {
            // unmatched bracket -> stop; query_json will treat as not found
            break;
        }
    }

    (key, selectors)
}

/// Query JSON by optional path (supports nested arrays, multi-indices, and simple filters)
pub fn query_json<'a>(json: &'a Value, path: Option<&str>) -> Option<&'a Value> {
    match path {
        None => Some(json),
        Some(p) if p.trim().is_empty() => Some(json),
        Some(p) => {
            let parts = split_path_parts(p);
            let mut current = json;

            for part in parts {
                let (key, selectors) = parse_key_and_selectors(&part);

                if !key.is_empty() {
                    current = current.get(&key)?;
                }

                for sel in selectors {
                    match sel {
                        ArraySelector::Index(idx) => {
                            if let Value::Array(arr) = current {
                                current = arr.get(idx)?;
                            } else {
                                return None;
                            }
                        }
                        ArraySelector::FilterEq { field, value } => {
                            if let Value::Array(arr) = current {
                                current = arr.iter().find(|item| match item.get(&field) {
                                    Some(Value::String(s)) => s == &value,
                                    Some(Value::Number(n)) => n.to_string() == value,
                                    Some(Value::Bool(b)) => {
                                        (*b && value == "true") || (!*b && value == "false")
                                    }
                                    _ => false,
                                })?;
                            } else {
                                return None;
                            }
                        }
                    }
                }
            }

            Some(current)
        }
    }
}

/// Print JSON value with optional pretty formatting
pub fn print_json(value: &Value, pretty: bool) -> Result<()> {
    if pretty {
        println!("{}", serde_json::to_string_pretty(value)?);
    } else {
        println!("{}", value);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_query_json_simple_path() {
        let json = json!({
            "name": "Alice",
            "age": 30
        });

        let result = query_json(&json, Some("name"));
        assert_eq!(result, Some(&json!("Alice")));

        let result = query_json(&json, Some("age"));
        assert_eq!(result, Some(&json!(30)));
    }

    #[test]
    fn test_query_json_nested_path() {
        let json = json!({
            "user": {
                "profile": {
                    "name": "Bob"
                }
            }
        });

        let result = query_json(&json, Some("user.profile.name"));
        assert_eq!(result, Some(&json!("Bob")));
    }

    #[test]
    fn test_query_json_array_index() {
        let json = json!({
            "items": ["first", "second", "third"]
        });

        let result = query_json(&json, Some("items[1]"));
        assert_eq!(result, Some(&json!("second")));
    }

    #[test]
    fn test_query_json_array_filter() {
        let json = json!({
            "users": [
                {"name": "Alice", "age": 30},
                {"name": "Bob", "age": 25}
            ]
        });

        let result = query_json(&json, Some("users[?(@.name==\"Alice\")]"));
        assert_eq!(result, Some(&json!({"name": "Alice", "age": 30})));
    }

    #[test]
    fn test_query_json_not_found() {
        let json = json!({"name": "Alice"});

        let result = query_json(&json, Some("nonexistent"));
        assert_eq!(result, None);
    }

    #[test]
    fn test_query_json_empty_path() {
        let json = json!({"name": "Alice"});

        let result = query_json(&json, None);
        assert_eq!(result, Some(&json));

        let result = query_json(&json, Some(""));
        assert_eq!(result, Some(&json));
    }

    #[test]
    fn test_split_path_parts() {
        assert_eq!(split_path_parts("name"), vec!["name"]);
        assert_eq!(split_path_parts("user.name"), vec!["user", "name"]);
        assert_eq!(split_path_parts("users[0].name"), vec!["users[0]", "name"]);
        assert_eq!(
            split_path_parts("users[?(@.name==\"Alice\")].age"),
            vec!["users[?(@.name==\"Alice\")]", "age"]
        );
    }

    #[test]
    fn test_parse_key_and_selectors() {
        let (key, selectors) = parse_key_and_selectors("users");
        assert_eq!(key, "users");
        assert_eq!(selectors.len(), 0);

        let (key, selectors) = parse_key_and_selectors("users[0]");
        assert_eq!(key, "users");
        assert_eq!(selectors.len(), 1);

        let (key, selectors) = parse_key_and_selectors("users[0][1]");
        assert_eq!(key, "users");
        assert_eq!(selectors.len(), 2);
    }

    #[test]
    fn test_read_json_input_with_file() {
        // Test the function with a file path (using existing functionality)
        use std::io::Write;
        use tempfile::NamedTempFile;

        let mut temp_file = NamedTempFile::new().unwrap();
        writeln!(temp_file, r#"{{"test": "value"}}"#).unwrap();

        let result = read_json_input(Some(temp_file.path().to_str().unwrap()));
        assert!(result.is_ok());
        let json = result.unwrap();
        assert_eq!(json["test"], "value");
    }
}
