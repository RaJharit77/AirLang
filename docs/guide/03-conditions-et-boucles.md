# 3. Conditions et boucles

## if / else if / else

Chaque bloc se termine par `end` — pas d'accolades, l'indentation est là pour vous lire.

```air-run
note = 14
if note >= 16
    putsOut "très bien"
else if note >= 10
    putsOut "admis"
else
    putsOut "insuffisant"
end
```
```text
admis
```

`unless` est un `if` inversé : il exécute le bloc quand la condition est **fausse**.

```air-run
solde = 0
unless solde > 0
    putsOut "compte vide"
end
```
```text
compte vide
```

Sur une seule ligne, `if … then … end` donne une valeur — pratique pour choisir entre deux résultats :

```air-run
moyenne = 11.5
mention = if moyenne >= 10 then "admis" else "refusé" end
putsOut mention
```
```text
admis
```

## for : parcourir

`for` parcourt une liste, un intervalle `a..b` (b **exclu**) ou les caractères d'une chaîne.

```air-run
for i in 1..4
    putsOut "tour {i}"
end

fruits = ["pomme", "poire"]
for fruit in fruits
    putsOut "- {fruit}"
end

for i, fruit in fruits
    putsOut "{i}. {fruit}"
end

for lettre in "abc"
    putsOut lettre
end
```
```text
tour 1
tour 2
tour 3
- pomme
- poire
0. pomme
1. poire
a
b
c
```

## while

```air-run
compteur = 3
while compteur > 0
    putsOut "décompte {compteur}"
    compteur -= 1
end
```
```text
décompte 3
décompte 2
décompte 1
```

`break` sort de la boucle, `continue` passe à l'itération suivante — dans `for` comme dans `while`.

```air-run
total = 0
for i in 1..100
    if i % 2 == 0
        continue
    end
    if total > 20
        break
    end
    total += i
end
putsOut total
```
```text
25
```

## match : choisir selon une valeur

`match` compare une valeur à des motifs ; `_` est le cas par défaut. C'est aussi une **expression** :
chaque bras peut donner une valeur.

```air-run
commande = "stop"
match commande
    "go" => echo("on avance")
    "stop" => echo("on s'arrête")
    _ => echo("commande inconnue")
end

nombre = 42
categorie = match nombre
    0 => "nul"
    42 => "réponse à tout"
    _ => "quelconque"
end
putsOut categorie
```
```text
on s'arrête
réponse à tout
```

Chaque bras peut contenir plusieurs instructions, et `match` sait aussi décomposer `Ok(v)` / `Err(m)`
(chapitre 7).

## À retenir

- Les blocs se terminent par `end` ; `unless` = « si pas » ; `if … then … else … end` pour une valeur.
- `a..b` exclut `b` ; `for i, v in liste` donne aussi l'indice.
- `match` remplace les longues chaînes de `else if` sur une même valeur.
- Prochain chapitre : [fonctions](04-fonctions.md).
