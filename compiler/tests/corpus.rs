//! Tests d'intégration du compilateur Rust, sans Python : corpus `tests/programs/` et
//! `tests/syntax/` (sorties `.expected`, normalement et sous GC stress), programmes d'erreurs
//! d'exécution, exemples exécutables de `docs/spec.md`, et compilation C stricte.
//!
//! Portage Rust de `tests/test_e2e.py`, `tests/test_syntax_corpus.py` et `tests/test_spec.py`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use air::airc::driver;

const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");

fn repo_path(rel: &str) -> PathBuf {
    Path::new(REPO).join(rel)
}

fn find_c_compiler() -> Option<String> {
    if let Ok(cc) = std::env::var("CC") {
        if !cc.trim().is_empty() {
            return Some(cc);
        }
    }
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

struct RunOutput {
    code: i32,
    stdout: String,
    stderr: String,
}

/// Compile `path` avec le compilateur Rust, exécute le binaire, renvoie la sortie.
fn run_program(label: &str, path: &Path, gc_stress: bool) -> RunOutput {
    let source = fs::read_to_string(path).expect("lecture du programme .air");
    let exe_dir = std::env::temp_dir().join(format!("air_test_{}_{label}", std::process::id()));
    let _ = fs::remove_dir_all(&exe_dir);
    fs::create_dir_all(&exe_dir).expect("création du dossier temporaire");
    let exe = exe_dir.join(path.file_stem().unwrap().to_string_lossy().to_string());
    driver::build_binary(path, &source, &exe).expect("compilation du programme");
    let mut cmd = Command::new(&exe);
    if gc_stress {
        cmd.env("AIR_GC_STRESS", "1");
    } else {
        cmd.env_remove("AIR_GC_STRESS");
    }
    let out = cmd.output().expect("exécution du binaire");
    RunOutput {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    }
}

fn expected_for(path: &Path) -> String {
    let mut expected = path.as_os_str().to_string_lossy().to_string();
    expected.truncate(expected.len() - ".air".len());
    fs::read_to_string(format!("{expected}.expected")).expect("lecture du .expected")
}

fn programs_with_expected(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let mut entries: Vec<PathBuf> = fs::read_dir(&d)
            .expect("lecture du dossier de corpus")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().map(|e| e == "air").unwrap_or(false) {
                let expected = p.as_os_str().to_string_lossy().replace(".air", ".expected");
                if Path::new(&expected).exists() {
                    found.push(p);
                }
            }
        }
    }
    found.sort();
    found
}

#[test]
fn programs_corpus_matches_expected_output() {
    let dir = repo_path("tests/programs");
    let programs = programs_with_expected(&dir);
    assert!(programs.len() >= 7, "corpus programs trop petit : {}", programs.len());
    for path in programs {
        let r = run_program("programs", &path, false);
        assert_eq!(r.code, 0, "{} a échoué :\n{}", path.display(), r.stderr);
        assert_eq!(r.stdout, expected_for(&path), "sortie différente pour {}", path.display());
    }
}

#[test]
fn programs_corpus_same_output_under_gc_stress() {
    let dir = repo_path("tests/programs");
    for path in programs_with_expected(&dir) {
        let r = run_program("programs_gc", &path, true);
        assert_eq!(r.code, 0, "{} (GC stress) a échoué :\n{}", path.display(), r.stderr);
        assert_eq!(
            r.stdout,
            expected_for(&path),
            "sortie différente sous GC stress pour {}",
            path.display()
        );
    }
}

#[test]
fn syntax_corpus_matches_expected_output() {
    let dir = repo_path("tests/syntax");
    let programs = programs_with_expected(&dir);
    assert!(programs.len() >= 8, "corpus syntax trop petit : {}", programs.len());
    for path in programs {
        let r = run_program("syntax", &path, false);
        assert_eq!(r.code, 0, "{} a échoué :\n{}", path.display(), r.stderr);
        assert_eq!(r.stdout, expected_for(&path), "sortie différente pour {}", path.display());
    }
}

#[test]
fn syntax_corpus_same_output_under_gc_stress() {
    let dir = repo_path("tests/syntax");
    for path in programs_with_expected(&dir) {
        let r = run_program("syntax_gc", &path, true);
        assert_eq!(r.code, 0, "{} (GC stress) a échoué :\n{}", path.display(), r.stderr);
        assert_eq!(
            r.stdout,
            expected_for(&path),
            "sortie différente sous GC stress pour {}",
            path.display()
        );
    }
}

#[test]
fn runtime_errors_are_clean_and_rattrapable_messages() {
    let cases: Vec<(&str, &str, &str)> = vec![
        ("div_zero.air", "avant\n", "division par zéro"),
        ("index_oob.air", "avant\n", "hors limites"),
        ("missing_key.air", "30\n", "introuvable"),
    ];
    for (name, expected_stdout, expected_in_stderr) in cases {
        let path = repo_path("tests/programs").join(name);
        let r = run_program("errors", &path, false);
        assert_eq!(r.code, 1, "{name} devrait quitter avec le code 1");
        assert_eq!(r.stdout, expected_stdout, "sortie stdout inattendue pour {name}");
        assert!(
            r.stderr.contains(expected_in_stderr),
            "stderr de {name} devrait contenir `{expected_in_stderr}` :\n{}",
            r.stderr
        );
        assert!(r.stderr.contains("Erreur d'exécution"), "stderr de {name} sans en-tête clair");
    }
}

/// Extrait les blocs ```air-run de `docs/spec.md` (avec leur ```text s'ils en ont un).
fn spec_blocks() -> Vec<(String, Option<String>)> {
    let text = fs::read_to_string(repo_path("docs/spec.md")).expect("lecture de docs/spec.md");
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i].trim() == "```air-run" {
            let mut code = Vec::new();
            i += 1;
            while i < lines.len() && lines[i].trim() != "```" {
                code.push(lines[i]);
                i += 1;
            }
            let mut expected = None;
            let mut j = i + 1;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            if j < lines.len() && lines[j].trim() == "```text" {
                let mut out = Vec::new();
                j += 1;
                while j < lines.len() && lines[j].trim() != "```" {
                    out.push(lines[j]);
                    j += 1;
                }
                expected = Some(out.join("\n"));
            }
            blocks.push((code.join("\n"), expected));
        }
        i += 1;
    }
    blocks
}

#[test]
fn spec_examples_run_and_match_documented_output() {
    let blocks = spec_blocks();
    assert!(blocks.len() >= 9, "blocs air-run de la spec introuvables");
    let filename = Path::new("docs/spec.md");
    for (n, (code, expected)) in blocks.iter().enumerate() {
        let source = format!("{code}\n");
        match expected {
            Some(expected) => {
                let exe_dir = std::env::temp_dir().join(format!("air_spec_{}", std::process::id()));
                fs::create_dir_all(&exe_dir).expect("dossier temporaire");
                let exe = exe_dir.join(format!("spec_{n}"));
                driver::build_binary(filename, &source, &exe)
                    .unwrap_or_else(|e| panic!("bloc {} de la spec ne compile pas : {e}", n + 1));
                let out = Command::new(&exe).output().expect("exécution");
                assert_eq!(out.status.code(), Some(0), "bloc {} de la spec a échoué", n + 1);
                assert_eq!(
                    String::from_utf8_lossy(&out.stdout).trim_end(),
                    expected.trim_end(),
                    "bloc {} de la spec : sortie différente de la documentation",
                    n + 1
                );
            }
            None => {
                driver::check(filename, &source)
                    .unwrap_or_else(|e| panic!("bloc {} de la spec ne vérifie pas : {e}", n + 1));
            }
        }
    }
}

#[test]
fn generated_c_compiles_without_warnings_in_strict_mode() {
    let Some(cc) = find_c_compiler() else {
        eprintln!("aucun compilateur C : test ignoré");
        return;
    };
    let source = fs::read_to_string(repo_path("tests/programs/features.air")).expect("lecture");
    let c_code = driver::compile_to_c(Path::new("features.air"), &source).expect("génération du C");
    let tmp = std::env::temp_dir().join(format!("air_strict_{}.c", std::process::id()));
    fs::write(&tmp, &c_code).expect("écriture du C");
    let include = repo_path("runtime");
    let out = Command::new(&cc)
        .args([
            "-std=gnu11",
            "-Wall",
            "-Wextra",
            "-Wno-unused-parameter",
            "-Wno-unused-function",
            "-Wno-unused-variable",
            "-Werror",
            "-fsyntax-only",
        ])
        .arg("-I")
        .arg(&include)
        .arg(&tmp)
        .output()
        .expect("lancement du compilateur C");
    let _ = fs::remove_file(&tmp);
    assert_eq!(
        out.status.code(),
        Some(0),
        "le C généré ne compile pas en mode strict :\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
