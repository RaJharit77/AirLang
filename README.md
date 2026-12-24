<div align="center">
  <img src="public/airlang-logo.svg" alt="Logo AirLang" width="192" height="192" />
  <h1 style="font-size: 3rem; margin-top: 1rem;">AirLang</h1>
</div>

> Simple comme respirer. Léger comme l'air.

AirLang est un langage lisible, à typage progressif, qui se compile en C puis en binaire natif.
Fichiers sources : `.air`. État actuel : **2.5.0 (stable)**.

## Installation

Quatre façons d'installer AirLang, aucune ne demande de cloner le dépôt à la main.
Compiler vos programmes nécessite gcc ou clang (sur Windows : MinGW-w64).

### Via cargo (tous OS, façon Rust)

Si Rust est installé (via [rustup](https://rustup.rs)), une commande suffit :

```bash
cargo install --git https://github.com/RaJharit77/AirLang air
```

Le binaire est **autonome** : le runtime C, la bibliothèque standard et les paquets intégrés
sont embarqués dedans et extraits automatiquement dans `~/.airlang` au premier lancement.
Il est installé dans `~/.cargo/bin`, déjà présent dans le PATH.

### Linux et macOS

```bash
curl -fsSL https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.sh | sh
```

### Windows (PowerShell)

```powershell
iwr https://raw.githubusercontent.com/RaJharit77/AirLang/main/install.ps1 | iex
```

Le script installe `air` et sa bibliothèque (runtime C, stdlib, paquets) dans `~/.airlang`
(Windows : `%USERPROFILE%\.airlang`), puis ajoute le binaire au PATH. Il utilise d'abord les
binaires précompilés publiés à chaque version sur
[GitHub Releases](https://github.com/RaJharit77/AirLang/releases) — Linux x86_64/arm64,
macOS Intel/Apple Silicon, Windows x86_64 — et, à défaut, compile automatiquement depuis les
sources dans un clone temporaire (git et Rust requis, rien à cloner à la main).

### Archive manuelle (sans script, façon Go)

Téléchargez l'archive de votre plateforme depuis
[la dernière version](https://github.com/RaJharit77/AirLang/releases/latest)
(`airlang-<os>-<arch>.tar.gz` ou `.zip`), décompressez-la où vous voulez, puis :

```bash
export PATH="$PWD/airlang-linux-x86_64/bin:$PATH"
```

Le dossier contient `air` ainsi que `runtime/`, `stdlib/` et `packages/` ; gardez-les ensemble
(ou laissez `air` extraire ce qu'il faut dans `~/.airlang` automatiquement).

### Depuis les sources (contributeurs)

```bash
git clone https://github.com/RaJharit77/AirLang.git && cd AirLang
cd tools/air && cargo build --release && cd ../..
export PATH="$PWD/tools/air/target/release:$PATH"
```

À partir de la 2.0.0, le compilateur est **écrit en Rust** (`tools/air/src/airc/`) : `air` n'a plus besoin de Python.

## Utilisation

```bash
air run examples/hello.air        # compile et exécute
air check examples/hello.air      # analyse sans compiler
air build examples/hello.air      # produit un binaire
air emit-c examples/hello.air     # affiche le C généré
air test examples/tests           # lance les tests intégrés d'un dossier
air fmt examples                  # formate (aligne les champs de blueprint)
air fmt --check examples          # vérifie le format (utile en CI)
```

Sans Rust : `python3 -m compiler run|check|build fichier.air` — le compilateur Python est conservé
dans `compiler/` comme référence historique (il n'est plus nécessaire à aucune étape).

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
        print("Je m'appelle {name}")
    end
end

blueprint Student extends Person
    grades: List[Int]

    fun describe()
        print("{name} a {len(grades)} notes")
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
chaînes interpolées, **listes et maps typées** (littéraux, indices, méthodes, parcours),
blueprints avec **héritage et redéfinition de méthodes**, erreurs claires (ligne, colonne, extrait, aide),
**fonctions anonymes et fermetures** (`fun(x) => x * 2`, `map`/`filter`/`reduce`/`each`/`any`/`all`),
**`Result[T]`** avec `Ok` / `Err` / `?`, **`match`** (instruction et expression) à motifs,
**`try` / `catch` / `fail`**, **optionnels** `Float?` / `Int?` / `String?` avec promotion après `if x == null … return end`,
modules standard `io` `math` `string` `list`, **imports de fichiers** (`import "./utils"`, `export` de fonctions, constantes, blueprints et traits), tests intégrés (`assert`, `assert_eq`, `air test`), **traits comme types** (`fun f(x: Named)`, `Named?`, `List[Named]`), **fonctions imbriquées**, console **`air repl`**, **mémoire récupérée automatiquement** (ramasse-miettes, `docs/memory.md`), `for ch in texte`, `"42".to_int()`, `"3.5".to_float()`, `texte.slice(a, b)`.

Référence complète et vérifiée par les tests : [docs/spec.md](docs/spec.md) ; ce qui est figé pour la 1.0 : [docs/syntax-freeze.md](docs/syntax-freeze.md).

## Ce qui n'est pas encore là (voir [ROADMAP.md](ROADMAP.md))

- v0.9 : relecture de la spec, corpus de non-régression de syntaxe, blueprints déclarés dans une fonction ; puis 1.0 (voir `docs/syntax-freeze.md`).
  Un module utilisateur ne peut contenir que des fonctions, constantes et imports ;
  `@native("symbole_c")` n'est utilisable que comme unique corps d'une fonction.
- Le ramasse-miettes n'est actif que sous Linux avec gcc/clang ; ailleurs la mémoire n'est rendue qu'à la fin du programme.
- `Int / Int` est une division entière (comme en C) ; `float(x) / y` pour une division décimale.

## Outils

| Outil | Langage | Rôle |
|---|---|---|
| compilateur (`tools/air/src/airc/`) | Rust | lexer → parser → vérificateur de types → génération de C |
| compilateur (`compiler/`) | Python | référence historique (1.x), mêmes garanties d'erreurs |
| runtime (`runtime/`) | C | chaînes, listes, maps, erreurs d'exécution |
| `airdoc` (`tools/airdoc.rb`) | Ruby | génère `docs/stdlib/*.md` depuis les commentaires `##` |

`make help` liste les raccourcis (`make test`, `make docs`, `make fmt`, `make sanitize`).

## Documentation

- [Guide du langage, pas à pas](docs/guide/README.md) — pour découvrir AirLang chapitre par chapitre
- [Spécification](docs/spec.md) · [Référence de la stdlib](docs/stdlib/)
- [Ce qui différencie AirLang](docs/differentiation.md) · [Propositions d'évolution](docs/propositions.md)
- [Audit et feuille de route](ROADMAP.md) · [Journal des changements](CHANGELOG.md)
- [Code de conduite](CODE_OF_CONDUCT.md) · [Politique de sécurité](SECURITY.md)

## Structure du dépôt

```
tools/air/         compilateur Rust + CLI `air` (run, build, check, emit-c, test, fmt, version)
compiler/          compilateur Python de référence (1.x) ; airc.py à la racine est son point d'entrée
runtime/           runtime C lié à chaque binaire (chaînes, listes, maps, GC, erreurs)
stdlib/            modules standard en AirLang (io, math, string, list) via @native
docs/              spec, guide (docs/guide/), doc stdlib (docs/stdlib/), propositions, différenciation
docs/archive/      documents et outils historiques (anciennes specs, audit 1.0, formateur airfmt)
examples/          programmes d'exemple et tests intégrés (examples/tests/)
tests/             corpus de non-régression (syntax/, programs/) et suites Python (test_*.py)
editors/vscode     extension VS Code (coloration syntaxique)
tools/airdoc.rb    générateur de doc stdlib (Ruby) ; make docs / make docs-check
```

