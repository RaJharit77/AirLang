# 2. Variables et types

## Créer une variable

`x = valeur` crée une variable : le type est **inféré**, vous n'avez rien à annoncer.

```air-run
nom = "Ada"          # String
age = 36             # Int
taille = 1.68        # Float
majeur = true        # Bool
putsOut "nom={nom} age={age} taille={taille} majeur={majeur}"
```
```text
nom=Ada age=36 taille=1.68 majeur=true
```

Pour documenter votre intention (ou forcer un type), annoncez-le avec `:` :

```air-run
age: Int = 36
prix: Float = 9.99
putsOut age, prix
```
```text
36 9.99
```

`const` crée une valeur **non modifiable** : réaffecter est une erreur de compilation.

```air-run
const LIMITE = 10
putsOut LIMITE
```
```text
10
```

## Les types de base

| Type | Contient | Exemple |
|---|---|---|
| `Int` | entiers 64 bits | `42`, `-7` |
| `Float` | nombres décimaux | `3.14`, `-0.5` |
| `Bool` | vrai ou faux | `true`, `false` |
| `String` | texte UTF-8 | `"salut"` |

Un littéral avec un point est un `Float`, sans point un `Int`. `Int / Int` est une **division entière**
(comme en C) : utilisez `float(x)` pour une division décimale.

```air-run
putsOut 7 / 2
putsOut 7 % 2
putsOut 7 / 2.0
putsOut float(7) / 2
```
```text
3
1
3.5
3.5
```

## L'interpolation : écrire du texte et des valeurs

Dans une chaîne, `{expression}` est remplacé par la valeur de l'expression. C'est **la** façon de
construire du texte — AirLang refuse `"texte" + nombre` pour vous éviter les surprises.

```air-run
article = "café"
prix = 2.5
quantite = 3
total = prix * quantite
putsOut "3 café(s) à 2.5 = {total}"
putsOut "demain : {article} x{quantite + 1}"
putsOut "accolade littérale : \{comme ceci\}"
```
```text
3 café(s) à 2.5 = 7.5
demain : café x4
accolade littérale : {comme ceci}
```

Quand on tente une addition chaîne + nombre, le compilateur explique quoi faire :

```text
Erreur de type : impossible d'ajouter `String` et `Int` : AirLang ne convertit pas implicitement
 --> exemple.air:2
  |
2 | echo("n=" + 1)
  |            ^
  |
  = aide : utilisez l'interpolation, ex : "texte {valeur}"
```

## Opérateurs

- Arithmétiques : `+ - * / %`, et les formes composées `+= -= *= /=`.
- Comparaisons : `== != < > <= >=` — elles fonctionnent aussi entre `String` (ordre alphabétique).
- Logiques : `and`, `or`, `not`.

```air-run
score = 0
score += 10
score *= 2
putsOut score, score > 15, score >= 20 and score < 100, not (score == 20)
putsOut "abc" < "abd"
```
```text
20 true true false
true
```

## Conversions explicites

| Besoin | Fonction |
|---|---|
| `String -> Int` | `"42".to_int()` — renvoie un `Int?` (chapitre 6) |
| `String -> Float` | `"3.5".to_float()` — renvoie un `Float?` |
| `Int -> Float` | `float(x)` |
| `valeur -> String` | `str(valeur)` |

## À retenir

- `x = valeur` suffit ; `x: Type = valeur` documente ; `const` fige.
- `Int / Int` divise en entier ; mélanger `Int` et `Float` dans un calcul est permis.
- Tout texte se construit par interpolation `"{...}"`, jamais par `"..." + nombre`.
- Prochain chapitre : [conditions et boucles](03-conditions-et-boucles.md).
