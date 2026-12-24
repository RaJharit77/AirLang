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

ROOT = os.path.join(os.path.dirname(__file__), "..", "..", "..")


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


# ── traits optionnels ────────────────────────────────────────────────────────

TRAIT = '''trait Named
    fun label() -> String
end
blueprint Dog implements Named
    fun label() -> String
        return "Dog"
    end
end
'''


def test_optional_trait_null_checks_and_narrowing():
    o, e, c = run_src(TRAIT + '''fun find(flag: Bool) -> Named?
    if flag
        return Dog.new()
    end
    return null
end
fun describe(n: Named?) -> String
    if n == null
        return "personne"
    end
    return n.label()
end
a = find(true)
b = find(false)
print(describe(a), describe(b), describe(null), a != null, b == null)
c: Named? = null
c = Dog.new()
if c != null and c.label() == "Dog"
    print("ok")
end
items: List[Named?] = [Dog.new(), null]
print(items.length())
''')
    assert c == 0 and o.splitlines() == ["Dog personne personne true true", "ok", "2"], e


def test_optional_trait_use_without_check_is_an_error():
    e = errors_of(TRAIT + "x: Named? = null\nprint(x.label())\n")
    assert "null" in e and "x" in e


def test_optional_trait_program_identical_under_gc_stress():
    path = os.path.join(ROOT, "tests", "programs", "optional_traits.air")
    src = open(path, encoding="utf-8").read()
    c = driver.compile_to_c(src, path)
    with tempfile.TemporaryDirectory() as tmp:
        exe = os.path.join(tmp, "p")
        driver.build_binary(c, exe)
        env = dict(os.environ, AIR_GC_STRESS="1")
        r = subprocess.run([exe], capture_output=True, text=True, env=env, timeout=60)
    assert r.returncode == 0 and r.stdout == open(path[:-4] + ".expected", encoding="utf-8").read()


# ── REPL ─────────────────────────────────────────────────────────────────────

def repl(session: str):
    airc = os.path.join(os.path.dirname(__file__), "..", "airc.py")
    r = subprocess.run([sys.executable, airc, "repl"], input=session, capture_output=True,
                       text=True, cwd=ROOT, timeout=180)
    assert r.returncode == 0, r.stderr
    return r.stdout


def test_repl_expressions_definitions_variables_and_blocks():
    out = repl('''x = 5
x * 2
fun double(n: Int) -> Int
    return n * 2
end
double(x) + 1
s = "a\\"b \\{c}"
print(s.length(), s)
xs = [1, 2]
xs.append(3)
print(xs)
for i in [7, 8]
    print(i)
end
:vars
''')
    lines = out.splitlines()
    assert lines[:2] == ["10", "11"]
    assert '4 a"b {c}' in lines or "6 a\"b {c}" in lines or any(l.endswith('a"b {c}') for l in lines)
    assert "[1, 2, 3]" in lines and "7" in lines and "8" in lines
    assert "x : Int = 5" in lines and any(l.startswith("xs : List[Int]") for l in lines)


def test_repl_errors_point_at_the_input_and_session_survives():
    out = repl('x = 1\nnope + 1\nx + 1\nbad(\n\nx + 2\n:reset\n:vars\n')
    assert "variable inconnue `nope`" in out and "<repl>:1:1" in out
    assert "\n2\n" in "\n" + out and "\n3\n" in "\n" + out         # x + 1 puis x + 2
    assert "session effacée" in out and "(aucune variable)" in out


def test_repl_does_not_register_invalid_definitions():
    out = repl('fun f() -> Int\n    return "x"\nend\n:defs\n')
    assert "(aucune définition)" in out
