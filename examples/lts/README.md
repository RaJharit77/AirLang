# Exemples AirLang LTS

Ces programmes illustrent la syntaxe 1.x sans changement de langage. Ils sont exécutables avec `air run` et leurs sorties sont comparées dans le harness LTS.

| Niveau | Programme | Concepts |
|---|---|---|
| Simple | `simple/hello.air` | affichage, interpolation et boucle |
| Simple | `simple/variables.air` | types, affectation et condition |
| Moyen | `medium/calculator.air` | fonctions, `Result`, `match` et module `math` |
| Moyen | `medium/inventory.air` | blueprint, liste et calcul |
| Complexe | `complex/report.air` | trait, blueprints, héritage, liste et `Result` |
| Annexe | `extra/collections.air` | listes, chaînes et maps |
| Annexe | `extra/modules/main.air` | import de fichier et blueprint exporté |

Pour vérifier tous les programmes :

```bash
cargo test -p air --test lts_examples
```

Le guide de style associé est [`docs/style-guide.md`](../../docs/style-guide.md), et la politique de compatibilité est [`docs/lts.md`](../../docs/lts.md).
