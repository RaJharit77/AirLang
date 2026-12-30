# net

Sockets TCP synchrones pour les applications réseau.
Import : `import net`

> Généré par `tools/airdoc.rb` depuis `stdlib/net.air` — ne pas modifier à la main.

## `connect`

```air
fun connect(host: String, port: Int) -> Int
```

Ouvre une connexion TCP et retourne son descripteur.

```air
socket = net.connect("127.0.0.1", 8080)
```

## `connect_service`

```air
fun connect_service(host: String, port: String) -> Int
```

Ouvre une connexion TCP avec un service ou un port textuel.

## `send`

```air
fun send(socket: Int, data: String) -> Int
```

Envoie toutes les données et retourne le nombre d’octets écrits.

## `recv`

```air
fun recv(socket: Int, max_bytes: Int) -> String
```

Réceptionne au plus `max_bytes` octets ; une chaîne vide signale la fin de flux.

## `close`

```air
fun close(socket: Int)
```

Ferme le descripteur TCP.
