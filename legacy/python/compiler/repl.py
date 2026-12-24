"""`air repl` : boucle interactive.

Chaque entrée est compilée avec ce que la session a déjà défini, puis exécutée (comptez ~1 s par entrée) :
- les définitions (`fun`, `blueprint`, `trait`, `import`, `const`) sont conservées ;
- une expression seule est affichée (`1 + 2` affiche `3`) ;
- les variables de type Int, Float, Bool, String et List[Int|Float|Bool] sont conservées d'une entrée à l'autre
  (leur valeur est relue sous forme de littéral) ; les autres (objets, maps...) vivent le temps d'une entrée.
Un bloc (`fun`, `if`, `for`...) peut s'écrire sur plusieurs lignes : une ligne vide ou le `end` final l'exécute.
"""

from __future__ import annotations

import os
import subprocess
import sys
import tempfile
from typing import Dict, List, Optional, Tuple

from . import driver
from .ast_nodes import Assign, BlueprintDecl, ExprStmt, FunDecl, ImportDecl, TraitDecl, VarDecl
from .driver import CompileErrors, __version__
from .errors import AirError, ParseError

MARK = "@@VAR "
HELP = """\
  :help      cette aide
  :defs      affiche les définitions de la session
  :vars      affiche les variables conservées
  :reset     efface la session
  :quit      quitte (ou Ctrl-D)
"""

_SIMPLE = {"Int", "Float", "Bool"}


def _serializable(t) -> bool:
    if t is None or t.optional:
        return False
    if t.name in _SIMPLE or t.name == "String":
        return True
    return t.name == "List" and len(t.params) == 1 and t.params[0].name in _SIMPLE and not t.params[0].optional


def _dump_stmt(name: str, t) -> str:
    """Instruction AirLang qui imprime `@@VAR name = <littéral>` pour la variable `name`."""
    if t.name == "String":
        lit = (r'"\"" + ' + name + r'.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n")'
               r'.replace("\t", "\\t").replace("\{", "\\\{").replace("\}", "\\\}") + "\""')
    else:
        lit = f'"{{{name}}}"'
    return f'print("{MARK}{name} = " + {lit})'


class Session:
    def __init__(self):
        self.defs: List[str] = []
        self.vars: Dict[str, Tuple[str, str]] = {}     # nom -> (instruction `x = littéral`, type affiché)

    def reset(self):
        self.defs.clear()
        self.vars.clear()

    def _program(self, body: str, dump: List[Tuple[str, object]]) -> str:
        parts = list(self.defs) + [stmt for stmt, _ in self.vars.values()] + [body]
        parts += [_dump_stmt(n, t) for n, t in dump]
        return "\n".join(parts) + "\n"

    def run(self, text: str, out) -> None:
        """Compile et exécute une entrée ; écrit la sortie dans `out`. Lève AirError/CompileErrors si invalide."""
        program = driver.parse(text, "<repl>")
        stmts = program.statements
        if not stmts:
            return
        is_def = all(isinstance(s, (FunDecl, BlueprintDecl, TraitDecl, ImportDecl))
                     or (isinstance(s, VarDecl) and getattr(s, "is_const", False)) for s in stmts)
        if is_def:
            candidate = list(self.defs) + [text]
            driver.check("\n".join(candidate) + "\n", "<repl>")        # n'enregistre que du code valide
            self.defs.append(text)
            return
        # une expression seule est affichée ; si ce n'est pas possible (appel Void), on l'exécute telle quelle
        bodies = [text]
        if len(stmts) == 1 and isinstance(stmts[0], ExprStmt):
            bodies.insert(0, f"print({text.strip()})")
        last_error: Optional[Exception] = None
        for body in bodies:
            try:
                self._execute(body, out)
                return
            except (CompileErrors, AirError) as e:
                last_error = e
        raise last_error

    def _rebase(self, err: Exception, body: str) -> Exception:
        """Les erreurs sont relatives à l'entrée de l'utilisateur, pas au programme assemblé."""
        offset = (len(self.defs) and "\n".join(self.defs).count("\n") + 1) + len(self.vars)
        for e in getattr(err, "errors", [err]):
            if getattr(e, "line", 0) and e.line > offset:
                e.line -= offset
                e.source = body
                e.filename = "<repl>"
        return err

    def _execute(self, body: str, out) -> None:
        try:
            self._execute_inner(body, out)
        except (CompileErrors, AirError) as e:
            raise self._rebase(e, body)

    def _execute_inner(self, body: str, out) -> None:
        # passe 1 : vérification, pour connaître le type des variables de premier niveau
        checked = driver.check(self._program(body, []), "<repl>")
        dump: List[Tuple[str, object]] = []
        skipped: List[Tuple[str, str]] = []
        seen = set()
        for st in checked.statements:
            if isinstance(st, Assign) and getattr(st, "target", None) is not None and hasattr(st.target, "name") \
                    and st.op == "=" or isinstance(st, VarDecl):
                name = st.name if isinstance(st, VarDecl) else st.target.name
                t = st.var_type if isinstance(st, VarDecl) else getattr(st, "target_type", None)
                if name in seen:
                    continue
                seen.add(name)
                if _serializable(t):
                    dump.append((name, t))
                else:
                    skipped.append((name, str(t)))
        c_code = driver.compile_to_c(self._program(body, dump), "<repl>")
        with tempfile.TemporaryDirectory() as tmp:
            exe = os.path.join(tmp, "repl")
            driver.build_binary(c_code, exe, optimize=False)
            r = subprocess.run([exe], capture_output=True, text=True, timeout=60)
        newvars: Dict[str, Tuple[str, str]] = {}
        for line in r.stdout.splitlines(keepends=True):
            if line.startswith(MARK):
                stmt = line[len(MARK):].rstrip("\n")
                name = stmt.split(" = ", 1)[0]
                tname = next((str(t) for n, t in dump if n == name), "?")
                newvars[name] = (stmt, tname)
            else:
                out.write(line)
        if r.stderr:
            out.write(r.stderr)
        if r.returncode == 0:
            self.vars.update(newvars)
            for name, tname in skipped:
                out.write(f"(variable `{name}` non conservée : type `{tname}`)\n")


def _needs_more(text: str) -> bool:
    """Vrai si `text` est un bloc non terminé (fin de fichier atteinte avant un `end`)."""
    try:
        driver.parse(text, "<repl>")
        return False
    except ParseError as e:
        msg = str(getattr(e, "message", e))
        return "fin de fichier" in msg or "end" in msg and "EOF" in msg.upper() or _at_eof(e, text)
    except AirError:
        return False


def _at_eof(e: ParseError, text: str) -> bool:
    last = len(text.rstrip("\n").split("\n"))
    return getattr(e, "line", 0) >= last and "end" in str(getattr(e, "message", "")).lower() \
        or getattr(e, "line", 0) > last


def run_repl(stdin=None, out=None) -> int:
    stdin = stdin or sys.stdin
    out = out or sys.stdout
    interactive = hasattr(stdin, "isatty") and stdin.isatty()
    session = Session()
    if interactive:
        out.write(f"AirLang {__version__} — REPL. `:help` pour l'aide, `:quit` pour quitter.\n")

    def prompt(p: str):
        if interactive:
            out.write(p)
            out.flush()

    buf: List[str] = []
    while True:
        prompt("... " if buf else "air> ")
        line = stdin.readline()
        if line == "":
            break
        line = line.rstrip("\n")
        if not buf and line.strip().startswith(":"):
            cmd = line.strip()
            if cmd in (":quit", ":q", ":exit"):
                break
            if cmd == ":help":
                out.write(HELP)
            elif cmd == ":reset":
                session.reset()
                out.write("session effacée\n")
            elif cmd == ":defs":
                out.write("\n".join(session.defs) + ("\n" if session.defs else "(aucune définition)\n"))
            elif cmd == ":vars":
                out.write("".join(f"{n} : {t} = {s.split(' = ', 1)[1]}\n" for n, (s, t) in session.vars.items())
                          or "(aucune variable)\n")
            else:
                out.write(f"commande inconnue `{cmd}` (essayez :help)\n")
            continue
        if not buf and not line.strip():
            continue
        buf.append(line)
        text = "\n".join(buf)
        if line.strip() and _needs_more(text):
            continue
        buf = []
        try:
            session.run(text, out)
        except CompileErrors as ce:
            for e in ce.errors:
                out.write(e.format() + "\n")
        except AirError as e:
            out.write(e.format() + "\n")
        out.flush()
    return 0
