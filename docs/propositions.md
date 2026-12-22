# Propositions d'évolution — AirLang pour les débutants, les experts et les IA

> Ce document **propose** ; il ne promet rien. Rien ici n'est figé dans la syntaxe tant que ce n'est
> pas accepté dans [ROADMAP.md](../ROADMAP.md) puis implémenté et testé. Les priorités « Après la
> 1.0 » de la roadmap restent la base (génériques, clés de map, REPL, stdlib) ; ce document les
> prolonge en les classant par **public visé**. Pour la comparaison avec les autres langages et les
> propositions les plus différenciantes, voir [differentiation.md](differentiation.md).

Fil conducteur : une fonctionnalité n'est acceptée que si elle rend le langage **plus facile à
comprendre** — pour une personne qui débute, pour une personne expérimentée, ou pour un programme
(outil ou IA) qui lit et écrit du AirLang. Une fonctionnalité qui aide un public sans compliquer les
deux autres passe avant.

---

## 1. Pour les débutants

L'objectif : que le premier programme fonctionne en moins de cinq minutes, et que chaque erreur
soit une leçon, pas un mur.

### 1.1 `air explain` — les erreurs expliquées en mots simples

Aujourd'hui les erreurs donnent déjà ligne, colonne, extrait et une aide. Proposition : une couche
au-dessus qui réexplique l'erreur avec un mini-cours de trois lignes et un exemple complet avant/après.

```bash
air explain             # réexplique la dernière erreur rencontrée dans le dossier
air check --explain f.air
```

Le contenu pédagogique serait dérivé des codes d'erreur (§3.2) : chaque code a sa fiche, testée
comme la documentation.

### 1.2 `air check --show-types` — voir les types inférés

Le typage progressif cache le travail du compilateur, ce qui embrouille quand une erreur de type
apparaît. Afficher le type inféré de chaque variable (annoté dans le source ou en tableau) rend
l'inférence **visible** et enseigne les types au passage.

### 1.3 Blueprints déclarés dans une fonction

Déjà en roadmap (« Après la 1.0 »). Pour un débutant qui écrit un petit programme dans un seul
fichier, devoir sortir son type utilitaire en tête de fichier est une cérémonie inutile. Le
lever, avec la même règle de capture que les fonctions imbriquées.

### 1.4 `air tour` — le guide exécutable intégré

Le [guide du langage](guide/README.md) contient 42 exemples vérifiés. Les embarquer dans la CLI :
`air tour` affiche le chapitre courant, l'exécute, propose une petite modification à essayer, puis
passe au suivant. Le guide et la CLI ne peuvent alors plus se désynchroniser, puisque c'est le même
contenu.

### 1.5 `assert_eq` pour tous les types

`assert_eq` refuse aujourd'hui les listes et les maps. Les débutants testent d'abord des listes
(`assert_eq(trier([3, 1]), [1, 2, 3])`). Étendre la comparaison aux types composés supprime une
frustration fréquente sans toucher à la sémantique du langage.

### 1.6 Messages « presque ça » (did you mean)

`printe("bonjour")` → « fonction inconnue `printe` — vouliez-vous dire `print` ? ». La distance
d'édition est déjà calculable dans le compilateur ; c'est l'amélioration au rapport effort/bénéfice
la plus élevée pour les erreurs de frappe.

---

## 2. Pour les experts

L'objectif : qu'AirLang reste petit, mais qu'on puisse y écrire des programmes structurés de
plusieurs milliers de lignes sans se battre avec le langage.

### 2.1 Génériques définis par l'utilisateur

Déjà priorité n°1 en roadmap. `List[T]` et `Map[String, T]` existent : les déclarer soi-même
(`type Paire[K, V]`, `fun premier(xs: List[T]) -> T`) est la suite logique. Sans cela, les
bibliothèques dupliquent leur code par type. À coupler avec les clés de map non-String.

### 2.2 Clés de `Map` non String

`Map[Int, T]` et `Map[T, T]` (types hachables). Les enums du §2.3 en sont le cas d'usage naturel
(`Map[Statut, String]` pour les libellés).

### 2.3 Types somme (enums) et motifs structurés

```air
enum Forme
    Cercle(rayon: Float)
    Rectangle(largeur: Float, hauteur: Float)
end

fun aire(f: Forme) -> Float
    match f
        Cercle(r) => 3.14159 * r * r
        Rectangle(l, h) => l * h
    end
end
```

C'est la généralisation naturelle de `match` (qui accepte déjà littéraux, `Ok(v)`, `Err(m)`) et de
`Result`. Avec l'exhaustivité vérifiée à la compilation — la garantie qui fait la valeur de `match`
sur `Result` — c'est la plus grosse avancée d'expressivité sans ajouter de complexité à la lecture.

### 2.4 Traits avec implémentations par défaut

Un trait pourrait fournir un corps par défaut pour certaines méthodes, réutilisable par tous les
blueprints qui l'implémentent. Réduit la duplication sans héritage multiple, reste vérifié à la
compilation.

### 2.5 Modules imbriqués et imports à points

`import net.http` (un dossier `net/` contenant `http.air`). Aujourd'hui seul un chemin de fichier
relatif est possible ; les bibliothèques de taille moyenne manquent d'espace de noms. Conserver la
règle actuelle (relatif au fichier qui importe) et ajouter la résolution par dossier.

### 2.6 LSP et intégration éditeur de première classe

Une extension VS Code existe déjà ; un LSP officiel (diagnostics à la frappe, complétion, survol de
type) en ferait profiter tous les éditeurs. Le compilateur Rust est structuré pour : lexer, parser
et typechecker sont des bibliothèques séparées de la CLI.

### 2.7 Mesures de performance honnêtes

`air build --measure` : temps de compilation, taille du binaire, temps d'exécution et mémoire du
programme. Les experts décident avec des chiffres, et les régressions de performance du compilateur
deviennent visibles dans la CI.

---

## 3. Pour les IA (et tous les outils qui lisent du code)

AirLang a des atouts naturels pour être écrit et relu par des IA : syntaxe à blocs `end` sans
ambiguïté, zéro conversion implicite, erreurs structurées, gel de la syntaxe. L'objectif est de
rendre la boucle **écrire → vérifier → corriger** entièrement automatisable.

### 3.1 Diagnostics en JSON : `air check --format json`

```json
{
  "diagnostics": [{
    "code": "AIR-E-0402",
    "message": "impossible d'ajouter `String` et `Int`",
    "file": "exemple.air",
    "line": 2, "column": 12,
    "excerpt": "print(\"n=\" + 1)",
    "help": "utilisez l'interpolation, ex : \"texte {valeur}\"",
    "severity": "error"
  }]
}
```

C'est la proposition à plus fort impact : une IA qui compile n'a plus à analyser du texte coloré et
formaté pour les humains. Même code stable, même champ `help` — la correction devient un
appariement, pas une devinette.

### 3.2 Codes d'erreur stables (`AIR-E-XXXX`)

Chaque erreur reçoit un identifiant permanent, documenté dans `docs/errors.md` (fiche par code :
message type, cause, correction, exemple). Stables **entre versions** et garantis par la politique
de compatibilité, au même titre que la syntaxe. Une IA peut alors mémoriser « AIR-E-0402 →
interpolation » une fois pour toutes.

### 3.3 `air parse --json` — l'AST exporté

Exposer l'arbre syntaxique complet en JSON. Un outil ou une IA peut alors analyser, transformer ou
générer du AirLang via une structure vérifiée, au lieu d'approximer avec des expressions
régulières. Le compilateur possède déjà cette structure ; il s'agit de la sérialiser.

### 3.4 Sortie reproductible et ordre stable

Garantir qu'un même programme produit **toujours** les mêmes diagnostics dans le même ordre
(notamment l'ordre des erreurs de type, aujourd'hui dépendant de l'ordre interne de collections).
Sans déterminisme, un agent qui corrige une erreur peut voir les erreurs suivantes changer
d'explication d'une exécution à l'autre.

### 3.5 Le guide et la spec vérifiés par la CI

Les 42 exemples du guide sont vérifiés manuellement à chaque publication ; les intégrer au harnais
de tests (comme les blocs `air-run` de la spec, déjà testés par `tests/test_spec.py`). Une IA qui
apprend le langage sur des documents auto-vérifiés n'apprend jamais un exemple périmé.

### 3.6 Version de syntaxe déclarée en tête de fichier

```air
#! air 2.1
```

Facultatif et silencieux s'il correspond ; sinon, message clair : « ce fichier demande air 2.3,
vous avez air 2.1 » — avec la liste exacte des fonctionnalités plus récentes utilisées. Une IA
génère du code pour une version cible et le sait vérifié ; l'humain comprend immédiatement un
échec de version.

### 3.7 `air doc` — documentation machine-lisible de tout module

`airdoc` (Ruby) génère déjà la doc stdlib depuis les commentaires `##`. L'intégrer à la CLI Rust
(`air doc module.air`) et y ajouter un mode JSON (signatures, doc, exemples) : une IA découvre
l'API d'un module sans lire son code source, exactement comme un humain lit la référence.

---

## 4. Récapitulatif et priorités suggérées

| # | Proposition | Public | Effort | Valeur |
|---|---|---|---|---|
| 3.1 | Diagnostics JSON | IA, outils | moyen | très haute |
| 1.6 | Erreurs « vouliez-vous dire… » | débutants | faible | haute |
| 1.5 | `assert_eq` étendu | débutants | faible | haute |
| 3.2 | Codes d'erreur stables | IA, tous | moyen | haute |
| 3.5 | Guide vérifié en CI | IA, tous | faible | haute |
| 2.1 | Génériques utilisateur | experts | élevé | très haute |
| 2.3 | Enums + motifs structurés | experts | élevé | très haute |
| 1.1 | `air explain` | débutants | moyen | haute |
| 1.2 | `--show-types` | débutants | faible | moyenne |
| 1.3 | Blueprints dans une fonction | débutants | moyen | moyenne |
| 1.4 | `air tour` | débutants | moyen | moyenne |
| 2.2 | Clés de map non String | experts | moyen | haute |
| 2.4 | Traits par défaut | experts | moyen | moyenne |
| 2.5 | Imports à points | experts | moyen | moyenne |
| 2.6 | LSP | experts, tous | élevé | haute |
| 2.7 | `--measure` | experts | faible | moyenne |
| 3.3 | `air parse --json` | IA, outils | faible | moyenne |
| 3.4 | Sortie déterministe | IA | faible | moyenne |
| 3.6 | Version de syntaxe | IA | faible | moyenne |
| 3.7 | `air doc` | IA, tous | moyen | moyenne |

Prochaine étape proposée : choisir trois à cinq lignes de ce tableau, les discuter, puis les
déplacer vers la section « Après la 1.0 » de [ROADMAP.md](../ROADMAP.md) avec un jalon de version.
