# AirLang sur GitHub : nom et couleur du langage

Grâce au fichier `.gitattributes` (`*.air linguist-language=AirLang`), GitHub
affiche **AirLang** dans la barre des langages du dépôt dès que ce fichier est sur `main`.

## Obtenir la couleur turquoise (turquoise `#40E0D0`)

La couleur d'un langage dans la barre GitHub est définie en amont, dans
[languages.yml de github-linguist](https://github.com/github-linguist/linguist/blob/main/lib/linguist/languages.yml).
C'est une contribution à un projet open source tiers : une fois fusionnée, tous les
dépôts AirLang du monde passent en turquoise.

Étapes (5 minutes) :

1. Forkez `github-linguist/linguist` puis éditez `lib/linguist/languages.yml`.
2. Ajoutez cette entrée, par ordre alphabétique (entre `Air` et `Alef`) :

```yaml
AirLang:
  type: programming
  color: "#40E0D0"
  extensions:
    - ".air"
  tm_scope: source.air
  ace_mode: text
  language_id: 0
```

3. `language_id` : prenez un identifiant libre (le plus grand de `languages.yml` + 1).
4. Ouvrez une PR vers `github-linguist/linguist` avec un lien vers ce dépôt comme exemple.
5. Une fois fusionnée et déployée par GitHub, la barre des langages affiche AirLang en turquoise.

En attendant, le nom « AirLang » s'affiche déjà correctement (gris par défaut).
