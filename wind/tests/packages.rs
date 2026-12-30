use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn project_dir() -> PathBuf {
    let directory = std::env::temp_dir().join(format!("wind_packages_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    fs::write(
        directory.join("project.air"),
        "project = \"demo\"\nversion = \"0.1.0\"\n\n[packages]\n",
    )
    .unwrap();
    directory
}

fn run_wind(directory: &PathBuf, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_wind"))
        .args(args)
        .current_dir(directory)
        .env("AIR", "/chemin/inexistant/air")
        .output()
        .unwrap();
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn embedded_packages_work_without_air() {
    let directory = project_dir();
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

    let _ = fs::remove_dir_all(directory);
}
