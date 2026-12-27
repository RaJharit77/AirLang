//! AirLang parser — portage Rust de `compiler/parser.py`.
//! Descente récursive : tokens → AST.

use super::ast::*;
use super::errors::{err_expected_end, err_expected_token, AirError, PARSE};
use super::lift::lift_nested;
use super::lexer::{Lexer, StrPart, Token, TokenType};

pub struct Parser<'a> {
    tokens: Vec<Token>,
    depth: Vec<u32>,
    pos: usize,
    source: &'a str,
    filename: &'a str,
}

type PResult<T> = Result<T, AirError>;

pub fn parse_source(source: &str, filename: &str) -> PResult<Program> {
    let tokens = Lexer::new(source, filename).tokenize()?;
    let mut parser = Parser::new(tokens, source, filename);
    parser.parse()
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<Token>, source: &'a str, filename: &'a str) -> Parser<'a> {
        let tokens: Vec<Token> = tokens.into_iter().filter(|t| t.ttype != TokenType::Newline).collect();
        let mut depth = Vec::with_capacity(tokens.len());
        let mut d = 0u32;
        for t in &tokens {
            depth.push(d);
            match t.ttype {
                TokenType::LParen | TokenType::LBracket | TokenType::LBrace => d += 1,
                TokenType::RParen | TokenType::RBracket | TokenType::RBrace => d = d.saturating_sub(1),
                _ => {}
            }
        }
        Parser { tokens, depth, pos: 0, source, filename }
    }

    fn peek(&self, offset: usize) -> &Token {
        self.tokens.get(self.pos + offset).unwrap_or_else(|| self.tokens.last().unwrap())
    }
    fn current(&self) -> &Token {
        self.peek(0)
    }
    fn at(&self, t: TokenType) -> bool {
        self.current().ttype == t
    }
    fn at_any(&self, ts: &[TokenType]) -> bool {
        ts.contains(&self.current().ttype)
    }

    /// Comme `at`, mais un opérateur au début d'une nouvelle ligne (hors parenthèses)
    /// commence une nouvelle instruction au lieu de continuer l'expression précédente.
    fn cont_at(&self, t: TokenType) -> bool {
        let tok = self.current();
        if tok.ttype != t {
            return false;
        }
        if self.pos > 0 && tok.line > self.tokens[self.pos - 1].line && self.depth[self.pos] == 0 {
            return false;
        }
        true
    }

    fn advance(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, ttype: TokenType, hint: Option<String>) -> PResult<Token> {
        let tok = self.current().clone();
        if tok.ttype != ttype {
            let got = if tok.value.is_empty() { tok.ttype.name().to_string() } else { tok.value.clone() };
            return Err(err_expected_token(
                ttype.name(),
                &got,
                tok.line,
                tok.column,
                self.filename,
                self.source,
                hint,
            ));
        }
        Ok(self.advance())
    }

    fn expect_end(&mut self, construct: &str) -> PResult<Token> {
        let tok = self.current().clone();
        if tok.ttype != TokenType::End {
            return Err(err_expected_end(construct, tok.line, tok.column, self.filename, self.source));
        }
        Ok(self.advance())
    }

    fn m(&mut self, ttype: TokenType) -> Option<Token> {
        if self.current().ttype == ttype {
            Some(self.advance())
        } else {
            None
        }
    }

    fn pos_here(&self) -> (i32, i32) {
        let t = self.current();
        (t.line, t.column)
    }

    fn mk(&self, data: NodeData, line: i32, column: i32) -> N {
        Node::new(data, line, column)
    }

    fn err(&self, msg: impl Into<String>, line: i32, column: i32, hint: Option<String>) -> AirError {
        AirError::new(PARSE, msg, line, column, self.filename, Some(self.source.to_string()), hint, 1)
    }

    // ── Point d'entrée ────────────────────────────────────────────────────────

    pub fn parse(&mut self) -> PResult<Program> {
        let mut stmts = Vec::new();
        while !self.at(TokenType::Eof) {
            stmts.push(self.parse_statement()?);
        }
        let (line, column) = self.pos_here();
        let mut program = Program { statements: stmts, line, column };
        lift_nested(&mut program, self.source, self.filename)?;
        Ok(program)
    }

    // ── Statements ────────────────────────────────────────────────────────────

    fn parse_statement(&mut self) -> PResult<N> {
        let tok = self.current().clone();
        match tok.ttype {
            TokenType::At => Err(self.err(
                "les décorateurs (`@native`, `@strict`) n'existent pas dans AirLang 1.0",
                tok.line,
                tok.column,
                Some("`@native` est réservé à la bibliothèque standard ; retirez la ligne qui commence par `@`".into()),
            )),
            TokenType::Import => self.parse_import(),
            TokenType::Export => self.parse_export(),
            TokenType::Fun => self.parse_fun_decl(),
            TokenType::Blueprint => self.parse_blueprint(),
            TokenType::Trait => self.parse_trait(),
            TokenType::Const => self.parse_const(),
            TokenType::If => self.parse_if_stmt(),
            TokenType::Unless => self.parse_unless(),
            TokenType::While => self.parse_while(),
            TokenType::For => self.parse_for(),
            TokenType::Match => self.parse_match_stmt(),
            TokenType::Try => self.parse_try_catch(),
            TokenType::Out => self.parse_out(),
            TokenType::Return => self.parse_return(),
            TokenType::Break => {
                let (l, c) = self.pos_here();
                self.advance();
                Ok(self.mk(NodeData::Break, l, c))
            }
            TokenType::Continue => {
                let (l, c) = self.pos_here();
                self.advance();
                Ok(self.mk(NodeData::Continue, l, c))
            }
            _ => self.parse_assign_or_expr(),
        }
    }

    fn parse_block(&mut self, stop: &[TokenType]) -> PResult<Vec<N>> {
        let mut body = Vec::new();
        while !self.at_any(stop) && !self.at(TokenType::Eof) {
            body.push(self.parse_statement()?);
        }
        Ok(body)
    }

    // ── Import / Export ───────────────────────────────────────────────────────

    fn parse_import(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let tok = self.current().clone();
        let path = match tok.ttype {
            TokenType::String => self.advance().value,
            TokenType::Ident => {
                let mut parts = vec![self.advance().value];
                while self.at(TokenType::Dot) {
                    self.advance();
                    parts.push(self.expect(TokenType::Ident, None)?.value);
                }
                parts.join(".")
            }
            _ => {
                return Err(err_expected_token(
                    "nom de module ou chemin",
                    &tok.value,
                    tok.line,
                    tok.column,
                    self.filename,
                    self.source,
                    None,
                ));
            }
        };
        let alias = if self.m(TokenType::As).is_some() {
            Some(self.expect(TokenType::Ident, None)?.value)
        } else {
            None
        };
        Ok(self.mk(NodeData::ImportDecl { path, alias }, line, column))
    }

    fn parse_export(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let decl = self.parse_statement()?;
        if let NodeData::FunDecl(f) = &mut decl.borrow_mut().data {
            f.is_export = true;
        }
        if let NodeData::BlueprintDecl(b) = &mut decl.borrow_mut().data {
            b.is_export = true;
        }
        if let NodeData::TraitDecl(t) = &mut decl.borrow_mut().data {
            t.is_export = true;
        }
        Ok(self.mk(NodeData::ExportDecl(decl), line, column))
    }

    // ── Déclaration de fonction ───────────────────────────────────────────────

    fn parse_fun_decl(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let name = self.expect(TokenType::Ident, None)?.value;
        let params = self.parse_params()?;
        let mut return_type = None;
        if self.m(TokenType::Arrow).is_some() {
            return_type = Some(self.parse_type_annotation()?);
        }
        let mut decorators: Vec<String> = Vec::new();
        let body;
        if self.at(TokenType::At) {
            decorators.push(format!("native:{}", self.parse_native_symbol()?));
            body = Vec::new();
        } else {
            body = self.parse_block(&[TokenType::End])?;
        }
        self.expect_end("fun")?;
        Ok(self.mk(NodeData::FunDecl(FunDeclData { name, params, return_type, body, is_export: false, decorators }), line, column))
    }

    fn parse_native_symbol(&mut self) -> PResult<String> {
        self.advance(); // @
        let name = self.current().clone();
        if name.ttype != TokenType::Ident || name.value != "native" {
            return Err(self.err(
                format!("décorateur inconnu `@{}`", name.value),
                name.line,
                name.column,
                Some("seul `@native(\"symbole_c\")` existe, comme unique contenu d'une fonction".into()),
            ));
        }
        self.advance();
        self.expect(TokenType::LParen, None)?;
        let sym = self.expect(TokenType::String, None)?.value;
        self.expect(TokenType::RParen, None)?;
        Ok(sym)
    }

    /// Signature de méthode de trait : `fun nom(params) [-> Type]`, sans corps ni `end`.
    fn parse_fun_signature(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let name = self.expect(TokenType::Ident, None)?.value;
        let params = self.parse_params()?;
        let mut return_type = None;
        if self.m(TokenType::Arrow).is_some() {
            return_type = Some(self.parse_type_annotation()?);
        }
        Ok(self.mk(
            NodeData::FunDecl(FunDeclData { name, params, return_type, body: Vec::new(), is_export: false, decorators: Vec::new() }),
            line,
            column,
        ))
    }

    fn parse_params(&mut self) -> PResult<Vec<Param>> {
        self.expect(TokenType::LParen, None)?;
        let mut params = Vec::new();
        while !self.at(TokenType::RParen) && !self.at(TokenType::Eof) {
            params.push(self.parse_single_param()?);
            if self.m(TokenType::Comma).is_none() {
                break;
            }
        }
        self.expect(TokenType::RParen, None)?;
        Ok(params)
    }

    fn parse_single_param(&mut self) -> PResult<Param> {
        let (line, column) = self.pos_here();
        let name = self.expect(TokenType::Ident, None)?.value;
        let mut type_ann = None;
        if self.m(TokenType::Colon).is_some() {
            type_ann = Some(self.parse_type_annotation()?);
        }
        let mut default = None;
        if self.m(TokenType::Assign).is_some() {
            default = Some(self.parse_expression()?);
        }
        Ok(Param::new(name, type_ann, default, line, column))
    }

    // ── Blueprint ─────────────────────────────────────────────────────────────

    fn dotted_name(&mut self) -> PResult<String> {
        let mut name = self.expect(TokenType::Ident, None)?.value;
        if self.at(TokenType::Dot) && self.peek(1).ttype == TokenType::Ident {
            self.advance();
            name.push('.');
            name.push_str(&self.advance().value);
        }
        Ok(name)
    }

    fn parse_blueprint(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let name = self.expect(TokenType::Ident, None)?.value;
        let mut extends = None;
        if self.m(TokenType::Extends).is_some() {
            extends = Some(self.dotted_name()?);
        }
        let mut implements = Vec::new();
        if self.m(TokenType::Implements).is_some() {
            implements.push(self.dotted_name()?);
            while self.m(TokenType::Comma).is_some() {
                implements.push(self.dotted_name()?);
            }
        }
        let (mut fields, mut methods) = (Vec::new(), Vec::new());
        while !self.at(TokenType::End) && !self.at(TokenType::Eof) {
            if self.at(TokenType::Fun) {
                methods.push(self.parse_fun_decl()?);
            } else {
                fields.push(self.parse_field()?);
            }
        }
        self.expect_end("blueprint")?;
        Ok(self.mk(NodeData::BlueprintDecl(BlueprintData { name, extends, implements, fields, methods, is_export: false }), line, column))
    }

    fn parse_field(&mut self) -> PResult<Field> {
        let (line, column) = self.pos_here();
        let name = self.expect(TokenType::Ident, None)?.value;
        let mut type_ann = None;
        if self.m(TokenType::Colon).is_some() {
            type_ann = Some(self.parse_type_annotation()?);
        }
        let mut default = None;
        if self.m(TokenType::Assign).is_some() {
            default = Some(self.parse_expression()?);
        }
        Ok(Field { name, type_ann, default, line, column, ty: None })
    }

    // ── Trait ─────────────────────────────────────────────────────────────────

    fn parse_trait(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let name = self.expect(TokenType::Ident, None)?.value;
        let mut methods = Vec::new();
        while !self.at(TokenType::End) && !self.at(TokenType::Eof) {
            if !self.at(TokenType::Fun) {
                let tok = self.current().clone();
                return Err(err_expected_token(
                    "une signature `fun nom(...)`",
                    &if tok.value.is_empty() { tok.ttype.name().to_string() } else { tok.value.clone() },
                    tok.line,
                    tok.column,
                    self.filename,
                    self.source,
                    None,
                ));
            }
            methods.push(self.parse_fun_signature()?);
        }
        self.expect_end("trait")?;
        Ok(self.mk(NodeData::TraitDecl(TraitData { name, methods, is_export: false }), line, column))
    }

    // ── Constante ─────────────────────────────────────────────────────────────

    fn parse_const(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let name = self.expect(TokenType::Ident, None)?.value;
        let mut type_ann = None;
        if self.m(TokenType::Colon).is_some() {
            type_ann = Some(self.parse_type_annotation()?);
        }
        self.expect(TokenType::Assign, None)?;
        let value = self.parse_expression()?;
        Ok(self.mk(NodeData::VarDecl { name, type_ann, value: Some(value), is_const: true }, line, column))
    }

    // ── Structures de contrôle ────────────────────────────────────────────────

    fn parse_if_stmt(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let condition = self.parse_expression()?;
        self.m(TokenType::Then);
        let then_body = self.parse_block(&[TokenType::Else, TokenType::End])?;
        let mut elif_clauses = Vec::new();
        let mut else_body = Vec::new();
        while self.at(TokenType::Else) {
            self.advance();
            if self.at(TokenType::If) {
                self.advance();
                let elif_cond = self.parse_expression()?;
                self.m(TokenType::Then);
                let elif_body = self.parse_block(&[TokenType::Else, TokenType::End])?;
                elif_clauses.push((elif_cond, elif_body));
            } else {
                else_body = self.parse_block(&[TokenType::End])?;
                break;
            }
        }
        self.expect_end("if")?;
        Ok(self.mk(NodeData::IfStmt { condition, then_body, elif_clauses, else_body }, line, column))
    }

    fn parse_unless(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let condition = self.parse_expression()?;
        let body = self.parse_block(&[TokenType::End])?;
        self.expect_end("unless")?;
        Ok(self.mk(NodeData::UnlessStmt { condition, body }, line, column))
    }

    fn parse_while(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let condition = self.parse_expression()?;
        let body = self.parse_block(&[TokenType::End])?;
        self.expect_end("while")?;
        Ok(self.mk(NodeData::WhileStmt { condition, body }, line, column))
    }

    fn parse_for(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let first = self.expect(TokenType::Ident, None)?.value;
        let (index_var, var) = if self.m(TokenType::Comma).is_some() {
            (Some(first), self.expect(TokenType::Ident, None)?.value)
        } else {
            (None, first)
        };
        self.expect(TokenType::In, None)?;
        let iterable = self.parse_expression()?;
        let body = self.parse_block(&[TokenType::End])?;
        self.expect_end("for")?;
        Ok(self.mk(NodeData::ForStmt { var, index_var, iterable, body }, line, column))
    }

    fn parse_pattern(&mut self) -> PResult<N> {
        let tok = self.current().clone();
        if tok.ttype == TokenType::Ident
            && (tok.value == "Ok" || tok.value == "Err")
            && self.peek(1).ttype == TokenType::LParen
        {
            let (line, column) = self.pos_here();
            self.advance();
            self.advance();
            let var = self.expect(TokenType::Ident, None)?.value;
            self.expect(TokenType::RParen, None)?;
            return Ok(self.mk(NodeData::ResultPattern { kind: tok.value, var }, line, column));
        }
        self.parse_expression()
    }

    fn at_arm_start(&mut self) -> bool {
        let save = self.pos;
        let ok = self.parse_pattern().is_ok() && self.at(TokenType::FatArrow);
        self.pos = save;
        ok
    }

    fn parse_match_stmt(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let subject = self.parse_expression()?;
        let mut cases = Vec::new();
        while !self.at(TokenType::End) && !self.at(TokenType::Eof) {
            let pattern = self.parse_pattern()?;
            self.expect(TokenType::FatArrow, None)?;
            let mut body = Vec::new();
            while !self.at(TokenType::End) && !self.at(TokenType::Eof) && !self.at_arm_start() {
                body.push(self.parse_statement()?);
            }
            cases.push((pattern, body));
        }
        self.expect_end("match")?;
        Ok(self.mk(NodeData::MatchStmt { subject, cases }, line, column))
    }

    fn parse_match_expr(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let subject = self.parse_expression()?;
        let mut cases = Vec::new();
        while !self.at(TokenType::End) && !self.at(TokenType::Eof) {
            let pattern = self.parse_pattern()?;
            self.expect(TokenType::FatArrow, None)?;
            let value = self.parse_expression()?;
            cases.push((pattern, value));
        }
        self.expect_end("match")?;
        Ok(self.mk(NodeData::MatchExpr { subject, cases }, line, column))
    }

    fn parse_try_catch(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let try_body = self.parse_block(&[TokenType::Catch])?;
        self.expect(TokenType::Catch, None)?;
        let error_var = self.expect(TokenType::Ident, None)?.value;
        let mut error_type = None;
        if self.m(TokenType::Colon).is_some() {
            error_type = Some(self.parse_type_annotation()?);
        }
        let catch_body = self.parse_block(&[TokenType::End])?;
        self.expect_end("try")?;
        Ok(self.mk(NodeData::TryCatch { try_body, error_var, error_type, catch_body }, line, column))
    }

    /// `putsOut` — instruction d'affichage sans parenthèses, désucrée en un
    /// appel interne `echo(...)`. `putsOut "x", 1 + 2` ≡ `echo("x", 1 + 2)`.
    /// Les parenthèses restent acceptées : `putsOut("x")` ≡ `putsOut "x"`.
    fn parse_out(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let mut args = Vec::new();
        if self.at(TokenType::LParen) {
            let (parsed, kwargs) = self.parse_call_args()?;
            args = parsed;
            if !kwargs.is_empty() {
                return Err(self.err(
                    "putsOut n'accepte pas d'arguments nommés",
                    line,
                    column,
                    Some("affichez des valeurs : putsOut \"x\", 1 + 2".into()),
                ));
            }
        } else {
            let same_line = self.current().line == line;
            if same_line && !self.at(TokenType::Eof) {
                args.push(self.parse_expression()?);
                while self.m(TokenType::Comma).is_some() {
                    if self.current().line != line || self.at(TokenType::Eof) {
                        break;
                    }
                    args.push(self.parse_expression()?);
                }
            }
        }
        let callee = self.mk(NodeData::Identifier("echo".into()), line, column);
        let call = self.mk(NodeData::Call { callee, args, kwargs: Vec::new() }, line, column);
        Ok(self.mk(NodeData::ExprStmt(call), line, column))
    }

    fn parse_return(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let mut value = None;
        let same_line = self.current().line == line;
        if same_line
            && !self.at_any(&[TokenType::End, TokenType::Else, TokenType::Eof, TokenType::Blueprint])
        {
            value = Some(self.parse_expression()?);
        }
        Ok(self.mk(NodeData::Return { value }, line, column))
    }

    // ── Assignation ou expression ─────────────────────────────────────────────

    fn parse_assign_or_expr(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();

        // Déclaration typée : "name: Type = value"
        if self.at(TokenType::Ident) && self.peek(1).ttype == TokenType::Colon {
            let name_tok = self.advance();
            self.advance(); // :
            let type_ann = self.parse_type_annotation()?;
            if self.at(TokenType::Assign) {
                self.advance();
                let value = self.parse_expression()?;
                return Ok(self.mk(
                    NodeData::VarDecl { name: name_tok.value, type_ann: Some(type_ann), value: Some(value), is_const: false },
                    line,
                    column,
                ));
            }
            return Ok(self.mk(
                NodeData::VarDecl { name: name_tok.value, type_ann: Some(type_ann), value: None, is_const: false },
                line,
                column,
            ));
        }

        let expr = self.parse_expression()?;

        let assign_op = match self.current().ttype {
            TokenType::Assign => Some("="),
            TokenType::PlusEq => Some("+="),
            TokenType::MinusEq => Some("-="),
            TokenType::StarEq => Some("*="),
            TokenType::SlashEq => Some("/="),
            _ => None,
        };
        if let Some(op) = assign_op {
            self.advance();
            let value = self.parse_expression()?;
            return Ok(self.mk(NodeData::Assign { target: expr, op: op.to_string(), value }, line, column));
        }
        Ok(self.mk(NodeData::ExprStmt(expr), line, column))
    }

    // ── Annotations de type ───────────────────────────────────────────────────

    fn parse_type_annotation(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        let name = self.dotted_name()?;
        let mut params = Vec::new();
        if self.m(TokenType::LBracket).is_some() {
            params.push(self.parse_type_annotation()?);
            while self.m(TokenType::Comma).is_some() {
                params.push(self.parse_type_annotation()?);
            }
            self.expect(TokenType::RBracket, None)?;
        }
        let optional = self.m(TokenType::Question).is_some();
        Ok(self.mk(NodeData::TypeAnnotation { name, params, optional }, line, column))
    }

    // ── Expressions (ordre de précédence croissant) ───────────────────────────

    fn parse_expression(&mut self) -> PResult<N> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> PResult<N> {
        let mut left = self.parse_and()?;
        while self.cont_at(TokenType::Or) {
            let optok = self.advance();
            let right = self.parse_and()?;
            left = self.mk(
                NodeData::BinaryOp { left, op: optok.value.clone(), right },
                optok.line,
                optok.column,
            );
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> PResult<N> {
        let mut left = self.parse_not()?;
        while self.cont_at(TokenType::And) {
            let optok = self.advance();
            let right = self.parse_not()?;
            left = self.mk(
                NodeData::BinaryOp { left, op: optok.value.clone(), right },
                optok.line,
                optok.column,
            );
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        if self.at(TokenType::Not) {
            let op = self.advance().value;
            let operand = self.parse_not()?;
            return Ok(self.mk(NodeData::UnaryOp { op, operand }, line, column));
        }
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> PResult<N> {
        let mut left = self.parse_range()?;
        loop {
            let op = match self.current().ttype {
                TokenType::Eq => "==",
                TokenType::Neq => "!=",
                TokenType::Lt => "<",
                TokenType::Gt => ">",
                TokenType::Lte => "<=",
                TokenType::Gte => ">=",
                _ => break,
            };
            if !self.cont_at(self.current().ttype) {
                break;
            }
            let optok = self.advance();
            let right = self.parse_range()?;
            left = self.mk(NodeData::BinaryOp { left, op: op.to_string(), right }, optok.line, optok.column);
        }
        Ok(left)
    }

    fn parse_range(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        let start = self.parse_additive()?;
        if self.cont_at(TokenType::DotDot) {
            self.advance();
            let end = self.parse_additive()?;
            return Ok(self.mk(NodeData::RangeLiteral(start, end), line, column));
        }
        Ok(start)
    }

    fn parse_additive(&mut self) -> PResult<N> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = if self.cont_at(TokenType::Plus) {
                "+"
            } else if self.cont_at(TokenType::Minus) {
                "-"
            } else {
                break;
            };
            let optok = self.advance();
            let right = self.parse_multiplicative()?;
            left = self.mk(NodeData::BinaryOp { left, op: op.to_string(), right }, optok.line, optok.column);
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> PResult<N> {
        let mut left = self.parse_unary()?;
        loop {
            let op = if self.cont_at(TokenType::Star) {
                "*"
            } else if self.cont_at(TokenType::Slash) {
                "/"
            } else if self.cont_at(TokenType::Percent) {
                "%"
            } else {
                break;
            };
            let optok = self.advance();
            let right = self.parse_unary()?;
            left = self.mk(NodeData::BinaryOp { left, op: op.to_string(), right }, optok.line, optok.column);
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        if self.at(TokenType::Minus) {
            let op = self.advance().value;
            let operand = self.parse_unary()?;
            return Ok(self.mk(NodeData::UnaryOp { op, operand }, line, column));
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        let mut expr = self.parse_primary()?;
        loop {
            if self.at(TokenType::Dot) {
                self.advance();
                let member = self.expect(TokenType::Ident, None)?.value;
                if self.at(TokenType::LParen) {
                    let (args, kwargs) = self.parse_call_args()?;
                    expr = self.mk(NodeData::MethodCall { obj: expr, method: member, args, kwargs }, line, column);
                } else {
                    expr = self.mk(NodeData::MemberAccess { obj: expr, member }, line, column);
                }
            } else if self.cont_at(TokenType::LBracket) {
                self.advance();
                let index = self.parse_expression()?;
                self.expect(TokenType::RBracket, None)?;
                expr = self.mk(NodeData::IndexAccess { obj: expr, index }, line, column);
            } else if self.cont_at(TokenType::LParen) && matches!(expr.borrow().data, NodeData::Call { .. }) {
                let (args, kwargs) = self.parse_call_args()?;
                expr = self.mk(NodeData::Call { callee: expr, args, kwargs }, line, column);
            } else if self.cont_at(TokenType::Question) {
                self.advance();
                expr = self.mk(NodeData::ErrorPropagate(expr), line, column);
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        let tok = self.current().clone();
        match tok.ttype {
            TokenType::Int => {
                self.advance();
                Ok(self.mk(NodeData::IntLiteral(tok.value.parse::<i64>().unwrap_or(0)), line, column))
            }
            TokenType::Float => {
                self.advance();
                Ok(self.mk(NodeData::FloatLiteral(tok.value.parse::<f64>().unwrap_or(0.0)), line, column))
            }
            TokenType::String => {
                self.advance();
                match &tok.parts {
                    Some(parts) => self.interpolated(parts, line, column),
                    None => Ok(self.mk(NodeData::StringLiteral(tok.value.clone()), line, column)),
                }
            }
            TokenType::Bool => {
                self.advance();
                Ok(self.mk(NodeData::BoolLiteral(tok.value == "true"), line, column))
            }
            TokenType::Null => {
                self.advance();
                Ok(self.mk(NodeData::NullLiteral, line, column))
            }
            TokenType::LBracket => self.parse_list_literal(),
            TokenType::LBrace => self.parse_map_literal(),
            TokenType::Fun => self.parse_lambda(),
            TokenType::Match => self.parse_match_expr(),
            TokenType::If => self.parse_if_expression(),
            TokenType::LParen => {
                self.advance();
                let expr = self.parse_expression()?;
                self.expect(TokenType::RParen, None)?;
                Ok(expr)
            }
            TokenType::Ident => {
                if tok.value == "_" {
                    self.advance();
                    return Ok(self.mk(NodeData::Identifier("_".to_string()), line, column));
                }
                self.advance();
                let mut name = tok.value.clone();

                // module.Blueprint.new(...)
                if self.at(TokenType::Dot)
                    && self.peek(1).ttype == TokenType::Ident
                    && self.peek(2).ttype == TokenType::Dot
                    && self.peek(3).ttype == TokenType::New
                {
                    self.advance();
                    name.push('.');
                    name.push_str(&self.advance().value);
                }
                // Blueprint.new(...)
                if self.at(TokenType::Dot) && self.peek(1).ttype == TokenType::New {
                    self.advance();
                    self.advance();
                    self.expect(TokenType::LParen, None)?;
                    let kwargs = self.parse_kwargs()?;
                    self.expect(TokenType::RParen, None)?;
                    return Ok(self.mk(NodeData::NewInstance { blueprint: name, kwargs }, line, column));
                }
                if self.cont_at(TokenType::LParen) {
                    let (args, kwargs) = self.parse_call_args()?;
                    let callee = self.mk(NodeData::Identifier(name), line, column);
                    return Ok(self.mk(NodeData::Call { callee, args, kwargs }, line, column));
                }
                Ok(self.mk(NodeData::Identifier(name), line, column))
            }
            _ => Err(self.err(
                format!("Expression inattendue : `{}`", tok.value),
                tok.line,
                tok.column,
                Some("Vérifiez la syntaxe de votre expression.".into()),
            )),
        }
    }

    // ── Helpers pour listes, maps, lambdas ────────────────────────────────────

    fn parse_list_literal(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let mut elements = Vec::new();
        while !self.at(TokenType::RBracket) && !self.at(TokenType::Eof) {
            elements.push(self.parse_expression()?);
            if self.m(TokenType::Comma).is_none() {
                break;
            }
        }
        self.expect(TokenType::RBracket, None)?;
        Ok(self.mk(NodeData::ListLiteral(elements), line, column))
    }

    fn parse_map_literal(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let mut pairs = Vec::new();
        while !self.at(TokenType::RBrace) && !self.at(TokenType::Eof) {
            let key = self.parse_expression()?;
            self.expect(TokenType::Colon, None)?;
            let val = self.parse_expression()?;
            pairs.push((key, val));
            if self.m(TokenType::Comma).is_none() {
                break;
            }
        }
        self.expect(TokenType::RBrace, None)?;
        Ok(self.mk(NodeData::MapLiteral(pairs), line, column))
    }

    fn parse_lambda(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let params = self.parse_params()?;
        self.expect(TokenType::FatArrow, None)?;
        let body = self.parse_expression()?;
        Ok(self.mk(NodeData::Lambda { params, body }, line, column))
    }

    fn parse_if_expression(&mut self) -> PResult<N> {
        let (line, column) = self.pos_here();
        self.advance();
        let condition = self.parse_expression()?;
        self.m(TokenType::Then);
        let then_value = self.parse_expression()?;
        self.expect(TokenType::Else, None)?;
        let else_value = self.parse_expression()?;
        self.expect_end("if")?;
        Ok(self.mk(NodeData::IfExpression { condition, then_value, else_value }, line, column))
    }

    fn interpolated(&mut self, parts: &[StrPart], line: i32, column: i32) -> PResult<N> {
        let mut out: Vec<IPart> = Vec::new();
        for part in parts {
            match part {
                StrPart::Text(t) => out.push(IPart::Text(t.clone())),
                StrPart::Expr(src, l, c) => {
                    let sub_tokens = {
                        let mut lx = Lexer::new(src, self.filename);
                        lx.set_position(*l, *c);
                        lx.tokenize()?
                    };
                    let mut sub = Parser::new(sub_tokens, self.source, self.filename);
                    let expr = sub.parse_expression()?;
                    if !sub.at(TokenType::Eof) {
                        let extra = sub.current().clone();
                        let got = if extra.value.is_empty() {
                            extra.ttype.name().to_string()
                        } else {
                            extra.value.clone()
                        };
                        return Err(err_expected_token(
                            "}",
                            &got,
                            extra.line,
                            extra.column,
                            self.filename,
                            self.source,
                            Some("une interpolation ne contient qu'une seule expression".into()),
                        ));
                    }
                    out.push(IPart::Expr(expr));
                }
            }
        }
        Ok(self.mk(NodeData::InterpolatedString(out), line, column))
    }

    fn parse_call_args(&mut self) -> PResult<(Vec<N>, Vec<(String, N)>)> {
        self.expect(TokenType::LParen, None)?;
        let (mut args, mut kwargs) = (Vec::new(), Vec::new());
        while !self.at(TokenType::RParen) && !self.at(TokenType::Eof) {
            if self.at(TokenType::Ident) && self.peek(1).ttype == TokenType::Colon {
                let name = self.advance().value;
                self.advance(); // :
                let val = self.parse_expression()?;
                kwargs.push((name, val));
            } else {
                args.push(self.parse_expression()?);
            }
            if self.m(TokenType::Comma).is_none() {
                break;
            }
        }
        self.expect(TokenType::RParen, None)?;
        Ok((args, kwargs))
    }

    fn parse_kwargs(&mut self) -> PResult<Vec<(String, N)>> {
        let mut kwargs = Vec::new();
        while !self.at(TokenType::RParen) && !self.at(TokenType::Eof) {
            let name = self.expect(TokenType::Ident, None)?.value;
            self.expect(TokenType::Colon, None)?;
            let val = self.parse_expression()?;
            kwargs.push((name, val));
            if self.m(TokenType::Comma).is_none() {
                break;
            }
        }
        Ok(kwargs)
    }
}

impl NodeData {
    // (réservé)
}
