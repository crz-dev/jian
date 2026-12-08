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
        (Keyword::Else, "否则"),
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

/// The compact card agents should be given instead of the full spec. Keep it
/// under ~600 characters: it is charged on every fresh session.
pub const CHEATSHEET_ZH: &str = "\
Jian(zh) cheat sheet
fn=函 let=令 let-mut=设 if=若 else=否则 while=当 for=逐 in=于 return=返 print=印 struct=构 int=整 bool=布 string=串 break=停 continue=续 true=真/是 false=假/否
Types 整 布 串 [整] [串]. `设`/`令`/`let` declare mutable locals; a newline or `;` ends a statement; the last expression returns; `main()` has no return type.
若 c { } 否则 { }; 当 c { }; 逐 x 于 xs { }; 于 0..n (excludes n) / 0..=n.
构 P { x: 整 }; P { x: 1 }; p.x; p.x=2; xs[0]=9; empty list `[]` or `设 xs: [整] = []`.
Calls use parentheses: 长(xs) 推(xs,v) 字(s,i) 分(s,sep) 合(xs,sep). Builtins 转串 修 含 转整 倒串 换 升 降 绝 小 大. `+` joins strings. // comment.
";

pub const CHEATSHEET_EN: &str = "\
Jian(en) grammar card
fn f(xs: [int]) -> int { let mut t = 0
  for x in xs { t = t + x }
  t }
let/let mut, if/else, while, break/continue; 0..n excludes n, 0..=n includes n; print e; return e. Locals are mutable.
Types int bool string [int] [string]; struct P { x: int }; P { x: 1 }; p.x; p.x = 2; xs[0] = 9.
Builtins len push char_at to_string split join trim contains to_int replace upper lower abs min max; + concatenates strings; // comments.
Statements end at newline or ;. The last expression of a function is returned.
";

pub const CHEATSHEET_HY: &str = "\
Jian(hy) grammar card
fn f(xs: [整]) -> 整 { let mut t = 0
  for x 于 xs { t = t + x }
  t }
let/let mut, if/else, while, break/continue; 0..n excludes n, 0..=n includes n; print e; return e. Locals are mutable.
Types 整 bool 串 [整] [串]; struct P { x: 整 }; P { x: 1 }; p.x; p.x = 2; xs[0] = 9.
Builtins 长 推 字 转串 分 合 修 含 转整 倒串 (English names also work); + concatenates strings; // comments.
Statements end at newline or ;. The last expression of a function is returned.
";

pub fn variant(id: &str) -> Option<&'static Variant> {
    variants().iter().copied().find(|v| v.id == id)
}

/// Builtins are plain function names, not keywords. Chinese offers short
/// aliases so a Chinese program does not have to switch scripts for `push`,
/// `len`, `char_at` and `to_string`. English spellings stay valid everywhere.
pub fn canonical_builtin(word: &str) -> Option<&'static str> {
    match word {
        "push" | "推" => Some("push"),
        "len" | "长" | "length" | "size" => Some("len"),
        "char_at" | "字" | "字符" | "取" => Some("char_at"),
        "range" | "列" => Some("range"),
        "to_string" | "转串" => Some("to_string"),
        "split" | "分" | "切" | "分割" => Some("split"),
        "join" | "合" | "连接" => Some("join"),
        "trim" | "修" | "去空格" | "修剪" | "修整" => Some("trim"),
        "contains" | "含" | "包含" => Some("contains"),
        "starts_with" | "始" => Some("starts_with"),
        "ends_with" | "末" => Some("ends_with"),
        "to_int" | "转整" | "转整数" => Some("to_int"),
        "str_reverse" | "倒串" | "反转" => Some("str_reverse"),
        "replace" | "换" | "替换" => Some("replace"),
        "upper" | "升" | "大写" => Some("upper"),
        "lower" | "降" | "小写" => Some("lower"),
        "abs" | "绝" | "绝对值" => Some("abs"),
        "min" | "小" | "最小" => Some("min"),
        "max" | "大" | "最大" => Some("max"),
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
            "split" => return "分".to_string(),
            "join" => return "合".to_string(),
            "trim" => return "修".to_string(),
            "contains" => return "含".to_string(),
            "starts_with" => return "始".to_string(),
            "ends_with" => return "末".to_string(),
            "to_int" => return "转整".to_string(),
            "str_reverse" => return "倒串".to_string(),
            "replace" => return "换".to_string(),
            "upper" => return "升".to_string(),
            "lower" => return "降".to_string(),
            "abs" => return "绝".to_string(),
            "min" => return "小".to_string(),
            "max" => return "大".to_string(),
            _ => {}
        }
    }
    canonical.to_string()
}

/// Resolve a word against all variants. Exact, whole-token matching only.
pub fn lookup(word: &str) -> Option<Keyword> {
    // Natural Chinese truth words. `否` cannot be `else` for this reason;
    // the Chinese `else` is the two-character `否则`.
    if word == "是" {
        return Some(Keyword::True);
    }
    if word == "否" {
        return Some(Keyword::False);
    }
    // Natural synonyms models use even when the card says otherwise.
    if word == "归" || word == "返回" || word == "回" {
        return Some(Keyword::Return);
    }
    if word == "如" || word == "如果" {
        return Some(Keyword::If);
    }
    if word == "不然" {
        return Some(Keyword::Else);
    }
    if word == "打印" || word == "输出" {
        return Some(Keyword::Print);
    }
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
