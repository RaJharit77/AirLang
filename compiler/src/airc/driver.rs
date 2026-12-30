//! Pipeline complet du compilateur : lecture → parsing → modules → type check → C.
//! Portage Rust de `compiler/driver.py`.

use std::path::{Path, PathBuf};

use super::ast::Program;
use super::codegen::CCodegen;
use super::errors::AirError;
use super::modules;
use super::parser;
use super::typecheck::TypeChecker;

pub fn check(filename: &Path, source: &str) -> Result<Program, AirError> {
    let mut program = parser::parse_source(source, &filename.to_string_lossy())?;
    let stdlib_dir = find_air_home().map(|root| root.join("stdlib")).ok_or_else(|| {
        AirError::simple(
            "Impossible de trouver le dossier d'installation d'AirLang (avec `stdlib/` et `runtime/`).\nAstuce : définissez la variable d'environnement AIR_HOME.",
        )
    })?;
    let fname = filename.to_string_lossy().to_string();
    modules::resolve_imports(&mut program, source, &fname, &stdlib_dir)?;
    let mut checker = TypeChecker::new(source, &fname);
    checker.check(&mut program);
    if let Some(e) = checker.errors.into_iter().next() {
        return Err(e);
    }
    Ok(program)
}

pub fn compile_to_c(filename: &Path, source: &str) -> Result<String, AirError> {
    let mut program = check(filename, source)?;
    let fname = filename.to_string_lossy().to_string();
    let mut gen = CCodegen::new(source, &fname);
    gen.generate(&mut program)
}

/// Racine d'installation AirLang (contenant `runtime/` et `stdlib/`).
pub fn find_air_home() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("AIR_HOME") {
        let p = PathBuf::from(home);
        if p.join("runtime").join("air_runtime.h").exists() {
            return Some(p);
        }
    }
    // 1. à partir du répertoire courant (cas le plus courant : le projet de l'utilisateur)
    let mut dir = std::env::current_dir().ok()?;
    loop {
        if dir.join("runtime").join("air_runtime.h").exists() && dir.join("stdlib").is_dir() {
            return Some(dir);
        }
        if !dir.pop() {
            break;
        }
    }
    // 2. à côté de l'exécutable (installation déplacée)
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf())?;
        for _ in 0..5 {
            if dir.join("runtime").join("air_runtime.h").exists() && dir.join("stdlib").is_dir() {
                return Some(dir);
            }
            if !dir.pop() {
                break;
            }
        }
    }
    // 3. binaire autonome (ex. `cargo install`) : extraire les fichiers embarqués
    materialize_home()
}

/// Fichiers embarqués dans le binaire : runtime, stdlib et paquets.
pub const EMBEDDED: &[(&str, &str)] = &[
    (
        "runtime/air_runtime.h",
        include_str!("../../../runtime/air_runtime.h"),
    ),
    (
        "runtime/air_runtime.c",
        include_str!("../../../runtime/air_runtime.c"),
    ),
    (
        "runtime/air_stdlib.c",
        include_str!("../../../runtime/air_stdlib.c"),
    ),
    ("stdlib/io.air", include_str!("../../../stdlib/io.air")),
    ("stdlib/list.air", include_str!("../../../stdlib/list.air")),
    ("stdlib/math.air", include_str!("../../../stdlib/math.air")),
    (
        "stdlib/string.air",
        include_str!("../../../stdlib/string.air"),
    ),
    ("stdlib/time.air", include_str!("../../../stdlib/time.air")),
    ("stdlib/net.air", include_str!("../../../stdlib/net.air")),
    ("stdlib/http.air", include_str!("../../../stdlib/http.air")),
    ("stdlib/concurrency.air", include_str!("../../../stdlib/concurrency.air")),
    ("packages/csv.air", include_str!("../../../packages/csv.air")),
    (
        "packages/json.air",
        include_str!("../../../packages/json.air"),
    ),
    (
        "packages/mathx.air",
        include_str!("../../../packages/mathx.air"),
    ),
    (
        "packages/stringx.air",
        include_str!("../../../packages/stringx.air"),
    ),
];

fn default_home() -> Option<PathBuf> {
    #[cfg(windows)]
    let home = std::env::var("USERPROFILE").ok()?;
    #[cfg(not(windows))]
    let home = std::env::var("HOME").ok()?;
    Some(PathBuf::from(home).join(".airlang"))
}

fn materialize_home() -> Option<PathBuf> {
    let root = default_home()?;
    for (rel, content) in EMBEDDED {
        let path = root.join(rel);
        if path.exists() {
            continue;
        }
        if let Some(parent) = path.parent() {
            if std::fs::create_dir_all(parent).is_err() {
                return None;
            }
        }
        if std::fs::write(&path, content).is_err() {
            return None;
        }
    }
    if root.join("runtime").join("air_runtime.h").exists() {
        Some(root)
    } else {
        None
    }
}

fn find_c_compiler() -> Option<String> {
    if let Ok(cc) = std::env::var("CC") {
        if !cc.trim().is_empty() {
            return Some(cc);
        }
    }
    for cc in ["gcc", "cc", "clang"] {
        if std::process::Command::new(cc)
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

/// Compile le C généré avec le runtime, produit un exécutable.
pub fn build_binary(filename: &Path, source: &str, output: &Path) -> Result<(), AirError> {
    let c_code = compile_to_c(filename, source)?;
    let cc = find_c_compiler().ok_or_else(|| {
        AirError::simple("Compilateur C introuvable (gcc, cc ou clang). Installez-en un, ou définissez CC.")
    })?;
    let home = find_air_home().ok_or_else(|| {
        AirError::simple("Impossible de trouver le dossier d'installation d'AirLang (avec `runtime/`).\nAstuce : définissez la variable d'environnement AIR_HOME.")
    })?;
    static TMP_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let tmp = std::env::temp_dir().join(format!(
        "airlang_{}_{}.c",
        std::process::id(),
        TMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::write(&tmp, c_code)
        .map_err(|e| AirError::simple(format!("Impossible d'écrire le fichier temporaire {} : {e}", tmp.display())))?;
    let runtime_c = home.join("runtime").join("air_runtime.c");
    let stdlib_c = home.join("runtime").join("air_stdlib.c");
    let mut cmd = std::process::Command::new(&cc);
    cmd.args(["-std=gnu11", "-O1", "-w", "-o"])
        .arg(output)
        .arg("-I")
        .arg(home.join("runtime"))
        .arg(&tmp)
        .arg(&runtime_c);
    if stdlib_c.exists() {
        cmd.arg(&stdlib_c);
    }
    #[cfg(not(windows))]
    cmd.arg("-pthread");
    cmd.arg("-lm");
    #[cfg(windows)]
    cmd.arg("-lws2_32");
    let out = cmd.output().map_err(|e| AirError::simple(format!("Impossible de lancer {cc} : {e}")))?;
    let _ = std::fs::remove_file(&tmp);
    if !out.status.success() {
        return Err(AirError::simple(format!(
            "La compilation C a échoué :\n{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    Ok(())
}
