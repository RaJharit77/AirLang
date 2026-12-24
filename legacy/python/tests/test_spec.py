"""La spécification est exécutable : chaque exemple ```air est vérifié, chaque ```air-run est exécuté
et sa sortie comparée au bloc ```text qui le suit."""

import os
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

import pytest

from compiler import driver

pytestmark = pytest.mark.skipif(driver.find_c_compiler() is None, reason="aucun compilateur C")

ROOT = os.path.join(os.path.dirname(__file__), "..", "..", "..")
DOCS = ["docs/spec.md", "README.md"]
BLOCK = re.compile(r"```(air-run|air)\n(.*?)```(?:\n```text\n(.*?)```)?", re.S)


def blocks():
    out = []
    for doc in DOCS:
        with open(os.path.join(ROOT, doc), encoding="utf-8") as f:
            text = f.read()
        for i, m in enumerate(BLOCK.finditer(text)):
            out.append(pytest.param(doc, m.group(1), m.group(2), m.group(3), id=f"{doc}#{i}"))
    return out


def test_spec_has_examples():
    assert len([b for b in blocks() if "spec.md" in b.id]) >= 10


@pytest.mark.parametrize("doc,kind,code,expected", blocks())
def test_doc_example(doc, kind, code, expected):
    if kind == "air":
        driver.check(code, doc)
        return
    assert expected is not None, "un bloc air-run doit être suivi d'un bloc ```text"
    c = driver.compile_to_c(code, doc)
    with tempfile.TemporaryDirectory() as tmp:
        exe = os.path.join(tmp, "prog")
        driver.build_binary(c, exe)
        r = subprocess.run([exe], capture_output=True, text=True, timeout=30)
    assert r.returncode == 0, r.stderr
    assert r.stdout == expected
