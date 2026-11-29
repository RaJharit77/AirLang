"""Outils communs pour parcourir et transformer l'AST (modules, fonctions imbriquées)."""

from __future__ import annotations

import dataclasses
from typing import Set

from .ast_nodes import Assign, ForStmt, Identifier, Node, Param, ResultPattern, TryCatch, VarDecl


def children(node: Node):
    for f in dataclasses.fields(node):
        if f.name == "ty":
            continue
        yield f.name, getattr(node, f.name)


def walk_replace(value, fn):
    """Applique `fn` à chaque nœud (bas en haut) et remplace le résultat dans son parent."""
    if isinstance(value, Node):
        for name, child in children(value):
            new = walk_replace(child, fn)
            if new is not child:
                setattr(value, name, new)
        return fn(value)
    if isinstance(value, list):
        for i, item in enumerate(value):
            value[i] = walk_replace(item, fn)
        return value
    if isinstance(value, tuple):
        items = tuple(walk_replace(v, fn) for v in value)
        return items if any(a is not b for a, b in zip(items, value)) else value
    return value


def binders(root) -> Set[str]:
    """Noms liés localement (paramètres, variables, boucles, catch, motifs) : jamais renommés."""
    names: Set[str] = set()

    def collect(n):
        if isinstance(n, (VarDecl, Param)):
            names.add(n.name)
        elif isinstance(n, Assign) and isinstance(n.target, Identifier):
            names.add(n.target.name)               # `x = 1` crée une variable locale
        elif isinstance(n, ForStmt):
            names.add(n.var)
            if n.index_var:
                names.add(n.index_var)
        elif isinstance(n, TryCatch):
            names.add(n.error_var)
        elif isinstance(n, ResultPattern):
            names.add(n.var)
        return n
    walk_replace(root, collect)
    return names


