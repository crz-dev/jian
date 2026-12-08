use crate::diag::{Diag, Span};
use crate::lang::{self, Keyword};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Punct {
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Semi,
    Arrow,
    Dot,
    DotDot,
    DotDotEq,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    AndAnd,
    OrOr,
    Bang,
}

impl Punct {
    pub fn text(self) -> &'static str {
        match self {
            Punct::LParen => "(",
            Punct::RParen => ")",
            Punct::LBrace => "{",
            Punct::RBrace => "}",
            Punct::LBracket => "[",
            Punct::RBracket => "]",
            Punct::Comma => ",",
            Punct::Colon => ":",
            Punct::Semi => ";",
            Punct::Arrow => "->",
            Punct::Dot => ".",
            Punct::DotDot => "..",
            Punct::DotDotEq => "..=",
            Punct::Plus => "+",
            Punct::Minus => "-",
            Punct::Star => "*",
            Punct::Slash => "/",
            Punct::Percent => "%",
            Punct::Eq => "=",
            Punct::EqEq => "==",
            Punct::NotEq => "!=",
            Punct::Lt => "<",
            Punct::LtEq => "<=",
            Punct::Gt => ">",
            Punct::GtEq => ">=",
            Punct::AndAnd => "&&",
            Punct::OrOr => "||",
            Punct::Bang => "!",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Int(i64),
    Str(String),
    Kw(Keyword),
    Punct(Punct),
    Eof,
}

impl Tok {
    pub fn describe(&self) -> String {
        match self {
            Tok::Ident(s) => format!("identifier `{s}`"),
            Tok::Int(n) => format!("number `{n}`"),
            Tok::Str(_) => "string literal".to_string(),
            Tok::Kw(k) => format!("keyword `{}`", keyword_name(*k)),
            Tok::Punct(p) => format!("`{}`", p.text()),
            Tok::Eof => "end of file".to_string(),
        }
    }
}

fn keyword_name(k: Keyword) -> &'static str {
    match k {
        Keyword::Fn => "fn",
        Keyword::Let => "let",
        Keyword::Mut => "mut",
        Keyword::If => "if",
        Keyword::Else => "else",
        Keyword::While => "while",
        Keyword::For => "for",
        Keyword::In => "in",
        Keyword::Return => "return",
        Keyword::Break => "break",
        Keyword::Continue => "continue",
        Keyword::True => "true",
        Keyword::False => "false",
        Keyword::Print => "print",
        Keyword::Struct => "struct",
        Keyword::TypeInt => "int",
        Keyword::TypeBool => "bool",
        Keyword::TypeString => "string",
    }
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
}

/// Map common full-width CJK punctuation to ASCII. Applied outside string
/// literals only, so user data is never rewritten.
fn normalize(c: char) -> char {
    match c {
        '，' => ',',
        '；' | '。' => ';',
        '：' => ':',
        '（' => '(',
        '）' => ')',
        '｛' => '{',
        '｝' => '}',
        '［' | '【' => '[',
        '］' | '】' => ']',
        '＋' => '+',
        '－' => '-',
        '＊' => '*',
        '／' => '/',
        '％' => '%',
        '＝' => '=',
        '＜' => '<',
        '＞' => '>',
        '！' => '!',
        '＆' => '&',
        '｜' => '|',
        '→' => '-',
        other => other,
    }
}

fn fw_digit(c: char) -> Option<char> {
    match c {
        '０'..='９' => char::from_u32('0' as u32 + (c as u32 - '０' as u32)),
        _ => None,
    }
}

pub fn lex(source: &str) -> Result<Vec<Token>, Diag> {
    Lexer::new(source).run()
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: u32,
    col: u32,
}

impl Lexer {
    fn new(source: &str) -> Self {
        Lexer {
            chars: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn span(&self) -> Span {
        Span::new(self.line, self.col)
    }

    fn peek(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek(0)?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn run(mut self) -> Result<Vec<Token>, Diag> {
        let mut tokens = Vec::new();
        loop {
            self.skip_trivia()?;
            let span = self.span();
            let Some(raw) = self.peek(0) else {
                tokens.push(Token {
                    tok: Tok::Eof,
                    span,
                });
                return Ok(tokens);
            };

            if raw == '"' {
                let value = self.read_string(span)?;
                tokens.push(Token {
                    tok: Tok::Str(value),
                    span,
                });
                continue;
            }

            if raw.is_ascii_digit() || fw_digit(raw).is_some() {
                let value = self.read_number(span)?;
                tokens.push(Token {
                    tok: Tok::Int(value),
                    span,
                });
                continue;
            }

            let compact_mut_word = raw == '设'
                && !self
                    .peek(1)
                    .map(|c| c == '_' || c.is_alphanumeric())
                    .unwrap_or(false);
            if compact_mut_word {
                // `设` is a one-token spelling of `令 变` when it stands alone.
                // An identifier such as `设备` must stay an identifier.
                self.bump();
                tokens.push(Token {
                    tok: Tok::Kw(Keyword::Let),
                    span,
                });
                tokens.push(Token {
                    tok: Tok::Kw(Keyword::Mut),
                    span,
                });
                continue;
            }

            if raw == '_' || raw.is_alphabetic() {
                let word = self.read_ident();
                let tok = match lang::lookup(&word) {
                    Some(kw) => Tok::Kw(kw),
                    None => Tok::Ident(word),
                };
                tokens.push(Token { tok, span });
                continue;
            }

            let c = normalize(raw);
            self.bump();
            let punct = match c {
                '(' => Punct::LParen,
                ')' => Punct::RParen,
                '{' => Punct::LBrace,
                '}' => Punct::RBrace,
                '[' => Punct::LBracket,
                ']' => Punct::RBracket,
                ',' => Punct::Comma,
                ':' => Punct::Colon,
                ';' => Punct::Semi,
                '+' => Punct::Plus,
                '*' => Punct::Star,
                '/' => Punct::Slash,
                '%' => Punct::Percent,
                '=' => {
                    if self.peek(0) == Some('=') {
                        self.bump();
                        Punct::EqEq
                    } else {
                        Punct::Eq
                    }
                }
                '!' => {
                    if self.peek(0) == Some('=') {
                        self.bump();
                        Punct::NotEq
                    } else {
                        Punct::Bang
                    }
                }
                '<' => {
                    if self.peek(0) == Some('=') {
                        self.bump();
                        Punct::LtEq
                    } else {
                        Punct::Lt
                    }
                }
                '>' => {
                    if self.peek(0) == Some('=') {
                        self.bump();
                        Punct::GtEq
                    } else {
                        Punct::Gt
                    }
                }
                '&' => {
                    if self.peek(0) == Some('&') {
                        self.bump();
                        Punct::AndAnd
                    } else {
                        return Err(
                            Diag::new(span, "unexpected `&`").with_hint("use `&&` for logical and")
                        );
                    }
                }
                '|' => {
                    if self.peek(0) == Some('|') {
                        self.bump();
                        Punct::OrOr
                    } else {
                        return Err(
                            Diag::new(span, "unexpected `|`").with_hint("use `||` for logical or")
                        );
                    }
                }
                '-' => {
                    if self.peek(0) == Some('>') {
                        self.bump();
                        Punct::Arrow
                    } else {
                        Punct::Minus
                    }
                }
                '.' => {
                    if self.peek(0) == Some('.') {
                        self.bump();
                        if self.peek(0) == Some('=') {
                            self.bump();
                            Punct::DotDotEq
                        } else {
                            Punct::DotDot
                        }
                    } else {
                        Punct::Dot
                    }
                }
                other => {
                    let diag = Diag::new(span, format!("unexpected character `{other}`"));
                    let diag = match other {
                        '\'' => diag.with_hint(
                            "character literals are not supported; use a double-quoted string and `char_at(s, i)`",
                        ),
                        _ => diag,
                    };
                    return Err(diag);
                }
            };
            tokens.push(Token {
                tok: Tok::Punct(punct),
                span,
            });
        }
    }

    fn skip_trivia(&mut self) -> Result<(), Diag> {
        loop {
            match self.peek(0) {
                Some(c) if c.is_whitespace() => {
                    self.bump();
                }
                Some('#') => {
                    while let Some(c) = self.peek(0) {
                        self.bump();
                        if c == '\n' {
                            break;
                        }
                    }
                }
                Some('/') if self.peek(1) == Some('/') => {
                    while let Some(c) = self.peek(0) {
                        self.bump();
                        if c == '\n' {
                            break;
                        }
                    }
                }
                Some('/') if self.peek(1) == Some('*') => {
                    let start = self.span();
                    self.bump();
                    self.bump();
                    let mut depth = 1usize;
                    while depth > 0 {
                        match (self.peek(0), self.peek(1)) {
                            (Some('/'), Some('*')) => {
                                self.bump();
                                self.bump();
                                depth += 1;
                            }
                            (Some('*'), Some('/')) => {
                                self.bump();
                                self.bump();
                                depth -= 1;
                            }
                            (Some(_), _) => {
                                self.bump();
                            }
                            (None, _) => {
                                return Err(Diag::new(start, "unterminated block comment"));
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn read_ident(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek(0) {
            if c == '_' || c.is_alphanumeric() {
                s.push(c);
                self.bump();
            } else {
                break;
            }
        }
        s
    }

    fn read_number(&mut self, span: Span) -> Result<i64, Diag> {
        let mut raw = String::new();
        while let Some(c) = self.peek(0) {
            if let Some(d) = fw_digit(c) {
                raw.push(d);
                self.bump();
            } else if c.is_ascii_digit() {
                raw.push(c);
                self.bump();
            } else if c == '_' {
                self.bump();
            } else {
                break;
            }
        }
        raw.parse::<i64>().map_err(|_| {
            Diag::new(
                span,
                format!("integer literal `{raw}` does not fit in 64 bits"),
            )
        })
    }

    fn read_string(&mut self, start: Span) -> Result<String, Diag> {
        self.bump(); // opening quote
        let mut value = String::new();
        loop {
            match self.bump() {
                Some('"') => return Ok(value),
                Some('\\') => match self.bump() {
                    Some('n') => value.push('\n'),
                    Some('t') => value.push('\t'),
                    Some('r') => value.push('\r'),
                    Some('0') => value.push('\0'),
                    Some('\\') => value.push('\\'),
                    Some('"') => value.push('"'),
                    Some('\'') => value.push('\''),
                    Some(other) => {
                        return Err(Diag::new(
                            self.span(),
                            format!("unknown escape `\\{other}`"),
                        ));
                    }
                    None => return Err(Diag::new(start, "unterminated string literal")),
                },
                Some('\n') => {
                    return Err(
                        Diag::new(start, "string literal cannot contain a raw newline")
                            .with_hint("use `\\n` for a newline"),
                    );
                }
                Some(c) => value.push(c),
                None => return Err(Diag::new(start, "unterminated string literal")),
            }
        }
    }
}
