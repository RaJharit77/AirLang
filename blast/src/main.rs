use std::env;
use std::process::exit;

use blast::{install, install_all, remove, statuses};

const HELP: &str = "blast — installateur optionnel de paquets AirLang

Usage :
  blast packages             liste les paquets et leur état
  blast add <paquet>         ajoute un paquet à [optional]
  blast install <paquet>     alias de blast add
  blast remove <paquet>      retire un paquet de [optional]
  blast install-deps         installe tous les paquets de [optional]
  blast version              affiche la version de blast
  blast help                 affiche cette aide

Les paquets obligatoires de [packages] ne sont pas modifiés.";

fn list_packages() -> i32 {
    match statuses() {
        Ok(list) => {
            println!("Paquets AirLang (blast add <paquet> pour les rendre optionnels) :");
            for package in list {
                let state = if package.required && package.optional {
                    "obligatoire + optionnel"
                } else if package.required {
                    "obligatoire"
                } else if package.optional {
                    "optionnel"
                } else if package.installed {
                    "installé"
                } else {
                    "-"
                };
                println!("  {:<10} v{:<8} {}", package.name, package.version, state);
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
    match install(name) {
        Ok(version) => {
            println!("{name} v{version} ajouté à [optional] dans air_modules/.");
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn remove_package(name: &str) -> i32 {
    match remove(name) {
        Ok(()) => {
            println!("{name} retiré de [optional].");
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn install_dependencies(args: &[String]) -> i32 {
    if !args.is_empty() {
        eprintln!("Erreur : usage : blast install-deps");
        return 2;
    }
    match install_all() {
        Ok(installed) => {
            if installed.is_empty() {
                println!("Aucun paquet dans [optional].");
            } else {
                println!("{} paquet(s) optionnel(s) installé(s) : {}", installed.len(), installed.join(", "));
            }
            0
        }
        Err(error) => {
            eprintln!("Erreur : {error}");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        None | Some("help") | Some("-h") | Some("--help") => {
            println!("{HELP}");
            0
        }
        Some("version") | Some("--version") | Some("-V") => {
            println!("blast {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("packages") => list_packages(),
        Some("add") | Some("install") => {
            if args.len() != 2 {
                eprintln!("Erreur : usage : blast add <paquet>");
                2
            } else {
                add_package(&args[1])
            }
        }
        Some("remove") => {
            if args.len() != 2 {
                eprintln!("Erreur : usage : blast remove <paquet>");
                2
            } else {
                remove_package(&args[1])
            }
        }
        Some("install-deps") => install_dependencies(&args[1..]),
        Some(other) => {
            eprintln!("Erreur : commande inconnue `{other}`\n  = aide : `blast help`");
            2
        }
    };
    exit(code);
}
