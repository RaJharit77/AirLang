# concurrency

Threads natifs pour fonctions pures `Fun[Int, Int]`.
Import : `import concurrency`

> Généré par `tools/airdoc.rb` depuis `stdlib/concurrency.air` — ne pas modifier à la main.

## `spawn`

```air
fun spawn(function: Fun[Int, Int], argument: Int) -> Int
```

Lance une fonction `Int -> Int` dans un thread et retourne un descripteur. La fonction ne doit pas allouer ni partager de données mutables avec le thread principal.

## `join`

```air
fun join(handle: Int) -> Int
```

Attend la fin du thread et retourne sa valeur `Int`.
