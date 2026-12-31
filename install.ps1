# install.ps1 — installe AirLang (Windows) en une commande, proprement.
#
#   iwr https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.ps1 | iex
#
# Par défaut : télécharge UNIQUEMENT le binaire précompilé de la dernière version
# (GitHub Releases). Aucun clone git, aucun compilateur Rust — le binaire est autonome
# (runtime, stdlib et paquets embarqués, extraits dans %USERPROFILE%\.airlang au premier
# lancement). Seule condition pour COMPILER des programmes : gcc (MinGW-w64).
#
# Compilation depuis les sources (contributeurs, git + Rust requis) :
#   & ([scriptblock]::Create((iwr https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.ps1))) -FromSource
#
# Installation dans %USERPROFILE%\.airlang : bin\air.exe + bin\wind.exe + bin\gust.exe + bin\blast.exe optionnel + runtime\ + stdlib\ + packages\,
# puis ajout du dossier bin au PATH utilisateur.
param([switch]$FromSource)
$ErrorActionPreference = "Stop"

$Repo = "RaJharit77/AirLang"
$Dest = Join-Path $env:USERPROFILE ".airlang"

function Add-Layout($src) {
    $air = Join-Path $src "bin\air.exe"
    $wind = Join-Path $src "bin\wind.exe"
    $gust = Join-Path $src "bin\gust.exe"
    $blast = Join-Path $src "bin\blast.exe"
    if (-not (Test-Path $air)) { throw "Binaire air introuvable dans $src." }
    if (-not (Test-Path $wind)) { throw "Archive incomplète : binaire wind introuvable dans $src." }
    if (-not (Test-Path $gust)) { throw "Archive incomplète : binaire gust introuvable dans $src." }
    New-Item -ItemType Directory -Force -Path (Join-Path $Dest "bin") | Out-Null
    Copy-Item $air (Join-Path $Dest "bin\air.exe") -Force
    Copy-Item $wind (Join-Path $Dest "bin\wind.exe") -Force
    Copy-Item $gust (Join-Path $Dest "bin\gust.exe") -Force
    if (Test-Path $blast) {
        Copy-Item $blast (Join-Path $Dest "bin\blast.exe") -Force
    }
    foreach ($d in @("runtime", "stdlib", "packages", "editors")) {
        $from = Join-Path $src $d
        if (Test-Path $from) {
            if (Test-Path (Join-Path $Dest $d)) {
                Remove-Item -Recurse -Force (Join-Path $Dest $d)
            }
            Copy-Item -Recurse $from (Join-Path $Dest $d)
        }
    }
}

$installed = $false
$tmp = Join-Path $env:TEMP ("airlang-install-" + [guid]::NewGuid())
try {
    $url = "https://github.com/$Repo/releases/latest/download/airlang-windows-x86_64.zip"
    $zip = Join-Path $tmp "airlang.zip"
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null
    Write-Host "Téléchargement du binaire précompilé (windows-x86_64)…"
    Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
    Expand-Archive -Path $zip -DestinationPath $tmp -Force
    $dir = Get-ChildItem $tmp -Directory -Filter "airlang-*" | Select-Object -First 1
    if ($dir) {
        Add-Layout $dir.FullName
        $installed = $true
    }
} catch {
    Write-Host "Installation depuis la release impossible : $($_.Exception.Message)"
} finally {
    if (Test-Path $tmp) { Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue }
}

if (-not $installed) {
    if (-not $FromSource) {
        Write-Host ""
        Write-Host "Vérifiez les archives disponibles : https://github.com/$Repo/releases/latest"
        Write-Host "Pour compiler depuis les sources à la place (git + Rust requis) :"
        Write-Host "  & ([scriptblock]::Create((iwr https://raw.githubusercontent.com/$Repo/main/install.ps1))) -FromSource"
        throw "Installation impossible (aucun binaire précompilé). Relancez avec -FromSource pour compiler depuis les sources."
    }
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
        throw "git est requis — https://git-scm.com"
    }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "Rust (cargo) est requis — https://rustup.rs"
    }
    $src = Join-Path $env:TEMP ("airlang-src-" + [guid]::NewGuid())
    git clone --quiet --depth 1 "https://github.com/$Repo" $src
    Push-Location (Join-Path $src "compiler")
    cargo build --release --workspace --quiet
    Pop-Location
    $pkg = Join-Path $env:TEMP ("airlang-pkg-" + [guid]::NewGuid())
    New-Item -ItemType Directory -Force -Path (Join-Path $pkg "bin") | Out-Null
    Copy-Item (Join-Path $src "compiler\target\release\air.exe") (Join-Path $pkg "bin\")
    Copy-Item (Join-Path $src "compiler\target\release\wind.exe") (Join-Path $pkg "bin\")
    Copy-Item (Join-Path $src "compiler\target\release\gust.exe") (Join-Path $pkg "bin\")
    $blastSource = Join-Path $src "compiler\target\release\blast.exe"
    if (Test-Path $blastSource) {
        Copy-Item $blastSource (Join-Path $pkg "bin\")
    }
    Copy-Item -Recurse (Join-Path $src "runtime") (Join-Path $pkg "runtime")
    Copy-Item -Recurse (Join-Path $src "stdlib") (Join-Path $pkg "stdlib")
    Copy-Item -Recurse (Join-Path $src "packages") (Join-Path $pkg "packages")
    Add-Layout $pkg
    Remove-Item -Recurse -Force $src, $pkg -ErrorAction SilentlyContinue
}

$binDir = Join-Path $Dest "bin"
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (($userPath -split ";") -notcontains $binDir) {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$binDir", "User")
    Write-Host "Ajouté au PATH utilisateur : $binDir (redémarrez le terminal pour l'utiliser)."
}

& (Join-Path $binDir "air.exe") version
if ((Get-Command code -ErrorAction SilentlyContinue) -and (Test-Path (Join-Path $Dest "editors\vscode"))) {
    code --install-extension (Join-Path $Dest "editors\vscode") 2>$null | Out-Null
    Write-Host "Extension VS Code installée (coloration syntaxique et snippets AirLang)."
}
Write-Host "AirLang installé dans $Dest."
Write-Host "Remarque : compiler des programmes nécessite gcc (MinGW-w64 — https://www.mingw-w64.org)."
