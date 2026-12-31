use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn project_dir(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!(
        "wind_packages_{label}_{}_{nonce}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(
        directory.join("project.air"),
        "project = \"demo\"\nversion = \"0.1.0\"\n\n[packages]\n",
    )
    .unwrap();
    directory
}

fn run_wind_with_air(directory: &Path, args: &[&str], air: &Path) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_wind"))
        .args(args)
        .current_dir(directory)
        .env("AIR", air)
        .output()
        .unwrap();
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn run_wind(directory: &Path, args: &[&str]) -> (i32, String, String) {
    run_wind_with_air(directory, args, Path::new("/chemin/inexistant/air"))
}

fn air_binary() -> Option<PathBuf> {
    if let Some(program) = std::env::var_os("AIR") {
        let path = PathBuf::from(program);
        if path.is_file() {
            return Some(path);
        }
    }
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()?
        .join("compiler/target");
    for profile in ["debug", "release"] {
        let candidate = target.join(profile).join(if cfg!(windows) { "air.exe" } else { "air" });
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[test]
fn embedded_packages_work_without_air() {
    let directory = project_dir("fallback");
    let (code, output, error) = run_wind(&directory, &["packages"]);
    assert_eq!(code, 0, "wind packages a échoué : {error}");
    for name in ["csv", "json", "mathx", "stringx"] {
        assert!(output.contains(name), "{name} absent de {output}");
    }

    let (code, _, error) = run_wind(&directory, &["add", "json"]);
    assert_eq!(code, 0, "wind add a échoué : {error}");
    assert!(directory.join("air_modules/json.air").is_file());
    assert!(fs::read_to_string(directory.join("project.air"))
        .unwrap()
        .contains("json ="));

    let (code, _, error) = run_wind(&directory, &["remove", "json"]);
    assert_eq!(code, 0, "wind remove a échoué : {error}");
    assert!(!directory.join("air_modules/json.air").exists());

    fs::write(
        directory.join("project.air"),
        "project = \"demo\"\n\n[packages]\njson = \"1.0.0\"\n",
    )
    .unwrap();
    let (code, output, error) = run_wind(&directory, &["install-deps"]);
    assert_eq!(code, 0, "wind install-deps a échoué : {error}");
    assert!(output.contains("json"));
    assert!(directory.join("air_modules/json.air").is_file());

    let (code, output, error) = run_wind(&directory, &["install-deps", "--all"]);
    assert_eq!(code, 0, "wind install-deps --all a échoué : {error}");
    for name in ["csv", "json", "mathx", "stringx"] {
        assert!(output.contains(name), "{name} absent de {output}");
        assert!(directory.join(format!("air_modules/{name}.air")).is_file());
    }

    let (code, _, error) = run_wind(&directory, &["install-deps", "--invalid"]);
    assert_eq!(code, 2, "une option inconnue doit être refusée : {error}");
    assert!(error.contains("usage : wind install-deps [--all]"), "{error}");

    let manifest_before = fs::read_to_string(directory.join("project.air")).unwrap();
    let (code, _, error) = run_wind(&directory, &["install-deps", "--all"]);
    assert_eq!(code, 0, "la réinstallation --all doit être idempotente : {error}");
    let manifest_after = fs::read_to_string(directory.join("project.air")).unwrap();
    assert_eq!(manifest_after, manifest_before, "le manifeste a été dupliqué");

    let _ = fs::remove_dir_all(directory);
}

#[test]
fn embedded_packages_work_with_airlang_core() {
    let Some(air) = air_binary() else {
        eprintln!("compilateur air introuvable ; test du cœur AirLang ignoré");
        return;
    };
    let directory = project_dir("airlang-core");

    let (code, _, error) = run_wind_with_air(&directory, &["add", "json"], &air);
    assert_eq!(code, 0, "wind add avec AirLang a échoué : {error}");
    assert!(directory.join("air_modules/json.air").is_file());
    let manifest = fs::read_to_string(directory.join("project.air")).unwrap();
    assert_eq!(manifest.matches("json =").count(), 1, "{manifest}");

    let (code, _, error) = run_wind_with_air(&directory, &["add", "json"], &air);
    assert_eq!(code, 0, "la réinstallation avec AirLang a échoué : {error}");
    let manifest = fs::read_to_string(directory.join("project.air")).unwrap();
    assert_eq!(manifest.matches("json =").count(), 1, "{manifest}");

    let (code, output, error) = run_wind_with_air(&directory, &["install-deps"], &air);
    assert_eq!(code, 0, "wind install-deps avec AirLang a échoué : {error}");
    assert!(output.contains("json"));

    let (code, _, error) = run_wind_with_air(&directory, &["install-deps", "--all"], &air);
    assert_eq!(code, 0, "wind install-deps --all avec AirLang a échoué : {error}");
    for name in ["csv", "json", "mathx", "stringx"] {
        assert!(directory.join(format!("air_modules/{name}.air")).is_file());
    }

    let (code, _, error) = run_wind_with_air(&directory, &["remove", "json"], &air);
    assert_eq!(code, 0, "wind remove avec AirLang a échoué : {error}");
    assert!(!directory.join("air_modules/json.air").exists());
    let manifest = fs::read_to_string(directory.join("project.air")).unwrap();
    assert!(!manifest.contains("json ="), "{manifest}");

    let _ = fs::remove_dir_all(directory);
}
