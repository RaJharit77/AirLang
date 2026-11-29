# Gel de la syntaxe — candidat 1.0 (état v0.8)

Objectif : à partir de la **1.0**, un programme valide ne cesse plus de compiler (hors correction de bug de
sécurité). Ce document dit ce qui est **figé**, ce qui est **provisoire** et ce qui est **absent**.
Tout ce qui est « figé » est couvert par des tests (`tests/`, `tests/programs/`, `examples/`).

## Figé (ne changera plus avant la 1.0, sauf bug)

**Mots réservés** : `and as blueprint break catch const continue else end export extends false for fun if
implements import in match new not null or return then trait true try unless while`.

**Blocs** : tout bloc se ferme par `end` (pas d'accolades, pas d'indentation significative).
Commentaires `# ...` ; documentation `## ...` (lue par `airdoc`).

**Valeurs et types** : `Int` (64 bits), `Float`, `Bool`, `String` (UTF-8), `List[T]`, `Map[String, T]`,
`Result[T]`, `Fun[A, B]` (fonction), `Error` (dans `catch`), `T?` (optionnel), `Void` (absence de retour).
Pas de conversion implicite : `"a" + 1` est une erreur ; on écrit `"a{1}"`. `Int / Int` est entier.

**Instructions** : `x = e` (le type est inféré) · `x: T = e` · `const X = e` · `x += e` `-=` `*=` `/=` ·
`if / else if / else / end` · `unless` · `while` · `for x in e` · `for i, x in e` · `for i in a..b` ·
`break` · `continue` · `return` · `match` · `try / catch e / end`.

**Expressions** : arithmétique `+ - * / %`, comparaisons `== != < > <= >=` (aussi entre `String`),
logique `and or not`, `x?` (propagation de `Result`), interpolation `"{expr}"` (et `\{` pour une accolade),
`if c then a else b end`, `match` comme expression, indexation `xs[i]` / `m["k"]`, appel de méthode `x.f()`,
fonction anonyme `fun(x) => e`.

**Fonctions** : `fun nom(a: T, b: T = défaut) -> R ... end`, arguments nommés, fonctions imbriquées (sans capture),
fonctions comme valeurs, fermetures (capture par valeur).

**Blueprints et traits** : `blueprint B extends P implements T`, champs avec valeurs par défaut, constructeur
`B.new(champ: valeur)`, méthodes redéfinissables, dispatch dynamique ; `trait T` avec signatures ; un trait est un
type (`Named`, `Named?`, `List[Named]`).

**Erreurs** : `Result[T]` avec `Ok(v)` / `Err(msg)`, `fail("msg")`, `try / catch`, `assert`, `assert_eq`, `exit`.

**Modules** : `import io|math|string|list`, `import "./chemin" [as nom]`, `export fun|const|blueprint|trait`.

**Outils** : `air run | build | check | fmt | test | repl | version | help`, `airdoc`.

## Provisoire (peut encore changer avant la 1.0 ; préviendra dans le CHANGELOG)

- Le **format exact** des messages d'erreur (le contenu utile reste : fichier, ligne, colonne, extrait, aide).
- Les noms et signatures de la **bibliothèque standard** (`io`, `math`, `string`, `list`) : on peut en ajouter ;
  un renommage serait annoncé une version à l'avance.
- `@native("symbole_c")` : réservé à la bibliothèque standard.
- L'affichage (`print`) des objets, des maps et des `Result` imbriqués.
- Les **limites de la capture** : les fermetures capturent par valeur ; les fonctions imbriquées ne capturent rien.

## Absent (ne fait pas partie de la 1.0)

Génériques définis par l'utilisateur, `async`, FFI, threads, clés de map non `String`, modules à points
(`import net.http`), blueprints imbriqués dans une fonction, bibliothèque réseau/JSON, ramasse-miettes hors
Linux + gcc/clang (la mémoire n'y est rendue qu'à la fin du programme).

## Ce qu'il reste à faire avant de geler pour de bon

1. Une passe de **relecture de la spec** (`docs/spec.md` date de la v0.1 : certains exemples y utilisent encore
   des idées abandonnées) et alignement complet sur ce document.
2. Tests de non-régression de syntaxe : un corpus de programmes valides qui doivent compiler en 1.x.
3. Décision sur les points « provisoire » ci-dessus.
