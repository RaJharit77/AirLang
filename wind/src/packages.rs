use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{air_program, unique_path};

pub struct EmbeddedPackage {
    pub name: &'static str,
    pub source: &'static str,
}

pub const EMBEDDED_PACKAGES: &[EmbeddedPackage] = &[
    EmbeddedPackage {
        name: "csv",
        source: include_str!("../air/csv.air"),
    },
    EmbeddedPackage {
        name: "json",
        source: include_str!("../air/json.air"),
    },
    EmbeddedPackage {
        name: "mathx",
        source: include_str!("../air/mathx.air"),
    },
    EmbeddedPackage {
        name: "stringx",
        source: include_str!("../air/stringx.air"),
    },
];

pub struct Manifest {
    pub path: PathBuf,
    pub packages: Vec<(String, String)>,
    pub optional: Vec<(String, String)>,
    pub raw: String,
}

fn strip_comment(line: &str) -> &str {
    line.find('#').map_or(line, |index| &line[..index])
}

pub fn find_manifest() -> Option<PathBuf> {
    let mut directory = std::env::current_dir().ok()?;
    loop {
        let candidate = directory.join("project.air");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !directory.pop() {
            return None;
        }
    }
}

pub fn parse(text: &str, path: &Path) -> Manifest {
    let mut packages = Vec::new();
    let mut optional = Vec::new();
    let mut section = String::new();
    for raw_line in text.lines() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if section == "packages" || section == "optional" {
            if let Some(equation) = line.find('=') {
                let name = line[..equation].trim().to_string();
                let version = line[equation + 1..]
                    .trim()
                    .trim_matches('"')
                    .to_string();
                if section == "packages" {
                    packages.push((name, version));
                } else {
                    optional.push((name, version));
                }
            }
        }
    }
    Manifest {
        path: path.to_path_buf(),
        packages,
        optional,
        raw: text.to_string(),
    }
}

pub fn load() -> Result<Manifest, String> {
    let path = find_manifest().ok_or_else(|| {
        "project.air introuvable (ni ici, ni au-dessus). Lancez `air init` pour créer un projet."
            .to_string()
    })?;
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("project.air illisible : {error}"))?;
    Ok(parse(&text, &path))
}

pub fn package_version(source: &str) -> String {
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("# version") {
            let rest = rest.trim_start_matches(|character| character == ':' || character == ' ');
            if !rest.is_empty() {
                return rest.to_string();
            }
        }
    }
    "0.0.0".to_string()
}

pub fn set_section_entry(raw: &str, section: &str, name: &str, version: &str) -> String {
    let section_header = format!("[{section}]");
    let mut output = Vec::new();
    let mut in_section = false;
    let mut section_seen = false;
    let mut entry_written = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_section && !entry_written && !version.is_empty() {
                output.push(format!("{name} = \"{version}\""));
                entry_written = true;
            }
            in_section = trimmed == section_header;
            if in_section {
                section_seen = true;
            }
            output.push(line.to_string());
            continue;
        }
        let code = strip_comment(line).trim();
        if in_section && !code.is_empty() {
            if let Some(equation) = code.find('=') {
                let key = code[..equation].trim();
                if key == name {
                    if !version.is_empty() && !entry_written {
                        output.push(format!("{name} = \"{version}\""));
                        entry_written = true;
                    }
                    continue;
                }
            }
        }
        output.push(line.to_string());
    }
    if in_section && !entry_written && !version.is_empty() {
        output.push(format!("{name} = \"{version}\""));
    }
    if !section_seen && !version.is_empty() {
        output.push(String::new());
        output.push(section_header);
        output.push(format!("{name} = \"{version}\""));
    }
    let mut text = output.join("\n");
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

pub fn set_package_entry(raw: &str, name: &str, version: &str) -> String {
    set_section_entry(raw, "packages", name, version)
}

pub fn set_optional_entry(raw: &str, name: &str, version: &str) -> String {
    set_section_entry(raw, "optional", name, version)
}

pub fn installed_names() -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    if let Some(path) = find_manifest() {
        if let Ok(text) = fs::read_to_string(&path) {
            for (name, _) in parse(&text, &path).packages {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    if let Ok(mut directory) = std::env::current_dir() {
        loop {
            let modules = directory.join("air_modules");
            if modules.is_dir() {
                if let Ok(entries) = fs::read_dir(&modules) {
                    for entry in entries.filter_map(Result::ok) {
                        let path = entry.path();
                        if path.extension().map(|extension| extension == "air").unwrap_or(false) {
                            if let Some(name) = path.file_stem() {
                                let name = name.to_string_lossy().to_string();
                                if !names.contains(&name) {
                                    names.push(name);
                                }
                            }
                        }
                    }
                }
                break;
            }
            if !directory.pop() {
                break;
            }
        }
    }
    names.sort();
    Ok(names)
}

pub fn list_builtin() -> Result<Vec<(String, String, bool)>, String> {
    let installed = installed_names()?;
    Ok(EMBEDDED_PACKAGES
        .iter()
        .map(|package| {
            (
                package.name.to_string(),
                package_version(package.source),
                installed.contains(&package.name.to_string()),
            )
        })
        .collect())
}

fn embedded_package(name: &str) -> Result<&'static EmbeddedPackage, String> {
    EMBEDDED_PACKAGES
        .iter()
        .find(|package| package.name == name)
        .ok_or_else(|| {
            format!("paquet `{name}` inconnu dans wind. Lancez `wind packages` pour la liste.")
        })
}

fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| {
                character.is_ascii_alphanumeric() || character == '_' || character == '-'
            })
}

fn run_air_core(command: &str, name: &str, manifest: &Manifest) -> Result<Option<String>, String> {
    let work = unique_path("wind-core");
    let packages_directory = work.join("packages");
    fs::create_dir_all(&packages_directory)
        .map_err(|error| format!("impossible de préparer le cœur AirLang : {error}"))?;
    let core = work.join("core.air");
    let result = work.join("result.txt");
    let prepared = (|| {
        fs::write(&core, include_str!("../core.air"))
            .map_err(|error| format!("impossible d'écrire le cœur AirLang : {error}"))?;
        for package in EMBEDDED_PACKAGES {
            fs::write(packages_directory.join(format!("{}.air", package.name)), package.source)
                .map_err(|error| format!("impossible d'écrire le paquet {} : {error}", package.name))?;
        }
        Ok(())
    })();
    if let Err(error) = prepared {
        let _ = fs::remove_dir_all(&work);
        return Err(error);
    }

    let project_directory = manifest.path.parent().unwrap_or(Path::new("."));
    let output = Command::new(air_program())
        .arg("run")
        .arg(&core)
        .current_dir(project_directory)
        .env("WIND_PACKAGES_DIR", &packages_directory)
        .env("WIND_COMMAND", command)
        .env("WIND_PACKAGE", name)
        .env("WIND_RESULT_FILE", &result)
        .output();
    let mut core_result = match output {
        Err(_) => Ok(None),
        Ok(output) if !output.status.success() => Err(format!(
            "le cœur AirLang a échoué :\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )),
        Ok(_) if command == "add" => fs::read_to_string(&result)
            .map(Some)
            .map_err(|error| format!("impossible de lire le résultat du cœur AirLang : {error}")),
        Ok(_) => Ok(Some(String::new())),
    };
    let _ = fs::remove_dir_all(&work);
    if let Ok(Some(version)) = &core_result {
        if command == "add" && version.is_empty() {
            core_result = Err("le cœur AirLang n'a pas renvoyé de version".to_string());
        }
    }
    core_result
}

pub fn install_package(name: &str) -> Result<String, String> {
    embedded_package(name)?;
    let manifest = load()?;
    if let Some(version) = run_air_core("add", name, &manifest)? {
        return Ok(version);
    }
    install_package_native(name)
}

fn install_package_native(name: &str) -> Result<String, String> {
    let package = embedded_package(name)?;
    let manifest = load()?;
    let project_directory = manifest.path.parent().unwrap_or(Path::new("."));
    let modules = project_directory.join("air_modules");
    fs::create_dir_all(&modules)
        .map_err(|error| format!("impossible de créer {} : {error}", modules.display()))?;
    let destination = modules.join(format!("{name}.air"));
    fs::write(&destination, package.source)
        .map_err(|error| format!("impossible d'écrire {} : {error}", destination.display()))?;
    let version = package_version(package.source);
    let updated = set_package_entry(&manifest.raw, name, &version);
    if updated != manifest.raw {
        fs::write(&manifest.path, updated)
            .map_err(|error| format!("impossible de mettre à jour {} : {error}", manifest.path.display()))?;
    }
    Ok(version)
}

pub fn remove_package(name: &str) -> Result<(), String> {
    if !valid_package_name(name) {
        return Err(format!("nom de paquet invalide : `{name}`"));
    }
    let manifest = load()?;
    if run_air_core("remove", name, &manifest)?.is_some() {
        return Ok(());
    }
    remove_package_native(name)
}

fn remove_package_native(name: &str) -> Result<(), String> {
    let manifest = load()?;
    let project_directory = manifest.path.parent().unwrap_or(Path::new("."));
    let destination = project_directory.join("air_modules").join(format!("{name}.air"));
    if destination.exists() {
        fs::remove_file(&destination)
            .map_err(|error| format!("impossible de supprimer {} : {error}", destination.display()))?;
    }
    let updated = set_package_entry(&manifest.raw, name, "");
    if updated != manifest.raw {
        fs::write(&manifest.path, updated)
            .map_err(|error| format!("impossible de mettre à jour {} : {error}", manifest.path.display()))?;
    }
    Ok(())
}

pub fn install_all() -> Result<Vec<String>, String> {
    let manifest = load()?;
    for (name, _) in &manifest.packages {
        embedded_package(name)?;
    }
    if run_air_core("install-deps", "", &manifest)?.is_some() {
        for (name, wanted) in &manifest.packages {
            let package = embedded_package(name)?;
            let version = package_version(package.source);
            if !wanted.is_empty() && wanted != &version {
                eprintln!("attention : {name} demandé en {wanted}, installé en {version}");
            }
        }
        return Ok(manifest.packages.iter().map(|(name, _)| name.clone()).collect());
    }
    install_all_native()
}

pub fn install_all_embedded() -> Result<Vec<String>, String> {
    let mut installed = install_all()?;
    for package in EMBEDDED_PACKAGES {
        if !installed.iter().any(|name| name == package.name) {
            install_package(package.name)?;
            installed.push(package.name.to_string());
        }
    }
    Ok(installed)
}

fn install_all_native() -> Result<Vec<String>, String> {
    let manifest = load()?;
    let mut installed = Vec::new();
    for (name, wanted) in &manifest.packages {
        let version = install_package_native(name)?;
        if !wanted.is_empty() && wanted != &version {
            eprintln!("attention : {name} demandé en {wanted}, installé en {version}");
        }
        installed.push(name.clone());
    }
    Ok(installed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_sources_have_versions() {
        assert_eq!(EMBEDDED_PACKAGES.len(), 4);
        for package in EMBEDDED_PACKAGES {
            assert!(!package.source.is_empty());
            assert_ne!(package_version(package.source), "0.0.0");
        }
    }

    #[test]
    fn manifest_entries_are_added_updated_and_removed() {
        let base = "project = \"demo\"\n\n[packages]\n";
        let added = set_package_entry(base, "json", "1.0.0");
        assert!(added.contains("json = \"1.0.0\""));
        let updated = set_package_entry(&added, "json", "2.0.0");
        assert!(updated.contains("json = \"2.0.0\""));
        assert!(!updated.contains("json = \"1.0.0\""));
        let removed = set_package_entry(&updated, "json", "");
        assert!(!removed.contains("json = "));
    }

    #[test]
    fn parses_only_the_packages_section() {
        let manifest = parse(
            "project = \"demo\"\nversion = \"1.0.0\"\n[packages]\njson = \"1.2.3\"\n[build]\njson = \"ignored\"\n",
            Path::new("project.air"),
        );
        assert_eq!(manifest.packages, vec![("json".to_string(), "1.2.3".to_string())]);
    }

    #[test]
    fn optional_section_is_independent_from_required_packages() {
        let base = "project = \"demo\"\n\n[packages]\njson = \"1.0.0\"\n\n[optional]\n";
        let manifest = parse(&base, Path::new("project.air"));
        assert_eq!(manifest.packages, vec![("json".to_string(), "1.0.0".to_string())]);
        assert!(manifest.optional.is_empty());
        let updated = set_optional_entry(&base, "mathx", "1.0.0");
        let manifest = parse(&updated, Path::new("project.air"));
        assert_eq!(manifest.optional, vec![("mathx".to_string(), "1.0.0".to_string())]);
        assert_eq!(manifest.packages, vec![("json".to_string(), "1.0.0".to_string())]);
        let removed = set_optional_entry(&updated, "mathx", "");
        assert!(!removed.contains("mathx ="));
        assert!(removed.contains("json = \"1.0.0\""));
    }
}
