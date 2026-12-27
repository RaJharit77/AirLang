# 5. Listes, maps et chaînes

## List[T] : la liste typée

Une liste contient des valeurs d'**un seul type**, vérifié à la compilation : mélanger `[1, "a"]`
est refusé avant même l'exécution.

```air-run
courses: List[String] = ["pain", "lait"]
nombres: List[Int] = [3, 1, 2]

courses.append("œufs")
nombres.append(9)

putsOut courses
putsOut nombres.length(), nombres[0], nombres.first(), nombres.last()
putsOut nombres.contains(9), nombres.index_of(1)
```
```text
["pain", "lait", "œufs"]
4 3 3 9
true 1
```

Parcours avec l'indice :

```air-run
notes: List[Int] = [12, 15, 9]
for i, note in notes
    putsOut "note {i + 1} : {note}"
end
```
```text
note 1 : 12
note 2 : 15
note 3 : 9
```

Méthodes à connaître :

| Méthode | Effet |
|---|---|
| `append(v)`, `pop()`, `clear()` | ajoute, retire le dernier, vide |
| `length()`, `first()`, `last()` | taille, premier, dernier |
| `contains(v)`, `index_of(v)` | recherche |
| `remove_at(i)` | retire l'élément à l'indice |
| `sort()`, `reverse()` | renvoient une **nouvelle** liste triée / inversée |
| `join(sep)` | colle une `List[String]` en une chaîne |

```air-run
nombres: List[Int] = [3, 1, 2]
putsOut nombres.sort()
putsOut nombres.reverse()
putsOut ["a", "b", "c"].join("-")
```
```text
[1, 2, 3]
[2, 1, 3]
a-b-c
```

Lire `nombres[99]` sur une liste de 3 éléments est une **erreur d'exécution claire et rattrapable**
(chapitre 7) — jamais une valeur fantôme.

## Map[String, T] : le dictionnaire

Les clés sont des `String`, les valeurs d'un seul type `T`.

```air-run
ages: Map[String, Int] = {"ada": 36, "alan": 41}
ages["grace"] = 45

putsOut ages["ada"], ages.length()
putsOut ages.has("alan"), ages.has("zoe")
putsOut ages.get_or("zoe", 0)
putsOut ages.keys(), ages.values()
```
```text
36 3
true false
0
["ada", "alan", "grace"] [36, 41, 45]
```

Parcourir une map :

```air-run
ages: Map[String, Int] = {"ada": 36, "alan": 41}
for nom in ages.keys()
    putsOut "{nom} a {ages[nom]} ans"
end
```
```text
ada a 36 ans
alan a 41 ans
```

Méthodes : `length has get_or keys values delete clear`. Lire une clé absente avec `[]` est une
erreur d'exécution ; `get_or(clé, défaut)` est la version sans risque.

## Les chaînes : tout un arsenal

Les chaînes sont des objets à part entière, avec leurs méthodes — enchaînables :

```air-run
titre = "  AirLang  "
putsOut titre.trim().upper()
putsOut titre.trim().length()
putsOut "a,b,c".split(",").length()
putsOut "AirLang".slice(0, 3)
putsOut "AirLang".contains("Lang"), "AirLang".starts_with("Air")
putsOut "bonjour".replace("bon", "salut")
putsOut "2024-06-15".split("-")
```
```text
AIRLANG
7
3
Air
true true
salutjour
["2024", "06", "15"]
```

| Méthode | Effet |
|---|---|
| `length`, `trim`, `upper`, `lower` | taille, sans espaces, majuscules, minuscules |
| `contains`, `starts_with`, `ends_with` | recherches |
| `replace(a, b)`, `split(sep)` | transformation, découpage |
| `slice(début, fin)` | sous-chaîne (`fin` exclu) |
| `to_int()`, `to_float()` | conversion — renvoient un optionnel (chapitre 6) |

```air-run
nombre = "42".to_int()
if nombre != null
    putsOut nombre + 1
end
putsOut "abc".to_int()
```
```text
43
null
```

## À retenir

- `List[T]` et `Map[String, T]` sont typés : les erreurs de contenu sont attrapées à la compilation.
- `sort` et `reverse` ne modifient pas la liste : ils en renvoient une nouvelle.
- `get_or` et `to_int()` renvoient des valeurs sûres plutôt que de planter.
- Prochain chapitre : [optionnels](06-optionnels.md).
