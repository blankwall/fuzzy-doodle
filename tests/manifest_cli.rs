use std::io::Write;
use std::process::Command;
use tempfile::NamedTempFile;

#[test]
fn cli_manifest_outputs_valid_deterministic_json() {
    let mut temp_file = NamedTempFile::new().expect("failed to create temp file");
    temp_file
        .write_all(b"abc")
        .expect("failed to write test data");
    temp_file.flush().expect("failed to flush temp file");

    let file_path = temp_file.path().to_str().unwrap();
    let bin_path = env!("CARGO_BIN_EXE_fuzzy-doodle");

    let output = Command::new(bin_path)
        .args(["manifest", file_path])
        .output()
        .expect("failed to execute fuzzy-doodle binary");

    assert!(
        output.status.success(),
        "CLI exited with error: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    let trimmed = stdout.trim();

    let expected = format!(
        r#"{{"file":"{}","size_bytes":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"}}"#,
        file_path.escape_default()
    );

    assert_eq!(trimmed, expected);
}

#[test]
fn cli_manifest_fails_gracefully_on_missing_file() {
    let bin_path = env!("CARGO_BIN_EXE_fuzzy-doodle");

    let output = Command::new(bin_path)
        .args(["manifest", "non_existent_artifact_12345.bin"])
        .output()
        .expect("failed to execute fuzzy-doodle binary");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
