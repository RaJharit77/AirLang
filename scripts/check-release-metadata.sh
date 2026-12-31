#!/usr/bin/env bash
set -euo pipefail

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' compiler/Cargo.toml | head -n 1)
lock_version=$(awk '
  $0 == "name = \"air\"" {
    getline
    if ($0 ~ /^version = "/) {
      sub(/^version = "/, "", $0)
      sub(/"$/, "", $0)
      print
      exit
    }
  }
' Cargo.lock)
changelog_version=$(grep -E '^## [0-9]+\.[0-9]+\.[0-9]+$' CHANGELOG.md | head -n 1 | sed 's/^## //')

if [[ -z "$version" || -z "$lock_version" || -z "$changelog_version" ]]; then
  echo "Erreur : version AirLang introuvable dans les métadonnées." >&2
  exit 1
fi
if [[ "$version" != "$lock_version" || "$version" != "$changelog_version" ]]; then
  echo "Erreur : versions incohérentes (Cargo.toml=$version, Cargo.lock=$lock_version, CHANGELOG=$changelog_version)." >&2
  exit 1
fi

printf 'Versions AirLang cohérentes : %s\n' "$version"
