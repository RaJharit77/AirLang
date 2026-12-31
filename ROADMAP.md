# AirLang — Audit de l'existant et roadmap de stabilisation

> Mise à jour 2.0.0 : le noyau du compilateur est désormais en Rust. L'audit ci-dessous porte sur
> l'architecture Python d'origine (1.x), conservée comme référence ; les priorités « Après la 1.0 »
> s'appliquent désormais au noyau Rust.
>
> Propositions détaillées d'évolution (débutants, experts, IA) : [docs/propositions.md](docs/propositions.md).

## Statut (1.0.0)

| Étape | État |
|---|---|
| v0.2 — pipeline réel, erreurs unifiées, CLI, codegen typé | **fait** |
| v0.3 — listes/maps typées, blueprints + héritage, `break`/`continue`, ordre d'évaluation | **fait** |
| v0.4 — lambdas, `Result`/`?`, `match` à motifs, `try/catch`, optionnels, `io`/`math`, traits | **fait** |
| v0.5 — imports de fichiers (`export`, cycles), stdlib `string`/`list` | **fait** |
| v0.6 — blueprints/traits dans les modules, `assert`/`exit`, `air test`, listes mixtes | **fait** |
| v0.7 — ramasse-miettes conservatif (`docs/memory.md`), traits comme type de valeur | **fait** |
| v0.8 — fonctions imbriquées, traits optionnels, REPL, document de gel de la syntaxe (`docs/syntax-freeze.md`) | **fait** |
| v0.9 — spec réécrite et exécutable (`tests/test_spec.py`), corpus de non-régression (`tests/syntax/`), décisions sur le « provisoire » | **fait** |
| 1.0.0 — fuzzing du front end, coloration VS Code, gel de la syntaxe et politique de compatibilité | **fait** |
| 2.0.0 — compilateur réécrit en Rust (`compiler/src/airc/`), `air emit-c`, `air test` ; Python conservé comme référence | **fait** |
| 2.1.0 — guide du langage pas à pas (`docs/guide/`), exemples vérifiés par le compilateur | **fait** |
| 2.7.0 — module standard `time` (horloges, durées, dates), ramasse-miettes étendu à macOS et Windows/MinGW | **fait** |
| 2.x — `wind`, `gust`, installation multiplateforme et releases contenant `air` + `wind` + `gust` | en cours |
| LTS — politique de compatibilité 1.x, guide de lisibilité et exemples vérifiés | **fait** |
| Stabilité continue — aucune expiration au 15 janvier 2027, versions épinglables avec `gust` | en cours |
| 2.x — voir « Après la 1.0 » ci-dessous (s'applique au noyau Rust) | à faire |

### Après la 1.0 (non promis, par ordre de priorité)
1. Capture dans les fonctions imbriquées ; blueprints déclarés dans une fonction.
2. Types génériques définis par l'utilisateur ; clés de `Map` non `String`.
3. REPL plus rapide (compilation incrémentale) ; ramasse-miettes hors Linux — **fait pour macOS et
   Windows/MinGW (2.7.0)** ; reste MSVC.
4. Bibliothèque standard : JSON (**fait**, paquet `json`), temps (**fait**, module `time`, 2.7.0),
   TCP et HTTP/1.0 (**base faite**, modules `net` et `http`, test loopback). Restent HTTPS/TLS,
   client HTTP complet, expressions régulières et concurrence générale ; `spawn`/`join` pour
   `Fun[Int, Int]` est une base testée.
5. Performances : conserver les benchmarks reproductibles de `benchmarks/`, ajouter des mesures de
   compilation, d'exécution, de mémoire et de taille sur chaque plateforme de release.
6. Runtime : poursuivre les tests du GC conservatif sous `AIR_GC_STRESS=1`, ASan/UBSan et les tests
   de charge sur Linux, macOS et Windows/MinGW ; documenter les pauses et les limites MSVC.
7. Self-hosting : faire compiler le compilateur principal par un compilateur AirLang, avec une CI de
   bootstrap et une vérification de non-régression ; l'outil `selfhost/airstats.air` ne suffit pas à
   revendiquer cette étape.
8. Versions publiques : synchroniser `compiler/Cargo.toml`, `CHANGELOG.md`, GitHub Releases et le site
   avant chaque communication ; `wind` permet d'épingler une version sans mise à jour forcée.

*Le reste de ce document est l'audit initial (v0.1) ; les problèmes P0 et la plupart des P1 sont résolus.*

---
Audit réalisé sur le dépôt `RaJharit77/AirLang` (branche `main`, commit `c11f3bc`), avec exécution réelle des tests et du pipeline. Python 3.13, gcc 13.3.

## 1. Résumé

| Étage | État | Verdict |
|---|---|---|
| Lexer (339 l.) | Fonctionne, testé | Bon socle. Un seul vrai défaut : `@` non reconnu |
| Parser (693 l.) | Fonctionne sur `hello` et `todo` | Bon socle, manques de syntaxe |
| AST (318 l.) | Complet pour la v0.1 | Pas de slot pour les types calculés |
| Type checker (579 l.) | Existe, **jamais appelé** | À corriger et à brancher |
| Codegen C (663 l.) | **Ne compile pas `hello.air`** | Plus gros chantier |
| Runtime C + stdlib C | Partiel | Fonctions déclarées non implémentées |
| CLI `airc.py` | Lexer seulement | Pipeline non branché |
| Tests | 107 tests : **101 OK, 6 KO** | Les 6 échecs sont tous des tests e2e du codegen |
| Docs | Une spec (v0.1), copiée 3 fois | README vide |

Le front-end (lexer + parser) est sain. Tout ce qui est après l'AST est à reprendre. **Aucun programme `.air` ne s'exécute aujourd'hui de bout en bout.**

## 2. Architecture actuelle

```
airc.py (racine) == compiler/airc.py   (doublons identiques)
compiler/  lexer.py → parser.py → ast_nodes.py → type_checker.py → codegen_c.py ; errors.py
runtime/   air_runtime.{h,c}, air_stdlib.c
stdlib/    io.air, string.air, math.air, list.air   (wrappers @native)
examples/  hello.air, todo.air, calculator.air
tests/     test_lexer.py, test_parser.py, test_codegen.py
docs/      spec.md = spec_model.md = spec_v_1_0.md   (md5 identiques)
airfmt     formatter (script Python sans extension)
project.air  manifeste (TOML-like, non lu par aucun code)
```

Le choix fondamental est bon et cohérent avec votre philosophie : **transpilation vers C + compilation par gcc**, sans VM. C'est ce qu'il faut garder.

## 3. Langage actuel (d'après le parser et la spec)

- Variables : `x = 1`, `x: Int = 1`, `const`, types optionnels `T?`
- Types : `Int Float Bool String Char Null List[T] Map[K,V] Result[T]`
- Contrôle : `if / else if / else / end`, `unless`, `while`, `for x in`, `for i, x in`, `match`, ranges `0..10`
- Fonctions : `fun`, paramètres typés, valeurs par défaut, lambdas `fun(x) => …`
- OOP : `blueprint`, `extends`, `trait`, `implements`, `Nom.new(champ: v)`
- Erreurs : `Result`, `Ok/Err`, `?`, `try/catch`
- Modules : `import`, `export`
- Mots réservés : voir spec §13

## 4. Problèmes détectés (priorisés)

### P0 — Bloquants (rien ne tourne tant qu'ils ne sont pas réglés)

| # | Problème | Pourquoi c'est grave | Correction |
|---|---|---|---|
| 1 | `airc` n'appelle ni parser, ni checker, ni codegen | Pas de compilateur utilisable | Brancher le pipeline complet + gcc |
| 2 | Le codegen devine les types (`_infer_c_type`, `name[0].isupper()` pour trouver un blueprint) | `"Bonjour, " + name` génère `air_int_to_str(AirStr)` → **hello.air ne compile pas** | Le checker annote chaque nœud avec son type ; le codegen lit ce type |
| 3 | `AirVal = void*` pour les listes/maps | Une `AirStr` ou un `double` ne tient pas dans un `void*` (`todo.air` : erreur gcc) | Représentation uniforme (voir §6) |
| 4 | `Blueprint_new` : prototype et usage incohérents (struct par valeur vs pointeur, arguments par défaut ignorés, appel de méthode sans préfixe `hello(g)`) | Les blueprints ne compilent pas | Blueprints = pointeurs alloués, méthodes `Type_methode(self, …)`, résolues via le type statique |
| 5 | `TypeChecker.check()` retourne un `ErrorCollector` non itérable | Le checker plante dès qu'on l'utilise | Corriger l'API de retour |
| 6 | `calculator.air` utilise `@native`, `break`, `continue`, patterns `Ok(v)` : le lexer rejette `@` | L'exemple phare ne se parse pas | Compléter lexer + parser (voir P1) |

### P1 — Importants

| # | Problème | Correction |
|---|---|---|
| 7 | `errors.py` redéfinit `TypeError` et `NameError` (masque les builtins) ; deux `LexerError` (lexer.py et errors.py) | Hiérarchie unique `AirError` + sous-classes `LexError`, `ParseError`, `TypeCheckError`, `CodegenError` |
| 8 | Imports plats (`from lexer import …`) : `compiler` n'est pas un package | `compiler/__init__.py`, imports relatifs, tests via `pip install -e .` |
| 9 | Les `NEWLINE` sont supprimés par le parser | `return` sans valeur suivi d'une ligne est lu comme `return x`. Les garder comme tokens significatifs |
| 10 | Type checker : `Int` non compatible avec `Float`, `Any` non assignable | Faux positifs partout. Règle : widening `Int→Float` explicite, `Any` bidirectionnel en mode dynamique |
| 11 | Pas de vérification du nombre d'arguments ni des champs requis dans `.new()` | Erreurs C incompréhensibles au lieu d'erreurs AirLang |
| 12 | Runtime : `air_list_sort`, `air_map_keys`, `air_map_values`, `air_map_free` déclarés, non implémentés ; `@native` de `list.air` ne correspondent pas aux noms de `air_stdlib.c` ; `memmem` sans `_GNU_SOURCE` | Aligner noms et implémentations, ajouter un test de liaison stdlib |
| 13 | Statements top-level émis au niveau fichier C | Invalide en C. Les mettre dans `main` (ou une fonction `__air_init`) |
| 14 | Lambdas, `try/catch`, maps littérales, traits : pas de code généré | Voir roadmap v0.4 |

### P2 — Qualité et hygiène

| # | Problème | Correction |
|---|---|---|
| 15 | `spec.md` triplée, README vide, spec de 612 lignes qui mélange spec et roadmap | Une seule spec, README réel, roadmap séparée |
| 16 | `airfmt` à base de regex : touche l'intérieur des commentaires, casse `-1`, `1..5`, `if … then … end` | Refaire à partir des tokens |
| 17 | `project.air` jamais lu | Soit implémenter (`air build`), soit le retirer jusqu'à ce qu'il serve |
| 18 | Extension `.a` acceptée par la CLI mais absente de la spec | Supprimer, `.air` uniquement |
| 19 | Pas de CI, pas de packaging, pas de `.gitignore` vérifié | GitHub Actions + `pyproject.toml` |
| 20 | Pas de tests de messages d'erreur (golden tests) | À ajouter avec la v0.2 |

## 5. Décision d'architecture : interpréteur, VM ou compilateur ?

| Option | Pour | Contre |
|---|---|---|
| Interpréteur d'AST | Le plus simple, REPL gratuit | Lent, ne tient pas la promesse « léger / natif » |
| VM bytecode | Portable, bon REPL | Un runtime + un jeu d'instructions à concevoir et maintenir |
| **Transpilation vers C + gcc/clang** (existant) | Performance native, déjà commencé, runtime minimal, interop C directe | Dépend d'un compilateur C installé ; messages d'erreur C à masquer |

**Recommandation : garder la transpilation C.** C'est la seule option qui réalise votre promesse « compilation native, pas de VM ». Pour `air repl` et l'expérience « ça marche tout de suite », on pourra plus tard ajouter un petit interpréteur d'AST. Ce n'est pas nécessaire pour 1.0.

Pipeline cible :

```
.air → Lexer → Parser → AST → Résolution de noms + Type checker (AST annoté)
     → [IR simple, optionnel] → Codegen C → gcc/clang + runtime → binaire
```

Je n'ajouterais **pas** d'IR avant la 1.0 : l'AST annoté suffit, et chaque couche supplémentaire est un coût de maintenance.

## 6. Décision sur la représentation des valeurs (le point technique central)

| Option | Principe | Verdict |
|---|---|---|
| A. `void*` partout (actuel) | Tout est un pointeur | Impossible pour `double`/`String` par valeur ; boxing généralisé lent |
| B. Valeur taguée `AirValue {tag, union}` | Un type unique pour le dynamique | Simple, mais lent et sans sécurité statique |
| **C. Types C natifs + collections génériques par monomorphisation** | `List[Int]` → `AirList_Int`, `List[String]` → `AirList_String` ; `Int→int64_t`, `Float→double`, `String→AirStr`, blueprint→`T*` | Rapide, typé, cohérent avec un checker qui annote |

**Recommandation : C**, avec `Any` implémenté en option B (valeur taguée) seulement pour le mode dynamique de la spec §6.

Mémoire pour 1.0 : **comptage de références simple pour strings, listes, maps et blueprints**. C'est le plus petit modèle correct. Une promesse « borrow-lite » (spec §1) n'est pas tenable à ce stade : je recommande de la retirer de la spec 1.0 et de la remettre en question plus tard.

## 7. Rôle de chaque langage

| Langage | Rôle | Pourquoi |
|---|---|---|
| **Python** | Compilateur jusqu'à la 1.0 | Vitesse d'itération. Réécrire en Rust maintenant ralentirait la stabilisation |
| **C** | Runtime + cible de génération | Pas de choix |
| **Rust** | Après la 1.0 : outil `air` (CLI unifiée, fmt, test, paquets) puis éventuellement compilateur auto-hébergé | Binaire unique facile à distribuer |

Je ne propose **aucun C++**. La spec évoque Go comme option : à retirer pour garder une histoire cohérente.

## 8. Roadmap vers 1.0.0

Priorité : **correction → architecture → simplicité → tests → ergonomie → performance → fonctionnalités**.

### Phase 1 — Stabilisation de la base (v0.2) — « hello.air compile et tourne »
- Package `compiler/` + `pyproject.toml`, hiérarchie d'erreurs unique, suppression des doublons
- CLI branchée : `air check | build | run | --tokens | --ast | --emit-c`
- Le checker annote les types sur l'AST ; codegen typé pour : Int, Float, Bool, String, fonctions, if/while/for, print
- Erreurs au format cible (ligne, colonne, extrait, `help:`), avec golden tests
- CI GitHub Actions
- **Critère de sortie :** `hello.air` compile et s'exécute ; 0 test en échec

### Phase 2 — Langage utilisable (v0.3 → v0.4)
- v0.3 : blueprints (champs, `.new()`, méthodes, héritage), listes et maps typées, `break`/`continue`, `then` sur une ligne, garder les `NEWLINE`
- v0.4 : lambdas + fermetures, `Result`/`Ok`/`Err`/`?`, `match` (valeur + patterns), `try/catch`, traits
- **Critère de sortie :** `todo.air` et `calculator.air` compilent et tournent

### Phase 3 — Langage exploitable (v0.5 → v0.6)
- Modules/`import`/`export` résolus (fichiers locaux + stdlib), `@native` aligné sur le runtime
- Stdlib : `io`, `string`, `list`, `map`, `math`, `os`, `time`, `json`, chacune testée
- `airfmt` basé sur les tokens, `air test`, `air repl` (si simple)
- Documentation : guide, référence stdlib, erreurs courantes
- Mise en place de la politique de compatibilité

### Phase 4 — Maturité (v0.7 → v0.9)
- Gel progressif de la syntaxe, RFC courtes pour tout changement
- Fuzzing du lexer/parser, tests de non-régression des erreurs
- Benchmarks (boucles, strings, listes) et options `-O2`
- Sécurité du runtime : bornes, overflow, fuites (valgrind/ASan en CI)
- Coloration syntaxique VS Code, `project.air` fonctionnel
- Décision sur les features avancées (async, FFI C) : **uniquement si utilisées par un vrai programme exemple**, sinon repoussées en 1.x

### Phase 5 — Release 1.0.0
- Spécification figée, documentation complète, exemples, `CHANGELOG`
- Binaires/installation en une commande, release candidate (`1.0.0-rc1`), puis `1.0.0`
- Versioning sémantique

## 9. Décisions à valider avec vous

1. **Rester sur la transpilation C** (recommandé) — oui/non ?
2. **Valeurs typées natives + monomorphisation** (§6, option C) — oui/non ?
3. **Mémoire : comptage de références** pour la 1.0, et retirer « borrow-lite » de la spec ?
4. **Python pour le compilateur jusqu'à 1.0, Rust après** — d'accord ?
5. **Concurrence/async et FFI** hors du périmètre 1.0 ?
6. **Compatibilité :** `+` entre String et Int (`"Itération " + i`) est utilisé dans vos exemples mais contredit « pas de coercition » de la spec. Je propose de garder `"texte" + entier` interdit et d'ajouter une interpolation `"Itération {i}"`. Cela casse vos exemples (à migrer) mais cadre avec la philosophie. Alternative : conversion implicite vers String uniquement pour `+` avec une String.
