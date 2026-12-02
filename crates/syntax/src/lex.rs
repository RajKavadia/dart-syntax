#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kw {
    Abstract,
    As,
    Assert,
    Break,
    Case,
    Catch,
    Class,
    Const,
    Continue,
    Covariant,
    Default,
    Deferred,
    Do,
    Dynamic,
    Else,
    Enum,
    Export,
    Extends,
    Extension,
    External,
    Factory,
    False,
    Final,
    Finally,
    For,
    Get,
    Hide,
    If,
    Implements,
    Import,
    In,
    Interface,
    Is,
    Late,
    Library,
    Mixin,
    New,
    Null,
    Of,
    On,
    Operator,
    Part,
    Required,
    Return,
    Rethrow,
    Set,
    Show,
    Static,
    Super,
    Switch,
    This,
    Throw,
    True,
    Try,
    Typedef,
    Var,
    Void,
    While,
    With,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok {
    Ident,
    Keyword(Kw),
    Int,
    Double,
    String,
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Lt,
    Gt,
    Comma,
    Semicolon,
    Colon,
    Dot,
    Question,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    EqEq,
    Bang,
    BangEq,
    AmpAmp,
    PipePipe,
    LtEq,
    GtEq,
    Arrow,
    Unknown,
    Eof,
}

#[derive(Debug, Clone, Copy)]
pub struct Token {
    pub kind: Tok,
    pub start: u32,
    pub end: u32,
}

pub fn tokenize(source: &str) -> Vec<Token> {
    let bytes = source.as_bytes();
    let mut i = 0usize;
    let mut tokens = Vec::new();
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'/' && bytes.get(i + 1) == Some(&b'/') {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if c == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            if i + 1 < bytes.len() {
                i += 2;
            } else {
                i = bytes.len();
            }
            continue;
        }
        let start = i as u32;
        let kind = match c {
            b'(' => {
                i += 1;
                Tok::LParen
            }
            b')' => {
                i += 1;
                Tok::RParen
            }
            b'{' => {
                i += 1;
                Tok::LBrace
            }
            b'}' => {
                i += 1;
                Tok::RBrace
            }
            b'[' => {
                i += 1;
                Tok::LBracket
            }
            b']' => {
                i += 1;
                Tok::RBracket
            }
            b',' => {
                i += 1;
                Tok::Comma
            }
            b';' => {
                i += 1;
                Tok::Semicolon
            }
            b':' => {
                i += 1;
                Tok::Colon
            }
            b'.' => {
                i += 1;
                Tok::Dot
            }
            b'?' => {
                i += 1;
                Tok::Question
            }
            b'*' => {
                i += 1;
                Tok::Star
            }
            b'%' => {
                i += 1;
                Tok::Percent
            }
            b'+' => {
                i += 1;
                Tok::Plus
            }
            b'<' => {
                i += 1;
                if bytes.get(i) == Some(&b'=') {
                    i += 1;
                    Tok::LtEq
                } else {
                    Tok::Lt
                }
            }
            b'>' => {
                i += 1;
                if bytes.get(i) == Some(&b'=') {
                    i += 1;
                    Tok::GtEq
                } else {
                    Tok::Gt
                }
            }
            b'=' => {
                i += 1;
                if bytes.get(i) == Some(&b'=') {
                    i += 1;
                    Tok::EqEq
                } else if bytes.get(i) == Some(&b'>') {
                    i += 1;
                    Tok::Arrow
                } else {
                    Tok::Eq
                }
            }
            b'!' => {
                i += 1;
                if bytes.get(i) == Some(&b'=') {
                    i += 1;
                    Tok::BangEq
                } else {
                    Tok::Bang
                }
            }
            b'&' if bytes.get(i + 1) == Some(&b'&') => {
                i += 2;
                Tok::AmpAmp
            }
            b'|' if bytes.get(i + 1) == Some(&b'|') => {
                i += 2;
                Tok::PipePipe
            }
            b'-' => {
                i += 1;
                Tok::Minus
            }
            b'/' => {
                i += 1;
                Tok::Slash
            }
            b'\'' | b'"' => {
                i = scan_string(bytes, i);
                Tok::String
            }
            b'0'..=b'9' => {
                let (next, kind) = scan_number(bytes, i);
                i = next;
                kind
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' | b'$' => {
                i += 1;
                while i < bytes.len() && is_ident_continue(bytes[i]) {
                    i += 1;
                }
                let text = &source[start as usize..i];
                match keyword(text) {
                    Some(kw) => Tok::Keyword(kw),
                    None => Tok::Ident,
                }
            }
            _ => {
                i += 1;
                Tok::Unknown
            }
        };
        tokens.push(Token {
            kind,
            start,
            end: i as u32,
        });
    }
    tokens.push(Token {
        kind: Tok::Eof,
        start: source.len() as u32,
        end: source.len() as u32,
    });
    tokens
}

fn is_ident_continue(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$'
}

fn scan_string(bytes: &[u8], start: usize) -> usize {
    let quote = bytes[start];
    let triple = bytes.get(start + 1) == Some(&quote) && bytes.get(start + 2) == Some(&quote);
    let mut i = if triple { start + 3 } else { start + 1 };
    if triple {
        while i + 2 < bytes.len() {
            if bytes[i] == quote && bytes[i + 1] == quote && bytes[i + 2] == quote {
                return i + 3;
            }
            i += 1;
        }
        bytes.len()
    } else {
        while i < bytes.len() {
            if bytes[i] == b'\\' {
                i += 2;
                continue;
            }
            if bytes[i] == quote {
                return i + 1;
            }
            if bytes[i] == b'\n' {
                return i;
            }
            i += 1;
        }
        bytes.len()
    }
}

fn scan_number(bytes: &[u8], start: usize) -> (usize, Tok) {
    let mut i = start + 1;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let mut kind = Tok::Int;
    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
        kind = Tok::Double;
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if bytes.get(i).is_some_and(|c| *c == b'e' || *c == b'E') {
        let mut j = i + 1;
        if bytes.get(j).is_some_and(|c| *c == b'+' || *c == b'-') {
            j += 1;
        }
        if bytes.get(j).is_some_and(|c| c.is_ascii_digit()) {
            kind = Tok::Double;
            i = j + 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    (i, kind)
}

fn keyword(text: &str) -> Option<Kw> {
    Some(match text {
        "abstract" => Kw::Abstract,
        "as" => Kw::As,
        "assert" => Kw::Assert,
        "break" => Kw::Break,
        "case" => Kw::Case,
        "catch" => Kw::Catch,
        "class" => Kw::Class,
        "const" => Kw::Const,
        "continue" => Kw::Continue,
        "covariant" => Kw::Covariant,
        "default" => Kw::Default,
        "deferred" => Kw::Deferred,
        "do" => Kw::Do,
        "dynamic" => Kw::Dynamic,
        "else" => Kw::Else,
        "enum" => Kw::Enum,
        "export" => Kw::Export,
        "extends" => Kw::Extends,
        "extension" => Kw::Extension,
        "external" => Kw::External,
        "factory" => Kw::Factory,
        "false" => Kw::False,
        "final" => Kw::Final,
        "finally" => Kw::Finally,
        "for" => Kw::For,
        "get" => Kw::Get,
        "hide" => Kw::Hide,
        "if" => Kw::If,
        "implements" => Kw::Implements,
        "import" => Kw::Import,
        "in" => Kw::In,
        "interface" => Kw::Interface,
        "is" => Kw::Is,
        "late" => Kw::Late,
        "library" => Kw::Library,
        "mixin" => Kw::Mixin,
        "new" => Kw::New,
        "null" => Kw::Null,
        "of" => Kw::Of,
        "on" => Kw::On,
        "operator" => Kw::Operator,
        "part" => Kw::Part,
        "required" => Kw::Required,
        "rethrow" => Kw::Rethrow,
        "return" => Kw::Return,
        "set" => Kw::Set,
        "show" => Kw::Show,
        "static" => Kw::Static,
        "super" => Kw::Super,
        "switch" => Kw::Switch,
        "this" => Kw::This,
        "throw" => Kw::Throw,
        "true" => Kw::True,
        "try" => Kw::Try,
        "typedef" => Kw::Typedef,
        "var" => Kw::Var,
        "void" => Kw::Void,
        "while" => Kw::While,
        "with" => Kw::With,
        _ => return None,
    })
}
