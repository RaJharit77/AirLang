# 10. Tests et outils

## Écrire des tests dans le langage

Un test est simplement une fonction dont le nom commence par `test_`. Pas de cadre à apprendre :
`assert` et `assert_eq` suffisent.

`test_mon_module.air` :

```air
fun test_addition()
    assert_eq(2 + 2, 4)
end

fun test_chaine()
    assert("abc".upper() == "ABC", "upper doit donner ABC")
end
```

Lancez un fichier ou un dossier entier :

```bash
air test test_mon_module.air
```

```text
test_mon_module.air
  ✔ test_addition
  ✔ test_chaine
2 réussi(s), 0 échoué(s)
```

`air test dossier/` découvre tous les fichiers de test du dossier. Un `assert` qui échoue affiche
le fichier, la fonction et le message — et le total passé/échoué se lit en un coup d'œil.

## Les fonctions intégrées utiles

| Instruction / fonction | Effet |
|---|---|
| `output v1, v2, ...` | affiche des valeurs (instruction sans parenthèses ; `echo(...)`, `print(...)`, `println(...)` équivalents) |
| `debug(...)`, `info(...)`, `warn(...)` | affiche avec préfixe : `[debug]`, `[info]`, `[warn]` (débogage) |
| `len(x)` | taille d'une liste, d'une map ou d'une chaîne |
| `str(v)` | convertit en `String` |
| `int(s)`, `float(s)` | conversions de base |
| `exit(code)` | quitte avec un code de retour |

## fmt : un seul style pour tout le monde

Le formateur aligne les champs de blueprint, normalise l'indentation et les espaces :

```bash
air fmt examples/           # formate
air fmt --check examples/   # vérifie seulement (utile en CI)
```

Le style est unique et non négociable : plus de débats sur l'indentation, plus de diffs bruités.

## build et emit-c

`air build` produit un binaire natif autonome :

```bash
air build bonjour.air -o bonjour
./bonjour
```

Le binaire ne dépend plus d'AirLang. Curieux de ce que donne votre programme en C ?
`air emit-c bonjour.air` affiche le code généré — le langage se compile en C, puis en binaire,
sans machine virtuelle.

## À retenir

- `test_*` + `assert` / `assert_eq` = tests intégrés, lancés par `air test`.
- `air fmt --check` dans la CI garantit un style uniforme.
- `air build` distribue un binaire autonome ; `air emit-c` montre le dessous du capot.

## Et après ?

Vous avez fait le tour. Pour aller plus loin :

- La **référence complète** : [docs/spec.md](../spec.md)
- La **bibliothèque standard** : [docs/stdlib/](../stdlib/)
- Les **exemples** du dépôt : [`examples/`](../../examples/) (`hello.air`, `students.air`, `todo.air`)

## Linter : `air lint`

```bash
air lint examples        # un dossier ou des fichiers ; code 1 s'il y a des avertissements
```

| Élément | Convention | Exemple |
|---|---|---|
| Variables, paramètres, champs, fonctions | `snake_case` | `user_name` |
| Blueprints et traits | `PascalCase` | `UserAccount` |
| Constantes | `UPPER_SNAKE_CASE` | `MAX_SIZE` |

## Installateurs de dépendances

`wind` gère les paquets obligatoires de `[packages]` ; `blast` gère les paquets optionnels de `[optional]`.

```bash
blast packages
blast add mathx
blast install-deps
blast remove mathx
```

Les deux outils copient les modules dans `air_modules/`. `blast` ne nécessite pas le compilateur `air` et préserve un paquet obligatoire lors de la suppression d’une entrée optionnelle.

L'affichage officiel est `output` : le linter signale `echo`, `print` et `println`, qui restent
acceptés par le compilateur. `write` (sans saut de ligne) n'est pas signalé.
