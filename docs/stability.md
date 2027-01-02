# Stabilité et cycle de vie d’AirLang

AirLang ne doit pas dépendre d’une date d’expiration ou d’une mise à jour forcée. Une version stable reste installable après sa publication ; il n’y a pas de date limite au 15 janvier 2027 ni de migration obligatoire liée à cette date.

La politique de longue durée est détaillée dans [AirLang LTS](lts.md). Elle confirme la compatibilité 1.x et les contrôles attendus pour les versions LTS. La direction stratégique est définie dans [VISION.md](../VISION.md) et suivie dans [ROADMAP.md](../ROADMAP.md).

## Versions et installation

- La version du compilateur est définie dans `compiler/Cargo.toml` et documentée dans `CHANGELOG.md`.
- Les tags GitHub `vX.Y.Z` sont la référence des releases publiques.
- `install.sh` (Linux/macOS) et `install.ps1` (Windows) téléchargent les binaires précompilés sans Git, Rust ni clone du dépôt ; `air`, `wind`, `gust` et `blast` lorsqu’il est disponible sont inclus dans l’archive.
- `gust install` utilise la release la plus récente.
- `gust install vX.Y.Z` conserve la possibilité d’installer une version précise, sans dépendre d’une mise à jour automatique.
- `gust update` est explicite : il ne modifie pas l’installation pendant l’exécution d’un programme.
- `gust fix` réinstalle la version détectée pour réparer le SDK.
- `wind install-deps` installe les dépendances déclarées dans `project.air` ; `--all` ajoute tous les paquets embarqués.

Les archives publiées couvrent Linux x86_64 et AArch64, macOS Intel et Apple Silicon, ainsi que Windows x86_64. Une cible absente doit produire une erreur claire et proposer la compilation depuis les sources, jamais un téléchargement deviné.

## Contrôles de release

Chaque release doit passer les tests Rust du workspace, le corpus de programmes sous GC stress, les vérifications ASan/UBSan disponibles et la compilation des cinq archives. Les binaires `air`, `wind` et `gust` sont empaquetés ensemble pour éviter qu’une installation contienne un compilateur, un gestionnaire de dépendances et un installateur incompatibles.

La procédure détaillée est dans [Checklist de release](release-checklist.md).

Le site `AirLang-Website` synchronise les tags, releases, guides et commandes d’installation depuis ce dépôt. Les versions affichées par le site, le README et le changelog doivent donc être vérifiées ensemble avant une communication publique.

## Chantiers encore ouverts

La stabilité de l’installation ne vaut pas achèvement des fonctionnalités. Les modules TCP et HTTP/1.0 sont une base testée ; HTTPS/TLS, le client HTTP complet, la concurrence générale, les benchmarks de référence sur plusieurs plateformes, les tests approfondis du GC sur chaque système et le compilateur entièrement auto-hébergé restent suivis dans `ROADMAP.md`.
