//! Gestionnaire de paquets — manifeste `project.air`, installation dans `air_modules/`.
//!
//! Les paquets intégrés vivent dans `packages/` à côté de `runtime/` et `stdlib/`
//! (mêmes règles de localisation que le runtime : AIR_HOME, puis marche vers la racine).
//! `air add <nom>` copie le paquet dans `air_modules/` du projet et enregistre sa version
//! dans la section `[packages]` de `project.air` ; le compilateur résout ensuite
//! `import <nom>` dans `air_modules/`.

use std::path::{Path, PathBuf};

pub struct Manifest {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    /// entrées `[packages]` : nom → version demandée
    pub packages: Vec<(String, String)>,
    pub raw: String,
}

/// Cherche `project.air` à partir du répertoire courant, en remontant.
pub fn find_manifest() -> Option<PathBuf> {
    let mut dir = std::env::current_dir().ok()?;
    loop {
        let cand = dir.join("project.air");
        if cand.is_file() {
            return Some(cand);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(i) => &line[..i],
        None => line,
    }
}

pub fn parse(text: &str, path: &Path) -> Manifest {
    let mut name = String::new();
    let mut version = String::new();
    let mut packages: Vec<(String, String)> = Vec::new();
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
        if let Some(eq) = line.find('=') {
            let key = line[..eq].trim().to_string();
            let value = line[eq + 1..].trim().trim_matches('"').to_string();
            if section.is_empty() {
                if (key == "project" || key == "name") && name.is_empty() {
                    name = value;
                } else if key == "version" && version.is_empty() {
                    version = value;
                }
            } else if section == "packages" {
                packages.push((key, value));
            }
        }
    }
    Manifest {
        path: path.to_path_buf(),
        name,
        version,
        packages,
        raw: text.to_string(),
    }
}

pub fn load() -> Result<Manifest, String> {
    let path = find_manifest().ok_or_else(|| {
        "project.air introuvable (ni ici, ni au-dessus). Lancez `air init` pour créer un projet.".to_string()
    })?;
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("project.air illisible : {e}"))?;
    Ok(parse(&text, &path))
}

/// Modifie (ou ajoute, ou supprime si `version` vide) une entrée de `[packages]`
/// en préservant le reste du fichier.
pub fn set_package_entry(raw: &str, name: &str, version: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut in_packages = false;
    let mut section_seen = false;
    let mut entry_written = false;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_packages && !entry_written && !version.is_empty() {
                out.push(format!("{name} = \"{version}\""));
                entry_written = true;
            }
            in_packages = trimmed == "[packages]";
            if in_packages {
                section_seen = true;
            }
            out.push(line.to_string());
            continue;
        }
        let code = strip_comment(line).trim();
        if in_packages && !code.is_empty() {
            if let Some(eq) = code.find('=') {
                let key = code[..eq].trim();
                if key == name {
                    if !version.is_empty() && !entry_written {
                        out.push(format!("{name} = \"{version}\""));
                        entry_written = true;
                    }
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    if in_packages && !entry_written && !version.is_empty() {
        out.push(format!("{name} = \"{version}\""));
    }
    if !section_seen && !version.is_empty() {
        out.push(String::new());
        out.push("[packages]".to_string());
        out.push(format!("{name} = \"{version}\""));
    }
    let mut text = out.join("\n");
    if !raw.ends_with('\n') && raw.contains('\n') {
        // tel quel : join ne rajoute pas de saut final
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// Version déclarée dans l'en-tête d'un paquet (`# version : 1.0.0`).
pub fn package_version(source: &str) -> String {
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("# version") {
            let rest = rest.trim_start_matches(|c| c == ':' || c == ' ');
            if !rest.is_empty() {
                return rest.to_string();
            }
        }
    }
    "0.0.0".to_string()
}

pub fn packages_dir() -> Result<PathBuf, String> {
    let home = super::driver::find_air_home()
        .ok_or_else(|| "installation AirLang introuvable (dossier `packages/`). Définissez AIR_HOME.".to_string())?;
    Ok(home.join("packages"))
}

/// Liste les paquets intégrés : (nom, version, installé dans air_modules ?).
pub fn list_builtin() -> Result<Vec<(String, String, bool)>, String> {
    let dir = packages_dir()?;
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|e| format!("dossier des paquets illisible ({}) : {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "air").unwrap_or(false))
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
        .collect();
    names.sort();
    let installed = installed_names()?;
    let mut out = Vec::new();
    for name in names {
        let src = dir.join(format!("{name}.air"));
        let text = std::fs::read_to_string(&src).unwrap_or_default();
        out.push((name.clone(), package_version(&text), installed.contains(&name)));
    }
    Ok(out)
}

pub fn installed_names() -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    // entrées du manifeste, s'il existe
    if let Some(path) = find_manifest() {
        if let Ok(text) = std::fs::read_to_string(&path) {
            for (n, _) in parse(&text, &path).packages {
                names.push(n);
            }
        }
    }
    // dossier air_modules/, recherché vers la racine depuis le répertoire courant
    if let Ok(mut dir) = std::env::current_dir() {
        loop {
            let mods = dir.join("air_modules");
            if mods.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&mods) {
                    for e in entries.filter_map(|e| e.ok()) {
                        let p = e.path();
                        if p.extension().map(|x| x == "air").unwrap_or(false) {
                            let n = p.file_stem().unwrap().to_string_lossy().to_string();
                            if !names.contains(&n) {
                                names.push(n);
                            }
                        }
                    }
                }
                break;
            }
            if !dir.pop() {
                break;
            }
        }
    }
    names.sort();
    Ok(names)
}

/// Installe un paquet intégré dans `air_modules/` et l'enregistre dans `project.air`.
pub fn install(name: &str) -> Result<String, String> {
    let dir = packages_dir()?;
    let src = dir.join(format!("{name}.air"));
    let text = std::fs::read_to_string(&src)
        .map_err(|_| format!("paquet `{name}` inconnu. Lancez `air packages` pour la liste."))?;
    let version = package_version(&text);
    let manifest = load()?;
    let project_dir = manifest.path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let air_modules = project_dir.join("air_modules");
    std::fs::create_dir_all(&air_modules)
        .map_err(|e| format!("impossible de créer {} : {e}", air_modules.display()))?;
    let dest = air_modules.join(format!("{name}.air"));
    std::fs::write(&dest, &text)
        .map_err(|e| format!("impossible d'écrire {} : {e}", dest.display()))?;
    let new_raw = set_package_entry(&manifest.raw, name, &version);
    if new_raw != manifest.raw {
        std::fs::write(&manifest.path, &new_raw)
            .map_err(|e| format!("impossible de mettre à jour {} : {e}", manifest.path.display()))?;
    }
    Ok(version)
}

/// Désinstalle un paquet : retire l'entrée du manifeste et le fichier de `air_modules/`.
pub fn remove(name: &str) -> Result<(), String> {
    let manifest = load()?;
    let project_dir = manifest.path.parent().unwrap_or(Path::new(".")).to_path_buf();
    let dest = project_dir.join("air_modules").join(format!("{name}.air"));
    if dest.exists() {
        std::fs::remove_file(&dest)
            .map_err(|e| format!("impossible de supprimer {} : {e}", dest.display()))?;
    }
    let new_raw = set_package_entry(&manifest.raw, name, "");
    if new_raw != manifest.raw {
        std::fs::write(&manifest.path, &new_raw)
            .map_err(|e| format!("impossible de mettre à jour {} : {e}", manifest.path.display()))?;
    }
    Ok(())
}

/// Installe tous les paquets du manifeste (intégrés uniquement).
pub fn install_all() -> Result<Vec<String>, String> {
    let manifest = load()?;
    let mut done = Vec::new();
    for (name, wanted) in &manifest.packages {
        let version = install(name)?;
        if !wanted.is_empty() && *wanted != version {
            eprintln!("attention : {name} demandé en {wanted}, installé en {version}");
        }
        done.push(name.clone());
    }
    Ok(done)
}

/// Modèle de `project.air` créé par `air init`.
pub fn manifest_template(name: &str) -> String {
    format!(
        "# project.air — manifeste du projet AirLang « {name} »\n# Lu par `air add`, `air install` et le compilateur (résolution de air_modules/).\n\nproject = \"{name}\"\nversion = \"0.1.0\"\ndescription = \"Projet AirLang\"\nmain = \"main.air\"\n\n[packages]\n# Liste des paquets installés par `air add` / `air install`.\n# Exemple : mathx = \"1.0.0\"\n\n[optional]\n# Paquets optionnels gérés par blast.\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_section_and_headers() {
        let m = parse(
            "project = \"demo\"\nversion = \"0.2.0\"\n# commentaire\n[packages]\nmathx = \"1.0.0\"\n# csv = \"1.0.0\"\n",
            Path::new("project.air"),
        );
        assert_eq!(m.name, "demo");
        assert_eq!(m.version, "0.2.0");
        assert_eq!(m.packages, vec![("mathx".to_string(), "1.0.0".to_string())]);
        assert_eq!(package_version("# csv — CSV\n# version : 1.2.3\n"), "1.2.3");
        assert_eq!(package_version("# pas de version\n"), "0.0.0");
    }

    #[test]
    fn set_entry_adds_updates_and_removes() {
        let base = "project = \"d\"\n\n[packages]\n";
        let added = set_package_entry(base, "mathx", "1.0.0");
        assert!(added.contains("mathx = \"1.0.0\""));
        let updated = set_package_entry(&added, "mathx", "2.0.0");
        assert!(updated.contains("mathx = \"2.0.0\""));
        assert!(!updated.contains("mathx = \"1.0.0\""));
        let removed = set_package_entry(&updated, "mathx", "");
        assert!(!removed.contains("mathx = "));
        let no_section = set_package_entry("project = \"d\"\n", "mathx", "1.0.0");
        assert!(no_section.contains("[packages]\nmathx = \"1.0.0\""));
    }

    #[test]
    fn template_is_parseable() {
        let t = manifest_template("essai");
        let m = parse(&t, Path::new("project.air"));
        assert_eq!(m.name, "essai");
        assert!(m.packages.is_empty());
    }
}
