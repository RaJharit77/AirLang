//! `air` — point d'entrée unique d'AirLang (compilateur intégré, en Rust).
//!
//!   air run <fichier.air>            compile et exécute
//!   air build <fichier.air> [-o out] produit un binaire
//!   air check <fichier.air> [...]    vérifie sans compiler
//!   air emit-c <fichier.air>         affiche le C généré
//!   air test <fichier ou dossier>    exécute les fonctions test_*
//!   air fmt [--check] [--stdout] <fichiers ou dossiers>
//!   air version | help

use air::{airc, fmt};

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use airc::ast::{self, NodeData, unwrap_export};
use airc::driver;
use airc::errors::AirError;
use airc::pkg;
use airc::{is_source_file, SOURCE_EXTS};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        None | Some("help") | Some("-h") | Some("--help") => {
            println!("{HELP}");
            0
        }
        Some("version") | Some("--version") | Some("-V") => {
            println!("air {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("fmt") => cmd_fmt(&args[1..]),
        Some("lint") => cmd_lint(&args[1..]),
        Some("check") => cmd_check(&args[1..]),
        Some("emit-c") => cmd_emit_c(&args[1..]),
        Some("build") => cmd_build(&args[1..]),
        Some("run") => cmd_run(&args[1..]),
        Some("test") => cmd_test(&args[1..]),
        Some("init") => cmd_init(&args[1..]),
        Some("packages") => cmd_packages(),
        Some("add") => cmd_add(&args[1..]),
        Some("remove") => cmd_remove(&args[1..]),
        Some("install") => cmd_install(),
        Some(other) if is_source_file(other) => cmd_run(&args),
        Some(other) => {
            eprintln!("Erreur : commande inconnue `{other}`\n  = aide : `air help` liste les commandes");
            2
        }
    };
    exit(code);
}

const HELP: &str = "AirLang — simple comme respirer (compilateur en Rust, v2.12.0).

Usage :
  air run <fichier.air>            compile et exécute
  air build <fichier.air> [-o out] produit un binaire
  air check <fichier.air> [...]    vérifie sans compiler
  air emit-c <fichier.air>         affiche le code C généré
  air test <fichier ou dossier>    exécute les fonctions test_*
  air init [nom]                   crée un projet (project.air + main.air)
  air packages                     liste les paquets intégrés (installé ?)
  air add <paquet>                 installe un paquet dans air_modules/ et l'enregistre
  air remove <paquet>              désinstalle un paquet
  air install                      (ré)installe tous les paquets de project.air
  air fmt [--check] [--stdout] [--no-align] <fichiers ou dossiers>
                                   formate les fichiers .air (--check : ne modifie rien, code 1 si
                                   un fichier n'est pas formaté ; --no-align : n'aligne pas les champs)
  air lint <fichiers ou dossiers>  vérifie les conventions de nommage et l'affichage officiel
                                   (code 1 s'il y a des avertissements)
  air version                      affiche la version
  air help                         affiche cette aide";

fn fail(e: &AirError) -> i32 {
    eprint!("{}", e.format(true));
    1
}

fn read_source(path: &Path) -> Result<String, i32> {
    fs::read_to_string(path).map_err(|e| {
        eprintln!("Erreur : lecture de {} impossible : {e}", path.display());
        2
    })
}

fn cmd_check(args: &[String]) -> i32 {
    let files: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
    if files.is_empty() {
        eprintln!("Erreur : aucun fichier à vérifier\n  = aide : air check <fichier.air> [...]");
        return 2;
    }
    let mut failed = 0;
    for f in &files {
        let path = Path::new(f);
        let source = match read_source(path) {
            Ok(s) => s,
            Err(c) => return c,
        };
        match driver::check(path, &source) {
            Ok(_) => println!("OK : {f}"),
            Err(e) => {
                failed += 1;
                fail(&e);
            }
        }
    }
    if failed > 0 {
        1
    } else {
        0
    }
}

fn cmd_emit_c(args: &[String]) -> i32 {
    let mut out: Option<PathBuf> = None;
    let mut file: Option<&String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => match it.next() {
                Some(o) => out = Some(PathBuf::from(o)),
                None => {
                    eprintln!("Erreur : -o attend un nom de fichier");
                    return 2;
                }
            },
            s if s.starts_with('-') => {
                eprintln!("Erreur : option inconnue `{s}`");
                return 2;
            }
            _ => file = Some(a),
        }
    }
    let file = match file {
        Some(f) => f,
        None => {
            eprintln!("Erreur : aucun fichier à compiler\n  = aide : air emit-c <fichier.air>");
            return 2;
        }
    };
    let path = Path::new(file);
    let source = match read_source(path) {
        Ok(s) => s,
        Err(c) => return c,
    };
    match driver::compile_to_c(path, &source) {
        Ok(c) => match out {
            Some(o) => {
                if let Err(e) = fs::write(&o, &c) {
                    eprintln!("Erreur : écriture de {} impossible : {e}", o.display());
                    return 2;
                }
                println!("C écrit dans {}", o.display());
                0
            }
            None => {
                print!("{c}");
                0
            }
        },
        Err(e) => fail(&e),
    }
}

fn cmd_build(args: &[String]) -> i32 {
    let mut out: Option<PathBuf> = None;
    let mut file: Option<&String> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" => match it.next() {
                Some(o) => out = Some(PathBuf::from(o)),
                None => {
                    eprintln!("Erreur : -o attend un nom de fichier");
                    return 2;
                }
            },
            s if s.starts_with('-') => {
                eprintln!("Erreur : option inconnue `{s}`\n  = aide : air build <fichier.air> [-o sortie]");
                return 2;
            }
            _ => file = Some(a),
        }
    }
    let file = match file {
        Some(f) => f,
        None => {
            eprintln!("Erreur : aucun fichier à compiler\n  = aide : air build <fichier.air> [-o sortie]");
            return 2;
        }
    };
    let path = Path::new(file);
    let source = match read_source(path) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let output = out.unwrap_or_else(|| {
        path.with_extension("")
            .file_name()
            .map(|n| PathBuf::from(n))
            .unwrap_or_else(|| PathBuf::from("a.out"))
    });
    match driver::build_binary(path, &source, &output) {
        Ok(()) => {
            println!("binaire : {}", output.display());
            0
        }
        Err(e) => fail(&e),
    }
}

fn cmd_run(args: &[String]) -> i32 {
    let file = match args.iter().find(|a| !a.starts_with('-')) {
        Some(f) => f,
        None => {
            eprintln!("Erreur : aucun fichier à exécuter\n  = aide : air run <fichier.air>");
            return 2;
        }
    };
    let path = Path::new(file);
    let source = match read_source(path) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let exe = env::temp_dir().join(format!("airlang_run_{}", std::process::id()));
    if let Err(e) = driver::build_binary(path, &source, &exe) {
        return fail(&e);
    }
    let rest: Vec<&String> = args.iter().skip(1 + args.iter().position(|a| a == file).unwrap_or(0)).collect();
    let status = std::process::Command::new(&exe).args(&rest).status();
    let _ = fs::remove_file(&exe);
    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("Erreur : impossible de lancer le programme : {e}");
            2
        }
    }
}

// ── air test ──────────────────────────────────────────────────────────────────

fn find_test_files(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.to_path_buf()];
    }
    let mut found = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let mut entries: Vec<PathBuf> = match fs::read_dir(&dir) {
            Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
            Err(_) => continue,
        };
        entries.sort();
        for e in entries {
            let name = e.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
            if e.is_dir() {
                if !name.starts_with('.') && !name.starts_with('_') && name != "build" {
                    stack.push(e);
                }
            } else if is_source_file(&name) && (name.starts_with("test_") || {
                let stem = name.rsplit_once('.').map_or("", |(s, _)| s);
                stem.ends_with("_test")
            }) {
                found.push(e);
            }
        }
    }
    found.sort();
    found
}

fn test_functions(source: &str, path: &Path) -> Result<Vec<String>, AirError> {
    let program = driver::check(path, source)?;
    let mut names = Vec::new();
    for st in &program.statements {
        let d = unwrap_export(st);
        let b = d.borrow();
        if let NodeData::FunDecl(fd) = &b.data {
            if fd.name.starts_with("test_") {
                if !fd.params.is_empty() {
                    return Err(AirError::new(
                        "Erreur",
                        format!("le test `{}` ne doit pas avoir de paramètres", fd.name),
                        b.line,
                        b.column,
                        path.to_string_lossy(),
                        Some(source.to_string()),
                        Some("un test s'écrit `fun test_nom()`".into()),
                        fd.name.len(),
                    ));
                }
                names.push(fd.name.clone());
            }
        }
    }
    Ok(names)
}

fn runner_source(names: &[String]) -> String {
    let mut out = String::from("\nfun air_run_all_tests()\n    passed = 0\n    failed = 0\n");
    for n in names {
        out.push_str(&format!(
            "    try\n        {n}()\n        passed += 1\n        output \"  ✔ {n}\"\n    catch e\n        failed += 1\n        output \"  ✘ {n} : {{e.message}}\"\n    end\n"
        ));
    }
    out.push_str("    output \"{passed} réussi(s), {failed} échoué(s)\"\n    if failed > 0\n        exit(1)\n    end\nend\nair_run_all_tests()\n");
    out
}

fn cmd_test(args: &[String]) -> i32 {
    let path = match args.iter().find(|a| !a.starts_with('-')) {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("Erreur : aucun fichier ou dossier de test\n  = aide : air test <fichier.air | dossier>");
            return 2;
        }
    };
    let files = find_test_files(&path);
    if files.is_empty() {
        eprintln!("Erreur : aucun fichier test_*.air trouvé dans {}", path.display());
        return 2;
    }
    let mut total_failed = 0;
    let mut total = 0;
    for f in &files {
        let source = match read_source(f) {
            Ok(s) => s,
            Err(_) => return 2,
        };
        let names = match test_functions(&source, f) {
            Ok(n) => n,
            Err(e) => return fail(&e),
        };
        if names.is_empty() {
            continue;
        }
        println!("{}", f.display());
        let mut src = source;
        if !src.ends_with('\n') {
            src.push('\n');
        }
        src.push_str(&runner_source(&names));
        let exe = env::temp_dir().join(format!("airlang_test_{}", std::process::id()));
        if let Err(e) = driver::build_binary(f, &src, &exe) {
            return fail(&e);
        }
        let out = std::process::Command::new(&exe).output();
        let _ = fs::remove_file(&exe);
        match out {
            Ok(o) => {
                print!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
                total += names.len();
                if !o.status.success() {
                    total_failed += 1;
                }
            }
            Err(e) => {
                eprintln!("Erreur : impossible de lancer les tests : {e}");
                return 2;
            }
        }
    }
    if total == 0 {
        println!("(aucune fonction test_* trouvée)");
    }
    if total_failed > 0 {
        1
    } else {
        0
    }
}

// ── air fmt (inchangé, natif) ─────────────────────────────────────────────────

fn collect(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        let mut entries: Vec<PathBuf> = match fs::read_dir(path) {
            Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
            Err(_) => return,
        };
        entries.sort();
        for e in entries {
            let name = e.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with('.') || name == "target" || name == "node_modules" {
                continue;
            }
            collect(&e, out);
        }
    } else if is_source_file(&path.file_name().and_then(|n| n.to_str()).unwrap_or("")) {
        out.push(path.to_path_buf());
    }
}

fn cmd_fmt(args: &[String]) -> i32 {
    let mut check = false;
    let mut to_stdout = false;
    let mut opts = fmt::Options::default();
    let mut files = Vec::new();
    for a in args {
        match a.as_str() {
            "--check" => check = true,
            "--stdout" => to_stdout = true,
            "--no-align" => opts.align_fields = false,
            s if s.starts_with("--") => {
                eprintln!("Erreur : option inconnue `{s}`\n  = aide : air fmt [--check] [--stdout] <fichiers ou dossiers>");
                return 2;
            }
            s => collect(Path::new(s), &mut files),
        }
    }
    if files.is_empty() {
        eprintln!("Erreur : aucun fichier .air à formater\n  = aide : air fmt <fichier.air | dossier>");
        return 2;
    }
    let (mut changed, mut failed) = (0, 0);
    for f in &files {
        let src = match fs::read_to_string(f) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Erreur : lecture de {} impossible : {e}", f.display());
                failed += 1;
                continue;
            }
        };
        match fmt::format_with(&src, opts) {
            Err(e) => {
                eprintln!("{} : {e} (fichier non modifié)", f.display());
                failed += 1;
            }
            Ok(new) => {
                if to_stdout {
                    print!("{new}");
                } else if new != src {
                    changed += 1;
                    if check {
                        println!("à reformater : {}", f.display());
                    } else if let Err(e) = fs::write(f, new) {
                        eprintln!("Erreur : écriture de {} impossible : {e}", f.display());
                        failed += 1;
                    } else {
                        println!("formaté : {}", f.display());
                    }
                }
            }
        }
    }
    if failed > 0 {
        return 2;
    }
    if check && changed > 0 {
        return 1;
    }
    0
}

fn cmd_lint(args: &[String]) -> i32 {
    let mut files = Vec::new();
    for a in args {
        if a.starts_with('-') {
            eprintln!("Erreur : option inconnue `{a}`\n  = aide : air lint <fichiers ou dossiers>");
            return 2;
        }
        let before = files.len();
        collect(Path::new(a), &mut files);
        if files.len() == before && !Path::new(a).is_dir() {
            eprintln!("Erreur : {a} n'est pas un fichier source AirLang lisible");
            return 2;
        }
    }
    // project.air est un manifeste, pas du code.
    files.retain(|f| f.file_name().is_none_or(|n| n != "project.air"));
    if files.is_empty() {
        eprintln!("Erreur : aucun fichier à analyser\n  = aide : air lint <fichier.air | dossier>");
        return 2;
    }
    let (mut warnings, mut failed) = (0, 0);
    for f in &files {
        let source = match read_source(f) {
            Ok(s) => s,
            Err(c) => return c,
        };
        match airc::lint::lint_source(&source, &f.to_string_lossy()) {
            Ok(found) => {
                for w in &found {
                    println!("{}:{}:{}: [{}] {}", f.display(), w.line, w.column, w.rule, w.message);
                }
                warnings += found.len();
            }
            Err(e) => {
                failed += 1;
                fail(&e);
            }
        }
    }
    println!("{warnings} avertissement(s), {} fichier(s) analysé(s)", files.len());
    if failed > 0 {
        2
    } else if warnings > 0 {
        1
    } else {
        0
    }
}

fn cmd_init(args: &[String]) -> i32 {
    if pkg::find_manifest().is_some() {
        eprintln!("Erreur : project.air existe déjà (au-dessus du dossier courant)");
        return 1;
    }
    let name = args
        .first()
        .cloned()
        .unwrap_or_else(|| "mon_projet".to_string());
    let manifest = pkg::manifest_template(&name);
    if let Err(e) = fs::write("project.air", &manifest) {
        eprintln!("Erreur : écriture de project.air impossible : {e}");
        return 1;
    }
    if !Path::new("main.air").exists() {
        let hello = "# Projet AirLang — point d'entrée\n\nfun main()\n    output \"Bonjour, Monde !\"\nend\n\nmain()\n";
        let _ = fs::write("main.air", hello);
    }
    println!("Projet « {name} » créé.");
    println!("Ensuite : air add mathx    # installe un paquet dans air_modules/");
    println!("           air run main.air");
    0
}

fn cmd_packages() -> i32 {
    match pkg::list_builtin() {
        Ok(list) => {
            if list.is_empty() {
                println!("Aucun paquet intégré trouvé (dossier packages/).");
                return 1;
            }
            println!("Paquets intégrés (air add <nom> pour installer) :");
            for (name, version, installed) in list {
                let state = if installed { "installé" } else { "-" };
                println!("  {name:<10} v{version:<8} {state}");
            }
            0
        }
        Err(e) => {
            eprintln!("Erreur : {e}");
            1
        }
    }
}

fn cmd_add(args: &[String]) -> i32 {
    let name = match args.first() {
        Some(n) => n,
        None => {
            eprintln!("Erreur : aucun paquet à installer\n  = aide : air add <nom> (voir : air packages)");
            return 2;
        }
    };
    match pkg::install(name) {
        Ok(version) => {
            println!("{name} v{version} installé dans air_modules/.");
            println!("Utilisation : import {name}  →  {name}.fonction(...)");
            0
        }
        Err(e) => {
            eprintln!("Erreur : {e}");
            1
        }
    }
}

fn cmd_remove(args: &[String]) -> i32 {
    let name = match args.first() {
        Some(n) => n,
        None => {
            eprintln!("Erreur : aucun paquet à désinstaller\n  = aide : air remove <nom>");
            return 2;
        }
    };
    match pkg::remove(name) {
        Ok(_) => {
            println!("{name} désinstallé.");
            0
        }
        Err(e) => {
            eprintln!("Erreur : {e}");
            1
        }
    }
}

fn cmd_install() -> i32 {
    match pkg::install_all() {
        Ok(done) => {
            if done.is_empty() {
                println!("Aucun paquet dans project.air ([packages] vide).");
            } else {
                println!("{} paquet(s) installé(s) : {}", done.len(), done.join(", "));
            }
            0
        }
        Err(e) => {
            eprintln!("Erreur : {e}");
            1
        }
    }
}
