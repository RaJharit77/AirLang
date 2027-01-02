# Checklist de release AirLang

Cette checklist s’applique aux versions patch et LTS. Elle ne publie rien automatiquement.

## Avant la PR

- Mettre à jour `compiler/Cargo.toml`, `Cargo.lock` et la section correspondante de `CHANGELOG.md`.
- Vérifier que la syntaxe 1.x et les exemples LTS restent compatibles.
- Vérifier que `VISION.md`, `ROADMAP.md` et les limites documentées restent cohérents.
- Exécuter `cargo test --workspace --quiet` et `make test-lts`.
- Exécuter `make fmt-check`, `make lint`, `make sanitize` et `make bench`.
- Exécuter `make release-check` pour contrôler la cohérence des versions.

## Avant la publication

- Faire relire la PR et attendre la CI.
- Après fusion, créer le tag `vX.Y.Z` uniquement avec une confirmation explicite.
- Vérifier que les archives contiennent `air`, `wind`, `gust` et `blast` lorsqu’il est disponible sur chaque plateforme.
- Synchroniser le site et ses notes de version après la release AirLang.

Les releases ne sont pas créées par cette checklist ; la publication reste une action séparée et approuvée.
