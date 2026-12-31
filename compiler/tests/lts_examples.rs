use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const EXAMPLES: &[&str] = &[
    "examples/lts/simple/hello.air",
    "examples/lts/simple/variables.air",
    "examples/lts/medium/calculator.air",
    "examples/lts/medium/inventory.air",
    "examples/lts/complex/report.air",
    "examples/lts/extra/collections.air",
    "examples/lts/extra/modules/main.air",
];

fn repo_path(relative: &str) -> PathBuf {
    Path::new(REPO).join(relative)
}

#[test]
fn lts_examples_are_formatted() {
    let output = Command::new(env!("CARGO_BIN_EXE_air"))
        .arg("fmt")
        .arg("--check")
        .arg(repo_path("examples/lts"))
        .current_dir(repo_path("."))
        .output()
        .expect("lancement du formateur AirLang");
    assert!(
        output.status.success(),
        "les exemples LTS ne sont pas formatés :\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn lts_examples_match_expected_output() {
    for relative in EXAMPLES {
        let path = repo_path(relative);
        let expected_path = path.with_extension("expected");
        let expected = fs::read_to_string(&expected_path)
            .unwrap_or_else(|error| panic!("lecture de {} : {error}", expected_path.display()));
        let output = Command::new(env!("CARGO_BIN_EXE_air"))
            .arg("run")
            .arg(&path)
            .current_dir(repo_path("."))
            .output()
            .unwrap_or_else(|error| panic!("lancement de {} : {error}", path.display()));
        assert!(
            output.status.success(),
            "{} a échoué :\n{}{}",
            path.display(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "sortie différente pour {}",
            path.display()
        );
    }
}
