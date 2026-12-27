# 7. Erreurs

AirLang propose deux mécanismes complémentaires :

- **`Result[T]`** : quand l'échec fait partie du fonctionnement normal (fichier absent, entrée
  invalide). Le type de la fonction l'annonce, le compilateur force à le traiter.
- **`try` / `catch`** : pour rattraper les erreurs d'exécution, y compris `fail()` et les erreurs
  du langage (division par zéro, indice hors limites…).

## Result[T] : un retour honnête

Une fonction qui peut échouer renvoie `Ok(valeur)` ou `Err(message)` :

```air-run
fun diviser(a: Int, b: Int) -> Result[Int]
    if b == 0
        return Err("division par zéro")
    end
    return Ok(a / b)
end

putsOut diviser(10, 2)
putsOut diviser(1, 0)
```
```text
Ok(5)
Err(division par zéro)
```

## match : traiter les deux cas

`match` décompose `Ok(v)` et `Err(m)` — et le compilateur **exige** les deux :

```air-run
fun diviser(a: Int, b: Int) -> Result[Int]
    if b == 0
        return Err("division par zéro")
    end
    return Ok(a / b)
end

match diviser(10, 0)
    Ok(v) => echo("résultat : {v}")
    Err(m) => echo("échec : {m}")
end
```
```text
échec : division par zéro
```

## L'opérateur `?` : propager sans cérémonie

Dans une fonction qui renvoie elle-même un `Result`, `expr?` dit « si c'est une erreur, renvoie-la
à l'appelant ; sinon donne-moi la valeur ». C'est le chaînage des appels qui peuvent échouer,
sans `if` imbriqués :

```air-run
fun diviser(a: Int, b: Int) -> Result[Int]
    if b == 0
        return Err("division par zéro")
    end
    return Ok(a / b)
end

fun doubler(a: Int, b: Int) -> Result[Int]
    quotient = diviser(a, b)?
    return Ok(quotient * 2)
end

match doubler(10, 2)
    Ok(v) => echo("10/2 doublé : {v}")
    Err(m) => echo("échec : {m}")
end

match doubler(5, 0)
    Ok(v) => echo("{v}")
    Err(m) => echo("échec : {m}")
end
```
```text
10/2 doublé : 10
échec : division par zéro
```

## Les méthodes de Result

| Méthode | Effet |
|---|---|
| `is_ok()`, `is_err()` | tester sans décomposer |
| `unwrap()` | donne la valeur, ou lève une erreur rattrapable |
| `unwrap_or(défaut)` | donne la valeur, ou le défaut |
| `message()` | donne le message d'erreur |

```air-run
fun diviser(a: Int, b: Int) -> Result[Int]
    if b == 0
        return Err("division par zéro")
    end
    return Ok(a / b)
end

putsOut diviser(9, 3).unwrap_or(-1)
putsOut diviser(1, 0).unwrap_or(-1)
```
```text
3
-1
```

## try / catch : rattraper tout

`fail("message")` lève une erreur ; `try / catch` la rattrape. Les erreurs d'exécution du langage
sont rattrapables de la même façon :

```air-run
try
    fail("boum")
catch e
    putsOut "capturé : {e.message}"
end

try
    x = 10 / 0
    putsOut x
catch e
    putsOut "capturé : {e.message}"
end
```
```text
capturé : boum
capturé : division par zéro
```

Non rattrapée, une erreur d'exécution affiche `Erreur d'exécution : ...` et le programme quitte
avec le code 1 — jamais de trace incompréhensible de dix écrans.

## assert et assert_eq

Pour la programmation défensive et les tests :

```air-run
assert(2 + 2 == 4, "les maths se portent bien")
assert_eq("abc".upper(), "ABC")
putsOut "tout va bien"
```
```text
tout va bien
```

`assert(condition, "message")` interrompt le programme (rattrapable) si la condition est fausse ;
`assert_eq(a, b)` compare deux valeurs de base (`Int`, `Float`, `Bool`, `String`).

## À retenir

- L'échec **prévu** se type `Result[T]` : `Ok` / `Err`, `?` pour propager, `match` pour traiter.
- `try / catch` rattrape `fail` et les erreurs d'exécution ; `e.message` porte le détail.
- `unwrap_or` et `get_or` donnent une valeur de secours en une ligne.
- Prochain chapitre : [blueprints et traits](08-blueprints-et-traits.md).
