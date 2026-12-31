# gust

`gust` installe et met à jour AirLang sur Linux x86_64/AArch64, macOS Intel/Apple Silicon et Windows x86_64. Il réutilise le moteur Rust de `wind`, sans crate tierce.

```bash
gust install
gust install v2.12.0
gust update
gust path
gust doctor
```

L’installation utilise les archives GitHub Releases et ne demande ni Rust ni Git une fois `gust` installé. `AIRLANG_HOME` permet de choisir un autre dossier que `~/.airlang`.

`wind` reste le gestionnaire des dépendances d’un projet AirLang : `wind packages`, `wind add`, `wind remove` et `wind install-deps`.

## Vérifications

```bash
cargo test -p gust
cargo install --path gust --root /tmp/gust-install
```
