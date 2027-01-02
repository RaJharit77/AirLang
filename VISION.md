# Vision d’AirLang

> Simple comme respirer. Léger comme l’air.
>
> **Easy to learn, powerful to build, simple to maintain.**

AirLang est un langage de programmation indépendant, généraliste et durable. Il doit permettre à un débutant d’écrire son premier programme sans connaissance préalable des systèmes de types avancés, tout en donnant à un développeur expérimenté les outils nécessaires pour construire et maintenir des applications réelles.

## Mission

Rendre la programmation accessible sans simplifier le langage jusqu’à le rendre insuffisant pour les projets professionnels.

## Principes non négociables

- **Un seul langage** : une syntaxe, un compilateur et une spécification, sans dialecte beginner ou advanced.
- **Lisible par défaut** : la complexité doit être justifiée par un besoin concret.
- **Sûr par conception** : les erreurs sont détectées le plus tôt possible et expliquées actionablement.
- **Compilation native prévisible** : les programmes produisent des exécutables natifs dont le comportement est compréhensible.
- **Progressif** : les fonctionnalités avancées s’ajoutent sans rendre les programmes simples opaques.
- **Durable** : les releases sont reproductibles, les API sont documentées et la compatibilité est explicite.

## Indépendance

L’indépendance technique ne se limite pas au self-hosting. Elle comprend des builds reproductibles, des dépendances explicites, un écosystème ouvert et une gouvernance transparente. Le compilateur Rust reste la référence pendant que les outils et le compilateur AirLang progressent vers un bootstrap vérifiable.

## Publics et expériences

Les débutants disposent de tutoriels, d’exemples progressifs et de diagnostics pédagogiques. Les professionnels disposent de génériques, de modules, de packages, de mesures de performance et d’intégrations d’éditeur. Ces expériences partagent le même langage et le même compilateur.

## Politique d’évolution

Chaque fonctionnalité importante suit un cycle court : proposition ou RFC, spécification, implémentation, tests multiplateformes, documentation et release. Une fonctionnalité n’est pas annoncée comme disponible avant la fin de ce cycle.

`ROADMAP.md` décrit les phases de travail. `docs/propositions.md` reste un espace de réflexion et de propositions, sans engagement implicite de publication.

## Critères de réussite

- premier programme exécutable en moins de cinq minutes ;
- exemples officiels testés en CI ;
- plateformes annoncées réellement validées ;
- releases reproductibles et benchmarks comparables ;
- diagnostics compréhensibles par des débutants ;
- projets réels construits avec AirLang ;
- bootstrap complet seulement lorsqu’il est reproductible et testé.
