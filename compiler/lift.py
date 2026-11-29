"""Fonctions imbriquées : une fonction déclarée dans une autre est remontée au premier niveau.

    fun total(n: Int) -> Int
        fun fact(k: Int) -> Int          # fonction locale : visible seulement dans `total`
            if k <= 1
                return 1
            end
            return k * fact(k - 1)       # la récursivité fonctionne
        end
        return fact(n)
    end

devient (avant la vérification des types) une fonction `total__fact` du premier niveau, et les appels
`fact(...)` de `total` sont réécrits. Règle v0.8 : une fonction imbriquée ne doit pas utiliser les variables de
la fonction qui la contient (elle ne capture rien) ; pour capturer, on utilise une fonction anonyme
`fun(x) => ...` ou on passe la valeur en paramètre.
"""

from __future__ import annotations

from typing import List, Optional, Set

from .astutil import binders, walk_replace
from .ast_nodes import BlueprintDecl, ExportDecl, FunDecl, Identifier, Node, Program
from .errors import AirNameError


def _process(stmts: list, nested: List[FunDecl]):
    """Retire de `stmts` (et des blocs qu'ils contiennent) les FunDecl ; les range dans `nested`."""
    i = 0
    while i < len(stmts):
        item = stmts[i]
        if isinstance(item, FunDecl):
            nested.append(item)
            del stmts[i]
            continue
        _descend(item, nested)
        i += 1


def _descend(value, nested: List[FunDecl]):
    if isinstance(value, Node):
        if isinstance(value, (BlueprintDecl,)):
            return
        import dataclasses
        for f in dataclasses.fields(value):
            if f.name == "ty":
                continue
            child = getattr(value, f.name)
            if isinstance(child, list):
                _process(child, nested)
            elif isinstance(child, tuple):
                _descend(child, nested)
            elif isinstance(child, Node):
                _descend(child, nested)
    elif isinstance(value, tuple):
        for el in value:
            if isinstance(el, list):
                _process(el, nested)
            elif isinstance(el, (Node, tuple)):
                _descend(el, nested)


def _rename(root, old: str, new: str, shadow: Set[str]):
    if old in shadow:
        return root

    def ren(n):
        if isinstance(n, Identifier) and n.name == old:
            n.name = new
        return n
    return walk_replace(root, ren)


def _lift(fun: FunDecl, prefix: str, out: List[FunDecl], source: str, filename: str):
    nested: List[FunDecl] = []
    _process(fun.body, nested)
    if not nested:
        return
    enclosing = binders(fun.params) | binders(fun.body)
    names = {n.name for n in nested}
    for nd in nested:                                   # d'abord leurs propres fonctions imbriquées
        _lift(nd, f"{prefix}__{nd.name}", out, source, filename)
    for nd in nested:
        own = binders(nd.params) | binders(nd.body)
        seen: List[Identifier] = []

        def look(n, own=own):
            if isinstance(n, Identifier) and n.name not in own and n.name in enclosing and n.name not in names:
                seen.append(n)
            return n
        walk_replace(nd.body, look)
        if seen:
            v = seen[0]
            raise AirNameError(
                f"la fonction imbriquée `{nd.name}` utilise la variable `{v.name}` de `{fun.name}`",
                v.line, v.column, filename=filename, source=source, length=len(v.name),
                hint=f"une fonction imbriquée ne capture rien : passez `{v.name}` en paramètre, "
                     "ou utilisez une fonction anonyme `fun(x) => ...`")
    for nd in nested:                                   # renommages : appels depuis le parent et les frères
        new = f"{prefix}__{nd.name}"
        _rename(fun.body, nd.name, new, binders(fun.params) | {
            n for n in binders(fun.body) if n == nd.name})
        for other in nested:
            own = binders(other.params) | binders(other.body)
            _rename(other.body, nd.name, new, own if nd.name in own else set())
    for nd in nested:
        nd.name = f"{prefix}__{nd.name}"
        out.append(nd)


def lift_nested(program: Program, source: str, filename: str) -> Program:
    lifted: List[FunDecl] = []
    for st in program.statements:
        d = st.declaration if isinstance(st, ExportDecl) else st
        if isinstance(d, FunDecl):
            _lift(d, d.name, lifted, source, filename)
        elif isinstance(d, BlueprintDecl):
            for m in d.methods:
                _lift(m, f"{d.name}_{m.name}", lifted, source, filename)
    program.statements.extend(lifted)
    return program
