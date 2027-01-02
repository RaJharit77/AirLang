# Journal des changements

## [Unreleased]

### Added

- `VISION.md` et une roadmap en cinq phases avec critères de sortie explicites.
- Synchronisation des versions AirLang dans le README, le guide et la commande `gust` via `make release-check`.
- Nouveau second installateur `blast` pour les paquets optionnels de `[optional]`, avec repli Rust natif.
- `blast packages`, `blast add`, `blast remove` et `blast install-deps`, avec préservation des paquets `[packages]`.
- Politique **AirLang LTS** dans `docs/lts.md`, sans changement de syntaxe 1.x.
- Guide de lisibilité et exemples LTS simple, moyen, complexe et annexe avec sorties attendues.
- Harness `cargo test -p air --test lts_examples`, cible `make test-lts` et vérification CI.
- Nouveau gestionnaire de dépendances `wind` avec repli natif sans CLI `air`.
- Nouvel installateur multiplateforme `gust` avec `install`, `update`, `fix`, `path` et `doctor`.
- `wind install-deps --all` installe tous les paquets AirLang embarqués en plus des dépendances de `project.air`.
- Commandes `wind path`, `wind doctor` et gestion des paquets ; `wind install` et `wind update` restent des compatibilités vers le SDK.
- Cœur de gestion des paquets écrit en AirLang dans `wind/core.air`, exécuté par `wind` lorsqu’un compilateur est disponible.
- Nouvelles fonctions stdlib `io.mkdir` et `io.getenv`, utilisées par le cœur AirLang de `wind`.
- Sources AirLang `csv`, `json`, `mathx` et `stringx` vendored dans `wind/air/` et embarquées dans le binaire, avec contrôle CI de synchronisation.
- Validation des archives SDK complètes avant remplacement et refus des destinations qui sont des fichiers ou des liens symboliques.
- Installation depuis les archives pour Linux x86_64/AArch64, macOS Intel/Apple Silicon et Windows x86_64.
- Benchmarks reproductibles dans `benchmarks/` et exécution du corpus de programmes sous GC stress.
- Modules stdlib `net` et `http` pour TCP et HTTP/1.0, avec test d’intégration loopback et linkage Windows `ws2_32`.
- Module `concurrency` avec `spawn`/`join` pour `Fun[Int, Int]`, pthreads sous Unix et threads Windows.
- Timeouts socket de 30 secondes, préservation des codes d’erreur réseau et validation des URL HTTP.
- Inventaire des dépendances et limites restantes dans `docs/dependencies.md`.
- Politique de stabilité sans expiration au 15 janvier 2027 dans `docs/stability.md`.

### Changed

- L’installation principale utilise `install.sh` ou `install.ps1` pour télécharger les binaires sans Git ni Rust ; les instructions `cargo install --git` ne sont plus recommandées aux utilisateurs.
- `install.sh` ne compile plus automatiquement depuis un dossier local : la compilation reste réservée à l’option explicite `--from-source`.
- Les archives de release et les installateurs embarquent `air`, `wind` et `gust`, avec `blast` lorsqu’il est disponible.
- Le workspace Cargo compile et teste les quatre binaires avec les profils de release centralisés.

## 2.12.3

**Préparation des releases**
- Ajout d’une checklist de release et d’un contrôle de cohérence des versions dans `make release-check`.
- Documentation des étapes de validation avant publication, sans créer de tag automatiquement.

## 2.12.2

**Robustesse de `gust` et `wind`**
- Validation du parsing de la version installée par `gust fix` et des arguments de la commande.
- Tests des options inconnues et de l’idempotence de `wind install-deps --all`.

## 2.12.1

**Stabilisation du compilateur et des exemples LTS**
- Suppression des avertissements Rust restants dans le compilateur, sans changement de syntaxe.
- Ajout d’un test qui vérifie le formatage de tous les exemples LTS.

## 2.12.0

**Linter officiel et conventions de nommage**
- Nouvelle commande **`air lint <fichiers ou dossiers>`** (code 1 s'il y a des avertissements).
- Conventions : `snake_case` (variables, paramètres, champs, fonctions), `PascalCase`
  (blueprints, traits), `UPPER_SNAKE_CASE` (constantes).
- Signale `echo` / `print` / `println` et recommande `output`. Vérifié par la CI.

**Famille d'affichage : `output`, diagnostics `debug` / `info` / `warn`**
- L'instruction d'affichage officielle du langage est **`output`** (les noms de travail `out`,
  `putsOut` et `putsLn` disparaissent avant publication) ; corpus `tests/programs/output.air`.
- Nouvelles fonctions intégrées de diagnostic : **`debug(...)`, `info(...), warn(...)`** —
  affichent les valeurs (interpolation incluse) avec un préfixe de niveau : `[debug]`, `[info]`,
  `[warn]`, et `debug()` seul affiche `[debug]`. Implémentées dans le runtime (`air_log`) pour
  les deux compilateurs ; colorées par la grammaire VS Code. Corpus `tests/programs/diagnostics.air`.
- Nouvel alias **`println(...)`** (même sémantique que `echo`, familiarité Java/Rust) : le choix
  d'affichage devient `output` (instruction), `echo` / `print` / `println` (fonctions), `write`
  (sans saut de ligne), `debug` / `info` / `warn` (niveaux de diagnostic).

**Syntaxe familière : commentaires C, guillemets multiples, `${...}`**
- **Commentaires** : `//` et `#` (ligne), `/* ... */` (bloc, une ou plusieurs lignes) et
  `/** ... */` (documentation) en plus du `#` historique. Un bloc multi-ligne compte comme un
  saut de ligne. `air fmt` les préserve (les blocs multi-lignes sont recopiés tels quels).
- **Guillemets** : les chaînes acceptent `"..."` (canonique), `'...'` et `` `...` `` (optionnel) —
  même sémantique, interpolation incluse.
- **Interpolation** : `{expr}` ou `${expr}` (le `$` est optionnel) dans **toutes** les formes de
  guillemets.
- **`output`** : les parenthèses sont maintenant optionnelles dans l'autre sens aussi —
  `output("x", 1 + 2)` ≡ `output "x", 1 + 2` (pas d'arguments nommés).
- Reconnu par les deux compilateurs (Rust et référence Python) ; coloré par la grammaire
  VS Code (commentaires, trois guillemets, interpolation, règle dédiée `output`).
- Test corpus `tests/programs/comments.air` et `tests/programs/quotes.air` (ajoutés au
  balayage ASan).

**`output` : l'affichage devient une instruction, sans parenthèses**
- Nouvelle instruction **`output`** — la façon idiomatique d'afficher dans AirLang, unique au langage :
  ```air
  output "Bonjour, {nom} !"
  output "Somme :", 2 + 3      # Somme : 5
  output                       # ligne vide
  ```
  Une instruction, pas une fonction : pas de parenthèses, plusieurs valeurs séparées par des
  virgules, affichées sur une ligne suivie d'un saut de ligne.
- `output` est désucré en un appel interne `echo(...)` : une seule implémentation, zéro coût.
- **Compatibilité** : `echo(...)` et `print(...)` restent des fonctions intégrées équivalentes
  (aucun programme existant ne casse) ; `write(...)` reste l'affichage sans saut de ligne.
- `output` devient un **mot réservé** : les variables nommées `out` (stdlib, paquets) sont
  renommées `res`.
- Migré partout (les exemples montrent `output`, l'affichage signature d'AirLang) : exemples, corpus, tests de syntaxe, guide, spécification, README,
  paquet auto-hébergé, sortie de `air test`, modèle `air init`.
- Les deux compilateurs (Rust et référence Python) le reconnaissent ; `air fmt` préserve
  l'instruction ; la grammaire VS Code colore `output` comme mot-clé.
- Nouveau test corpus `tests/programs/output.air` (multi-arguments, sans argument, interpolation),
  ajouté au balayage ASan.

## 2.11.0

**`write` : affichage sans saut de ligne**
- Nouvelle fonction intégrée **`write(...)`** : mêmes arguments que `echo` (séparés par des
  espaces), mais **sans saut de ligne** — les appels successifs se collent sur la même ligne
  (barres de progression, invites, sorties composites). Le trio d'affichage :
  `echo` (avec saut de ligne, recommandé), `write` (sans), `print` (alias historique de `echo`).
- Reconnu par les deux compilateurs (Rust et référence Python) ; coloré par la grammaire
  VS Code ; déclaré dans le runtime (`air_io_print`, existant de longue date).
- Test corpus `tests/programs/write.air` (collage d'appels, `echo("")` comme terminateur de
  ligne, types mélangés), ajouté au balayage ASan.

## 2.10.0

**`echo` remplace `print` comme façon d'afficher**
- Nouvelle fonction intégrée **`echo(...)`** : même sémantique que `print` (affiche ses
  arguments séparés par des espaces, suivis d'un saut de ligne ; `echo()` affiche une ligne
  vide). `print` reste accepté comme alias historique — aucun programme existant ne casse.
- Tout le code du projet migre vers `echo` : exemples, corpus et tests de syntaxe, guide,
  spécification, README, paquet auto-hébergé, modèle `air init` et sortie de `air test`.
- Les deux compilateurs (Rust et référence Python) le reconnaissent ; la grammaire VS Code
  colore `echo` comme fonction intégrée.
- Nouveau test corpus `tests/programs/echo.air` (multi-arguments, sans argument, types variés),
  ajouté au balayage ASan.

## 2.9.0

**Nouvelles extensions de fichiers sources : `.arl`, `.ar`, `.a`**
- La CLI (`air run`, lancement implicite, `check`, `build`, `emit-c`, `fmt`, découverte des
  tests `test_*`/`*_test`) accepte les quatre extensions, `.air` restant la convention.
- La résolution des imports essaie désormais `.air`, `.arl`, `.ar` puis `.a` : un fichier
  importé existant sous l'une de ces extensions est utilisé tel quel.
- Extension VS Code : coloration et snippets associés aux quatre extensions.
- `.gitattributes` : les quatre extensions déclarées `linguist-language=AirLang` (GitHub).
- À noter : `.a` coïncide avec l'extension des bibliothèques statiques ar — acceptance
  délibérée (elle avait été retirée à l'époque de la v0.1) ; les artefacts de build restent
  hors du dépôt.

## 2.8.0

**Installation propre en une commande, sans dépendances ni clone git**
- `install.sh` / `install.ps1` téléchargent désormais **exclusivement** le binaire précompilé
  de la dernière version (GitHub Releases). Plus jamais de clone git ni de compilation Rust
  déclenchés automatiquement — l'installation ne demande aucune toolchain.
- La compilation depuis les sources devient un choix explicite : `install.sh --from-source`
  (ou `AIRLANG_FROM_SOURCE=1`) et `-FromSource` côté PowerShell.
- En cas d'échec du téléchargement (plateforme absente, réseau), message clair avec le lien
  vers les archives et la commande `--from-source`, puis code de sortie 1.
- README réorganisé : l'installation propre est mise en avant (le binaire `air` est autonome :
  runtime, stdlib et paquets embarqués, extraits au premier lancement ; seul un compilateur C
  est nécessaire pour compiler des programmes, pas pour installer).

## 2.7.0

Fermeture de deux points « pas encore là » du README (voir ROADMAP « Après la 1.0 »).
Aucune incompatibilité pour les programmes `.air` existants.

**Nouveau module standard `time`**
- `time.now()` (secondes epoch), `time.now_ms()` (millisecondes), `time.monotonic()`
  (horloge monotone pour mesurer des durées), `time.sleep(secondes)` / `time.sleep_ms(ms)`
  (pauses), `time.format(timestamp)` (« AAAA-MM-JJ HH:MM:SS » locale).
- Natives C portables : `clock_gettime` (POSIX) et `QueryPerformanceCounter`/`GetSystemTimeAsFileTime`
  (Windows). Doc générée : `docs/stdlib/time.md` ; test corpus `tests/programs/time.air` ;
  couvert par `make sanitize` ; embarqué dans le binaire autonome (`cargo install`).

**Ramasse-miettes hors Linux**
- Le GC conservatif (docs/memory.md) était actif uniquement sous Linux + gcc/clang, faute de
  racines globales identifiables ailleurs. Il est désormais actif aussi :
  - **macOS** (gcc/clang) : racines globales via le segment Mach-O `__DATA` (`getsegmentdata`) ;
  - **Windows/MinGW** : racines globales via les sections `.data`/`.bss` du PE (parcours de la
    table des sections du module).
- Reste inactif avec MSVC (comportement inchangé : mémoire rendue à la fin du processus).

**Interne**
- `modules.rs` : liste des modules standard étendue à `time` (messages d'aide inclus).

## 2.6.3

Correctif CI uniquement ; aucun changement de langage.

**Corrections (Release)**
- La release **v2.6.2** est sortie sans assets : l'étape de publication construisait la liste
  des archives avec `ls dist/airlang-*`, qui capturait aussi le **dossier** de packaging
  (`dist/airlang-<cible>/`) et son contenu — `gh release upload` recevait un pseudo-fichier
  `dist/…:` et échouait sur toutes les plateformes après 3 tentatives.
- La liste est désormais construite avec `find dist -maxdepth 1 -type f -name 'airlang-*'` :
  seules les archives (fichiers) sont publiées, et un manque d'archive échoue immédiatement
  avec un message clair.

## 2.6.2

Republication : la release **v2.6.1** est sortie sans aucun asset (tag pointant sur le workflow
bogué, avant la correction de la PR #25) et la **v2.6.0** sans les archives macOS (saturation des
runners arm64, corrigée par la PR #24). Cette version republie l'intégralité : Linux x86_64 +
aarch64, macOS x86_64 + aarch64, Windows x86_64. Aucun changement de langage depuis 2.6.1.

## 2.6.1

Correctif CI uniquement ; aucun changement de langage, aucune incompatibilité.

**Corrections (Release)**
- Le workflow de release 2.6.1 utilisait une expression `${{ replace(...) }}` inexistante dans
  GitHub Actions : le fichier était rejeté à la volée (runs échouant en 0 s, aucune job lancé).
  Les cibles macOS sont désormais passées en virgules, converties en espaces par le shell.
- Les jobs macOS (`darwin-x86_64`, `darwin-aarch64`) de la release 2.6.0 ont échoué sans
  s'exécuter : « The job was not acquired by Runner of type hosted » — saturation des runners
  macOS arm64 de GitHub (15 min de file d'attente, deux jobs en concurrence). La release
  v2.6.0 est donc sortie sans les archives macOS.
- Le workflow fusionne désormais les deux builds macOS en **un seul job** sur `macos-latest`
  qui cross-compile `x86_64-apple-darwin` et `aarch64-apple-darwin`, puis publie les deux
  archives : une seule acquisition de runner, deux fois moins d'exposition à la saturation.
- `timeout-minutes: 30` sur les builds et publication groupée des archives d'un même job.

## 2.6.0

Version « structure professionnelle » : le dépôt est réorganisé, le compilateur Rust est à sa
place, le code AirLang fait partie de la chaîne, et les éditeurs reconnaissent le langage.
Aucun changement de langage, aucune incompatibilité pour les programmes `.air`.

**Restructuration du dépôt**
- `compiler/` : le compilateur Rust et la CLI `air` (ancien `tools/air/`), avec un espace de
  travail Cargo à la racine.
- `legacy/python/` : le compilateur Python de référence 1.x et **toute** sa suite de tests
  (`legacy/python/tests/`, 350 tests) — le dépôt en lui-même ne porte plus de code de
  compilation Python.
- `selfhost/` : outils de la chaîne écrits en AirLang. `selfhost/airstats.air` est exécuté par
  `air` dans la CI (étape « Auto-hébergement ») : le compilateur exécute du code AirLang qui
  mesure le code AirLang embarqué dans le compilateur (stdlib + paquets via `include_str!`).
- `tests/` ne contient plus que le corpus (`.air` + `.expected`) ; Makefile, CI, installateurs
  et docs mis à jour.

**Éditeurs et GitHub**
- Extension VS Code complétée (`editors/vscode/`) : snippets (`fun`, `blueprint`, `trait`,
  `if/else`, `for`, `while`, `match`, `try/catch`, `import`), métadonnées à jour. Installée
  **automatiquement** par `install.sh` / `install.ps1` quand la commande `code` est détectée,
  et livrée dans les archives de release (`editors/`).
- `.gitattributes` : `*.air linguist-language=AirLang` — GitHub affiche **AirLang** dans la
  barre des langages ; `docs/linguist.md` documente la contribution upstream pour la couleur
  turquoise (`#40E0D0`) dans `github-linguist/linguist`.

**Interne**
- Chemins embarqués du binaire autonome mis à jour pour la nouvelle arborescence ;
  `cargo install --git https://github.com/RaJharit77/AirLang air` inchangé (membre `air`).

## 2.5.0

Version « installation cargo » + workflow de release corrigé. Aucun changement de langage,
aucune incompatibilité.

**Ajouts**
- Installation `cargo install --git https://github.com/RaJharit77/AirLang air` (tous OS,
  comme les outils de l'écosystème Rust) : le binaire `air` est désormais **autonome** —
  runtime C, stdlib et paquets intégrés sont embarqués via `include_str!` et extraits
  automatiquement dans `~/.airlang` (`%USERPROFILE%\.airlang`) au premier lancement si
  aucun dossier d'installation n'est trouvé. `AIR_HOME` reste prioritaire.
- README : nouvelles sections « Via cargo » et « Archive manuelle (sans script, façon Go) ».

**Corrections (CI/Release)**
- Workflow `release.yml` : la course entre les 5 jobs de la matrice qui créaient chacun la
  release (échec de publication, assets manquants) est éliminée — un job dédié
  `create-release` crée la release une fois (idempotent), les builds ne font que publier
  leur archive, avec 3 tentatives en cas d'erreur transitoire.
- Le job macOS Intel n'utilise plus le runner `macos-13` (bloqué en file d'attente) :
  cross-compilation `x86_64-apple-darwin` et `aarch64-apple-darwin` depuis `macos-latest`.

**Interne**
- Espace de travail Cargo à la racine (`Cargo.toml` + `Cargo.lock`, cible de build conservée
  dans `tools/air/target`) : permet l'installation via `cargo install --git` du membre `air`.

## 2.4.0

Version « installation sans clone » : AirLang s'installe en une commande, comme les langages
célèbres, sur n'importe quel OS. Aucun changement de langage, aucune incompatibilité.

**Ajouts**
- `install.sh` (Linux, macOS) et `install.ps1` (Windows) : installation en une commande
  (`curl … | sh` / `iwr … | iex`). Les scripts utilisent d'abord les binaires précompilés de
  GitHub Releases, puis retombent automatiquement sur une compilation depuis les sources dans un
  clone **temporaire** — l'utilisateur ne clone jamais le dépôt à la main. Installation dans
  `~/.airlang` (`%USERPROFILE%\.airlang`) : `bin/air` + `runtime/` + `stdlib/` + `packages/`,
  avec ajout au PATH.
- Workflow `.github/workflows/release.yml` : à chaque tag `v*`, publication de binaires
  précompilés pour Linux x86_64/arm64, macOS Intel/Apple Silicon et Windows x86_64, chacun avec
  le runtime C, la stdlib et les paquets embarqués (tar.gz, zip pour Windows).
- README : section Installation réécrite (une ligne par OS, sources pour les contributeurs).
- `air packages` fonctionne désormais hors projet (état « installé » déduit de `air_modules/`
  ou du manifeste s'il existe).

**Changements**
- Version 2.4.0.

## 2.3.0

Version « gestionnaire de paquets » : AirLang a désormais des paquets par défaut et un outil pour
les installer. Aucune incompatibilité pour les programmes existants.

**Ajouts**
- **Gestionnaire de paquets intégré à la CLI** : `air init`, `air packages`, `air add <paquet>`,
  `air remove <paquet>`, `air install`. Le manifeste `project.air` (jusqu'ici décoratif) est lu et
  écrit : la section `[packages]` enregistre nom et version de chaque dépendance.
- **Dossier `air_modules/`** : les paquets installés s'importent comme des modules standard
  (`import mathx` → `mathx.gcd(48, 18)`) ; le compilateur recherche `air_modules/` en remontant
  depuis le fichier compilé, et l'aide en cas de module inconnu suggère `air add <nom>`.
- **Quatre paquets intégrés** (`packages/`, écrits en AirLang, zéro dépendance) :
  `mathx` (statistiques, pgcd/ppcm, nombres premiers, clamp…), `stringx` (slugify, repeat, count,
  title, truncate…), `csv` (parse/encode avec échappement `""`), `json` (encodage + `decode_flat`
  pour objets plats, `Result` en cas d'entrée malformée).
- Tests : suite d'intégration du gestionnaire (`tools/air/tests/pkg.rs`, flux complet init → add →
  run → remove → install) et tests unitaires du manifeste. `cargo test` : 26 tests.

**Changements**
- `air help` documente les nouvelles commandes ; version 2.3.0.

## 2.2.0

Version « Python en moins » : le compilateur Rust est désormais **auto-vérifié** — construire,
tester et contrôler AirLang ne demande plus Python. Aucun changement de langage, aucune
incompatibilité.

**Ajouts**
- Le compilateur est exposé comme **bibliothèque Rust** (`tools/air/src/lib.rs`) : le pipeline
  complet est utilisable et testable sans la CLI ni Python.
- Nouvelle suite de **tests d'intégration Rust** (`tools/air/tests/corpus.rs`), portage de
  `test_e2e.py`, `test_syntax_corpus.py` et `test_spec.py` :
  corpus `tests/programs/` et `tests/syntax/` contre leurs `.expected` (normalement et sous
  `AIR_GC_STRESS=1`), programmes d'erreurs d'exécution (messages et code de sortie), les 9 exemples
  exécutables de `docs/spec.md` (la documentation ne peut pas mentir), et compilation C stricte
  (`-Wall -Wextra -Werror`). `cargo test` : 20 tests.

**Changements**
- `make sanitize` génère le C avec le compilateur Rust (`air emit-c`) au lieu de Python.
- La CI est réorganisée : le job principal fait tout en Rust (+ Ruby pour airdoc) ; les tests
  Python passent dans un job séparé « compilateur de référence (1.x), facultatif ».
- Correction : le fichier C temporaire de `air build` utilise un compteur unique (collision
  possible entre compilations parallèles lancées dans la même milliseconde).

**Python** reste uniquement comme référence 1.x (`compiler/`, `python3 -m compiler ...`) ; il n'est
plus nécessaire à aucune étape de développement ni de CI.

## 2.1.0

Version de la documentation : aucun changement de langage, aucune incompatibilité.

**Ajouts**
- `docs/guide/` : guide du langage en 10 chapitres, pas à pas (démarrer, types, conditions et
  boucles, fonctions, collections, optionnels, erreurs, blueprints et traits, modules, tests et
  outils). Chaque exemple exécutable du guide a été vérifié par le compilateur (`air run`).
- Le README pointe vers le guide comme point d'entrée pour les nouveaux utilisateurs.

## 2.0.0

Version de la réécriture : **le compilateur est maintenant écrit en Rust** (`tools/air/src/airc/`).
Aucun changement de langage, aucune incompatibilité pour les programmes valides de la 1.x.

**Ajouts**
- `air emit-c fichier.air` : affiche le C généré sans compiler.
- `air test dossier` : lance les tests intégrés d'un dossier (portage de `testrunner.py`).
- `air version` : affiche la version de la CLI.

**Changements**
- `air` (run, check, build, fmt) n'utilise plus Python : toute la chaîne lexer → parser →
  vérificateur de types → génération de C est en Rust, avec le même pipeline C (runtime + stdlib).
- Le compilateur Python (`compiler/`) reste dans le dépôt comme référence de la 1.x ;
  il produit les mêmes résultats sur les programmes et la suite de tests.

**Garanties conservées** : mêmes messages d'erreur (ligne, colonne, extrait, aide), même sémantique
d'exécution, même gel de la syntaxe 1.x (`docs/syntax-freeze.md`).

**Tests** : les exemples et les corpus `tests/programs/` et `tests/syntax/` donnent des sorties
identiques entre le compilateur Rust et le compilateur Python.

## 1.0.1

Version de correction : aucun changement de langage, aucune incompatibilité pour les programmes valides.

**Corrections**
- Appeler une méthode sur le résultat d'une instruction sans valeur (typiquement une ligne qui commence par
  `.delete(...)` juste après un `print(...)`) faisait planter le compilateur (exception Python) : erreur claire.
- Appeler une méthode sur un `Int`, `Float`, `Bool` ou une fonction (`x.trim()` avec `x = 1.5`) passait la
  vérification puis faisait planter la génération de code : erreur claire.

**Tests** : le fuzzing couvre maintenant toute la chaîne jusqu'au C (`test_mutations_never_crash_code_generation`).

## 1.0.0

**AirLang 1.0 : la syntaxe est gelée.** Voir `docs/syntax-freeze.md` pour l'engagement de compatibilité 1.x.

**Ajouts**
- `tests/test_fuzz.py` : fuzzing déterministe du front end (mutations des programmes de `tests/syntax/`).
- `editors/vscode/` : extension de coloration syntaxique pour `.air` (testée contre les mots réservés du lexer).
- Politique de compatibilité 1.x dans `docs/syntax-freeze.md`.

**Corrections**
- Un blueprint déclaré dans un bloc faisait planter le vérificateur de types (exception Python) : erreur claire.
- Un champ dont la valeur par défaut crée son propre blueprint bouclait à l'infini : erreur claire.
- Les messages d'erreur ne promettent plus de versions futures (« prévu en v0.5 »).

**Incompatibilités** : aucune pour les programmes valides.

**Limites connues** : voir `docs/spec.md`, section 12.

## 0.9.0

**Ajouts**
- `docs/spec.md` réécrite : référence fidèle à la v0.9, exemples complets. L'ancienne spec (v0.1) et ses deux
  copies sont dans `docs/archive/` (`spec_model.md` et `spec_v_1_0.md` ont été déplacés).
- `tests/test_spec.py` : les exemples de `docs/spec.md` et du README sont vérifiés ou exécutés.
- `tests/syntax/` : corpus de non-régression de la syntaxe (8 programmes + modules), exécuté aussi en mode
  GC stress, formaté par `make fmt-check`, passé à ASan/UBSan par `make sanitize`.
- `docs/syntax-freeze.md` : décisions sur les points provisoires.

**Incompatibilités** : aucune dans le langage.

## 0.8.0

**Ajouts**
- **Fonctions imbriquées** : `fun` dans une fonction ou une méthode, récursives, plusieurs niveaux, utilisables comme
  valeurs (`xs.map(helper)`). Elles ne capturent pas les variables de la fonction englobante : erreur claire qui
  nomme la variable et propose un paramètre ou une fonction anonyme.
- **Traits optionnels** : `Named?` pour paramètres, retours, variables, champs, listes ; `== null`, promotion après test.
- **`air repl`** : console interactive (définitions persistantes, expressions affichées, variables Int/Float/Bool/
  String/List de nombres conservées, blocs multi-lignes, erreurs relatives à la saisie, `:help :defs :vars :reset :quit`).
- `docs/syntax-freeze.md` : ce qui est figé, provisoire ou absent pour la 1.0.

**Corrections**
- Un module dont une fonction contient une variable locale créée par `x = ...` du même nom qu'une fonction du module
  (`min = 5`) renommait par erreur cette variable ; les assignations comptent maintenant comme variables locales.

**Changements incompatibles**
- Aucun. (Une fonction déclarée dans une fonction, auparavant refusée, est maintenant acceptée.)

**Limites connues**
- REPL : ~1 s par entrée (compilation C) ; les variables d'autres types (objets, maps, listes de String) ne durent
  qu'une entrée ; pas d'historique de touches ; `input` n'est pas adapté.
- Fonctions imbriquées sans capture ; blueprint déclaré dans une fonction : toujours refusé ; pas de modules à points.
- GC actif seulement sous Linux avec gcc/clang.

## 0.7.0

**Ajouts**
- **Mémoire récupérée automatiquement** : ramasse-miettes conservatif (marquage + balayage) dans le runtime.
  Libère aussi les cycles, ne change pas le code généré. Réglages : `AIR_GC=0`, `AIR_GC_STATS=1`,
  `AIR_GC_STRESS=N`, `AIR_GC_THRESHOLD`. Détails et limites : `docs/memory.md`.
- **Traits comme types de valeur** : `fun show(n: Named)`, `x: Named = Puppy.new()`, `List[Named]`, retours de
  type trait, trait exporté d'un module (`shapes.Named`). Dispatch dynamique (les redéfinitions des sous-classes
  sont respectées).
- `tests/programs/traits.air` ; `AIR_GC_STRESS=1 make sanitize`.

**Changement de plan (assumé)**
- Le comptage de références annoncé pour la v0.7 est remplacé par un ramasse-miettes : même résultat pour
  l'utilisateur (la mémoire est rendue), sans réécrire le générateur de code, et les cycles sont libérés.

**Changements incompatibles**
- Aucun changement de syntaxe. `air_free` est un no-op dans le runtime (le GC s'en charge).

**Limites connues**
- GC actif seulement sous Linux avec gcc/clang ; ailleurs le comportement est celui de la v0.6.
- Collecte non incrémentale (pause proportionnelle au tas vivant).
- Traits optionnels (`Named?`) : erreur claire ; pas de fonctions imbriquées ; pas de REPL ; modules à points absents.

## 0.6.0

**Ajouts**
- `assert(cond[, "msg"])`, `assert_eq(a, b)` (Int, Float, Bool, String) et `exit(code)`. Les assertions échouent avec une
  erreur rattrapable qui indique la ligne et, pour `assert_eq`, les deux valeurs.
- `air test <fichier|dossier>` : exécute les fonctions `test_*`, affiche ✔/✘ par test, code de sortie 1 en cas d'échec.
  `examples/tests/test_math.air` en est l'exemple.
- **Blueprints et traits exportables** depuis un module : `geo.Shape`, `geo.Shape.new(...)`, `extends geo.Shape`,
  héritage entre fichiers, mêmes contrôles `export` que pour les fonctions.
- Les messages d'erreur n'affichent plus les préfixes internes des modules (`Square`, pas `shapes_1__Square`).
- Littéraux de liste mixtes : `xs: List[Forme] = [carré, cercle]` et `[carré, cercle]` (ancêtre commun inféré).
- `docs/memory.md` : état et plan détaillé du comptage de références (v0.7).

**Corrections**
- Une fonction qui se termine par `fail(...)` ou `exit(...)` n'exige plus de `return` final (fausse erreur « chemin sans return »).

**Changements incompatibles**
- Les noms `assert`, `assert_eq` et `exit` sont désormais réservés comme fonctions intégrées.
- `[a, b]` avec deux sous-classes différentes est maintenant accepté (auparavant : erreur) ; une liste annotée
  vérifie chaque élément contre le type annoncé.

**Limites connues**
- La mémoire n'est toujours pas libérée (v0.7, voir `docs/memory.md`).
- Un trait ne peut pas encore servir de type de paramètre ou de variable (`fun f(x: Named)`) : erreur claire du compilateur.
- Les modules à points (`import net.http`) ne sont pas supportés ; pas de REPL.
- Les erreurs de types dans un module importé sont signalées avec le bon fichier, mais un module qui échoue à la
  génération de code (cas rares) peut citer la ligne du fichier principal.

## 0.5.0

**Ajouts**
- **Imports de fichiers** : `import "./utils/formatter"` et `import "./x" as y`, chemins relatifs au fichier importateur.
  Seules les déclarations `export` sont visibles (`n'est pas exporté par …` sinon) ; imports imbriqués et partagés
  (chargés une seule fois) ; détection des cycles (`a.air -> b.air -> a.air`).
- Chaque module est vérifié seul : une erreur de type dans `bad.air` est affichée avec le fichier et la ligne de `bad.air`.
- Modules standard `string` (`repeat pad_left pad_right reverse capitalize count is_empty`) et `list`
  (`range sum sum_float max_int min_int average`), écrits en AirLang.
- Un nom local (paramètre, variable, boucle, `catch`, motif) n'est jamais confondu avec un nom du module.
- `examples/modules/` : exemple multi-fichiers.

**Changements incompatibles**
- `stdlib/string.air` et `stdlib/list.air` sont réécrits (anciens `@native` pour un runtime de listes abandonné) ;
  les méthodes `s.split()`, `xs.map()`… restent des méthodes intégrées, sans import.
- `import x` avec `x` inconnu est une erreur (la liste des modules disponibles est donnée).

**Limites connues**
- Un module ne contient que des fonctions, constantes et imports ; blueprints/traits exportés : v0.6.
- La mémoire n'est toujours pas libérée : le comptage de références est repoussé à la v0.6 (changement trop profond pour un palier de modules).
- `import net.http` (modules à points) n'est pas supporté.

## 0.4.0

**Ajouts**
- Fonctions anonymes `fun(x) => …` et **fermetures** (capture par valeur), fonctions comme valeurs (`Fun[Int, Int]`),
  `f(1)(2)`, et méthodes de liste `map filter reduce each any all`.
- `Result[T]` avec `Ok(v)` / `Err(msg)`, opérateur `?` (propagation), `.is_ok() .is_err() .unwrap() .unwrap_or(d) .message`.
- `match` en instruction (bras à plusieurs instructions) et en expression, motifs `Ok(v)` / `Err(m)` / littéraux / `_`,
  vérification d'exhaustivité.
- `try` / `catch e` / `fail("msg")` : les erreurs d'exécution (division par zéro, index hors limites, `unwrap`, `io.read`…) sont rattrapables.
- Types optionnels `Int?` `Float?` `Bool?` `String?` + **promotion** après un test (`if x == null … return end`,
  `x != null and x > 3`).
- `String` : `slice(a, b)`, `to_int()`, `to_float()` (retournent `Int?` / `Float?`), comparaisons `< > <= >=`, `for ch in texte` (Unicode).
- Modules `import io` et `import math` (+ `math.PI`, `math.E`) ; `@native("symbole_c")` comme corps de fonction.
- `examples/calculator.air` et `examples/todo.air` compilent et s'exécutent ; `tests/programs/v04.air` passe sous ASan/UBSan.
- Messages d'erreur : indices pour optionnels non testés, lambdas sans type déductible, `catch` hors `Error`, module/fonction inconnus.

**Corrections**
- `print(1.0)` affichait `1` ; les flottants s'affichent en aller-retour exact (`1.0`, `0.1`, `180.0`).
- `io.read` échoue proprement (rattrapable) au lieu de renvoyer l'ancien `AirResult` incompatible.

**Changements incompatibles**
- `io.read` retourne `String` (et échoue si illisible) ; `io.write` / `io.append` retournent `Bool`.
- Les flottants s'affichent avec `.0` (`2.0 -1.0` dans `loops.expected`).
- `examples/calculator.air` migré : `"texte" + valeur` → interpolation `"texte {valeur}"`.

**Limites connues**
- Seuls `io` et `math` sont importables ; imports de fichiers et modules `string`/`list` : v0.5.
- `@native` seulement comme unique corps d'une fonction ; pas de fonctions imbriquées.
- Les fermetures capturent par valeur (une variable modifiée après la création n'est pas vue).
- La mémoire n'est toujours pas libérée (comptage de références prévu en v0.5) ; clés de map : `String` uniquement.

## 0.3.0

**Ajouts**
- Listes `List[T]` et maps `Map[String, V]` typées, stockées par valeur : littéraux, `xs[i]`, `xs[i] = v`, `m["k"] += 1`,
  `for x in xs`, `for i, x in xs`, `for k in map` ; méthodes `append length pop first last contains index_of remove_at clear reverse sort join`
  (liste) et `length has get_or keys values delete clear` (map) ; `String.split` ; `len(...)`, `print(...)` sur listes et maps.
- Héritage `extends` avec **appels virtuels** (table virtuelle par blueprint) : une méthode redéfinie est appelée même via une variable typée avec le parent.
- `break` / `continue` ; `if cond then … end` sur une ligne (le `then` est optionnel en multi-ligne).
- **Ordre d'évaluation garanti de gauche à droite** (`print(xs.pop(), xs)`), indépendant du compilateur C.
- `air` (Rust) : CLI unique + `air fmt` basé sur les tokens, qui ne change jamais les tokens et est idempotent.
- `tools/airdoc.rb` (Ruby) : référence de la stdlib générée depuis les commentaires `##`.
- Makefile, CI GitHub Actions (Python, Rust, Ruby, formatage, doc à jour, ASan + UBSan).

**Corrections**
- Boucle infinie du parseur sur un `trait` contenant une méthode sans corps (présente depuis la v0.1).
- Colonne d'erreur du lexer décalée de 1.
- `air_stdlib.c` utilisait encore l'ancienne représentation des listes et ne compilait plus avec le nouveau runtime.

**Changements incompatibles**
- Dans un `trait`, une signature `fun nom(...)` n'a ni corps ni `end` (comme dans la spec §3.3).
- `"texte" + entier` est une erreur : utilisez l'interpolation `"texte {x}"` (migré dans `examples/todo.air`).
- `@` est maintenant reconnu par le lexer ; le parseur répond « décorateurs pas encore supportés (v0.5) ».
- `airfmt` (script Python à regex) est obsolète : utilisez `air fmt`.

**Limites connues**
- La mémoire n'est jamais libérée (comptage de références prévu).
- Les clés de map sont uniquement des `String`.
- `Int / Int` est une division entière.
