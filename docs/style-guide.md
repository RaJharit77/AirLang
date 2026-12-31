# Guide de lisibilité AirLang

Ce guide documente les conventions déjà supportées par AirLang 1.x. Il ne propose aucune modification de syntaxe.

## Principes

- Privilégier des noms explicites en `snake_case` pour les variables et fonctions.
- Utiliser `PascalCase` pour les blueprints et traits.
- Indenter les blocs avec quatre espaces et terminer chaque bloc par `end`.
- Préférer `output` pour afficher un résultat et `return` pour une valeur de fonction.
- Garder les fonctions courtes et nommer les étapes importantes avec des commentaires `#`.
- Utiliser l’interpolation pour combiner du texte et des valeurs : `"Bonjour, {name}"`.
- Gérer les erreurs avec `Result`, `try`/`catch` plutôt que de masquer les échecs.

## Exemple simple

```air
name = "Monde"
output "Bonjour, {name} !"
```

## Exemple moyen

```air
fun double(value: Int) -> Int
    return value * 2
end

for value in 1..4
    output "{value} → {double(value)}"
end
```

## Exemple complexe

Les blueprints, traits, modules et `Result` doivent rester lisibles : un champ ou une opération par ligne, des noms de domaine explicites et des exemples complets dans [`examples/lts`](../examples/lts/).

## Vérification

Les programmes de ce guide sont des illustrations de style. Les programmes exécutables de [`examples/lts`](../examples/lts/) sont vérifiés par le harness LTS.
