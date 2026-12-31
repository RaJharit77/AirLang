# Gel de la syntaxe — AirLang 1.0

La politique de longue durée associée est documentée dans [AirLang LTS](lts.md).

**Engagement de la 1.0** : tout programme valide qui compile avec AirLang 1.0 compilera avec toute version 1.x
et gardera le même comportement (hors correction de bug de sécurité ou de mémoire). Ce qui casserait un
programme valide n'arrive que dans une version 2.0 et est annoncé dans le CHANGELOG. Ce document dit ce qui est **figé**, ce qui est **provisoire** et ce qui est **absent**.
Tout ce qui est « figé » est couvert par des tests (`tests/`, `tests/programs/`, `examples/`).

## Figé (ne changera plus avant la 1.0, sauf bug)

**Mots réservés** : `and as blueprint break catch const continue else end export extends false for fun if
implements import in match new not null or output return then trait true try unless while`.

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

## Décisions v0.9 sur les points qui étaient « provisoires »

- **Messages d'erreur** : le *contenu* (fichier, ligne, colonne, extrait, aide) est garanti ; la formulation exacte
  peut être améliorée en 1.x. Les tests ne doivent pas dépendre d'une phrase entière.
- **Bibliothèque standard** (`io`, `math`, `string`, `list`) : en 1.x on **ajoute** seulement. Un renommage ou une
  suppression exige une version majeure.
- **`@native("symbole_c")`** : réservé à la bibliothèque standard ; ce n'est pas une FFI utilisateur.
- **Affichage par l'instruction `output`** (sans parenthèses ; `echo(...)`/`print(...)` restent des fonctions équivalentes, `write(...)` affiche sans saut de ligne) : figé pour `Int Float Bool String`, les listes, `null` et `Ok(v)` (voir `docs/spec.md`
  et `tests/syntax/`). L'affichage des instances de blueprint et des maps n'est **pas** garanti.
- **Capture** : les fermetures capturent par valeur (figé) ; les fonctions imbriquées ne capturent rien.

## Absent (ne fait pas partie de la 1.0)

Génériques définis par l'utilisateur, `async`, FFI, threads, clés de map non `String`, modules à points
(`import net.http`), blueprints imbriqués dans une fonction, bibliothèque réseau/JSON, ramasse-miettes hors
Linux + gcc/clang (la mémoire n'y est rendue qu'à la fin du programme).

## Politique de compatibilité en 1.x

- **Autorisé en 1.x** : ajouter des fonctions à la bibliothèque standard, des méthodes aux types intégrés, des
  commandes ou options à `air`, améliorer les messages d'erreur, la vitesse, la mémoire, accepter plus de programmes
  (par ex. lever une limite de la section « Absent »).
- **Interdit en 1.x** : ajouter un mot réservé, changer le sens d'un programme valide, retirer ou renommer quoi que
  ce soit de la section « Figé », refuser un programme qui compilait.
- Le corpus `tests/syntax/` et `docs/spec.md` (exécutée par `tests/test_spec.py`) sont le contrat : s'ils changent
  autrement que par ajout, c'est une rupture.
