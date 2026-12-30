# Self-hosting AirLang

Les outils de `selfhost/` sont écrits en AirLang et exécutés par la CI avec le compilateur Rust. `airstats.air` couvre maintenant aussi les modules `net`, `http` et `concurrency`.

Cette étape ne signifie pas que le compilateur principal est auto-hébergé. Le bootstrap complet reste à faire :

1. écrire en AirLang les parties du front end nécessaires à un premier programme ;
2. faire compiler ce sous-ensemble par `air`, puis par le compilateur auto-hébergé ;
3. ajouter une CI de bootstrap qui compare les sorties des deux compilateurs ;
4. étendre le sous-ensemble jusqu’au compilateur complet, sans contourner les tests Rust.

Les dépendances et les limites actuelles sont documentées dans `docs/dependencies.md`.
