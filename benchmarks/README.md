# Benchmarks AirLang

Le benchmark compare des charges de boucles entières et de concaténations de chaînes sans dépendre d’un service externe. Il mesure le temps de compilation, le temps d’exécution et la taille du binaire. Sous Linux, GNU `time` ajoute aussi les ressources mémoire lorsque cette option est disponible.

## Linux et macOS

```bash
make air
make bench
```

Le script utilise GNU `time` s’il est présent, puis Bash `time`, et affiche la taille en octets avec `wc -c`. Pour conserver une mesure comparable, exécutez plusieurs fois sur la même machine, sans autre charge, et notez le système, l’architecture, la version d’AirLang et le compilateur C.

## Windows

```powershell
cargo build --release --workspace
powershell -File benchmarks/run.ps1
```

Le script PowerShell utilise `System.Diagnostics.Stopwatch` et retourne `Compilation_ms`, `Execution_ms` et `Binary_bytes`.

## Régression

Les résultats ne sont pas des seuils de CI : les machines partagées varient trop pour fixer une performance. Ajoutez une nouvelle charge à `benchmark.air` uniquement avec son résultat attendu et documentez les conditions de mesure dans une release. Les tests de non-régession fonctionnels et le corpus sous `AIR_GC_STRESS=1` restent les contrôles bloquants.
