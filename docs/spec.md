# AirLang — Référence du langage (1.0)

> *Simple comme respirer. Léger comme l'air.*

Cette référence décrit ce qui fonctionne **aujourd'hui**. Chaque exemple marqué `air` est un programme complet
vérifié par les tests (`tests/test_spec.py`) ; les exemples `air-run` sont aussi exécutés et leur sortie
(bloc `text` qui suit) est comparée. Ce qui est figé pour la 1.0 est listé dans `docs/syntax-freeze.md`.

AirLang se compile en C puis en binaire natif (`air run`, `air build`). Les erreurs sont écrites pour des humains :
fichier, ligne, colonne, extrait de code et aide.

## 1. Les bases

```air-run
const LIMIT = 10
name = "Air"
age: Int = 7
ratio = 3.5
ok = true
output "Bonjour {name}, {age + 1} ans, limite {LIMIT}"
output age / 2, age % 4, ratio * 2.0, ok and not false
```
```text
Bonjour Air, 8 ans, limite 10
3 3 7.0 true
```

- Un programme est une suite d'instructions ; les blocs se terminent toujours par `end`.
- **Commentaires** : `//` et `#` jusqu'à la fin de la ligne ; `/* ... */` en bloc (sur une ou
  plusieurs lignes) ; `/** ... */` pour la documentation. Un bloc multi-ligne compte comme un
  saut de ligne.
- **Chaînes** : `"..."` (canonique), `'...'` ou `` `...` `` — même sémantique, interpolation
  incluse. `{expr}` ou `${expr}` (le `$` est optionnel) interpole dans **toutes** les formes.
- `x = valeur` crée une variable (le type est **inféré**) ; `x: Type = valeur` l'annonce. `const` : non modifiable.
- Types de base : `Int` (64 bits), `Float`, `Bool`, `String` (UTF-8). `Int / Int` est une division entière.
- **Aucune conversion implicite** : `"n=" + 1` est une erreur, on écrit `"n={x}"`. `Int` et `Float` se mélangent
  dans les calculs (`1 + 2.5`).
- Interpolation : `"{expression}"` ; `\{` et `\}` donnent des accolades littérales. Autres échappements :
  `\n \t \r \" \\`.
- Opérateurs : `+ - * / %`, `== != < > <= >=` (aussi entre `String`), `and or not`, `+= -= *= /=`.

## 2. Conditions et boucles

```air-run
n = 5
if n > 10
    output "grand"
else if n > 3
    output "moyen"
else
    output "petit"
end
unless n == 0
    output "non nul"
end
for i in 0..3
    output "i={i}"
end
for idx, v in ["a", "b"]
    output "{idx}:{v}"
end
total = 0
while total < 100
    total += 40
    if total > 70
        break
    end
end
output total
label = if n > 3 then "oui" else "non" end
output label
```
```text
moyen
non nul
i=0
i=1
i=2
0:a
1:b
80
oui
```

`for` parcourt une liste, un intervalle `a..b` (b exclu) ou les caractères d'une chaîne. `continue` et `break`
fonctionnent dans `for` et `while`.

### match

```air-run
n = 5
match n
    1 => echo("un")
    5 => echo("cinq")
    _ => echo("autre")
end
name = match n
    5 => "cinq"
    _ => "autre"
end
output name
```
```text
cinq
cinq
```

`match` accepte des littéraux et `_` ; sur un `Result` il accepte `Ok(v)` et `Err(m)` (voir §6).
Chaque bras peut contenir plusieurs instructions.

## 3. Fonctions

```air-run
fun greet(name: String, punct: String = "!") -> String
    return "Salut {name}{punct}"
end

fun make_adder(n: Int) -> Fun[Int, Int]
    return fun(x: Int) => x + n
end

fun total(n: Int) -> Int
    fun fact(k: Int) -> Int
        if k <= 1
            return 1
        end
        return k * fact(k - 1)
    end
    return fact(n) + fact(3)
end

output greet("Ana"), greet("Ben", punct: "?")
add5 = make_adder(5)
output add5(10), total(5)
output [1, 2, 3].map(fun(x) => x * 2), [1, 2, 3, 4].filter(fun(x) => x % 2 == 0)
output [1, 2, 3].reduce(0, fun(acc, x) => acc + x)
```
```text
Salut Ana! Salut Ben?
15 126
[2, 4, 6] [2, 4]
6
```

- Les paramètres ont un type obligatoire ; `-> Type` donne le type de retour (absent = `Void`).
  Valeurs par défaut et **arguments nommés** : `greet("Ben", punct: "?")`.
- Une fonction est une valeur : `f = square`, `Fun[Int, Int]`. Les fonctions anonymes `fun(x) => expression`
  sont des **fermetures** : elles capturent les variables **par valeur**, au moment de leur création.
- Les types des paramètres d'une fonction anonyme sont déduits du contexte (`xs.map(fun(x) => x * 2)`) ;
  ailleurs, annoncez-les (`fun(x: Int) => ...`).
- **Fonctions imbriquées** : une `fun` dans une fonction est locale à celle-ci et peut être récursive. Elle ne peut
  pas utiliser les variables de la fonction englobante (passez-les en paramètre).
- Listes : `map`, `filter`, `reduce(départ, fun)`, `each`, `any`, `all`.

## 4. Collections

```air-run
xs: List[Int] = [3, 1, 2]
xs.append(9)
output xs, xs.length(), xs[0], xs.first(), xs.last()
output xs.sort(), xs.reverse(), xs.contains(9), xs.index_of(2)
m: Map[String, Int] = {"a": 1, "b": 2}
m["c"] = 3
output m["a"], m.length(), m.has("z"), m.get_or("z", 0), m.keys()
```
```text
[3, 1, 2, 9] 4 3 3 9
[1, 2, 3, 9] [9, 2, 1, 3] true 2
1 3 false 0 ["a", "b", "c"]
```

- `List[T]` : `append length first last pop remove_at contains index_of clear reverse sort` (+ `join(sep)` pour
  `List[String]`). `reverse` et `sort` renvoient une **nouvelle** liste.
- `Map[String, T]` : `length has get_or keys values delete clear`. Les clés sont des `String`.
- Accéder à un indice ou une clé inexistants est une erreur d'exécution (rattrapable, voir §6).

### Chaînes

`length trim upper lower contains starts_with ends_with replace split slice(début, fin) to_int to_float`.
`to_int` et `to_float` renvoient un optionnel (§5).

```air-run
s = "  Air Lang  "
output s.trim().upper(), "a,b".split(","), "hello".slice(1, 3), "42".to_int(), "zz".to_int()
```
```text
AIR LANG ["a", "b"] el 42 null
```

## 5. Optionnels

`T?` peut contenir une valeur ou `null`. Après un test, AirLang sait que la valeur est présente :

```air-run
fun half(s: String) -> Float?
    n = s.to_float()
    if n == null
        return null
    end
    return n / 2.0
end

output half("5"), half("zz")
x: Int? = null
output x, x == null
x = 5
if x != null and x > 3
    output "grand {x + 1}"
end
```
```text
2.5 null
null true
grand 6
```

Utiliser un optionnel sans test (`x + 1` quand `x` peut être `null`) est une **erreur de compilation** avec une aide.
Le test peut aussi se faire par sortie anticipée : `if x == null return end` puis `x` est utilisable.

## 6. Erreurs

```air-run
fun divide(a: Int, b: Int) -> Result[Int]
    if b == 0
        return Err("division par zéro")
    end
    return Ok(a / b)
end

fun twice(a: Int, b: Int) -> Result[Int]
    q = divide(a, b)?
    return Ok(q * 2)
end

match twice(8, 2)
    Ok(v) => echo("ok {v}")
    Err(m) => echo("erreur {m}")
end
output divide(9, 3), divide(1, 0).unwrap_or(-1)
try
    fail("boum")
catch e
    output "capturé : {e.message}"
end
try
    x = 10 / 0
    output x
catch e
    output "capturé : {e.message}"
end
```
```text
ok 8
Ok(3) -1
capturé : boum
capturé : division par zéro
```

- `Result[T]` : `Ok(v)` ou `Err(message)`. `expr?` renvoie l'erreur à l'appelant. Méthodes : `is_ok is_err unwrap
  unwrap_or(défaut) message`. `match` doit couvrir `Ok` et `Err`.
- `fail("message")` lève une erreur ; `try / catch e` la rattrape (`e.message`). Les erreurs d'exécution
  (division par zéro, indice hors limites, `unwrap` sur une erreur, fichier illisible) sont rattrapables aussi ;
  non rattrapées, elles affichent `Erreur d'exécution : ...` et quittent avec le code 1.
- `assert(condition, "message")`, `assert_eq(a, b)` (Int, Float, Bool, String) et `exit(code)`.

## 7. Blueprints et traits

```air-run
trait Named
    fun label() -> String
end

blueprint Animal implements Named
    name: String = "animal"
    legs: Int = 4

    fun label() -> String
        return "{name} ({legs} pattes)"
    end
end

blueprint Bird extends Animal
    legs: Int = 2

    fun label() -> String
        return "oiseau {name}"
    end
end

fun show(n: Named) -> String
    return n.label()
end

a = Animal.new(name: "Rex")
b = Bird.new(name: "Coco")
b.name = "Zoé"
zoo: List[Animal] = [a, b]
for z in zoo
    output z.label()
end
items: List[Named] = [a, b]
output show(b), items.length()
```
```text
Rex (4 pattes)
oiseau Zoé
oiseau Zoé 2
```

- Un `blueprint` a des **champs** (avec valeur par défaut éventuelle) et des **méthodes** ; on crée une instance
  avec `Nom.new(champ: valeur)`. Dans une méthode, les champs s'écrivent directement (`name`).
- `extends` : héritage simple ; une méthode redéfinie est appelée selon la classe réelle (**dispatch dynamique**).
- `trait` : liste de signatures. Un blueprint `implements` un ou plusieurs traits et doit toutes les fournir.
  Un trait est aussi un **type** : paramètre, variable, champ, liste, retour, et `Named?`.

## 8. Modules

```air
import math
import string
import list

output math.floor(2.7), string.pad_left("7", 3, "0"), list.sum([1, 2, 3])
```

- Modules standard : `io` (fichiers), `math`, `string`, `list`. Un module s'utilise avec son nom : `math.floor(x)`.
- Fichiers : `import "./utils"` ou `import "./utils" as u` (chemin relatif au fichier qui importe, `.air` facultatif).
  Seul ce qui est précédé de `export` est visible (`export fun`, `export const`, `export blueprint`, `export trait`) ;
  on écrit `utils.Type` pour un type. Un fichier n'est chargé qu'une fois ; les cycles d'imports sont refusés.
- Un fichier module ne contient que des fonctions, constantes, blueprints, traits et imports.

## 9. Outils

| Commande | Rôle |
|---|---|
| `air run f.air` | compile et exécute |
| `air build f.air [-o sortie]` | produit un exécutable |
| `air check f.air` | vérifie sans compiler |
| `air test <fichier\|dossier>` | exécute les fonctions `test_*` |
| `air repl` | console interactive |
| `air fmt [--check] <chemins>` | formate (outil Rust) |
| `airdoc` | génère la doc d'un module à partir des commentaires `##` (outil Ruby) |

Sans Rust : `python3 -m compiler run|check|build|test|repl`.

## 10. Mémoire

La mémoire est récupérée automatiquement (ramasse-miettes conservatif, Linux + gcc/clang). Voir `docs/memory.md`.

## 11. Mots réservés

`and as blueprint break catch const continue else end export extends false for fun if implements import in match
new not null or output return then trait true try unless while`

Noms de fonctions intégrées : `echo write print println debug info warn len str int float Ok Err fail assert assert_eq exit`.

**Affichage** : l'instruction **`output`** (sans parenthèses) est la façon recommandée d'afficher :
`output "Somme :", 2 + 3` affiche `Somme : 5` suivi d'un saut de ligne. `output` seul affiche une ligne vide.
Les parenthèses restent acceptées : `output("Somme :", 2 + 3)` est équivalent (sans arguments nommés).
Les fonctions `echo(...)`, `print(...)` et `println(...)` restent acceptées (même sémantique) ;
`write(...)` affiche sans saut de ligne. `output` est un mot réservé : nommez autrement vos variables.
**Diagnostics** : `debug(...)`, `info(...)` et `warn(...)` affichent avec un préfixe de niveau :
`debug("x =", 42)` affiche `[debug] x = 42` (même interpolation, plusieurs valeurs séparées par des virgules ;
`debug()` seul affiche `[debug]`).

## 12. Limites connues

Pas de génériques définis par l'utilisateur, d'`async`, de FFI, de threads ; clés de `Map` : `String` uniquement ;
pas de blueprint déclaré dans une fonction ; pas d'imports à points (`import net.http`) ; le ramasse-miettes
n'existe pas hors Linux + gcc/clang. Voir `ROADMAP.md`.
