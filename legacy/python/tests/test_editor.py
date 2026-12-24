"""The VS Code grammar must stay in sync with the compiler's reserved words."""

import json
import os
import re
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))

from compiler.lexer import KEYWORDS

ROOT = os.path.join(os.path.dirname(__file__), "..", "..", "..", "editors", "vscode")


def load(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
        return json.load(f)


def test_extension_files_are_valid_json():
    load("package.json")
    load("language-configuration.json")
    load("syntaxes/airlang.tmLanguage.json")


def test_grammar_keywords_match_the_lexer():
    g = load("syntaxes/airlang.tmLanguage.json")
    pattern = g["repository"]["keyword"]["match"]
    words = set(re.search(r"\((.*?)\)", pattern).group(1).split("|"))
    reserved = {k for k in KEYWORDS if k not in ("true", "false", "null")}
    assert words == reserved
