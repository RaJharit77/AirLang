# 1. Démarrer

## Installer

Installez `wind` avec [Rust](https://rustup.rs), puis installez le SDK AirLang. gcc ou clang sera nécessaire uniquement pour compiler vos programmes.

```bash
cargo install --git https://github.com/RaJharit77/AirLang wind
wind install
wind doctor
```

Vérifiez l'installation :

```bash
air version
# air 2.12.0
```

## Votre premier programme

Créez un fichier `bonjour.air` :

```air
nom = "Monde"
output "Bonjour, {nom} !"

for i in 1..3
    output "Itération {i}"
end
```

Lancez-le :

```bash
air run bonjour.air
```

```text
Bonjour, Monde !
Itération 1
Itération 2
Itération 3
```

C'est tout ce qu'il faut pour démarrer : pas de `public static void`, pas de point-virgule,
pas de déclaration de type obligatoire. Les blocs se terminent par `end`, `#` commence un commentaire.

## Les commandes

| Commande | Rôle |
|---|---|
| `air run fichier.air` | compile et exécute directement |
| `air build fichier.air -o programme` | produit un binaire natif autonome |
| `air check fichier.air` | vérifie le programme sans le compiler (idéal dans un éditeur) |
| `air emit-c fichier.air` | affiche le code C généré (par curiosité ou débogage) |
| `air test dossier/` | lance les tests intégrés (chapitre 10) |
| `air fmt fichier.air` | formate le code |

Un programme compilé avec `air build` est un exécutable normal : il ne dépend plus d'AirLang,
vous pouvez le copier et l'exécuter partout où le binaire fonctionne.

## À retenir

- `air run` pour essayer, `air build` pour distribuer, `air check` pour vérifier.
- Un programme AirLang est une suite d'instructions : pas de cérémonie, le premier programme tient en deux lignes.
- Prochain chapitre : [variables et types](02-variables-et-types.md).
