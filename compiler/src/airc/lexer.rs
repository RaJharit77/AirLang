//! AirLang lexer — portage Rust de `compiler/lexer.py`.
//! Tokenise le code source `.air` en liste de tokens.

use super::errors::{err_unexpected_char, err_unterminated_string, AirError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenType {
    Out,
    Int,
    Float,
    String,
    Bool,
    Null,
    Ident,
    Fun,
    Blueprint,
    Trait,
    Extends,
    Implements,
    Import,
    Export,
    Return,
    Break,
    Continue,
    If,
    Else,
    Unless,
    For,
    While,
    In,
    Match,
    End,
    Const,
    New,
    Then,
    At,
    Try,
    Catch,
    And,
    Or,
    Not,
    As,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    Neq,
    Lt,
    Gt,
    Lte,
    Gte,
    Assign,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    Arrow,
    FatArrow,
    Question,
    Dot,
    DotDot,
    Colon,
    Comma,
    Hash,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Newline,
    Eof,
}

impl TokenType {
    pub fn name(&self) -> &'static str {
        match self {
            TokenType::Int => "INT",
            TokenType::Float => "FLOAT",
            TokenType::String => "STRING",
            TokenType::Bool => "BOOL",
            TokenType::Null => "NULL",
            TokenType::Ident => "IDENT",
            TokenType::Fun => "FUN",
            TokenType::Blueprint => "BLUEPRINT",
            TokenType::Trait => "TRAIT",
            TokenType::Extends => "EXTENDS",
            TokenType::Implements => "IMPLEMENTS",
            TokenType::Import => "IMPORT",
            TokenType::Export => "EXPORT",
            TokenType::Out => "OUT",
            TokenType::Return => "RETURN",
            TokenType::Break => "BREAK",
            TokenType::Continue => "CONTINUE",
            TokenType::If => "IF",
            TokenType::Else => "ELSE",
            TokenType::Unless => "UNLESS",
            TokenType::For => "FOR",
            TokenType::While => "WHILE",
            TokenType::In => "IN",
            TokenType::Match => "MATCH",
            TokenType::End => "END",
            TokenType::Const => "CONST",
            TokenType::New => "NEW",
            TokenType::Then => "THEN",
            TokenType::At => "AT",
            TokenType::Try => "TRY",
            TokenType::Catch => "CATCH",
            TokenType::And => "AND",
            TokenType::Or => "OR",
            TokenType::Not => "NOT",
            TokenType::As => "AS",
            TokenType::Plus => "PLUS",
            TokenType::Minus => "MINUS",
            TokenType::Star => "STAR",
            TokenType::Slash => "SLASH",
            TokenType::Percent => "PERCENT",
            TokenType::Eq => "EQ",
            TokenType::Neq => "NEQ",
            TokenType::Lt => "LT",
            TokenType::Gt => "GT",
            TokenType::Lte => "LTE",
            TokenType::Gte => "GTE",
            TokenType::Assign => "ASSIGN",
            TokenType::PlusEq => "PLUS_EQ",
            TokenType::MinusEq => "MINUS_EQ",
            TokenType::StarEq => "STAR_EQ",
            TokenType::SlashEq => "SLASH_EQ",
            TokenType::Arrow => "ARROW",
            TokenType::FatArrow => "FAT_ARROW",
            TokenType::Question => "QUESTION",
            TokenType::Dot => "DOT",
            TokenType::DotDot => "DOTDOT",
            TokenType::Colon => "COLON",
            TokenType::Comma => "COMMA",
            TokenType::Hash => "HASH",
            TokenType::LParen => "LPAREN",
            TokenType::RParen => "RPAREN",
            TokenType::LBracket => "LBRACKET",
            TokenType::RBracket => "RBRACKET",
            TokenType::LBrace => "LBRACE",
            TokenType::RBrace => "RBRACE",
            TokenType::Newline => "NEWLINE",
            TokenType::Eof => "EOF",
        }
    }
}

fn keyword(word: &str) -> Option<TokenType> {
    Some(match word {
        "putsOut" => TokenType::Out,
        "fun" => TokenType::Fun,
        "blueprint" => TokenType::Blueprint,
        "trait" => TokenType::Trait,
        "extends" => TokenType::Extends,
        "implements" => TokenType::Implements,
        "import" => TokenType::Import,
        "export" => TokenType::Export,
        "return" => TokenType::Return,
        "break" => TokenType::Break,
        "continue" => TokenType::Continue,
        "if" => TokenType::If,
        "else" => TokenType::Else,
        "unless" => TokenType::Unless,
        "for" => TokenType::For,
        "while" => TokenType::While,
        "in" => TokenType::In,
        "match" => TokenType::Match,
        "end" => TokenType::End,
        "const" => TokenType::Const,
        "new" => TokenType::New,
        "then" => TokenType::Then,
        "try" => TokenType::Try,
        "catch" => TokenType::Catch,
        "and" => TokenType::And,
        "or" => TokenType::Or,
        "not" => TokenType::Not,
        "as" => TokenType::As,
        "true" | "false" => TokenType::Bool,
        "null" => TokenType::Null,
        _ => return None,
    })
}

/// Partie d'une chaîne interpolée : texte ou expression `{...}` (source, ligne, colonne).
#[derive(Clone, Debug)]
pub enum StrPart {
    Text(String),
    Expr(String, i32, i32),
}

#[derive(Clone, Debug)]
pub struct Token {
    pub ttype: TokenType,
    pub value: String,
    pub line: i32,
    pub column: i32,
    /// Pour les chaînes interpolées : liste de texte et d'expressions `{...}`.
    pub parts: Option<Vec<StrPart>>,
}

impl Token {
    fn plain(ttype: TokenType, value: String, line: i32, column: i32) -> Token {
        Token { ttype, value, line, column, parts: None }
    }
}

pub struct Lexer<'a> {
    src: Vec<char>,
    pos: usize,
    line: i32,
    column: i32,
    filename: &'a str,
    source: &'a str,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str, filename: &'a str) -> Lexer<'a> {
        Lexer { src: source.chars().collect(), pos: 0, line: 1, column: 1, filename, source }
    }

    /// Repositionne la ligne/colonne (sous-expressions interpolées).
    pub fn set_position(&mut self, line: i32, column: i32) {
        self.line = line;
        self.column = column;
        self.pos = 0;
    }

    fn error(&self, msg: String, line: i32, column: i32, hint: Option<String>) -> AirError {
        AirError::new("Erreur lexicale", msg, line, column, self.filename, Some(self.source.to_string()), hint, 1)
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.src.get(self.pos + offset).copied()
    }

    fn advance(&mut self) -> char {
        let ch = self.src[self.pos];
        self.pos += 1;
        self.column += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        }
        ch
    }

    fn at(&mut self, expected: char) -> bool {
        if self.peek(0) == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(0), Some(' ') | Some('\t') | Some('\r')) {
            self.advance();
        }
    }

    fn read_string(&mut self, quote: char) -> Result<Token, AirError> {
        let (start_line, start_col) = (self.line, self.column);
        self.advance(); // opening quote
        let mut parts: Vec<StrPart> = Vec::new();
        let mut buf: Vec<char> = Vec::new();
        while let Some(c) = self.peek(0) {
            if c == quote || c == '\n' {
                break;
            }
            let ch = self.advance();
            if ch == '\\' {
                if self.peek(0).is_none() {
                    break;
                }
                let esc = self.advance();
                match esc {
                    'n' => buf.push('\n'),
                    't' => buf.push('\t'),
                    'r' => buf.push('\r'),
                    '"' => buf.push('"'),
                    '\'' => buf.push('\''),
                    '`' => buf.push('`'),
                    '$' => buf.push('$'),
                    '\\' => buf.push('\\'),
                    '{' => buf.push('{'),
                    '}' => buf.push('}'),
                    '0' => buf.push('\0'),
                    other => {
                        buf.push('\\');
                        buf.push(other);
                    }
                }
            } else if ch == '{' || (ch == '$' && self.peek(0) == Some('{')) {
                if ch == '$' {
                    self.advance(); // $
                }
                let (expr_line, expr_col) = (self.line, self.column);
                let mut depth = 1i32;
                let mut expr = String::new();
                while let Some(c2) = self.peek(0) {
                    if c2 == quote || c2 == '\n' {
                        break;
                    }
                    let c = self.advance();
                    if c == '{' {
                        depth += 1;
                    } else if c == '}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    expr.push(c);
                }
                if depth != 0 {
                    return Err(self.error(
                        "interpolation `{...}` non fermée".into(),
                        start_line,
                        start_col,
                        Some(
                            "fermez l'expression avec `}` (ou écrivez `\\{` pour une accolade littérale)"
                                .into(),
                        ),
                    ));
                }
                if expr.trim().is_empty() {
                    return Err(self.error(
                        "interpolation vide `{}`".into(),
                        expr_line,
                        expr_col - 1,
                        Some("placez une expression entre les accolades, ex : \"{nom}\"".into()),
                    ));
                }
                if !buf.is_empty() {
                    parts.push(StrPart::Text(buf.iter().collect()));
                    buf.clear();
                }
                parts.push(StrPart::Expr(expr, expr_line, expr_col));
            } else {
                buf.push(ch);
            }
        }
        if self.peek(0) != Some(quote) {
            return Err(err_unterminated_string(start_line, start_col, self.filename, self.source));
        }
        self.advance(); // closing quote
        if parts.is_empty() {
            return Ok(Token::plain(TokenType::String, buf.iter().collect(), start_line, start_col));
        }
        if !buf.is_empty() {
            parts.push(StrPart::Text(buf.iter().collect()));
        }
        Ok(Token {
            ttype: TokenType::String,
            value: String::new(),
            line: start_line,
            column: start_col,
            parts: Some(parts),
        })
    }

    fn read_number(&mut self) -> Token {
        let (start_line, start_col) = (self.line, self.column);
        let mut buf = String::new();
        let mut is_float = false;
        while matches!(self.peek(0), Some(c) if c.is_ascii_digit()) {
            buf.push(self.advance());
        }
        if self.peek(0) == Some('.')
            && matches!(self.peek(1), Some(c) if c.is_ascii_digit())
        {
            is_float = true;
            buf.push(self.advance()); // .
            while matches!(self.peek(0), Some(c) if c.is_ascii_digit()) {
                buf.push(self.advance());
            }
        }
        Token::plain(
            if is_float { TokenType::Float } else { TokenType::Int },
            buf,
            start_line,
            start_col,
        )
    }

    fn read_ident(&mut self) -> Token {
        let (start_line, start_col) = (self.line, self.column);
        let mut buf = String::new();
        while matches!(self.peek(0), Some(c) if c.is_alphanumeric() || c == '_') {
            buf.push(self.advance());
        }
        let ttype = keyword(&buf).unwrap_or(TokenType::Ident);
        Token::plain(ttype, buf, start_line, start_col)
    }

    pub fn tokenize(mut self) -> Result<Vec<Token>, AirError> {
        let mut tokens = Vec::new();
        while self.pos < self.src.len() {
            self.skip_whitespace();
            let ch = match self.peek(0) {
                Some(c) => c,
                None => break,
            };
            let (start_line, start_col) = (self.line, self.column);

            if ch == '#' {
                while matches!(self.peek(0), Some(c) if c != '\n') {
                    self.advance();
                }
                continue;
            }
            if ch == '/' && self.peek(1) == Some('/') {
                while matches!(self.peek(0), Some(c) if c != '\n') {
                    self.advance();
                }
                continue;
            }
            if ch == '/' && self.peek(1) == Some('*') {
                self.advance();
                self.advance();
                let mut newlines = 0usize;
                while let Some(c) = self.peek(0) {
                    if c == '*' && self.peek(1) == Some('/') {
                        self.advance();
                        self.advance();
                        break;
                    }
                    if c == '\n' {
                        newlines += 1;
                    }
                    self.advance();
                }
                for _ in 0..newlines {
                    tokens.push(Token::plain(TokenType::Newline, "\\n".into(), start_line, start_col));
                }
                continue;
            }
            if ch == '\n' {
                tokens.push(Token::plain(TokenType::Newline, "\\n".into(), start_line, start_col));
                self.advance();
                continue;
            }
            if ch == '"' || ch == '\'' || ch == '`' {
                tokens.push(self.read_string(ch)?);
                continue;
            }
            if ch.is_ascii_digit() {
                tokens.push(self.read_number());
                continue;
            }
            if ch.is_alphabetic() || ch == '_' {
                tokens.push(self.read_ident());
                continue;
            }

            self.advance();
            let tt = match ch {
                '=' if self.at('=') => TokenType::Eq,
                '=' if self.at('>') => TokenType::FatArrow,
                '=' => TokenType::Assign,
                '!' if self.at('=') => TokenType::Neq,
                '<' if self.at('=') => TokenType::Lte,
                '<' => TokenType::Lt,
                '>' if self.at('=') => TokenType::Gte,
                '>' => TokenType::Gt,
                '-' if self.at('>') => TokenType::Arrow,
                '-' if self.at('=') => TokenType::MinusEq,
                '-' => TokenType::Minus,
                '+' if self.at('=') => TokenType::PlusEq,
                '+' => TokenType::Plus,
                '*' if self.at('=') => TokenType::StarEq,
                '*' => TokenType::Star,
                '/' if self.at('=') => TokenType::SlashEq,
                '/' => TokenType::Slash,
                '.' if self.at('.') => TokenType::DotDot,
                '.' => TokenType::Dot,
                '%' => TokenType::Percent,
                '@' => TokenType::At,
                '?' => TokenType::Question,
                ':' => TokenType::Colon,
                ',' => TokenType::Comma,
                '(' => TokenType::LParen,
                ')' => TokenType::RParen,
                '[' => TokenType::LBracket,
                ']' => TokenType::RBracket,
                '{' => TokenType::LBrace,
                '}' => TokenType::RBrace,
                other => {
                    return Err(err_unexpected_char(other, start_line, start_col, self.filename, self.source));
                }
            };
            tokens.push(Token::plain(tt, ch.to_string(), start_line, start_col));
        }
        tokens.push(Token::plain(TokenType::Eof, String::new(), self.line, self.column));
        Ok(tokens)
    }
}
