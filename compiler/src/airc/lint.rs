//! Linter officiel d'AirLang (`air lint`) : conventions de nommage et affichage officiel.
//!
//! - variables, paramètres, champs, fonctions, méthodes : `snake_case`
//! - blueprints et traits : `PascalCase`
//! - constantes (`const`) : `UPPER_SNAKE_CASE`
//! - affichage : `output` plutôt que ses alias `echo`, `print` et `println`
//!
//! Un `_` initial est toujours accepté.

use std::collections::HashSet;

use super::ast::*;
use super::errors::AirError;
use super::lexer::{Lexer, TokenType};
use super::parser::parse_source;

#[derive(Debug, PartialEq, Eq)]
pub struct Warning {
    pub line: i32,
    pub column: i32,
    pub rule: &'static str,
    pub message: String,
}

#[derive(Clone, Copy)]
enum Case {
    Snake,
    Pascal,
    Constant,
}

impl Case {
    fn label(self) -> &'static str {
        match self {
            Case::Snake => "snake_case",
            Case::Pascal => "PascalCase",
            Case::Constant => "UPPER_SNAKE_CASE",
        }
    }

    fn accepts(self, name: &str) -> bool {
        let name = name.trim_start_matches('_');
        match self {
            Case::Snake => !name.chars().any(char::is_uppercase),
            Case::Pascal => !name.contains('_') && !name.chars().next().is_some_and(char::is_lowercase),
            Case::Constant => !name.chars().any(char::is_lowercase),
        }
    }
}

#[derive(Default)]
struct Linter {
    warnings: Vec<Warning>,
    /// Une variable réaffectée n'est signalée qu'à sa première occurrence.
    seen: HashSet<String>,
}

impl Linter {
    fn name(&mut self, what: &str, name: &str, case: Case, line: i32, column: i32) {
        if case.accepts(name) || !self.seen.insert(name.to_string()) {
            return;
        }
        self.warnings.push(Warning {
            line,
            column,
            rule: "naming",
            message: format!("{what} `{name}` : attendu en {}", case.label()),
        });
    }

    fn params(&mut self, params: &[Param]) {
        for p in params {
            self.name("paramètre", &p.name, Case::Snake, p.line, p.column);
        }
    }

    fn node(&mut self, n: &N) {
        let node = n.borrow();
        let (line, column) = (node.line, node.column);
        match &node.data {
            NodeData::VarDecl { name, is_const, .. } => {
                if *is_const {
                    self.name("constante", name, Case::Constant, line, column);
                } else {
                    self.name("variable", name, Case::Snake, line, column);
                }
            }
            NodeData::Assign { target, .. } => {
                let t = target.borrow();
                if let NodeData::Identifier(name) = &t.data {
                    // Une constante réaffectée est une erreur de type, pas de style.
                    if !Case::Constant.accepts(name) {
                        self.name("variable", name, Case::Snake, t.line, t.column);
                    }
                }
            }
            NodeData::FunDecl(f) => {
                // Les fonctions imbriquées sont remontées sous le nom `parent__enfant`.
                let own = f.name.rsplit("__").next().unwrap_or(&f.name);
                self.name("fonction", own, Case::Snake, line, column);
                self.params(&f.params);
            }
            NodeData::Lambda { params, .. } => self.params(params),
            NodeData::BlueprintDecl(b) => {
                self.name("blueprint", &b.name, Case::Pascal, line, column);
                for f in &b.fields {
                    self.name("champ", &f.name, Case::Snake, f.line, f.column);
                }
            }
            NodeData::TraitDecl(t) => self.name("trait", &t.name, Case::Pascal, line, column),
            NodeData::ForStmt { var, index_var, .. } => {
                for v in index_var.iter().chain([var]) {
                    self.name("variable de boucle", v, Case::Snake, line, column);
                }
            }
            NodeData::TryCatch { error_var, .. } => {
                self.name("variable d'erreur", error_var, Case::Snake, line, column)
            }
            NodeData::ResultPattern { var, .. } => {
                self.name("variable", var, Case::Snake, line, column)
            }
            _ => {}
        }
    }
}

/// Analyse un source (sans vérification de types) et renvoie les avertissements triés.
pub fn lint_source(source: &str, filename: &str) -> Result<Vec<Warning>, AirError> {
    let program = parse_source(source, filename)?;
    let mut linter = Linter::default();
    for statement in &program.statements {
        walk(statement, &mut |n| linter.node(n));
    }

    // `output` est désucré en `echo(...)` par le parseur : on lit donc les tokens.
    let tokens = Lexer::new(source, filename).tokenize()?;
    for (i, t) in tokens.iter().enumerate() {
        let is_alias = t.ttype == TokenType::Ident && matches!(t.value.as_str(), "echo" | "print" | "println");
        let is_call = tokens.get(i + 1).is_some_and(|next| next.ttype == TokenType::LParen);
        let is_member = i > 0 && matches!(tokens[i - 1].ttype, TokenType::Dot | TokenType::Fun);
        if is_alias && is_call && !is_member {
            linter.warnings.push(Warning {
                line: t.line,
                column: t.column,
                rule: "display",
                message: format!("`{}` : utilisez `output`, l'affichage officiel", t.value),
            });
        }
    }

    linter.warnings.sort_by_key(|w| (w.line, w.column));
    Ok(linter.warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(source: &str) -> Vec<(i32, &'static str)> {
        lint_source(source, "test.air").unwrap().iter().map(|w| (w.line, w.rule)).collect()
    }

    #[test]
    fn accepts_conventional_code() {
        let source = "const MAX_SIZE = 3\nblueprint UserAccount\n    first_name: String\nend\nfun say_hello(user_name: String)\n    output \"{user_name}\"\nend\n";
        assert_eq!(rules(source), vec![]);
    }

    #[test]
    fn reports_bad_names_once() {
        let source = "const maxSize = 3\nblueprint user_account\n    firstName: String\nend\nfun sayHello(userName: String)\n    myValue = 1\n    myValue = 2\nend\n";
        let lines: Vec<i32> = rules(source).iter().map(|r| r.0).collect();
        assert_eq!(lines, vec![1, 2, 3, 5, 5, 6]);
    }

    #[test]
    fn reports_display_aliases() {
        let source = "echo(1)\nprint(2)\nprintln(3)\noutput 4\nwrite(5)\n";
        assert_eq!(rules(source), vec![(1, "display"), (2, "display"), (3, "display")]);
    }
}
