use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

pub mod packages;

pub const REPOSITORY: &str = "RaJharit77/AirLang";
pub const LAYOUT_DIRECTORIES: &[&str] = &["runtime", "stdlib", "packages", "editors"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub os: &'static str,
    pub arch: &'static str,
    pub archive_extension: &'static str,
}

impl Target {
    pub fn directory_name(&self) -> String {
        format!("airlang-{}-{}", self.os, self.arch)
    }

    pub fn asset_name(&self) -> String {
        format!(
            "{}.{}",
            self.directory_name(),
            self.archive_extension
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub root: PathBuf,
    pub target: Target,
    pub url: String,
}

pub fn target_for(os: &str, arch: &str) -> Result<Target, String> {
    let normalized_arch = match arch {
        "x86_64" | "amd64" | "x64" => "x86_64",
        "aarch64" | "arm64" => "aarch64",
        _ => {
            return Err(format!(
                "architecture AirLang non prise en charge : {arch}"
            ))
        }
    };
    match os {
        "linux" => Ok(Target {
            os: "linux",
            arch: normalized_arch,
            archive_extension: "tar.gz",
        }),
        "macos" | "darwin" => Ok(Target {
            os: "darwin",
            arch: normalized_arch,
            archive_extension: "tar.gz",
        }),
        "windows" if normalized_arch == "x86_64" => Ok(Target {
            os: "windows",
            arch: "x86_64",
            archive_extension: "zip",
        }),
        "windows" => Err(
            "Windows est publié uniquement pour x86_64 ; utilisez une archive manuelle ou compilez depuis les sources."
                .to_string(),
        ),
        _ => Err(format!("système AirLang non pris en charge : {os}")),
    }
}

pub fn current_target() -> Result<Target, String> {
    target_for(env::consts::OS, env::consts::ARCH)
}

pub fn release_url(target: &Target, version: Option<&str>) -> Result<String, String> {
    let requested = version.map(str::trim).filter(|value| !value.is_empty());
    let channel = match requested {
        None | Some("latest") => format!("releases/latest/download/{}", target.asset_name()),
        Some(tag) => {
            if tag == "."
                || tag == ".."
                || tag.contains('/')
                || tag.contains('\\')
                || tag.chars().any(char::is_whitespace)
            {
                return Err(format!("tag de release invalide : {tag}"));
            }
            format!("releases/download/{tag}/{}", target.asset_name())
        }
    };
    Ok(format!(
        "https://github.com/{REPOSITORY}/{channel}"
    ))
}

pub fn installation_root() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("AIRLANG_HOME").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let home = if cfg!(windows) {
        env::var_os("USERPROFILE")
    } else {
        env::var_os("HOME")
    }
    .ok_or_else(|| "Impossible de déterminer votre dossier personnel.".to_string())?;
    Ok(PathBuf::from(home).join(".airlang"))
}

pub fn air_executable(root: &Path) -> PathBuf {
    root.join("bin").join(if cfg!(windows) { "air.exe" } else { "air" })
}

pub(crate) fn unique_path(prefix: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    env::temp_dir().join(format!("{prefix}-{}-{nonce}", std::process::id()))
}

fn tool_available(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn command_error(program: &str, output: &Output) -> String {
    format!(
        "{program} a échoué :\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn download(url: &str, destination: &Path) -> Result<(), String> {
    if tool_available("curl", &["--version"]) {
        let output = Command::new("curl")
            .args(["-fsSL", "--retry", "3", "--output"])
            .arg(destination)
            .arg(url)
            .output()
            .map_err(|error| format!("impossible de lancer curl : {error}"))?;
        return if output.status.success() {
            Ok(())
        } else {
            Err(command_error("curl", &output))
        };
    }
    if tool_available("wget", &["--version"]) {
        let output = Command::new("wget")
            .arg("-qO")
            .arg(destination)
            .arg(url)
            .output()
            .map_err(|error| format!("impossible de lancer wget : {error}"))?;
        return if output.status.success() {
            Ok(())
        } else {
            Err(command_error("wget", &output))
        };
    }
    if cfg!(windows) {
        for shell in ["powershell", "pwsh"] {
            if !tool_available(shell, &["-NoProfile", "-Command", "$PSVersionTable"]) {
                continue;
            }
            let output = Command::new(shell)
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Invoke-WebRequest -Uri $env:WIND_URL -OutFile $env:WIND_DEST -UseBasicParsing",
                ])
                .env("WIND_URL", url)
                .env("WIND_DEST", destination)
                .output()
                .map_err(|error| format!("impossible de lancer {shell} : {error}"))?;
            return if output.status.success() {
                Ok(())
            } else {
                Err(command_error(shell, &output))
            };
        }
    }
    Err("curl, wget ou PowerShell est requis pour télécharger les archives AirLang.".to_string())
}

fn extract_tar(archive: &Path, destination: &Path) -> Result<(), String> {
    let output = Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(destination)
        .output()
        .map_err(|error| format!("tar est requis pour extraire les archives AirLang : {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(command_error("tar", &output))
    }
}

fn extract_powershell_zip(archive: &Path, destination: &Path) -> Result<(), String> {
    for shell in ["powershell", "pwsh"] {
        if !tool_available(shell, &["-NoProfile", "-Command", "$PSVersionTable"]) {
            continue;
        }
        let output = Command::new(shell)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Expand-Archive -LiteralPath $env:WIND_ARCHIVE -DestinationPath $env:WIND_DEST -Force",
            ])
            .env("WIND_ARCHIVE", archive)
            .env("WIND_DEST", destination)
            .output()
            .map_err(|error| format!("impossible de lancer {shell} : {error}"))?;
        return if output.status.success() {
            Ok(())
        } else {
            Err(command_error(shell, &output))
        };
    }
    Err("PowerShell est requis pour extraire les archives Windows AirLang.".to_string())
}

fn extract_zip(archive: &Path, destination: &Path) -> Result<(), String> {
    if cfg!(windows) {
        return extract_powershell_zip(archive, destination);
    }
    if tool_available("unzip", &["-v"]) {
        let output = Command::new("unzip")
            .arg("-q")
            .arg(archive)
            .arg("-d")
            .arg(destination)
            .output()
            .map_err(|error| format!("impossible de lancer unzip : {error}"))?;
        if output.status.success() {
            return Ok(());
        }
    }
    let output = Command::new("tar")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(destination)
        .output()
        .map_err(|error| format!("unzip ou tar est requis pour extraire les archives AirLang : {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(command_error("tar", &output))
    }
}

fn extract_archive(archive: &Path, destination: &Path, target: &Target) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|error| format!("impossible de créer {} : {error}", destination.display()))?;
    if target.archive_extension == "zip" {
        extract_zip(archive, destination)
    } else {
        extract_tar(archive, destination)
    }
}

fn find_package_root(directory: &Path, target: &Target, depth: usize) -> Option<PathBuf> {
    if air_executable(directory).is_file() {
        return Some(directory.to_path_buf());
    }
    let expected = directory.join(target.directory_name());
    if air_executable(&expected).is_file() {
        return Some(expected);
    }
    if depth == 0 {
        return None;
    }
    let entries = fs::read_dir(directory).ok()?;
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            if let Some(found) = find_package_root(&path, target, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn copy_directory(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_directory(&source_path, &destination_path)?;
        } else if kind.is_file() {
            fs::copy(source_path, destination_path)?;
        }
    }
    Ok(())
}

fn validate_layout(source: &Path) -> Result<(), String> {
    for file in ["runtime/air_runtime.h", "runtime/air_runtime.c", "runtime/air_stdlib.c"] {
        if !source.join(file).is_file() {
            return Err(format!("archive AirLang incomplète : {} introuvable", file));
        }
    }
    for directory in ["stdlib", "packages"] {
        if !source.join(directory).is_dir() {
            return Err(format!("archive AirLang incomplète : dossier {} introuvable", directory));
        }
    }
    Ok(())
}

fn stage_layout(source: &Path, staging: &Path) -> Result<(), String> {
    validate_layout(source)?;
    let air = air_executable(source);
    if !air.is_file() {
        return Err(format!("binaire air introuvable dans {}", source.display()));
    }
    let staging_bin = staging.join("bin");
    fs::create_dir_all(&staging_bin)
        .map_err(|error| format!("impossible de créer {} : {error}", staging_bin.display()))?;
    for tool in ["air", "wind", "gust"] {
        let file_name = if cfg!(windows) { format!("{tool}.exe") } else { tool.to_string() };
        let source_binary = source.join("bin").join(&file_name);
        if !source_binary.is_file() {
            return Err(format!("binaire {tool} introuvable dans {}", source.display()));
        }
        fs::copy(source_binary, staging_bin.join(file_name))
            .map_err(|error| format!("impossible de copier {tool} : {error}"))?;
    }
    let blast_name = if cfg!(windows) { "blast.exe" } else { "blast" };
    let source_blast = source.join("bin").join(blast_name);
    if source_blast.is_file() {
        fs::copy(&source_blast, staging_bin.join(blast_name))
            .map_err(|error| format!("impossible de copier blast : {error}"))?;
    }
    for directory in LAYOUT_DIRECTORIES {
        let source_directory = source.join(directory);
        if source_directory.is_dir() {
            copy_directory(&source_directory, &staging.join(directory))
                .map_err(|error| format!("impossible de copier {directory} : {error}"))?;
        }
    }
    Ok(())
}

fn verify_air(root: &Path) -> Result<(), String> {
    let output = Command::new(air_executable(root))
        .arg("version")
        .output()
        .map_err(|error| format!("impossible de vérifier air : {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(command_error("air version", &output))
    }
}

fn replace_directory(staging: &Path, destination: &Path) -> Result<(), String> {
    if let Ok(metadata) = fs::symlink_metadata(destination) {
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(format!(
                "le chemin d'installation {} doit être un dossier réel, pas un fichier ou un lien symbolique",
                destination.display()
            ));
        }
    }
    let parent = destination.parent().filter(|path| !path.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent)
        .map_err(|error| format!("impossible de créer {} : {error}", parent.display()))?;
    let backup = parent.join(format!(
        ".airlang-backup-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let had_destination = destination.exists();
    if had_destination {
        fs::rename(destination, &backup)
            .map_err(|error| format!("impossible de sauvegarder {} : {error}", destination.display()))?;
    }
    if let Err(error) = fs::rename(staging, destination) {
        if had_destination {
            let _ = fs::rename(&backup, destination);
        }
        return Err(format!("impossible d'installer {} : {error}", destination.display()));
    }
    if had_destination {
        fs::remove_dir_all(&backup)
            .map_err(|error| format!("installation réussie, mais sauvegarde impossible à supprimer {} : {error}", backup.display()))?;
    }
    Ok(())
}

fn install_layout(source: &Path, destination: &Path) -> Result<(), String> {
    let parent = destination.parent().filter(|path| !path.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(parent)
        .map_err(|error| format!("impossible de créer {} : {error}", parent.display()))?;
    let staging = parent.join(format!(
        ".airlang-install-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let result = (|| {
        stage_layout(source, &staging)?;
        verify_air(&staging)?;
        replace_directory(&staging, destination)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

pub fn install(version: Option<&str>) -> Result<InstallReport, String> {
    let target = current_target()?;
    let url = release_url(&target, version)?;
    let root = installation_root()?;
    let work = unique_path("wind-install");
    fs::create_dir_all(&work)
        .map_err(|error| format!("impossible de créer {} : {error}", work.display()))?;
    let result = (|| {
        let archive = work.join("airlang.archive");
        download(&url, &archive)?;
        let extracted = work.join("extracted");
        extract_archive(&archive, &extracted, &target)?;
        let package = find_package_root(&extracted, &target, 3)
            .ok_or_else(|| format!("archive AirLang invalide : binaire air introuvable dans {url}"))?;
        install_layout(&package, &root)?;
        Ok(InstallReport { root, target, url })
    })();
    let _ = fs::remove_dir_all(&work);
    result
}

pub fn air_program() -> String {
    if let Some(program) = env::var_os("AIR").filter(|value| !value.is_empty()) {
        return PathBuf::from(program).to_string_lossy().into_owned();
    }
    if let Ok(root) = installation_root() {
        let program = air_executable(&root);
        if program.is_file() {
            return program.to_string_lossy().into_owned();
        }
    }
    "air".to_string()
}

pub fn run_air(args: &[&str]) -> Result<Output, String> {
    Command::new(air_program())
        .args(args)
        .output()
        .map_err(|error| format!("impossible de lancer air : {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_all_published_targets() {
        let cases = [
            ("linux", "x86_64", "airlang-linux-x86_64.tar.gz"),
            ("linux", "aarch64", "airlang-linux-aarch64.tar.gz"),
            ("macos", "x86_64", "airlang-darwin-x86_64.tar.gz"),
            ("macos", "arm64", "airlang-darwin-aarch64.tar.gz"),
            ("windows", "x86_64", "airlang-windows-x86_64.zip"),
        ];
        for (os, arch, asset) in cases {
            let target = target_for(os, arch).unwrap();
            assert_eq!(target.asset_name(), asset);
        }
    }

    #[test]
    fn rejects_unpublished_targets() {
        assert!(target_for("windows", "aarch64").is_err());
        assert!(target_for("plan9", "x86_64").is_err());
        assert!(target_for("linux", "riscv64").is_err());
    }

    #[test]
    fn builds_latest_and_pinned_release_urls() {
        let target = target_for("linux", "x86_64").unwrap();
        assert_eq!(
            release_url(&target, None).unwrap(),
            "https://github.com/RaJharit77/AirLang/releases/latest/download/airlang-linux-x86_64.tar.gz"
        );
        assert_eq!(
            release_url(&target, Some("v2.12.0")).unwrap(),
            "https://github.com/RaJharit77/AirLang/releases/download/v2.12.0/airlang-linux-x86_64.tar.gz"
        );
        assert!(release_url(&target, Some("../main")).is_err());
    }

    #[test]
    fn copies_complete_layout() {
        let base = unique_path("wind-layout-test");
        let source = base.join("source");
        let destination = base.join("destination");
        fs::create_dir_all(source.join("bin")).unwrap();
        fs::create_dir_all(source.join("runtime")).unwrap();
        fs::create_dir_all(source.join("stdlib")).unwrap();
        fs::create_dir_all(source.join("packages")).unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "air.exe" } else { "air" }), "air").unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "wind.exe" } else { "wind" }), "wind").unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "gust.exe" } else { "gust" }), "gust").unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "blast.exe" } else { "blast" }), "blast").unwrap();
        fs::write(source.join("runtime/air_runtime.h"), "runtime").unwrap();
        fs::write(source.join("runtime/air_runtime.c"), "runtime").unwrap();
        fs::write(source.join("runtime/air_stdlib.c"), "stdlib").unwrap();
        stage_layout(&source, &destination).unwrap();
        assert!(air_executable(&destination).is_file());
        assert!(destination.join("bin").join(if cfg!(windows) { "wind.exe" } else { "wind" }).is_file());
        assert!(destination.join("bin").join(if cfg!(windows) { "gust.exe" } else { "gust" }).is_file());
        assert!(destination.join("bin").join(if cfg!(windows) { "blast.exe" } else { "blast" }).is_file());
        assert_eq!(fs::read_to_string(destination.join("runtime/air_runtime.h")).unwrap(), "runtime");
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn accepts_layout_without_optional_blast() {
        let base = unique_path("wind-layout-without-blast-test");
        let source = base.join("source");
        fs::create_dir_all(source.join("bin")).unwrap();
        fs::create_dir_all(source.join("runtime")).unwrap();
        fs::create_dir_all(source.join("stdlib")).unwrap();
        fs::create_dir_all(source.join("packages")).unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "air.exe" } else { "air" }), "air").unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "wind.exe" } else { "wind" }), "wind").unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "gust.exe" } else { "gust" }), "gust").unwrap();
        fs::write(source.join("runtime/air_runtime.h"), "runtime").unwrap();
        fs::write(source.join("runtime/air_runtime.c"), "runtime").unwrap();
        fs::write(source.join("runtime/air_stdlib.c"), "stdlib").unwrap();
        stage_layout(&source, &base.join("destination")).unwrap();
        assert!(!base.join("destination/bin").join(if cfg!(windows) { "blast.exe" } else { "blast" }).exists());
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn rejects_layout_without_gust() {
        let base = unique_path("wind-missing-gust-test");
        let source = base.join("source");
        fs::create_dir_all(source.join("bin")).unwrap();
        fs::create_dir_all(source.join("runtime")).unwrap();
        fs::create_dir_all(source.join("stdlib")).unwrap();
        fs::create_dir_all(source.join("packages")).unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "air.exe" } else { "air" }), "air").unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "wind.exe" } else { "wind" }), "wind").unwrap();
        fs::write(source.join("runtime/air_runtime.h"), "runtime").unwrap();
        fs::write(source.join("runtime/air_runtime.c"), "runtime").unwrap();
        fs::write(source.join("runtime/air_stdlib.c"), "stdlib").unwrap();
        let error = stage_layout(&source, &base.join("destination")).unwrap_err();
        assert!(error.contains("gust"), "erreur inattendue : {error}");
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn rejects_incomplete_layout() {
        let base = unique_path("wind-incomplete-test");
        let source = base.join("source");
        fs::create_dir_all(source.join("bin")).unwrap();
        fs::write(source.join("bin").join(if cfg!(windows) { "air.exe" } else { "air" }), "air").unwrap();
        let error = stage_layout(&source, &base.join("destination")).unwrap_err();
        assert!(error.contains("incomplète"), "erreur inattendue : {error}");
        let _ = fs::remove_dir_all(base);
    }
}
