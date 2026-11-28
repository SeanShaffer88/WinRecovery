use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_winrecovery-cli");

#[test]
fn tracks_version_and_rejects_unknown_commands() {
    let version = Command::new(BIN).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap().trim(),
        env!("CARGO_PKG_VERSION")
    );

    let unknown = Command::new(BIN).arg("unknown").output().unwrap();
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    assert!(!unknown.stderr.is_empty());
}

#[test]
#[cfg(windows)]
fn native_query_returns_one_json_result() {
    let result = Command::new(BIN).arg("programs").output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let json = String::from_utf8(result.stdout).unwrap();
    assert!(json.trim().starts_with('['));
    assert_eq!(json.lines().count(), 1);
}
