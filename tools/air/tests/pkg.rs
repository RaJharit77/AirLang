//! Tests d'intégration du gestionnaire de paquets : `air init`, `air packages`, `air add`,
//! `air remove`, `air install`, et résolution de `import <paquet>` via `air_modules/`.
//! Tout passe par le binaire `air` dans un projet temporaire — aucun réseau, aucun Python.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn air_bin() -> &'static str {
    env!("CARGO_BIN_EXE_air")
}

fn find_c_compiler() -> Option<String> {
    for cc in ["gcc", "cc", "clang"] {
        if Command::new(cc)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Some(cc.to_string());
        }
    }
    None
}

fn run_air(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(air_bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("lancement de air");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn project_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("air_pkg_test_{}_{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("création du projet temporaire");
    dir
}

#[test]
fn package_workflow_init_add_run_remove_install() {
    if find_c_compiler().is_none() {
        eprintln!("aucun compilateur C : test ignoré");
        return;
    }
    let dir = project_dir("flow");

    let (code, out, _) = run_air(&dir, &["init", "demo"]);
    assert_eq!(code, 0, "air init a échoué");
    assert!(out.contains("demo"), "message d'air init inattendu : {out}");
    assert!(dir.join("project.air").is_file());
    assert!(dir.join("main.air").is_file());

    let (code, out, _) = run_air(&dir, &["packages"]);
    assert_eq!(code, 0, "air packages a échoué");
    for expected in ["mathx", "stringx", "csv", "json"] {
        assert!(out.contains(expected), "`{expected}` absent de air packages :\n{out}");
    }

    let (code, out, _) = run_air(&dir, &["add", "mathx"]);
    assert_eq!(code, 0, "air add mathx a échoué : {out}");
    assert!(dir.join("air_modules").join("mathx.air").is_file());
    let manifest = fs::read_to_string(dir.join("project.air")).unwrap();
    assert!(manifest.contains("mathx = \"1.0.0\""), "manifeste sans l'entrée : {manifest}");

    let (code, _, _) = run_air(&dir, &["add", "stringx"]);
    assert_eq!(code, 0, "air add stringx a échoué");

    fs::write(
        dir.join("main.air"),
        "import mathx\nimport stringx\n\nprint(\"pgcd = {mathx.gcd(48, 18)}\")\nprint(stringx.slugify(\"Mon Super Projet\"))\n",
    )
    .unwrap();
    let (code, out, err) = run_air(&dir, &["run", "main.air"]);
    assert_eq!(code, 0, "air run a échoué :\n{err}");
    assert_eq!(out, "pgcd = 6\nmon-super-projet\n");

    let (code, _, _) = run_air(&dir, &["remove", "mathx"]);
    assert_eq!(code, 0, "air remove a échoué");
    assert!(!dir.join("air_modules").join("mathx.air").exists());
    let manifest = fs::read_to_string(dir.join("project.air")).unwrap();
    let active = manifest
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .any(|l| l.contains("mathx = "));
    assert!(!active, "entrée active restante après remove : {manifest}");

    fs::write(dir.join("project.air"), format!("{manifest}\n[packages]\nmathx = \"1.0.0\"\n")).unwrap();
    let (code, out, _) = run_air(&dir, &["install"]);
    assert_eq!(code, 0, "air install a échoué");
    assert!(out.contains("mathx"), "sortie d'air install inattendue : {out}");
    assert!(dir.join("air_modules").join("mathx.air").is_file());
}

#[test]
fn unknown_package_gives_a_clear_error() {
    let dir = project_dir("unknown");
    run_air(&dir, &["init", "demo"]);
    let (code, _, err) = run_air(&dir, &["add", "paquet_inexistant"]);
    assert_eq!(code, 1);
    assert!(err.contains("inconnu"), "erreur peu claire : {err}");
    assert!(err.contains("air packages"), "l'erreur devrait suggérer `air packages` : {err}");
}

#[test]
fn bare_import_without_package_is_a_clear_error() {
    if find_c_compiler().is_none() {
        eprintln!("aucun compilateur C : test ignoré");
        return;
    }
    let dir = project_dir("missing");
    run_air(&dir, &["init", "demo"]);
    fs::write(dir.join("main.air"), "import truc_inconnu\n\nmain()\n").unwrap();
    let (code, _, err) = run_air(&dir, &["run", "main.air"]);
    assert_eq!(code, 1);
    assert!(err.contains("truc_inconnu"), "erreur sans le nom du module : {err}");
    assert!(err.contains("air add truc_inconnu"), "l'aide devrait suggérer air add : {err}");
}
