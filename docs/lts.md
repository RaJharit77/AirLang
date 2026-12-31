# AirLang LTS

AirLang LTS est une ligne de versions longue durée fondée sur la compatibilité, pas sur une date d’expiration.

## Compatibilité garantie

- La syntaxe 1.x reste figée : un programme valide continue de compiler avec le même comportement.
- Les correctifs de bugs, de sécurité et de mémoire sont rétrocompatibles.
- Les nouvelles fonctions, commandes et bibliothèques sont additives ; elles ne retirent ni ne renomment pas une API existante.
- Les exemples du dépôt et le corpus `tests/` servent de contrat de non-régression.

## Versions et installation

- Une release LTS est identifiée par un tag `vX.Y.Z` et une note explicite dans `CHANGELOG.md`.
- Les archives restent téléchargeables et les versions peuvent être épinglées avec `gust install vX.Y.Z`.
- Aucune migration obligatoire n’est imposée pendant la période LTS.
- Une éventuelle fin de support est annoncée à l’avance ; elle ne supprime pas les archives publiques.

## Contrôles attendus

Les versions patch `2.12.x` conservent la syntaxe 1.x et passent les mêmes contrôles de non-régression.

- Tests Rust du workspace et corpus de syntaxe.
- Exécution des exemples simple, moyen, complexe et annexe.
- Vérifications ASan/UBSan disponibles et compilation des archives de release.
- Documentation du site synchronisée avec le README, le guide et le changelog.

## Limites connues

LTS ne signifie pas que toutes les fonctionnalités sont terminées. HTTPS/TLS, le client HTTP complet, la concurrence générale, le self-hosting complet et la validation approfondie sur chaque plateforme restent documentés dans `docs/dependencies.md` et `ROADMAP.md`.
