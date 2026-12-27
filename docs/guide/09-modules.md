# 9. Modules

## La bibliothèque standard

Quatre modules livrés avec le langage : `io` (fichiers), `math`, `string`, `list`. On importe puis
on préfixe par le nom du module — impossible de confondre d'où vient une fonction.

```air-run
import io
import math
import string
import list

putsOut math.sqrt(16.0), math.floor(2.7), math.max(3, 9)
putsOut string.pad_left("7", 3, "0")
putsOut list.sum([1, 2, 3])
```
```text
4.0 2.0 9.0
007
6
```

Chaque fonction est documentée dans [docs/stdlib/](../stdlib/) (`io.md`, `math.md`, `string.md`,
`list.md`).

## Fichiers avec io

```air-run
import io

io.write("notes.txt", "12\n15\n9\n")
putsOut io.exists("notes.txt")
contenu = io.read("notes.txt")
putsOut contenu.length() > 0
io.delete("notes.txt")
putsOut io.exists("notes.txt")
```
```text
true
true
false
```

`io.read(path) -> String`, `io.write(path, contenu) -> Bool`, `io.lines(path) -> List[String]`,
`io.append`, `io.exists`, `io.delete` — et `io.input("prompt")` lit une ligne au clavier.

## Vos propres modules

Un fichier `.air` peut servir de module. Seul ce qui est précédé de `export` est visible de
l'extérieur — le reste reste privé, sans effort.

`geometrie.air` :

```air
export const PI_APPROX = 3.14159

export fun aire_cercle(r: Float) -> Float
    return PI_APPROX * r * r
end

fun internal_log(message: String)
    putsOut "[debug] {message}"
end
```

`menu.air`, à côté :

```air
import "./geometrie" as geo

putsOut geo.aire_cercle(2.0)
```

```text
12.56636
```

Règles à connaître :

- Le chemin est **relatif au fichier qui importe** ; le `.air` final est facultatif.
- `as` renomme le module (`geo.aire_cercle(...)`).
- Sans `export`, une fonction ou une constante est privée : `internal_log` ne serait pas accessible.
- Les blueprints et traits s'exportent aussi (`export blueprint`, `export trait`) ; on les utilise
  alors via `geo.NomDuType`.
- Un fichier n'est chargé qu'une fois ; les **cycles d'imports** sont refusés avec une erreur claire.
- Un module ne contient que des fonctions, constantes, blueprints, traits et imports — pas de code
  au milieu du fichier.

## À retenir

- `import math` pour la stdlib, `import "./fichier" as nom` pour vos modules.
- `export` décide ce qui est public ; tout le reste est privé.
- Prochain chapitre : [tests et outils](10-tests-et-outils.md).
