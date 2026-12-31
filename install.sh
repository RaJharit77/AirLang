#!/bin/sh
# install.sh — installe AirLang (Linux, macOS) en une commande, proprement.
#
#   curl -fsSL https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.sh | sh
#
# Par défaut : télécharge UNIQUEMENT le binaire précompilé de la dernière version
# (GitHub Releases). Aucun clone git, aucun compilateur Rust, aucune autre dépendance
# de build — le binaire est autonome (runtime, stdlib et paquets embarqués, extraits
# dans ~/.airlang au premier lancement). Seule condition pour COMPILER des programmes :
# un compilateur C (gcc ou clang), non requis pour l'installation elle-même.
#
# Compilation depuis les sources (contribueurs, git + Rust requis) :
#   curl -fsSL https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.sh | sh -s -- --from-source
#   (ou : export AIRLANG_FROM_SOURCE=1)
#
# Installation dans $AIRLANG_HOME (défaut : ~/.airlang) : bin/air + bin/wind + bin/gust + bin/blast optionnel + runtime/ + stdlib/ + packages/.
# Variables de surcharge : AIRLANG_HOME, AIRLANG_REPO (dépôt GitHub « owner/repo »).
set -e

REPO="${AIRLANG_REPO:-RaJharit77/AirLang}"
DEST="${AIRLANG_HOME:-$HOME/.airlang}"
FROM_SOURCE="${AIRLANG_FROM_SOURCE:-0}"

log() { printf '%s\n' "$*"; }

for arg in "$@"; do
    case "$arg" in
        --from-source) FROM_SOURCE=1 ;;
        *) log "Option inconnue : $arg (accepté : --from-source)"; exit 2 ;;
    esac
done

download() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$2" "$1"
    else
        return 1
    fi
}

detect_target() {
    os=$(uname -s)
    arch=$(uname -m)
    case "$os" in
        Linux) os_id="linux" ;;
        Darwin) os_id="darwin" ;;
        *) return 1 ;;
    esac
    case "$arch" in
        x86_64|amd64) arch_id="x86_64" ;;
        arm64|aarch64) arch_id="aarch64" ;;
        *) return 1 ;;
    esac
    printf '%s-%s' "$os_id" "$arch_id"
}

install_layout() {
    src="$1"
    [ -x "$src/bin/air" ] || { log "Erreur : binaire air introuvable dans $src"; return 1; }
    [ -x "$src/bin/wind" ] || { log "Erreur : archive incomplète, binaire wind introuvable dans $src"; return 1; }
    [ -x "$src/bin/gust" ] || { log "Erreur : archive incomplète, binaire gust introuvable dans $src"; return 1; }
    mkdir -p "$DEST/bin"
    cp "$src/bin/air" "$DEST/bin/air"
    cp "$src/bin/wind" "$DEST/bin/wind"
    cp "$src/bin/gust" "$DEST/bin/gust"
    if [ -x "$src/bin/blast" ]; then
        cp "$src/bin/blast" "$DEST/bin/blast"
    fi
    for d in runtime stdlib packages editors; do
        if [ -d "$src/$d" ]; then
            rm -rf "$DEST/$d"
            cp -r "$src/$d" "$DEST/$d"
        fi
    done
}

try_release() {
    target=$(detect_target) || return 1
    url="https://github.com/$REPO/releases/latest/download/airlang-$target.tar.gz"
    tmp=$(mktemp -d)
    log "Téléchargement du binaire précompilé ($target)…"
    if download "$url" "$tmp/airlang.tar.gz" && tar -xzf "$tmp/airlang.tar.gz" -C "$tmp"; then
        dir=$(find "$tmp" -maxdepth 1 -type d -name 'airlang-*' | head -n 1)
        if [ -n "$dir" ] && install_layout "$dir"; then
            rm -rf "$tmp"
            return 0
        fi
    fi
    rm -rf "$tmp"
    return 1
}

build_from_source() {
    log "Compilation depuis les sources (git + Rust requis)…"
    command -v git >/dev/null 2>&1 || { log "Erreur : git est requis — https://git-scm.com"; return 1; }
    command -v cargo >/dev/null 2>&1 || { log "Erreur : Rust (cargo) est requis — https://rustup.rs"; return 1; }
    tmp=$(mktemp -d)
    if [ -d "$REPO" ]; then
        git clone --quiet "$REPO" "$tmp/airlang"
    else
        git clone --quiet --depth 1 "https://github.com/$REPO" "$tmp/airlang"
    fi
    if ! (cd "$tmp/airlang/compiler" && cargo build --release --workspace --quiet); then
        rm -rf "$tmp"
        log "Erreur : la compilation a échoué."
        return 1
    fi
    if [ ! -x "$tmp/airlang/compiler/target/release/air" ] || [ ! -x "$tmp/airlang/compiler/target/release/wind" ] || [ ! -x "$tmp/airlang/compiler/target/release/gust" ]; then
        rm -rf "$tmp"
        log "Erreur : binaires compilés introuvables."
        return 1
    fi
    mkdir -p "$tmp/pkg/bin"
    cp "$tmp/airlang/compiler/target/release/air" "$tmp/airlang/compiler/target/release/wind" "$tmp/airlang/compiler/target/release/gust" "$tmp/pkg/bin/"
    if [ -x "$tmp/airlang/compiler/target/release/blast" ]; then
        cp "$tmp/airlang/compiler/target/release/blast" "$tmp/pkg/bin/"
    fi
    for d in runtime stdlib packages editors; do
        cp -r "$tmp/airlang/$d" "$tmp/pkg/$d"
    done
    if ! install_layout "$tmp/pkg"; then
        rm -rf "$tmp"
        return 1
    fi
    rm -rf "$tmp"
}

path_hint() {
    case ":$PATH:" in
        *":$DEST/bin:"*) ;;
        *)
            log ""
            log "Ajoutez AirLang à votre PATH (dans ~/.profile, ~/.zshrc ou équivalent) :"
            log "  export PATH=\"$DEST/bin:\$PATH\""
            ;;
    esac
    if ! command -v gcc >/dev/null 2>&1 && ! command -v clang >/dev/null 2>&1; then
        log "Remarque : compiler des programmes nécessite gcc ou clang."
    fi
}

install_vscode_extension() {
    command -v code >/dev/null 2>&1 || return 0
    [ -d "$DEST/editors/vscode" ] || return 0
    if code --install-extension "$DEST/editors/vscode" >/dev/null 2>&1; then
        log "Extension VS Code installée (coloration syntaxique et snippets AirLang)."
    fi
}

if [ "$FROM_SOURCE" = "1" ]; then
    build_from_source && log "AirLang installé dans $DEST." || { log "Installation depuis les sources impossible."; exit 1; }
elif try_release; then
    log "AirLang installé dans $DEST."
else
    log ""
    log "Aucun binaire précompilé n'a pu être installé (plateforme : $(detect_target 2>/dev/null || echo 'inconnue'))."
    log "Vérifiez les archives disponibles : https://github.com/$REPO/releases/latest"
    log "Pour compiler depuis les sources à la place (git + Rust requis) :"
    log "  curl -fsSL https://raw.githubusercontent.com/$REPO/main/install.sh | sh -s -- --from-source"
    exit 1
fi

"$DEST/bin/air" version || true
install_vscode_extension
path_hint
