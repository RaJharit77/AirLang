# AirLang — raccourcis de développement.   make help
PY ?= python3

.PHONY: help test test-py test-rust test-ruby test-lts release-check air wind gust blast wind-vendor-check bench docs docs-check fmt fmt-check lint sanitize clean

help:
	@echo "make test        tous les tests (Python, Rust, Ruby)"
	@echo "make test-lts    vérifie les exemples LTS"
	@echo "make release-check contrôle la cohérence des versions de release"
	@echo "make air         compile les CLI Rust (air, wind, gust et blast)"
	@echo "make wind        compile uniquement le gestionnaire wind"
	@echo "make gust        compile uniquement l’installateur gust"
	@echo "make blast       compile uniquement l’installateur optionnel blast"
	@echo "make wind-vendor-check vérifie les sources AirLang vendored"
	@echo "make docs        régénère docs/stdlib/*.md (Ruby)"
	@echo "make fmt         formate les .air (examples, tests/programs, tests/syntax)"
	@echo "make lint        vérifie le nommage et l'affichage officiel"
	@echo "make sanitize    exécute les programmes de test avec ASan + UBSan"
	@echo "make bench       mesure compilation, exécution, mémoire et taille du benchmark"

test: air test-py test-rust test-ruby

test-py:
	$(PY) -m pytest -q legacy/python/tests

test-rust:
	cargo test --workspace --quiet

test-lts:
	cargo test -p air --test lts_examples --quiet

release-check:
	scripts/check-release-metadata.sh

test-ruby:
	ruby tools/test_airdoc.rb

air:
	cargo build --release --workspace --quiet

wind:
	cargo build --release -p wind --quiet

gust:
	cargo build --release -p gust --quiet

blast:
	cargo build --release -p blast --quiet

wind-vendor-check:
	@for name in csv json mathx stringx; do \
	  cmp "packages/$$name.air" "wind/air/$$name.air" || exit 1; \
	done

bench: air
	sh benchmarks/run.sh

docs:
	ruby tools/airdoc.rb stdlib/*.air

docs-check:
	ruby tools/airdoc.rb --check stdlib/*.air

fmt: air
	compiler/target/release/air fmt examples tests/programs tests/syntax wind/core.air

lint: air
	compiler/target/release/air lint examples stdlib packages selfhost wind/core.air

fmt-check: air
	compiler/target/release/air fmt --check examples tests/programs tests/syntax wind/core.air

# Mémoire : détecte accès hors limites et comportements indéfinis. `AIR_GC_STRESS=1 make sanitize` collecte à chaque allocation
# (détecte une libération trop précoce du GC). Les fuites ne sont pas testées : le GC les récupère.
# Le C est généré par le compilateur Rust (`air emit-c`) — Python n'est plus nécessaire.
sanitize: air
	@mkdir -p build/san
	@for f in tests/programs/collections tests/programs/features tests/programs/inheritance tests/programs/loops tests/programs/echo tests/programs/output tests/programs/comments tests/programs/quotes tests/programs/diagnostics tests/programs/write tests/programs/time tests/programs/v04 tests/programs/traits tests/programs/optional_traits tests/syntax/functions tests/syntax/collections tests/syntax/oop tests/syntax/errors tests/syntax/optionals examples/modules/main examples/students; do \
	  n=$$(basename $$f); \
	  compiler/target/release/air emit-c $$f.air > build/san/$$n.c; \
	  gcc -std=gnu11 -g -O1 -fsanitize=address,undefined -w -Iruntime build/san/$$n.c runtime/air_runtime.c runtime/air_stdlib.c -pthread -lm -o build/san/$$n && \
	  ASAN_OPTIONS=detect_leaks=0 build/san/$$n > /dev/null && echo "ok  $$n"; \
	done

clean:
	rm -rf build compiler/target .pytest_cache
