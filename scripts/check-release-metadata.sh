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
readme_version=$(sed -n 's/.*État actuel : \*\*\([0-9][0-9.]*\) (stable)\*\*.*/\1/p' README.md | head -n 1)
guide_version=$(sed -n 's/^# air \([0-9][0-9.]*\)$/\1/p' docs/guide/01-demarrer.md | head -n 1)
install_version=$(sed -n 's/^gust install v\([0-9][0-9.]*\)$/\1/p' README.md | head -n 1)

if [[ -z "$version" || -z "$lock_version" || -z "$changelog_version" || -z "$readme_version" || -z "$guide_version" || -z "$install_version" ]]; then
  echo "Erreur : version AirLang introuvable dans les métadonnées." >&2
  exit 1
fi
if [[ "$version" != "$lock_version" || "$version" != "$changelog_version" || "$version" != "$readme_version" || "$version" != "$guide_version" || "$version" != "$install_version" ]]; then
  echo "Erreur : versions incohérentes (Cargo.toml=$version, Cargo.lock=$lock_version, CHANGELOG=$changelog_version, README=$readme_version, guide=$guide_version, gust=$install_version)." >&2
  exit 1
fi

printf 'Versions AirLang cohérentes : %s\n' "$version"
