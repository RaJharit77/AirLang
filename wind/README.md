# wind

`wind` installe les dépendances d’un projet AirLang et ne dépend d’aucun crate Rust tiers. L’installation multiplateforme du SDK est assurée par [`gust`](../gust/). Pour les paquets optionnels de `[optional]`, utilisez le second installateur [`blast`](../blast/).

## Installation du SDK

Les scripts installent `air`, `wind` et `gust` sans Git ni Rust :

```bash
# Linux et macOS
curl -fsSL https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.sh | sh
```

```powershell
# Windows (PowerShell)
iwr https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.ps1 | iex
```

Vérifiez ensuite l’installation avec `gust doctor`. `gust install vX.Y.Z` réinstalle une version précise et `gust update` effectue une mise à jour explicite. L’archive couvre Linux x86_64/AArch64, macOS Intel/Apple Silicon et Windows x86_64.

`AIRLANG_HOME` permet de choisir un autre dossier que `~/.airlang`.

## Dépendances du projet

`wind install-deps` installe tous les paquets déclarés dans `project.air`. `wind install-deps --all` installe en plus tous les paquets AirLang embarqués (`csv`, `json`, `mathx` et `stringx`) et peut être relancé sans dupliquer les entrées du manifeste. Les commandes `wind packages`, `wind add` et `wind remove` gèrent les paquets un par un.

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
wind install-deps --all
```

La répartition est approximative, pas une égalité exacte de lignes. Sur cette branche, le cœur et les paquets AirLang représentent 838 lignes contre 1 174 lignes de sources Rust dans `wind/src`, soit **42 % AirLang / 58 % Rust**. Les sources vendored sont incluses dans cette mesure ; le cœur seul ne représente pas la moitié du code.

## Vérifications

```bash
cargo test -p wind
air check wind/core.air
cargo install --path wind --root /tmp/wind-install
```

Les tests couvrent le repli avec `AIR` pointant vers un chemin inexistant et le cœur AirLang avec un compilateur disponible. Le test avec compilateur est ignoré proprement si aucun binaire `air` n’est trouvé.
