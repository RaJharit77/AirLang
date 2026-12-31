# blast

`blast` est le second installateur de paquets AirLang, réservé aux dépendances optionnelles d’un projet. Il utilise le moteur Rust de `wind` et les mêmes paquets embarqués, sans crate Rust tiers ni compilateur `air` requis.

## Manifeste

Les dépendances obligatoires restent dans `[packages]` ; `blast` utilise `[optional]` :

```text
[packages]
json = "1.0.0"

[optional]
mathx = "1.0.0"
csv = "1.0.0"
```

Les paquets optionnels sont copiés dans `air_modules/` et peuvent être importés comme les autres modules AirLang. Ils ne sont installés que lorsque vous le demandez.

## Commandes

```bash
blast packages
blast add mathx
blast install csv
blast install-deps
blast remove mathx
```

`blast install` est un alias de `blast add`. `blast install-deps` installe toutes les entrées de `[optional]`. La suppression d’un paquet optionnel preserve le fichier et l’entrée `[packages]` si le même paquet est obligatoire.

## Compatibilité

`wind` conserve la gestion des dépendances obligatoires et son cœur AirLang. `blast` est inclus dans les nouvelles archives SDK lorsqu’il est compilé ; les archives plus anciennes sans `blast` restent acceptées par les installateurs.

## Vérification

```bash
cargo test -p blast
make blast
```
