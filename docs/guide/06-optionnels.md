# 6. Optionnels

## Le problème que ça règle

Dans beaucoup de langages, « pas de valeur » est représenté par une valeur spéciale qui se faufile
partout et plante le programme à un endroit sans rapport. AirLang rend le « pas de valeur » **visible
dans le type** : `T?` se lit « un T, ou rien ».

```air-run
x: Int? = null
putsOut x
putsOut x == null
x = 5
putsOut x
```
```text
null
true
5
```

## La règle d'or : tester avant d'utiliser

Utiliser un optionnel sans test est une **erreur de compilation**, avec l'aide qu'il faut :

```text
Erreur de type : `x` peut être null (`Int?`) : on ne peut pas l'utiliser ici
 --> exemple.air:2
  |
2 | echo(x + 1)
  |       ^
  |
  = aide : testez-la d'abord : `if x == null ... end` (puis `return`, `continue`...)
```

Le compilateur **suit les tests** : après un `if x != null` (ou une sortie anticipée sur
`x == null`), la valeur est utilisable sans risque.

```air-run
mot = "123"
nombre = mot.to_int()
if nombre == null
    putsOut "pas un nombre"
else
    putsOut "le double est {nombre * 2}"
end
```
```text
le double est 246
```

Version par sortie anticipée — tout ce qui suit le `if` sait que la valeur existe :

```air-run
fun double_si_nombre(mot: String) -> Int
    nombre = mot.to_int()
    if nombre == null
        return 0
    end
    return nombre * 2
end

putsOut double_si_nombre("21"), double_si_nombre("zz")
```
```text
42 0
```

## Écrire une fonction qui peut ne rien trouver

Le type de retour `T?` annonce honnêtement l'échec possible :

```air-run
fun trouver(liste: List[Int], cible: Int) -> Int?
    for i, v in liste
        if v == cible
            return i
        end
    end
    return null
end

position = trouver([4, 8, 15], 8)
if position != null
    putsOut "trouvé à l'indice {position}"
else
    putsOut "absent"
end

putsOut trouver([4, 8, 15], 99)
```
```text
trouvé à l'indice 1
null
```

## En pratique, ça sert à quoi ?

Vous avez déjà vu le type partout sans le savoir :

- `"42".to_int()` renvoie `Int?` : la chaîne n'est pas toujours un nombre.
- `m.get_or(clé, défaut)` existe pour ceux qui préfèrent une valeur de secours immédiate.
- Un champ `nom: String?` dans un blueprint dit que ce champ peut ne pas être rempli.

Le compilateur transforme un bug classique (utiliser un null par accident) en erreur de
compilation immédiate, sur la bonne ligne, avec la correction proposée.

## À retenir

- `T?` = « un T ou null » ; `null` n'existe pas hors des types optionnels.
- Pas de test, pas d'utilisation : le compilateur refuse et propose la correction.
- Après le test, la valeur s'utilise comme un `T` normal — sans déballage manuel.
- Prochain chapitre : [erreurs](07-erreurs.md).
