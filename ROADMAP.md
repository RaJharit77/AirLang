# AirLang — roadmap stratégique

La vision du projet est définie dans [VISION.md](VISION.md). Les propositions détaillées restent dans [docs/propositions.md](docs/propositions.md) et ne deviennent des engagements qu’après spécification, implémentation, tests et documentation.

L’ancien audit historique est conservé dans [docs/archive/ROADMAP-initial.md](docs/archive/ROADMAP-initial.md).

## Principes de livraison

- une phase par pull request, avec un critère de sortie vérifiable ;
- un seul langage et un seul compilateur pour tous les publics ;
- aucune fonctionnalité annoncée avant d’être testée et documentée ;
- les limites restantes restent explicitement documentées dans [docs/dependencies.md](docs/dependencies.md).

## Phase 1 — Consolider le socle et la gouvernance

**Objectif :** rendre les releases, la documentation et les contrôles fiables.

- publier `VISION.md` et actualiser cette roadmap ;
- synchroniser les versions publiques et étendre `make release-check` ;
- conserver les tests Rust, le corpus, le formatage, le lint, ASan/UBSan et les benchmarks en CI ;
- documenter les limites de portabilité sans les déclarer résolues.

**Critère de sortie :** les métadonnées de version sont cohérentes, les contrôles de release sont automatisés et les cinq phases ont un critère de sortie explicite.

## Phase 2 — Expressivité et maturité du langage

**Objectif :** permettre des programmes structurés sans deux dialectes.

- génériques définis par l’utilisateur ;
- captures dans les fonctions imbriquées ;
- enums, types somme et pattern matching exhaustif ;
- modules et namespaces ;
- collections et API associées à ces fonctionnalités.

**Critère de sortie :** chaque fonctionnalité possède une spécification, un support dans le lexer/parser/typechecker/codegen, des tests de non-régression et une documentation à jour.

## Phase 3 — Expérience pour les débutants

**Objectif :** faire de l’apprentissage une expérience native d’AirLang.

- `air explain` pour expliquer les diagnostics ;
- suggestions de correction pour les noms proches ;
- `air check --show-types` pour visualiser l’inférence ;
- `air tour` pour un tutoriel exécutable ;
- diagnostics et documentation bilingues, avec une gouvernance des traductions.

**Critère de sortie :** les nouveaux outils sont testés sur des erreurs réelles et un débutant peut corriger une erreur sans connaître le compilateur.

## Phase 4 — Écosystème professionnel

**Objectif :** fournir les outils nécessaires aux applications réelles.

- bibliothèque standard et client HTTP/HTTPS avec bibliothèques TLS éprouvées ;
- concurrence générale après stabilisation de son modèle d’exécution ;
- LSP officiel, débogage et mesure de performance ;
- packages avec versionnement, lockfile et vérification d’intégrité.

**Critère de sortie :** des applications CLI, de données et réseau peuvent être construites avec les outils documentés, et les dépendances natives sont validées sur les plateformes annoncées.

## Phase 5 — Indépendance technique et communauté

**Objectif :** rendre l’écosystème durable et le bootstrap vérifiable.

- auto-hébergement progressif des outils puis du compilateur ;
- bootstrap reproductible avec conservation du compilateur Rust de référence ;
- releases et documentation bilingues ;
- guide de contribution, RFC et projets de démonstration maintenus.

**Critère de sortie :** un compilateur produit par AirLang compile à nouveau les sources du compilateur avec des résultats corrects et reproductibles. Tant que ce n’est pas le cas, la phase reste marquée comme non atteinte.

## État actuel et limites

Les tests et les releases existantes constituent une base, pas une preuve que toutes les phases sont terminées. HTTPS/TLS, le client HTTP complet, la concurrence générale, le LSP, le registre de packages et le bootstrap complet restent des chantiers à traiter séparément.
