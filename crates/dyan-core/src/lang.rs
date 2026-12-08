//! Language surface variants.
//!
//! The lexer accepts the union of every variant's spellings. A variant only
//! controls which spelling the formatter/prompt emits. This lets all variants
//! share one parser, checker, IR and backend: a key architectural requirement
//! for fair benchmarking.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keyword {
    Fn,
    Let,
    Mut,
    If,
    Else,
    While,
    For,
    In,
    Return,
    Break,
    Continue,
    True,
    False,
    Print,
    Struct,
    TypeInt,
    TypeBool,
    TypeString,
}

pub struct Variant {
    pub id: &'static str,
    pub label: &'static str,
    /// Prefer the compact surface: one-keyword `设` for `let mut` and
    /// parenthesis-free `印 expr;`. The long forms remain accepted.
    pub compact: bool,
    pub keywords: &'static [(Keyword, &'static str)],
}

impl Variant {
    pub fn spell(&self, kw: Keyword) -> &'static str {
        self.keywords
            .iter()
            .find(|(k, _)| *k == kw)
            .map(|(_, s)| *s)
            .expect("variant is missing a keyword")
    }
}

pub const EN: Variant = Variant {
    id: "en",
    label: "English keywords",
    compact: false,
    keywords: &[
        (Keyword::Fn, "fn"),
        (Keyword::Let, "let"),
        (Keyword::Mut, "mut"),
        (Keyword::If, "if"),
        (Keyword::Else, "else"),
        (Keyword::While, "while"),
        (Keyword::For, "for"),
        (Keyword::In, "in"),
        (Keyword::Return, "return"),
        (Keyword::Break, "break"),
        (Keyword::Continue, "continue"),
        (Keyword::True, "true"),
        (Keyword::False, "false"),
        (Keyword::Print, "print"),
        (Keyword::Struct, "struct"),
        (Keyword::TypeInt, "int"),
        (Keyword::TypeBool, "bool"),
        (Keyword::TypeString, "string"),
    ],
};

pub const ZH: Variant = Variant {
    id: "zh",
    label: "Chinese keywords",
    compact: true,
    keywords: &[
        (Keyword::Fn, "函"),
        (Keyword::Let, "令"),
        (Keyword::Mut, "变"),
        (Keyword::If, "若"),
        (Keyword::Else, "否"),
        (Keyword::While, "当"),
        (Keyword::For, "逐"),
        (Keyword::In, "于"),
        (Keyword::Return, "返"),
        (Keyword::Break, "停"),
        (Keyword::Continue, "续"),
        (Keyword::True, "真"),
        (Keyword::False, "假"),
        (Keyword::Print, "印"),
        (Keyword::Struct, "构"),
        (Keyword::TypeInt, "整"),
        (Keyword::TypeBool, "布"),
        (Keyword::TypeString, "串"),
    ],
};

/// A mixed variant: conventional English control-flow words plus Chinese type
/// names and the preposition `于`. This is a benchmark hypothesis, not a
/// commitment.
pub const HYBRID: Variant = Variant {
    id: "hy",
    label: "Hybrid keywords",
    compact: false,
    keywords: &[
        (Keyword::Fn, "fn"),
        (Keyword::Let, "let"),
        (Keyword::Mut, "mut"),
        (Keyword::If, "if"),
        (Keyword::Else, "else"),
        (Keyword::While, "while"),
        (Keyword::For, "for"),
        (Keyword::In, "于"),
        (Keyword::Return, "return"),
        (Keyword::Break, "break"),
        (Keyword::Continue, "continue"),
        (Keyword::True, "真"),
        (Keyword::False, "假"),
        (Keyword::Print, "print"),
        (Keyword::Struct, "struct"),
        (Keyword::TypeInt, "整"),
        (Keyword::TypeBool, "bool"),
        (Keyword::TypeString, "串"),
    ],
};

pub fn variants() -> &'static [&'static Variant] {
    &[&EN, &ZH, &HYBRID]
}

pub fn variant(id: &str) -> Option<&'static Variant> {
    variants().iter().copied().find(|v| v.id == id)
}

/// Builtins are plain function names, not keywords. Chinese offers short
/// aliases so a Chinese program does not have to switch scripts for `push`,
/// `len`, `char_at` and `to_string`. English spellings stay valid everywhere.
pub fn canonical_builtin(word: &str) -> Option<&'static str> {
    match word {
        "push" | "推" => Some("push"),
        "len" | "长" => Some("len"),
        "char_at" | "字" => Some("char_at"),
        "to_string" | "转串" => Some("to_string"),
        _ => None,
    }
}

pub fn is_builtin(word: &str) -> bool {
    canonical_builtin(word).is_some()
}

/// Spelling the formatter and prompt should use for a canonical builtin name.
pub fn builtin_spell(variant: &Variant, canonical: &str) -> String {
    if variant.id == "zh" {
        match canonical {
            "push" => return "推".to_string(),
            "len" => return "长".to_string(),
            "char_at" => return "字".to_string(),
            "to_string" => return "转串".to_string(),
            _ => {}
        }
    }
    canonical.to_string()
}

/// Resolve a word against all variants. Exact, whole-token matching only.
pub fn lookup(word: &str) -> Option<Keyword> {
    for v in variants() {
        for (kw, spelling) in v.keywords {
            if *spelling == word {
                return Some(*kw);
            }
        }
    }
    None
}

/// `设` is a compact spelling of `令 变`. The lexer expands it into the two
/// canonical tokens, so the parser, checker and IR never see a new construct.
pub fn is_compact_mut(word: &str) -> bool {
    word == "设"
}

/// True if the word is reserved in any variant. Reserved words cannot be
/// identifiers, which keeps the union grammar unambiguous.
pub fn is_reserved(word: &str) -> bool {
    lookup(word).is_some() || is_compact_mut(word)
}
