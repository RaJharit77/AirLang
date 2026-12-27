# time

Temps : horloges, durées, pauses et formatage de dates.
Import : `import time`

> Généré par `tools/airdoc.rb` depuis `stdlib/time.air` — ne pas modifier à la main.

## `now`

```air
fun now() -> Int
```

Retourne l'heure actuelle en secondes depuis le 1er janvier 1970 (UTC).

```air
t = time.now()
```

## `now_ms`

```air
fun now_ms() -> Int
```

Retourne l'heure actuelle en millisecondes depuis le 1er janvier 1970 (UTC).

```air
t = time.now_ms()
```

## `monotonic`

```air
fun monotonic() -> Float
```

Retourne une horloge monotone en secondes (ne recule jamais) : idéale pour mesurer une durée.

```air
debut = time.monotonic()
```

## `sleep`

```air
fun sleep(seconds: Float)
```

Suspend l'exécution pendant le nombre de secondes indiqué (peut être fractionnaire).

```air
time.sleep(0.5)
```

## `sleep_ms`

```air
fun sleep_ms(ms: Int)
```

Met le programme en pause pendant `ms` millisecondes.

```air
time.sleep_ms(250)
```

## `format`

```air
fun format(timestamp: Int) -> String
```

Formate un timestamp (secondes depuis le 1er janvier 1970) en « AAAA-MM-JJ HH:MM:SS » (heure locale).

```air
putsOut time.format(time.now())
```
