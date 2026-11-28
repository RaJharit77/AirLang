"""Tests v0.8 : fonctions imbriquées, traits optionnels, REPL."""

import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

import pytest

from compiler import driver
from compiler.driver import CompileErrors

pytestmark = pytest.mark.skipif(driver.find_c_compiler() is None, reason="aucun compilateur C")

ROOT = os.path.join(os.path.dirname(__file__), "..")


def run_src(src: str, filename: str = "t.air"):
    c = driver.compile_to_c(src, filename)
    with tempfile.TemporaryDirectory() as tmp:
        exe = os.path.join(tmp, "prog")
        driver.build_binary(c, exe)
        r = subprocess.run([exe], capture_output=True, text=True, timeout=20)
    return r.stdout, r.stderr, r.returncode


def errors_of(src: str, filename: str = "t.air") -> str:
    with pytest.raises(CompileErrors) as ei:
        driver.compile_to_c(src, filename)
    return "\n".join(str(e) for e in ei.value.errors)


# ── fonctions imbriquées ─────────────────────────────────────────────────────

def test_nested_functions_recursion_siblings_and_methods():
    o, e, c = run_src('''fun total(n: Int) -> Int
    fun fact(k: Int) -> Int
        if k <= 1
            return 1
        end
        return k * fact(k - 1)
    end
    fun twice(k: Int) -> Int
        return fact(k) * 2
    end
    x = twice(n)
    return x + fact(3)
end
blueprint Calc
    fun run(a: Int) -> Int
        fun sq(v: Int) -> Int
            return v * v
        end
        return sq(a) + 1
    end
end
print(total(5), Calc.new().run(4))
''')
    assert c == 0 and o.strip() == "246 17", e


def test_nested_function_inside_nested_and_as_value():
    o, e, c = run_src('''fun outer() -> List[Int]
    fun middle(k: Int) -> Int
        fun leaf(v: Int) -> Int
            return v + 100
        end
        return leaf(k) * 2
    end
    return [1, 2, 3].map(middle)
end
print(outer())
''')
    assert c == 0 and o.strip() == "[202, 204, 206]", e


def test_nested_function_same_name_in_two_functions():
    o, e, c = run_src('''fun a() -> Int
    fun helper() -> Int
        return 1
    end
    return helper()
end
fun b() -> Int
    fun helper() -> Int
        return 2
    end
    return helper()
end
print(a(), b())
''')
    assert c == 0 and o.strip() == "1 2", e


def test_nested_function_cannot_capture_and_error_is_clear():
    e = errors_of('''fun f(n: Int) -> Int
    base = 10
    fun add(k: Int) -> Int
        return k + base
    end
    return add(n)
end
print(f(1))
''')
    assert "utilise la variable `base`" in e and "passez `base` en paramètre" in e
    assert "f__" not in e.split("-->")[0]


def test_nested_function_type_error_names_the_function_without_prefix():
    e = errors_of('fun f()\n    fun g() -> Int\n        return "x"\n    end\n    print(g())\nend\nf()\n')
    assert "`g`" in e or "g" in e
    assert "f__g" not in e


def test_module_local_assigned_variable_shadows_module_function():
    tmp = tempfile.mkdtemp()
    with open(os.path.join(tmp, "m.air"), "w", encoding="utf-8") as f:
        f.write('''export fun min(a: Int, b: Int) -> Int
    if a < b
        return a
    end
    return b
end
export fun use() -> Int
    min = 5
    return min + 1
end
''')
    main = os.path.join(tmp, "main.air")
    o, e, c = run_src('import "./m"\nprint(m.min(3, 2), m.use())\n', main)
    assert c == 0 and o.strip() == "2 6", e
