use std::io::Write;
use std::process::Command;
use tempfile::NamedTempFile;

#[test]
fn test_cli_basic_query() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, r#"{{"name": "Alice", "age": 30}}"#).unwrap();

    let output = Command::new("cargo")
        .args(&[
            "run",
            "--",
            "--file",
            temp_file.path().to_str().unwrap(),
            "--query",
            "name",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Alice"));
}

#[test]
fn test_cli_no_query_returns_full_json() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, r#"{{"name": "Bob"}}"#).unwrap();

    let output = Command::new("cargo")
        .args(&["run", "--", "--file", temp_file.path().to_str().unwrap()])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Bob"));
    assert!(stdout.contains("name"));
}

#[test]
fn test_cli_nonexistent_query() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, r#"{{"name": "Charlie"}}"#).unwrap();

    let output = Command::new("cargo")
        .args(&[
            "run",
            "--",
            "--file",
            temp_file.path().to_str().unwrap(),
            "--query",
            "nonexistent",
        ])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success()); // CLI handles gracefully
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not found") || stderr.contains("Error"));
}

#[test]
fn test_cli_stdin_input() {
    let json_data = r#"{"name": "StdinTest", "value": 42}"#;

    let mut child = Command::new("cargo")
        .args(&["run"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to execute command");

    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(json_data.as_bytes()).unwrap();
    }

    let output = child.wait_with_output().expect("Failed to read stdout");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("StdinTest"));
    assert!(stdout.contains("42"));
}

#[test]
fn test_cli_stdin_with_query() {
    let json_data = r#"{"user": {"name": "PipeTest"}, "id": 123}"#;

    let mut child = Command::new("cargo")
        .args(&["run", "--", "--query", "user.name"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("Failed to execute command");

    if let Some(stdin) = child.stdin.as_mut() {
        stdin.write_all(json_data.as_bytes()).unwrap();
    }

    let output = child.wait_with_output().expect("Failed to read stdout");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PipeTest"));
    assert!(!stdout.contains("123")); // Should only contain the queried value
}
