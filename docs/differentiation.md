# Ce qui différencie AirLang des autres langages

> *Simple comme respirer. Léger comme l'air.*

Ce document répond à une question simple : **pourquoi écrire AirLang plutôt qu'un autre langage ?**
Il liste d'abord ce qui est déjà unique (livré, testé), puis les propositions nouvelles qui
approfondiraient cette différenciation — elles rejoignent [propositions.md](propositions.md) quand
elles sont détaillées, et ne deviennent des engagements qu'une fois acceptées dans la
[ROADMAP](../ROADMAP.md).

## Positionnement en un tableau

| | AirLang | Python | Go | Rust | Lua |
|---|---|---|---|---|---|
| Résultat | binaire natif (via C) | interprété | binaire natif | binaire natif | interprété / embarqué |
| Machine virtuelle à installer | non | non (mais interpréteur) | non | non | oui (ou embarquée) |
| Conversion implicite | **jamais** | oui (coercitions) | non | non | oui (nombres/chaînes) |
| `null` sûr à la compilation | **oui** (`T?` + flux) | non | pointeurs nil (panique) | `Option<T>` (cérémonie) | non |
| Erreurs typées | `Result[T]` + `?` | exceptions | valeurs de retour | `Result<T, E>` + `?` | pcall |
| Tests intégrés au langage | **oui** (`test_*`, `air test`) | non (pytest à installer) | oui | oui (cargo test) | non |
| Style de code | **un seul, non configurable** | PEP 8 (outils tiers) | gofmt (un seul) | rustfmt (un seul) | aucun officiel |
| Spécification | **une page, exécutable en CI** | la référence + les implémentations | la spec + go | la référence (longue) | le manuel |
| Grammaire à blocs `end` | oui | indentation | accolades | accolades | `end` |
| Courbe d'entrée | **minutes** | minutes | jours | semaines | heures |

## Ce qui est déjà unique (livré)

### 1. La simplicité d'un langage de script, le résultat d'un langage compilé

`air run programme.air` tient en une ligne et produit du **natif** : pas de VM, pas d'interpréteur
à embarquer, pas de dépendance à distribuer. C'est la promesse de Go avec la syntaxe de Lua et
moins de mots-clés que les deux.

### 2. Zéro conversion implicite, partout, sans exception

`"n=" + 1` ne compile pas. Presque tous les langages grand public laissent une porte de sortie
(coercitions JavaScript/Python, conversions C) ; AirLang n'en a aucune, et le compilateur propose
la correction (`"n={1}"`). C'est une règle de langage, pas une règle de linter.

### 3. `null` impossible à oublier, sans cérémonie

`T?` + suivi de flux : après `if x != null`, `x` s'utilise comme un `T` normal — pas de `.unwrap()`,
pas de `x!!`, pas de `if val, ok := m[k]; ok`. La sûreté de Swift/Rust avec la facilité d'écriture
d'un langage de script.

### 4. Le langage embarque ses tests, sa doc et son format

- `fun test_*()` + `air test dossier/` : aucun cadre de test à installer.
- `air fmt` : un style unique, non configurable — zéro débat, zéro fichier de configuration.
- `airdoc` : la documentation stdlib est **générée et vérifiée** (`make docs-check` en CI).
- La spec elle-même est **exécutable** : `tests/test_spec.py` rejoue les exemples de
  `docs/spec.md` et compare leurs sorties. La documentation ne peut pas mentir.

### 5. Des messages d'erreur qui enseignent

Fichier, ligne, colonne, extrait, **aide concrète** — et en français, ce qui est rare dans
l'industrie. Le compilateur est pensé comme un professeur, pas comme un juge :

```text
Erreur de type : impossible d'ajouter `String` et `Int` : AirLang ne convertit pas implicitement
 --> exemple.air:2
  |
2 | putsOut "n=" + 1
  |            ^
  |
  = aide : utilisez l'interpolation, ex : "texte {valeur}"
```

## Nouvelles propositions différenciantes

Ce que les autres langages ne font (presque) pas aujourd'hui, et qui renforcerait la position
d'AirLang.

### 1. Le premier langage « bilingue par conception » : diagnostics localisés

Les messages d'erreur du compilateur sont déjà en français. Formaliser : `AIR_LANG=fr|en`
( français par défaut, anglais pour l'écosystème international), avec les deux jeux de messages
**testés en CI** comme la syntaxe. Aucun langage majeur ne traite la localisation des erreurs
comme une fonctionnalité de première classe — c'est un avantage direct pour l'apprentissage.

### 2. Le premier langage « agent-ready » : `air agent check`

Une commande unique qui renvoie en JSON, de façon déterministe : diagnostics avec codes stables,
types inférés, AST, et correctifs proposés. Objectif assumé : être **le langage que les IA écrivent
sans erreur** — la boucle générer → vérifier → corriger devient un appel, pas une analyse de texte.
Détails dans [propositions.md §3](propositions.md#3-pour-les-ia-et-tous-les-outils-qui-lisent-du-code).

### 3. Le « budget de simplicité » inscrit dans la gouvernance

Règle explicite, votable : **tout le langage doit tenir sur une page de référence** (`docs/spec.md`
resterait la référence complète, mais une page « tout AirLang » resterait exhaustive). Toute
proposition qui la ferait déborder doit rendre ailleurs un équivalent de complexité. C'est le
minimalisme de Go, mais **chiffré et opposable** — un contrat lisible entre le langage et ses
utilisateurs.

### 4. Le tutoriel vit dans le compilateur : `air tour`

Les 42 exemples vérifiés du guide exécutés pas à pas depuis la CLI, avec modification proposée à
chaque étape (`air tour`, `air tour 3`, `air tour --all`). Le langage s'apprend **dans son propre
outil**, et le tutoriel ne peut jamais être périmé puisqu'il est testé.

### 5. Un playground sans serveur : le compilateur en WASM

Le compilateur étant en Rust sans dépendances, le compiler en WebAssembly donne
`play.airlang.dev` : essayer le langage dans le navigateur, compiler vers C et exécuter dans la
page. Différenciation vs Go/Rust (install requis) et vs Python (Pyodide est lourd).

### 6. Chaque erreur est une fiche de cours : `air explain`

En extension du §5 ci-dessus : chaque code d'erreur a sa fiche (cause, explication, exemple
avant/après, exercice). `air check --explain` transforme chaque compilation ratée en leçon.
Rust s'en rapproche avec ses longues explications (`rustc --explain`) ; AirLang les rendrait
bilingues, progressives et testées.

### 7. Des programmes autoporteurs : en-tête de version `#! air 2.1`

Un fichier AirLang déclare la version de syntaxe qu'il vise ; le compilateur confirme ou refuse
**en nommant exactement** les fonctionnalités trop récentes. Les programmes échangent leur
compatibilité comme une donnée, pas comme une supposition — précieux pour les humains, décisif
pour les agents qui génèrent du code en masse.

## Résumé en une phrase

AirLang est le seul langage qui combine **la facilité d'un script, la sortie d'un binaire natif,
et un compilateur conçu comme un professeur** — avec l'ambition affichée d'être le langage le plus
lisible, pour un humain comme pour une IA.
