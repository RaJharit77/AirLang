# 8. Blueprints et traits

AirLang est un langage **orienté objet** : les objets se déclarent avec `blueprint`, héritent avec
`extends` et respectent des contrats avec `implements`.

## Un blueprint : champs + méthodes

Un blueprint décrit une catégorie d'objets. Chaque champ peut avoir une valeur par défaut ;
on crée une instance avec `Nom.new(champ: valeur)` — les arguments sont nommés, donc lisibles.

```air-run
blueprint Compte
    titulaire: String
    solde: Float = 0.0

    fun deposer(montant: Float)
        solde += montant
    end

    fun decrire() -> String
        return "Compte de {titulaire} : {solde}"
    end
end

compte = Compte.new(titulaire: "Ada")
compte.deposer(100.0)
putsOut compte.decrire()
compte.solde = 250.0
putsOut compte.solde
```
```text
Compte de Ada : 100.0
250.0
```

Dans une méthode, les champs s'écrivent **directement** (`titulaire`, `solde`) : pas de `this.` ni
de `self.` à répéter à chaque ligne.

## extends : l'héritage

Un blueprint enfant hérite des champs et méthodes de son parent, peut ajouter les siens et
**redéfinir** des méthodes. La méthode appelée est toujours celle de la **classe réelle** de
l'objet (dispatch dynamique) :

```air-run
blueprint Compte
    titulaire: String
    solde: Float = 0.0

    fun decrire() -> String
        return "Compte de {titulaire} : {solde}"
    end
end

blueprint CompteEpargne extends Compte
    taux: Float = 0.02

    fun decrire() -> String
        return "Épargne de {titulaire} : {solde} ({taux})"
    end
end

portefeuille: List[Compte] = [
    Compte.new(titulaire: "Ada", solde: 100.0),
    CompteEpargne.new(titulaire: "Alan", solde: 500.0)
]
for c in portefeuille
    putsOut c.decrire()
end
```
```text
Compte de Ada : 100.0
Épargne de Alan : 500.0 (0.02)
```

La liste est déclarée `List[Compte]`, mais chaque objet garde son comportement propre : c'est le
fondement du polymorphisme.

## trait : le contrat

Un `trait` liste des signatures qu'un blueprint s'engage à fournir. Il sert de **type** : on peut
écrire un paramètre, un champ ou une liste de type trait, et n'importe quel blueprint qui
l'implémente passera.

```air-run
trait Descriptible
    fun decrire() -> String
end

blueprint Compte implements Descriptible
    titulaire: String = "?"

    fun decrire() -> String
        return "Compte de {titulaire}"
    end
end

blueprint Produit implements Descriptible
    nom: String = "?"

    fun decrire() -> String
        return "Produit : {nom}"
    end
end

fun afficher_tout(elements: List[Descriptible])
    for e in elements
        putsOut e.decrire()
    end
end

afficher_tout([Compte.new(titulaire: "Ada"), Produit.new(nom: "Café")])
```
```text
Compte de Ada
Produit : Café
```

Si un blueprint oublie une méthode du trait, c'est une erreur de compilation — le contrat est
vérifié, pas espéré. Un trait est aussi utilisable en optionnel (`Descriptible?`).

## Un exemple complet

```air-run
blueprint Animal
    nom: String = "animal"
    pattes: Int = 4

    fun presenter() -> String
        return "{nom} ({pattes} pattes)"
    end
end

blueprint Oiseau extends Animal
    pattes: Int = 2

    fun presenter() -> String
        return "{nom} vole"
    end
end

zoo: List[Animal] = [Animal.new(nom: "Rex"), Oiseau.new(nom: "Coco")]
for animal in zoo
    putsOut animal.presenter()
end
```
```text
Rex (4 pattes)
Coco vole
```

## À retenir

- `blueprint` = champs + méthodes ; `Nom.new(champ: valeur)` pour instancier ; champs écrits
  directement dans les méthodes.
- `extends` pour l'héritage simple, redéfinition appelée selon la classe réelle.
- `trait` = contrat vérifié à la compilation, utilisable comme type partout.
- Prochain chapitre : [modules](09-modules.md).
