use std::fs;
use std::path::{Path, PathBuf};

use wind::packages::{self, EmbeddedPackage, Manifest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageStatus {
    pub name: String,
    pub version: String,
    pub required: bool,
    pub optional: bool,
    pub installed: bool,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
}

fn embedded(name: &str) -> Result<&'static EmbeddedPackage, String> {
    packages::EMBEDDED_PACKAGES
        .iter()
        .find(|package| package.name == name)
        .ok_or_else(|| format!("paquet `{name}` inconnu dans blast. Lancez `blast packages` pour la liste."))
}

fn project_directory(manifest: &Manifest) -> &Path {
    manifest.path.parent().unwrap_or(Path::new("."))
}

fn write_manifest(manifest: &Manifest, updated: String) -> Result<(), String> {
    if updated != manifest.raw {
        fs::write(&manifest.path, updated)
            .map_err(|error| format!("impossible de mettre à jour {} : {error}", manifest.path.display()))?;
    }
    Ok(())
}

fn modules_directory(manifest: &Manifest) -> PathBuf {
    project_directory(manifest).join("air_modules")
}

pub fn install(name: &str) -> Result<String, String> {
    if !valid_name(name) {
        return Err(format!("nom de paquet invalide : `{name}`"));
    }
    let package = embedded(name)?;
    let manifest = packages::load()?;
    let modules = modules_directory(&manifest);
    fs::create_dir_all(&modules)
        .map_err(|error| format!("impossible de créer {} : {error}", modules.display()))?;
    let destination = modules.join(format!("{name}.air"));
    fs::write(&destination, package.source)
        .map_err(|error| format!("impossible d’écrire {} : {error}", destination.display()))?;
    let version = packages::package_version(package.source);
    let updated = packages::set_optional_entry(&manifest.raw, name, &version);
    write_manifest(&manifest, updated)?;
    Ok(version)
}

pub fn remove(name: &str) -> Result<(), String> {
    if !valid_name(name) {
        return Err(format!("nom de paquet invalide : `{name}`"));
    }
    embedded(name)?;
    let manifest = packages::load()?;
    let required = manifest.packages.iter().any(|(package, _)| package == name);
    let updated = packages::set_optional_entry(&manifest.raw, name, "");
    write_manifest(&manifest, updated)?;
    if !required {
        let destination = modules_directory(&manifest).join(format!("{name}.air"));
        if destination.exists() {
            fs::remove_file(&destination)
                .map_err(|error| format!("impossible de supprimer {} : {error}", destination.display()))?;
        }
    }
    Ok(())
}

pub fn install_all() -> Result<Vec<String>, String> {
    let manifest = packages::load()?;
    for (name, _) in &manifest.optional {
        embedded(name)?;
    }
    let mut installed = Vec::new();
    for (name, wanted) in manifest.optional.clone() {
        let version = install(&name)?;
        if !wanted.is_empty() && wanted != version {
            eprintln!("attention : {name} demandé en {wanted}, installé en {version}");
        }
        installed.push(name);
    }
    Ok(installed)
}

pub fn statuses() -> Result<Vec<PackageStatus>, String> {
    let manifest = packages::load()?;
    let installed_names = packages::installed_names()?;
    Ok(packages::EMBEDDED_PACKAGES
        .iter()
        .map(|package| {
            let required = manifest.packages.iter().any(|(name, _)| name == package.name);
            let optional = manifest.optional.iter().any(|(name, _)| name == package.name);
            PackageStatus {
                name: package.name.to_string(),
                version: packages::package_version(package.source),
                required,
                optional,
                installed: required || optional || installed_names.contains(&package.name.to_string()),
            }
        })
        .collect())
}
