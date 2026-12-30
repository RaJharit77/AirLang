# wind

`wind` est un crate Rust autonome pour installer le SDK AirLang et gérer les paquets d’un projet sans dépendre de la CLI `air` pour ces opérations.

## Installation

```bash
cargo install --git https://github.com/RaJharit77/AirLang wind
wind install
```

`wind install` télécharge une archive GitHub Releases pour Linux x86_64/AArch64, macOS Intel/Apple Silicon ou Windows x86_64. Utilisez `wind install vX.Y.Z` pour épingler une version et `wind update` pour une mise à jour explicite.

## Paquets AirLang embarqués

Les sources de `csv`, `json`, `mathx` et `stringx` sont vendored dans [`air/`](air/) et incluses dans le binaire avec `include_str!`. Les commandes suivantes fonctionnent donc sans `air` installé :

```bash
wind packages
wind add json
wind remove json
wind install-deps
```

Elles lisent `project.air` en remontant depuis le dossier courant et installent les sources dans `air_modules/`, comme le fait le compilateur.

## Vérifications

```bash
cargo test -p wind
cargo install --path wind --root /tmp/wind-install
```

Le test d’intégration définit volontairement `AIR` sur un chemin inexistant pour garantir que la gestion des paquets ne passe pas par le compilateur.
