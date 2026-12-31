use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

fn project_dir(label: &str) -> PathBuf {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let directory = std::env::temp_dir().join(format!("blast_test_{label}_{}_{nonce}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    directory
}

fn run(directory: &PathBuf, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_blast"))
        .args(args)
        .current_dir(directory)
        .env("AIR", "/chemin/inexistant/air")
        .output()
        .unwrap()
}

fn write_manifest(directory: &PathBuf, content: &str) {
    fs::write(directory.join("project.air"), content).unwrap();
}

#[test]
fn optional_packages_are_independent_and_install_without_air() {
    let directory = project_dir("optional");
    write_manifest(
        &directory,
        "project = \"demo\"\n\n[packages]\njson = \"1.0.0\"\n\n[optional]\ncsv = \"1.0.0\"\nmathx = \"1.0.0\"\n",
    );
    let output = run(&directory, &["install-deps"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    for name in ["csv", "mathx"] {
        assert!(directory.join(format!("air_modules/{name}.air")).is_file());
    }
    let manifest = fs::read_to_string(directory.join("project.air")).unwrap();
    assert!(manifest.contains("[packages]\njson = \"1.0.0\""));
    assert!(manifest.contains("[optional]\ncsv ="));
    assert!(manifest.contains("mathx ="));

    let output = run(&directory, &["add", "stringx"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(directory.join("air_modules/stringx.air").is_file());
    let output = run(&directory, &["remove", "stringx"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(!directory.join("air_modules/stringx.air").exists());
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn removing_optional_preserves_a_required_package() {
    let directory = project_dir("required");
    write_manifest(
        &directory,
        "project = \"demo\"\n\n[packages]\njson = \"1.0.0\"\n\n[optional]\njson = \"1.0.0\"\n",
    );
    fs::create_dir_all(directory.join("air_modules")).unwrap();
    fs::write(directory.join("air_modules/json.air"), "required").unwrap();
    let output = run(&directory, &["remove", "json"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(directory.join("air_modules/json.air").is_file());
    let manifest = fs::read_to_string(directory.join("project.air")).unwrap();
    assert!(manifest.contains("[packages]\njson = \"1.0.0\""));
    assert!(!manifest.contains("[optional]\njson ="));
    let _ = fs::remove_dir_all(directory);
}

#[test]
fn list_and_invalid_arguments_are_clear() {
    let directory = project_dir("cli");
    write_manifest(&directory, "project = \"demo\"\n\n[packages]\njson = \"1.0.0\"\n\n[optional]\n");
    let output = run(&directory, &["packages"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for name in ["csv", "json", "mathx", "stringx"] {
        assert!(stdout.contains(name), "{name} absent de {stdout}");
    }
    assert!(stdout.contains("obligatoire"));

    let output = run(&directory, &["add", "unknown"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("inconnu"));
    let output = run(&directory, &["install-deps", "--all"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage : blast install-deps"));
    let _ = fs::remove_dir_all(directory);
}
