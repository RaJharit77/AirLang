# wind

`wind` installe le SDK AirLang et gère les paquets d’un projet. Il ne dépend d’aucun crate Rust tiers.

## Installation

```bash
cargo install --git https://github.com/RaJharit77/AirLang wind
wind install
```

`wind install` télécharge une archive GitHub Releases pour Linux x86_64/AArch64, macOS Intel/Apple Silicon ou Windows x86_64. Utilisez `wind install vX.Y.Z` pour épingler une version et `wind update` pour une mise à jour explicite.

L’installation du SDK, la détection de plateforme et les opérations système restent dans le moteur Rust. `AIRLANG_HOME` permet de choisir un autre dossier que `~/.airlang`.

## Architecture AirLang / Rust

La gestion des paquets possède un cœur écrit en AirLang dans [`core.air`](core.air) :

- lecture et mise à jour de `project.air` ;
- installation et suppression des modules dans `air_modules/` ;
- réinstallation des dépendances ;
- lecture des sources de paquets embarqués.

Le binaire incorpore `core.air` et les sources avec `include_str!`, les copie dans un dossier temporaire, puis exécute le cœur avec `air run`. Le dossier du projet est le répertoire de travail. Si `air` ne peut pas être lancé, `wind` utilise son implémentation Rust native de repli ; les paquets restent ainsi gérables sans compilateur installé.

Les sources `csv`, `json`, `mathx` et `stringx` sont vendored dans [`air/`](air/) et synchronisées avec `packages/` par `make wind-vendor-check`.

```bash
wind packages
wind add json
wind remove json
wind install-deps
```

La répartition est approximative, pas une égalité exacte de lignes. Sur cette branche, le cœur et les paquets AirLang représentent 838 lignes contre 1 153 lignes de sources Rust dans `wind/src`, soit **42 % AirLang / 58 % Rust**. Les sources vendored sont incluses dans cette mesure ; le cœur seul ne représente pas la moitié du code.

## Vérifications

```bash
cargo test -p wind
air check wind/core.air
cargo install --path wind --root /tmp/wind-install
```

Les tests couvrent le repli avec `AIR` pointant vers un chemin inexistant et le cœur AirLang avec un compilateur disponible. Le test avec compilateur est ignoré proprement si aucun binaire `air` n’est trouvé.
