# Dépendances AirLang

Cette page distingue les dépendances réellement utilisées des fonctionnalités qui restent à implémenter.

## Compilateur, `wind`, `gust` et `blast`

- Le compilateur Rust utilise la bibliothèque standard Rust, sans crate tierce.
- Le C++ n’est pas une dépendance de la chaîne actuelle ; voir [Analyse de compatibilité C++](cpp-feasibility.md).
- La génération de programmes natifs nécessite un compilateur C (`gcc`, `clang` ou MinGW-w64), la bibliothèque mathématique système `libm` et, sous Unix, `pthread` pour le module de concurrence.
- `wind` utilise uniquement la bibliothèque standard Rust, sans crate tierce, pour le repli natif de gestion des paquets ; `gust` réutilise ce moteur pour installer le SDK multiplateforme.
- `wind install-deps` installe les paquets déclarés dans `project.air` ; `--all` installe aussi tous les paquets AirLang embarqués.
- `blast` utilise la section `[optional]` de `project.air`, sans modifier `[packages]` ; ses commandes sont natives Rust et ne nécessitent pas `air`.
- `blast` est copié dans les nouvelles archives lorsqu’il est présent ; les archives anciennes sans `blast` restent installables.
- `gust fix` réinstalle la version détectée pour réparer le SDK sans modifier les dépendances du projet.
- Lorsque `air` est disponible, `wind` exécute aussi son cœur de paquets `wind/core.air` en AirLang ; ce chemin utilise les modules standard `io` et ne demande aucune dépendance externe.
- Le téléchargement par `gust` nécessite `curl`, `wget` ou PowerShell, ainsi que `tar` ou l’archiveur natif du système.

## Réseau et HTTP

- Les modules `net` et `http` utilisent les sockets du système d’exploitation.
- Sous Windows, le linkage utilise la bibliothèque système `ws2_32` ; sous Linux et macOS, les sockets font partie de l’API système standard.
- Le client actuel supporte HTTP/1.0 en clair, avec une réponse maximale de 16 Mio et un timeout de réception/envoi socket de 30 secondes. Les URL avec espaces ou caractères de contrôle sont refusées.
- HTTPS/TLS, les redirections, le chunked transfer encoding et un client HTTP complet nécessitent encore une bibliothèque TLS/HTTP et son linkage sur chaque plateforme. Ils ne sont pas déclarés installés.

## Concurrence et self-hosting

- `concurrency.spawn` et `concurrency.join` supportent uniquement `Fun[Int, Int]` ; ils utilisent `pthread` sous Unix et `CreateThread` sous Windows.
- Les fonctions threadées doivent être pures : pas d’allocation AirLang ni de données mutables partagées avec le thread principal. L’async/await, l’annulation et les fonctions génériques ne sont pas encore disponibles.
- Le compilateur principal reste en Rust. Les outils AirLang existants ne constituent pas encore un bootstrap complet du compilateur.

Les dépendances ajoutées ou modifiées dans une PR doivent être accompagnées de leur commande de linkage et d’un test sur les plateformes concernées.
