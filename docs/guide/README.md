# Guide d'AirLang

> *Simple comme respirer. Léger comme l'air.*

Ce guide est fait pour **découvrir AirLang pas à pas**, même sans expérience des langages compilés.
Chaque chapitre est court, chaque exemple est un programme complet **vérifié par le compilateur AirLang v2.1**
(`air run`). Pour la description exhaustive du langage, voir la [référence](../spec.md).

## Parcours conseillé

| # | Chapitre | Vous apprenez |
|---|---|---|
| 1 | [Démarrer](01-demarrer.md) | installer AirLang, lancer son premier programme |
| 2 | [Variables et types](02-variables-et-types.md) | `=`, `const`, `Int` / `Float` / `Bool` / `String`, interpolation |
| 3 | [Conditions et boucles](03-conditions-et-boucles.md) | `if` / `unless` / `while` / `for`, `match`, `break` / `continue` |
| 4 | [Fonctions](04-fonctions.md) | paramètres, valeurs de retour, fermetures, `map` / `filter` / `reduce` |
| 5 | [Listes, maps et chaînes](05-collections.md) | `List[T]`, `Map[String, T]`, méthodes de chaînes |
| 6 | [Optionnels](06-optionnels.md) | `T?` et `null`, sans jamais craindre le « null pointer » |
| 7 | [Erreurs](07-erreurs.md) | `Result[T]`, `?`, `try` / `catch`, `fail` |
| 8 | [Blueprints et traits](08-blueprints-et-traits.md) | objets, héritage, `implements`, dispatch dynamique |
| 9 | [Modules](09-modules.md) | `import`, `export`, la bibliothèque standard |
| 10 | [Tests et outils](10-tests-et-outils.md) | `assert`, `air test`, `air fmt`, `air build`, le REPL |

## La philosophie en trois règles

1. **Aucune conversion implicite.** `"n=" + 1` est refusé à la compilation : on écrit `"n={1}"`.
   C'est la source d'erreurs n°1 dans beaucoup de langages, AirLang l'élimine.
2. **`null` ne traverse jamais un test.** Une valeur `T?` n'est utilisable qu'après un `if x == null`,
   sinon c'est une erreur de compilation avec une aide — pas un plantage à l'exécution.
3. **Les erreurs sont écrites pour des humains.** Fichier, ligne, colonne, extrait de code et une
   proposition de correction à chaque fois :

```text
Erreur de type : impossible d'ajouter `String` et `Int` : AirLang ne convertit pas implicitement
 --> exemple.air:2
  |
2 | print("n=" + 1)
  |            ^
  |
  = aide : utilisez l'interpolation, ex : "texte {valeur}"
```

## Où aller ensuite

- La **référence complète** : [docs/spec.md](../spec.md)
- La **bibliothèque standard** fonction par fonction : [docs/stdlib/](../stdlib/)
- Ce qui est **figé** (compatibilité 1.x) : [docs/syntax-freeze.md](../syntax-freeze.md)
- Comment la **mémoire est gérée** : [docs/memory.md](../memory.md)
