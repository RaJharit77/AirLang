# 4. Fonctions

## Déclarer et appeler

Les paramètres annoncent leur type ; `-> Type` donne le type de retour (absent = la fonction ne
renvoie rien). Les blocs se terminent par `end`, comme partout.

```air-run
fun aire_carre(cote: Float) -> Float
    return cote * cote
end

fun afficher_titre(texte: String)
    putsOut "=== {texte} ==="
end

putsOut aire_carre(2.5)
afficher_titre("AirLang")
```
```text
6.25
=== AirLang ===
```

## Valeurs par défaut et arguments nommés

Un paramètre peut avoir une valeur par défaut ; à l'appel, on peut nommer les arguments dans
n'importe quel ordre — c'est plus lisible qu'une liste de valeurs mystères.

```air-run
fun saluer(nom: String, ponctuation: String = "!") -> String
    return "Salut {nom}{ponctuation}"
end

putsOut saluer("Ada")
putsOut saluer("Ada", ponctuation: " ?")
```
```text
Salut Ada!
Salut Ada ?
```

## Les fonctions sont des valeurs

Une fonction se stocke dans une variable, se passe en argument, se renvoie. Son type s'écrit
`Fun[TypeParametres..., TypeRetour]`.

```air-run
fun make_adder(n: Int) -> Fun[Int, Int]
    return fun(x: Int) => x + n
end

add5 = make_adder(5)
putsOut add5(10)
```
```text
15
```

## Fonctions anonymes et fermetures

`fun(x) => expression` crée une fonction d'une expression. C'est une **fermeture** : elle capture
les variables autour d'elle **par valeur**, au moment de sa création.

```air-run
facteur = 3
multiplier = fun(x: Int) => x * facteur
putsOut multiplier(7)
```
```text
21
```

Les types des paramètres sont déduits quand le contexte les connaît (par exemple dans `map`),
sinon annoncez-les : `fun(x: Int) => ...`.

## Fonctions imbriquées

Une `fun` déclarée dans une fonction est locale et peut être **récursive** :

```air-run
fun total_avec_fact(n: Int) -> Int
    fun fact(k: Int) -> Int
        if k <= 1
            return 1
        end
        return k * fact(k - 1)
    end
    return fact(n)
end

putsOut total_avec_fact(5)
```
```text
120
```

Une fonction imbriquée ne peut pas lire les variables de la fonction qui l'entoure :
passez-les en paramètres — c'est explicite et sans surprise.

## map, filter, reduce — et leurs amis

Les listes proposent les opérateurs fonctionnels classiques :

```air-run
nombres = [1, 2, 3, 4, 5]
putsOut nombres.map(fun(x) => x * x)
putsOut nombres.filter(fun(x) => x % 2 == 0)
putsOut nombres.reduce(0, fun(acc, x) => acc + x)
nombres.each(fun(x) => echo("x={x}"))
putsOut nombres.any(fun(x) => x > 4), nombres.all(fun(x) => x > 0)
```
```text
[1, 4, 9, 16, 25]
[2, 4]
15
x=1
x=2
x=3
x=4
x=5
true true
```

## À retenir

- `fun nom(param: Type, ...) -> Type` ; `-> Type` facultatif si la fonction ne renvoie rien.
- Valeurs par défaut + arguments nommés rendent les appels lisibles.
- `fun(x) => expression` : une fonction courte, qui capture par valeur.
- Prochain chapitre : [listes, maps et chaînes](05-collections.md).
