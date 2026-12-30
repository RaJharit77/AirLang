#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
AIR=${AIR:-"$ROOT/compiler/target/release/air"}
WORK=$(mktemp -d "${TMPDIR:-/tmp}/airlang-bench.XXXXXX")
trap 'rm -rf "$WORK"' EXIT HUP INT TERM

cd "$ROOT"
if [ ! -x "$AIR" ]; then
    printf '%s\n' "Compilation d'AirLang requise : make air" >&2
    exit 1
fi

run_timed() {
    if [ -x /usr/bin/time ]; then
        /usr/bin/time -f 'real=%e user=%U sys=%S' "$@"
    elif command -v bash > /dev/null 2>&1; then
        bash -c 'time "$@"' bash "$@"
    else
        "$@"
    fi
}

printf '%s\n' '== Compilation =='
run_timed "$AIR" build benchmarks/benchmark.air -o "$WORK/benchmark"
printf '%s\n' '== Exécution =='
run_timed "$WORK/benchmark"
printf '%s\n' '== Taille du binaire (octets) =='
wc -c < "$WORK/benchmark"
if [ -x /usr/bin/time ] && /usr/bin/time -v true > /dev/null 2>&1; then
    printf '%s\n' '== Ressources (GNU time) =='
    /usr/bin/time -v "$WORK/benchmark" > /dev/null
fi
