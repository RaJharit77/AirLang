<div align="center">
  <img src="public/airlang-logo.svg" alt="Logo AirLang" width="192" height="192" />
  <h1 style="font-size: 3rem; margin-top: 1rem;">AirLang</h1>
</div>

> Simple comme respirer. Léger comme l'air.

AirLang est un langage lisible, à typage progressif, qui se compile en C puis en binaire natif.
Fichiers sources : `.air` (la convention ; `.arl`, `.ar` et `.a` sont reconnus partout — CLI, imports, coloration VS Code, GitHub). État actuel : **2.12.0 (stable)**.

## Installation

Installation **propre** en une commande : uniquement le binaire précompilé publié à chaque
version — **aucun clone git, aucun compilateur Rust, aucune dépendance de build**. Le binaire
`air` est autonome (runtime C, stdlib et paquets embarqués, extraits dans `~/.airlang` au
premier lancement) ; `wind` est fourni à côté pour gérer les versions. Seule exigence pour **compiler vos programmes** : gcc ou clang
(Windows : MinGW-w64) — l'installation elle-même n'en a pas besoin.

### Via wind (recommandé, tous OS)

`wind` installe et met à jour AirLang depuis les archives de release, avec la même logique de versionnement que Cargo. Rust est nécessaire uniquement pour installer `wind` lui-même ; l’installation du SDK ne demande ni Rust ni Git.

```bash
cargo install --git https://github.com/RaJharit77/AirLang wind
wind install
```

Pour rester sur une version précise ou mettre à jour explicitement :

```bash
wind install v2.12.0
wind update
wind doctor
```

`wind` utilise `curl` ou `wget` sous Linux/macOS, et PowerShell sous Windows, ainsi que `tar` ou l’archiveur natif du système. L’installation se fait dans `~/.airlang` (`%USERPROFILE%\.airlang` sous Windows), ou dans le dossier défini par `AIRLANG_HOME`.

### Linux et macOS

```bash
curl -fsSL https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.sh | sh
```

### Windows (PowerShell)

```powershell
iwr https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.ps1 | iex
```

Le script installe `air`, `wind` et leur bibliothèque dans `~/.airlang` (Windows : `%USERPROFILE%\.airlang`),
puis ajoute le binaire au PATH. Plateformes couvertes par les binaires précompilés : Linux
x86_64/arm64, macOS Intel/Apple Silicon, Windows x86_64
([GitHub Releases](https://github.com/RaJharit77/AirLang/releases)).
Si l'interface en ligne de commande `code` (VS Code) est détectée, l'extension AirLang
(coloration syntaxique, snippets) est installée automatiquement — voir [Extension VS Code](#extension-vs-code).

### Via cargo (binaire `air`, tous OS, façon Rust)

Si Rust est installé (via [rustup](https://rustup.rs)), une commande suffit :

```bash
cargo install --git https://github.com/RaJharit77/AirLang air
```

Il est installé dans `~/.cargo/bin`, déjà présent dans le PATH.

### Archive manuelle (sans script, façon Go)

Téléchargez l'archive de votre plateforme depuis
[la dernière version](https://github.com/RaJharit77/AirLang/releases/latest)
(`airlang-<os>-<arch>.tar.gz` ou `.zip`), décompressez-la où vous voulez, puis :

```bash
export PATH="$PWD/airlang-linux-x86_64/bin:$PATH"
```

Le dossier contient `air`, `wind` ainsi que `runtime/`, `stdlib/` et `packages/` ; gardez-les ensemble
(ou laissez `air` extraire ce qu'il faut dans `~/.airlang` automatiquement).

### Compiler depuis les sources (contributeurs, sur demande)

Les installateurs ne touchent jamais à git ni à Rust par défaut. Pour compiler depuis les
sources explicitement :

```bash
curl -fsSL https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.sh | sh -s -- --from-source
```

```powershell
& ([scriptblock]::Create((iwr https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.ps1))) -FromSource
```

Ou directement :

```bash
git clone https://github.com/RaJharit77/AirLang.git && cd AirLang
cd compiler && cargo build --release --workspace && cd ..
export PATH="$PWD/compiler/target/release:$PATH"
```

À partir de la 2.0.0, le compilateur est **écrit en Rust** (`compiler/src/airc/`) : `air` n'a plus besoin de Python.

## Utilisation

```bash
air run examples/hello.air        # compile et exécute
air check examples/hello.air      # analyse sans compiler
air build examples/hello.air      # produit un binaire
air emit-c examples/hello.air     # affiche le C généré
air test examples/tests           # lance les tests intégrés d'un dossier
air fmt examples                  # formate (aligne les champs de blueprint)
air fmt --check examples          # vérifie le format (utile en CI)
air lint examples                 # nommage et affichage officiel (output)
```

Sans Rust : `cd legacy/python && python3 -m compiler run|check|build fichier.air` — le compilateur
Python est conservé dans `legacy/python/` comme référence historique 1.x (il n'est plus nécessaire
à aucune étape).

## Extension VS Code

L'extension officielle vit dans [`editors/vscode/`](editors/vscode/) : coloration syntaxique des
`.air` (mots-clés, types, interpolations `{x}`), snippets et appariement des blocs `fun … end`.
Elle est installée automatiquement par `install.sh` / `install.ps1` quand VS Code est présent ;
sinon, manuellement :

```bash
code --install-extension editors/vscode
```

Sur GitHub, les fichiers `.air` sont reconnus comme langage **AirLang** (`.gitattributes`) ; la
couleur du langage dans la barre GitHub se fixe en amont — voir [docs/linguist.md](docs/linguist.md).

## Auto-hébergement

Une partie de la chaîne elle-même est écrite en AirLang : la stdlib et les paquets sont du code
AirLang **embarqué dans le binaire du compilateur** (extraits dans `~/.airlang` au premier
lancement), et l'outil `selfhost/airstats.air` est exécuté par `air` dans la CI pour vérifier que
le compilateur tourne sur son propre code.

## Gestion des paquets

Un projet AirLang est décrit par `project.air` ; les paquets installés vivent dans `air_modules/`
et s'importent comme des modules (`import mathx` → `mathx.gcd(48, 18)`).

```bash
air init mon_projet      # crée project.air + main.air
air packages             # liste les paquets intégrés (installé ?)
air add mathx            # installe dans air_modules/ et enregistre la version
air remove mathx         # désinstalle
air install              # (ré)installe tous les paquets de project.air
```

Les mêmes opérations sont disponibles avec `wind`. Lorsque `air` est disponible, `wind` exécute le cœur de gestion des paquets écrit en AirLang (`wind/core.air`) ; sinon, il utilise son implémentation Rust native de repli. Les sources `csv`, `json`, `mathx` et `stringx` sont embarquées dans le binaire depuis `wind/air/` :

```bash
wind packages
wind add mathx
wind remove mathx
wind install-deps
```

Paquets intégrés en 2.3 (écrits en AirLang, sans dépendance externe) :

| Paquet | Contenu |
|---|---|
| `mathx` | moyennes/median/variance/écart-type, `gcd`/`lcm`, nombres premiers, `clamp`, `pow_int`, `sqrt_of` |
| `stringx` | `repeat`, `reverse`, `count`, `title`, `pad_center`, `truncate`, `slugify`, `trim_left/right` |
| `csv` | lecture/écriture de CSV (`parse` → `List[Map[String, String]]`, échappement `""`) |
| `json` | encodage JSON (`from_map`, `from_str_list`…) et lecture d'objets plats (`decode_flat`) |

## Un exemple

```air
blueprint Person
    name: String

    fun describe()
        output "Je m'appelle {name}"
    end
end

blueprint Student extends Person
    grades: List[Int]

    fun describe()
        output "{name} a {len(grades)} notes"
    end
end

fun main()
    people: List[Person] = [Person.new(name: "Ana"), Student.new(name: "Ben", grades: [12, 15])]
    for p in people
        p.describe()
    end
end
main()
```

AirLang ne convertit jamais implicitement : `"n=" + 1` est une erreur, utilisez `"n={x}"`.

## Ce qui fonctionne en 2.0

Variables, fonctions, `if` / `unless` / `while` / `for`, `break` / `continue`, `if … then … end` sur une ligne,
**instruction d'affichage `output` sans parenthèses** (`output "Bonjour, {nom} !"`, multi-valeurs, parenthèses optionnelles) et **diagnostics intégrés** `debug(...)` / `info(...)` / `warn(...)` (`[debug]`, `[info]`, `[warn]`) ;
`echo(...)` et `print(...)` restent acceptés, `write(...)` sans saut de ligne),
chaînes interpolées, **listes et maps typées** (littéraux, indices, méthodes, parcours),
blueprints avec **héritage et redéfinition de méthodes**, erreurs claires (ligne, colonne, extrait, aide),
**fonctions anonymes et fermetures** (`fun(x) => x * 2`, `map`/`filter`/`reduce`/`each`/`any`/`all`),
**`Result[T]`** avec `Ok` / `Err` / `?`, **`match`** (instruction et expression) à motifs,
**`try` / `catch` / `fail`**, **optionnels** `Float?` / `Int?` / `String?` avec promotion après `if x == null … return end`,
modules standard `io` `math` `string` `list` `time`, sockets TCP `net`, client HTTP/1.0 `http` et threads `concurrency` pour `Fun[Int, Int]`, **imports de fichiers** (`import "./utils"`, `export` de fonctions, constantes, blueprints et traits), tests intégrés (`assert`, `assert_eq`, `air test`), **traits comme types** (`fun f(x: Named)`, `Named?`, `List[Named]`), **fonctions imbriquées**, console **`air repl`**, **mémoire récupérée automatiquement** (ramasse-miettes, `docs/memory.md`), `for ch in texte`, `"42".to_int()`, `"3.5".to_float()`, `texte.slice(a, b)`.

Référence complète et vérifiée par les tests : [docs/spec.md](docs/spec.md) ; ce qui est figé pour la 1.0 : [docs/syntax-freeze.md](docs/syntax-freeze.md).

## Ce qui n'est pas encore là (voir [ROADMAP.md](ROADMAP.md))

- Capture dans les fonctions imbriquées ; blueprints déclarés dans une fonction (priorité 1 « après la 1.0 »).
  Un module utilisateur ne peut contenir que des fonctions, constantes et imports ;
  `@native("symbole_c")` n'est utilisable que comme unique corps d'une fonction.
- Types génériques définis par l'utilisateur ; clés de `Map` non `String` ; REPL par compilation
  incrémentale ; expressions régulières dans la bibliothèque standard.
- HTTPS/TLS, client HTTP complet (redirections, chunked transfer encoding) et concurrence générale
  (async/await, annulation, fonctions génériques) : les bases TCP/HTTP/1.0 et `Fun[Int, Int]` sont testées.
- Le compilateur principal reste écrit en Rust ; la stdlib et les outils sont auto-hébergés, mais
  le compilateur lui-même n'est pas encore compilé par une version d'AirLang.
- Le ramasse-miettes est actif sous **Linux, macOS et Windows (MinGW)** ; il reste inactif avec MSVC
  (la mémoire n'est alors rendue qu'à la fin du programme). Les tests de stress sont exécutés sur le
  corpus Rust et doivent être répétées sur chaque plateforme de release.
- `Int / Int` est une division entière (comme en C) ; `float(x) / y` pour une division décimale.

## Outils

| Outil | Langage | Rôle |
|---|---|---|
| compilateur (`compiler/src/airc/`) | Rust | lexer → parser → vérificateur de types → génération de C |
| gestionnaire (`wind/`) | Rust + AirLang | installation du SDK en Rust, cœur de paquets en AirLang et repli Rust natif |
| référence Python (`legacy/python/compiler/`) | Python | référence historique (1.x), mêmes garanties d'erreurs |
| runtime (`runtime/`) | C | chaînes, listes, maps, GC, sockets TCP et HTTP/1.0 |
| `airdoc` (`tools/airdoc.rb`) | Ruby | génère `docs/stdlib/*.md` depuis les commentaires `##` |

`make help` liste les raccourcis (`make test`, `make docs`, `make fmt`, `make sanitize`, `make bench`).

## Dépendances

Les dépendances Rust, C, sockets et les limites TLS/concurrence sont listées dans [docs/dependencies.md](docs/dependencies.md).

## Stabilité et versions

Les releases stables n’ont pas de date d’expiration et n’imposent pas de mise à jour au 15 janvier 2027. Utilisez `wind install vX.Y.Z` pour figer une version ou `wind update` pour choisir explicitement la release suivante. Les règles de cycle de vie et la matrice des plateformes sont détaillées dans [docs/stability.md](docs/stability.md).

## Documentation

- [Guide du langage, pas à pas](docs/guide/README.md) — pour découvrir AirLang chapitre par chapitre
- [Spécification](docs/spec.md) · [Référence de la stdlib](docs/stdlib/)
- [Ce qui différencie AirLang](docs/differentiation.md) · [Propositions d'évolution](docs/propositions.md)
- [Audit et feuille de route](ROADMAP.md) · [Stabilité et cycle de vie](docs/stability.md) · [Journal des changements](CHANGELOG.md)
- [Mise à jour automatique du site](docs/website-sync.md)
- [Code de conduite](CODE_OF_CONDUCT.md) · [Politique de sécurité](SECURITY.md)

## Structure du dépôt

```
compiler/          compilateur Rust + CLI `air` (run, build, check, emit-c, test, fmt, version, add)
wind/              gestionnaire `wind`, cœur AirLang et sources AirLang vendored dans wind/air/
benchmarks/        benchmark reproductible et mesures de performance
legacy/python/     compilateur Python de référence (1.x) et sa suite de tests ; airc.py est son point d'entrée
runtime/           runtime C lié à chaque binaire (chaînes, listes, maps, GC, erreurs)
stdlib/            modules standard en AirLang (io, math, string, list, time, net, http, concurrency) via @native
packages/          paquets intégrés en AirLang (csv, json, mathx, stringx)
selfhost/          outils de la chaîne écrits en AirLang (exécutés par la CI)
docs/              spec, guide (docs/guide/), doc stdlib (docs/stdlib/), propositions, différenciation
docs/archive/      documents et outils historiques (anciennes specs, audit 1.0, formateur airfmt)
examples/          programmes d'exemple et tests intégrés (examples/tests/)
tests/             corpus de non-régression (syntax/, programs/)
editors/vscode     extension VS Code (coloration, snippets)
tools/airdoc.rb    générateur de doc stdlib (Ruby) ; make docs / make docs-check
```

