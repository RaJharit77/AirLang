# http

Client HTTP/1.0 synchrone, limité aux URL `http://`.
Import : `import http`

> Généré par `tools/airdoc.rb` depuis `stdlib/http.air` — ne pas modifier à la main.

## `get`

```air
fun get(url: String) -> String
```

Effectue un GET et retourne la réponse HTTP brute, en-têtes compris. La réponse est limitée à 16 Mio. Les opérations de réception/envoi des sockets ont un timeout de 30 secondes. HTTPS nécessite un client TLS à ajouter.

## `status`

```air
fun status(response: String) -> Int
```

Extrait le code de statut, ou 0 si la réponse est invalide.

## `body`

```air
fun body(response: String) -> String
```

Extrait le corps après le séparateur d’en-têtes HTTP.
