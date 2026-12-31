use std::env;
use std::path::Path;
use std::process::{exit, Command, Output};

use wind::{air_executable, air_program, current_target, installation_root, install, run_air, InstallReport};

const HELP: &str = "gust — installation multiplateforme d'AirLang

Usage :
  gust install [version]       installe la dernière release ou une version exacte
  gust update [version]        met à jour l'installation AirLang
  gust fix [version]           répare le SDK avec la version installée ou celle indiquée
  gust path                    affiche le dossier d'installation
  gust doctor                  vérifie la plateforme et le binaire air
  gust version                 affiche la version de gust
  gust help                    affiche cette aide

Les archives couvrent Linux x86_64/AArch64, macOS Intel/Apple Silicon et Windows x86_64.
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

fn install_command(args: &[String], command: &str) -> i32 {
    if args.len() > 1 {
        eprintln!("Erreur : usage : gust {command} [version]");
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

fn parse_installed_version(stdout: &str) -> Option<String> {
    let version = stdout.trim().strip_prefix("air ")?.trim();
    if version.is_empty() || version.chars().any(char::is_whitespace) {
        return None;
    }
    Some(format!("v{version}"))
}

fn installed_version(root: &Path) -> Option<String> {
    let output = Command::new(air_executable(root)).arg("version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    parse_installed_version(&String::from_utf8_lossy(&output.stdout))
}

fn fix_command(args: &[String]) -> i32 {
    if args.len() > 1 {
        eprintln!("Erreur : usage : gust fix [version]");
        return 2;
    }
    let root = match installation_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("Erreur : {error}");
            return 1;
        }
    };
    let version = args
        .first()
        .cloned()
        .or_else(|| installed_version(&root));
    match install(version.as_deref()) {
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
            println!("gust {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("install") => install_command(&args[1..], "install"),
        Some("update") => install_command(&args[1..], "update"),
        Some("fix") => fix_command(&args[1..]),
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
        Some(other) => {
            eprintln!("Erreur : commande inconnue `{other}`\n  = aide : `gust help`");
            2
        }
    };
    exit(code);
}

#[cfg(test)]
mod tests {
    use super::parse_installed_version;

    #[test]
    fn parses_only_a_single_air_version() {
        assert_eq!(parse_installed_version("air 2.12.0\n"), Some("v2.12.0".to_string()));
        assert_eq!(parse_installed_version("air 2.12.1\n"), Some("v2.12.1".to_string()));
        assert_eq!(parse_installed_version("air \n"), None);
        assert_eq!(parse_installed_version("air 2.12.0 extra\n"), None);
        assert_eq!(parse_installed_version("wind 2.12.0\n"), None);
    }
}
