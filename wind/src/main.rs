use std::env;
use std::process::{exit, Output};

use wind::{air_program, current_target, installation_root, install, packages, run_air, InstallReport};

const HELP: &str = "wind — installation et gestion d'AirLang

Usage :
  wind install [version]       compatibilité SDK : préférez `gust install`
  wind update [version]        compatibilité SDK : préférez `gust update`
  wind path                    affiche le dossier d'installation
  wind doctor                  vérifie la plateforme et le binaire air
  wind packages                liste les paquets du projet
  wind add <paquet>            installe un paquet dans le projet
  wind remove <paquet>         désinstalle un paquet du projet
  wind install-deps [--all]    réinstalle project.air ou tous les paquets embarqués
  wind version                 affiche la version de wind
  wind help                    affiche cette aide

L'installation utilise les archives GitHub Releases et ne demande ni Rust ni Git.
AIRLANG_HOME permet de choisir un autre dossier que ~/.airlang.";

fn print_output(output: &Output) {
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
}

fn status_code(output: &Output) -> i32 {
    output.status.code().unwrap_or(1)
}

fn report_install(report: InstallReport) {
    println!(
        "AirLang {} installé dans {}",
        report.target.directory_name(),
        report.root.display()
    );
    println!("Source : {}", report.url);
    println!(
        "Ajoutez {} à votre PATH si nécessaire.",
        report.root.join("bin").display()
    );
}

fn install_command(args: &[String]) -> i32 {
    if args.len() > 1 {
        eprintln!("Erreur : usage : wind install [version]");
        return 2;
    }
    match install(args.first().map(String::as_str)) {
        Ok(report) => {
            report_install(report);
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn forward_air(args: &[&str]) -> i32 {
    match run_air(args) {
        Ok(output) => {
            print_output(&output);
            status_code(&output)
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            eprintln!("Installez AirLang avec `gust install` ou vérifiez AIRLANG_HOME.");
            1
        }
    }
}

fn list_packages() -> i32 {
    match packages::list_builtin() {
        Ok(list) => {
            if list.is_empty() {
                println!("Aucun paquet embarqué dans wind.");
                return 1;
            }
            println!("Paquets embarqués dans wind (wind add <paquet> pour installer) :");
            for (name, version, installed) in list {
                let state = if installed { "installé" } else { "-" };
                println!("  {name:<10} v{version:<8} {state}");
            }
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn add_package(name: &str) -> i32 {
    match packages::install_package(name) {
        Ok(version) => {
            println!("{name} v{version} installé dans air_modules/.");
            println!("Utilisation : import {name}  →  {name}.fonction(...)");
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn remove_package(name: &str) -> i32 {
    match packages::remove_package(name) {
        Ok(()) => {
            println!("{name} désinstallé.");
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn install_dependencies(args: &[String]) -> i32 {
    let all = match args {
        [] => false,
        [flag] if flag == "--all" => true,
        _ => {
            eprintln!("Erreur : usage : wind install-deps [--all]");
            return 2;
        }
    };
    let result = if all {
        packages::install_all_embedded()
    } else {
        packages::install_all()
    };
    match result {
        Ok(installed) => {
            if installed.is_empty() {
                println!("Aucun paquet dans project.air ([packages] vide).");
            } else {
                println!(
                    "{} paquet(s) installé(s) : {}",
                    installed.len(),
                    installed.join(", ")
                );
            }
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn doctor() -> i32 {
    let target = match current_target() {
        Ok(target) => target,
        Err(error) => {
            eprintln!("Erreur : {error}");
            return 1;
        }
    };
    let root = match installation_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("Erreur : {error}");
            return 1;
        }
    };
    println!("Plateforme : {}", target.directory_name());
    println!("Installation : {}", root.display());
    println!("Commande air : {}", air_program());
    forward_air(&["version"])
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        None | Some("help") | Some("-h") | Some("--help") => {
            println!("{HELP}");
            0
        }
        Some("version") | Some("--version") | Some("-V") => {
            println!("wind {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("install") => install_command(&args[1..]),
        Some("update") => install_command(&args[1..]),
        Some("path") => match installation_root() {
            Ok(root) => {
                println!("{}", root.display());
                0
            }
            Err(error) => {
                eprintln!("Erreur : {error}");
                1
            }
        },
        Some("doctor") => doctor(),
        Some("packages") => list_packages(),
        Some("add") => {
            if args.len() != 2 {
                eprintln!("Erreur : usage : wind add <paquet>");
                2
            } else {
                add_package(&args[1])
            }
        }
        Some("remove") => {
            if args.len() != 2 {
                eprintln!("Erreur : usage : wind remove <paquet>");
                2
            } else {
                remove_package(&args[1])
            }
        }
        Some("install-deps") => install_dependencies(&args[1..]),
        Some(other) => {
            eprintln!("Erreur : commande inconnue `{other}`\n  = aide : `wind help`");
            2
        }
    };
    exit(code);
}
