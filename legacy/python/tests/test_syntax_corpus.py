"""Corpus de non-régression de la syntaxe 1.0 : chaque programme de `tests/syntax/` doit compiler et produire
exactement la sortie de son `.expected` — normalement et avec un ramasse-miettes qui collecte à chaque allocation.

Si un de ces tests casse, c'est une rupture de compatibilité : corrigez le compilateur, ou documentez
la rupture dans CHANGELOG.md (« Changements incompatibles ») avant de modifier le `.expected`.
"""

import glob
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

import pytest

from compiler import driver

pytestmark = pytest.mark.skipif(driver.find_c_compiler() is None, reason="aucun compilateur C")

ROOT = os.path.join(os.path.dirname(__file__), "..", "..", "..", "tests", "syntax")
PROGRAMS = sorted(p for p in glob.glob(os.path.join(ROOT, "**", "*.air"), recursive=True)
                  if os.path.exists(p[:-4] + ".expected"))


def run(path: str, **env):
    with open(path, encoding="utf-8") as f:
        c = driver.compile_to_c(f.read(), path)
    with tempfile.TemporaryDirectory() as tmp:
        exe = os.path.join(tmp, "prog")
        driver.build_binary(c, exe)
        e = dict(os.environ)
        e.pop("AIR_GC_STRESS", None)
        e.update(env)
        r = subprocess.run([exe], capture_output=True, text=True, timeout=60, env=e)
    return r


def test_corpus_is_not_empty():
    assert len(PROGRAMS) >= 9


@pytest.mark.parametrize("path", PROGRAMS, ids=lambda p: os.path.relpath(p, ROOT))
def test_syntax_program_matches_expected(path):
    r = run(path)
    assert r.returncode == 0, r.stderr
    assert r.stdout == open(path[:-4] + ".expected", encoding="utf-8").read()


@pytest.mark.parametrize("path", PROGRAMS, ids=lambda p: os.path.relpath(p, ROOT))
def test_syntax_program_same_under_gc_stress(path):
    r = run(path, AIR_GC_STRESS="1")
    assert r.returncode == 0, r.stderr
    assert r.stdout == open(path[:-4] + ".expected", encoding="utf-8").read()
