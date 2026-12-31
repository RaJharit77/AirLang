use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn home() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!("gust_test_{}_{nonce}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn run(home: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gust"))
        .args(args)
        .env("AIRLANG_HOME", home)
        .output()
        .unwrap()
}

#[test]
fn version_and_help_are_available() {
    let home = home();
    let output = run(&home, &["version"]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "gust 0.1.0\n");

    let output = run(&home, &["help"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("gust install"));
    assert!(stdout.contains("gust fix"));
    assert!(stdout.contains("Linux x86_64/AArch64"));
    let _ = fs::remove_dir_all(home);
}

#[test]
fn path_uses_airlang_home() {
    let home = home();
    let output = run(&home, &["path"]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), format!("{}\n", home.display()));
    let _ = fs::remove_dir_all(home);
}

#[test]
fn invalid_version_is_rejected_before_download() {
    let home = home();
    let output = run(&home, &["install", "../main"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("tag de release invalide"), "{stderr}");

    let output = run(&home, &["fix", "../main"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("tag de release invalide"), "{stderr}");

    let output = run(&home, &["fix", "v2.12.1", "v2.12.2"]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("usage : gust fix [version]"), "{stderr}");
    let _ = fs::remove_dir_all(home);
}
