# gust

`gust` installe et met à jour AirLang sur Linux x86_64/AArch64, macOS Intel/Apple Silicon et Windows x86_64. Il réutilise le moteur Rust de `wind`, sans crate tierce.

```bash
gust install
gust install v2.12.0
gust update
gust fix
gust fix v2.12.0
gust path
gust doctor
```

L’installation utilise les archives GitHub Releases et ne demande ni Rust ni Git une fois `gust` installé. `AIRLANG_HOME` permet de choisir un autre dossier que `~/.airlang`.

`gust fix` détecte la version d’`air` installée et réinstalle cette version pour réparer un SDK incomplet ou corrompu. Sans installation détectable ou avec une version illisible, il utilise la release la plus récente. Une version peut aussi être indiquée explicitement.

`wind` reste le gestionnaire des dépendances obligatoires d’un projet AirLang : `wind packages`, `wind add`, `wind remove` et `wind install-deps`. Avec `wind install-deps --all`, il installe aussi tous les paquets AirLang embarqués. Le second installateur [`blast`](../blast/) gère les paquets optionnels de `[optional]` et est copié dans les archives lorsqu’il est disponible.

## Vérifications

```bash
cargo test -p gust
cargo install --path gust --root /tmp/gust-install
```
