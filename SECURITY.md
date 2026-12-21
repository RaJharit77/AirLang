# Politique de sécurité

## Versions concernées

Seule la **dernière version publiée** est prise en charge par les correctifs de sécurité.

| Version | Prise en charge |
|---|---|
| 2.x (dernière publiée) | ✅ correctifs de sécurité |
| versions antérieures (1.x et 2.x anciennes) | ❌ mettez à jour |

## Périmètre

Le projet se compose de :

- le **compilateur Rust** (`tools/air/src/airc/`) et la CLI `air` ;
- le **runtime C** (`runtime/`) et la **bibliothèque standard** (`stdlib/`), embarqués dans les
  programmes compilés ;
- le **compilateur Python de référence** (`compiler/`), conservé à titre de comparaison ;
- les outils auxiliaires (`tools/airdoc.rb`, formateur, tests).

Sont particulièrement sensibles :

- les programmes C générés : tout moyen pour un programme AirLang d'écrire hors des limites
  (indices, slices, clés de map, chaînes) doit produire une erreur d'exécution rattrapable, jamais
  un comportement indéfini ;
- le chargement des **modules importés** (`import "./fichier"`) : un projet importé depuis une
  source non fiable exécute du code au moment de la compilation (`air run`, `air build`, `air test`)
  — ne compilez que des projets dont vous faites confiance aux fichiers `.air` ;
- l'invocation du **compilateur C** (`gcc` / `clang`) avec des fichiers temporaires ;
- `@native("symbole_c")`, qui déclare des liens vers du code C arbitraire.

## Signaler une vulnérabilité

**N'ouvrez pas d'issue publique pour un problème de sécurité.**

Signalez de façon privée via GitHub : onglet **Security → Report a vulnerability**
([Private vulnerability reporting](https://github.com/RaJharit77/AirLang/security/advisories/new))
du dépôt [RaJharit77/AirLang](https://github.com/RaJharit77/AirLang). Si cette option n'est pas
disponible, contactez directement un mainteneur du dépôt.

Merci d'inclure, quand c'est possible :

- le type de problème et son impact concret ;
- un programme `.air` minimal qui le déclenche, plus la commande exacte (`air run`, `air build`…) ;
- la version d'`air` (`air version`) et du compilateur C utilisé ;
- une proposition de correction, si vous en avez une.

## Délais et divulgation

- Accusé de réception sous **7 jours**.
- Évaluation et correctif visés sous **30 jours** pour les problèmes critiques, sinon sous 90 jours.
- Une **advisory GitHub** est publiée avec le correctif ; le rapporteur est crédité (sauf demande
  contraire), et nous demandons de coordonner la divulgation publique après la publication du
  correctif.

## Mesures d'atténuation immédiates

En attendant un correctif : utilisez la dernière version publiée, évitez de compiler des projets
tiers non vérifiés, et préférez `air check` à `air run` pour examiner du code inconnu (aucune
exécution, aucune génération de binaire).
