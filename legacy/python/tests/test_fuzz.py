"""Robustness: broken programs must produce an AirError, never a Python crash.

Deterministic mutation fuzzing (fixed seed) over the syntax corpus: delete, duplicate or swap
tokens/lines/characters, then run the front end (lexer, parser, type checker). Any exception that is
not an AirError is a compiler bug.
"""

import glob
import os
import random
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

import pytest

from compiler import driver
from compiler.errors import AirError

ROOT = os.path.join(os.path.dirname(__file__), "..", "..", "..")
FILES = sorted(glob.glob(os.path.join(ROOT, "tests", "syntax", "*.air")))
JUNK = ["end", "(", ")", "[", "]", "{", "}", '"', "=>", "?", "fun", "match", "null", "..", ":", ",", "@", "\\", "#", "1.5", "->"]


def mutate(src: str, rng: random.Random) -> str:
    lines = src.split("\n")
    kind = rng.randrange(6)
    if kind == 0 and lines:
        del lines[rng.randrange(len(lines))]
    elif kind == 1 and lines:
        i = rng.randrange(len(lines))
        lines.insert(i, lines[rng.randrange(len(lines))])
    elif kind == 2 and len(lines) > 1:
        i, j = rng.randrange(len(lines)), rng.randrange(len(lines))
        lines[i], lines[j] = lines[j], lines[i]
    elif kind == 3:
        i = rng.randrange(len(src) + 1)
        return src[:i] + rng.choice(JUNK) + src[i:]
    elif kind == 4 and src:
        i = rng.randrange(len(src))
        return src[:i] + src[i + rng.randrange(1, 4):]
    else:
        return src[: rng.randrange(len(src) + 1)]
    return "\n".join(lines)


@pytest.mark.parametrize("path", FILES, ids=[os.path.basename(f) for f in FILES])
def test_mutations_never_crash_the_compiler(path):
    with open(path, encoding="utf-8") as f:
        src = f.read()
    rng = random.Random(1000 + len(src))
    for n in range(400):
        broken = mutate(src, rng)
        try:
            driver.check(broken, "fuzz.air")
        except (AirError, driver.CompileErrors):
            pass
        except RecursionError:
            pytest.fail(f"recursion overflow on mutation {n}:\n{broken}")
        except Exception as e:  # noqa: BLE001
            pytest.fail(f"{type(e).__name__}: {e} on mutation {n}:\n{broken}")


@pytest.mark.parametrize("path", FILES, ids=[os.path.basename(f) for f in FILES])
def test_mutations_never_crash_code_generation(path):
    """Same as above but through the whole compiler up to C (a program that checks must compile)."""
    with open(path, encoding="utf-8") as f:
        src = f.read()
    rng = random.Random(11 + len(src))
    for n in range(300):
        broken = mutate(src, rng)
        try:
            driver.compile_to_c(broken, "fuzz.air")
        except (AirError, driver.CompileErrors):
            pass
        except Exception as e:  # noqa: BLE001
            pytest.fail(f"{type(e).__name__}: {e} on mutation {n}:\n{broken}")
