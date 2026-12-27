use crate::common_syntax::internal_prelude::*;
use logos::{Lexer, Logos};

pub trait Lex {
    fn lex(self, file_id: FileId) -> Result<Vec<Token>, LexError>;
}

impl Lex for &str {
    fn lex(self, file_id: FileId) -> Result<Vec<Token>, LexError> {
        let mut lex = LogosToken::lexer(self);
        lex.extras.file_id = Some(file_id.clone());
        let mut tokens: Vec<Token> = vec![];
        let mut last_logos_token_summary = StartOfInputOrLogosTokenSummary::StartOfInput;

        loop {
            let token_start_position = lex.extras.position;
            let Some(result) = lex.next() else {
                last_logos_token_summary.validate_lookahead(EndOfInputOrLogosToken::EndOfInput)?;
                return Ok(tokens);
            };

            let Ok(current_logos_token) = result else {
                return Err(LexError {
                    character: match self[lex.extras.position.byte_index..].chars().next() {
                        Some(c) => UnexpectedCharOrEndOfInput::Char(c),
                        None => UnexpectedCharOrEndOfInput::EndOfInput,
                    },
                    position: lex.extras.position,
                    file_id: lex.extras.expect_file_id(),
                });
            };

            let current_logos_token_summary = {
                let end = lex.extras.position;
                let source = &self[token_start_position.byte_index..end.byte_index];

                LogosTokenSummary {
                    kind: current_logos_token.kind(),
                    source,
                    file_id: &file_id,
                }
            };

            last_logos_token_summary
                .validate_lookahead(EndOfInputOrLogosToken::LogosToken(&current_logos_token))?;

            current_logos_token.validate_lookbehind(last_logos_token_summary, &file_id)?;

            let current_token: Option<Token> = match Token::try_from(current_logos_token) {
                Ok(t) => Some(t),

                Err(LogosTokenNotConvertibleError::Comment)
                | Err(LogosTokenNotConvertibleError::Whitespace) => None,

                Err(LogosTokenNotConvertibleError::IllegalCharacter(token)) => {
                    return Err(LexError {
                        character: UnexpectedCharOrEndOfInput::Char(token.character),
                        position: token.span.start,
                        file_id,
                    });
                }
            };

            if let Some(token) = current_token {
                tokens.push(token);
            }

            last_logos_token_summary =
                StartOfInputOrLogosTokenSummary::LogosTokenSummary(current_logos_token_summary);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    DefKw(token::DefKw),
    IndKw(token::IndKw),
    VconKw(token::VconKw),
    ForKw(token::ForKw),
    FuncKw(token::FuncKw),
    DecKw(token::DecKw),
    MatchKw(token::MatchKw),
    ReturnKw(token::ReturnKw),
    CaseKw(token::CaseKw),
    StubKw(token::StubKw),
    SymbolKw(token::SymbolKw),
    LParen(token::LParen),
    RParen(token::RParen),
    LAngle(token::LAngle),
    RAngle(token::RAngle),
    LCurly(token::LCurly),
    RCurly(token::RCurly),
    LSquare(token::LSquare),
    RSquare(token::RSquare),

    Comma(token::Comma),
    Colon(token::Colon),
    Semicolon(token::Semicolon),
    Underscore(token::Underscore),
    AtSign(token::AtSign),
    Equal(token::Equal),

    SimpleNameChain(token::SimpleNameChain),
    StringLiteral(token::StringLiteral),
    UnnamedDeb(token::UnnamedDeb),
    ToBeNamedDeb(token::ToBeNamedDeb),
    Universe(token::Universe),
    Number(token::Number),
}

#[derive(Default)]
struct LogosExtras {
    pub position: TextPosition,
    pub file_id: Option<FileId>,
}

impl LogosExtras {
    fn expect_file_id(&self) -> FileId {
        self.file_id
            .clone()
            .expect("FileId was not set in LogosExtras")
    }
}

#[derive(Logos, Clone, Debug, PartialEq)]
#[logos(extras = LogosExtras)]
enum LogosToken {
    #[token("def", token_callback)]
    DefKw(token::DefKw),

    #[token("ind", token_callback)]
    IndKw(token::IndKw),

    #[token("vcon", token_callback)]
    VconKw(token::VconKw),

    #[token("For", token_callback)]
    ForKw(token::ForKw),

    #[token("func", token_callback)]
    FuncKw(token::FuncKw),

    #[token("dec", token_callback)]
    DecKw(token::DecKw),

    #[token("match", token_callback)]
    MatchKw(token::MatchKw),

    #[token("return", token_callback)]
    ReturnKw(token::ReturnKw),

    #[token("case", token_callback)]
    CaseKw(token::CaseKw),

    #[token("stub", token_callback)]
    StubKw(token::StubKw),

    #[token("symbol", token_callback)]
    SymbolKw(token::SymbolKw),

    #[token("(", token_callback)]
    LParen(token::LParen),

    #[token(")", token_callback)]
    RParen(token::RParen),

    #[token("<", token_callback)]
    LAngle(token::LAngle),

    #[token(">", token_callback)]
    RAngle(token::RAngle),

    #[token("{", token_callback)]
    LCurly(token::LCurly),

    #[token("}", token_callback)]
    RCurly(token::RCurly),

    #[token("[", token_callback)]
    LSquare(token::LSquare),

    #[token("]", token_callback)]
    RSquare(token::RSquare),

    #[token(",", token_callback)]
    Comma(token::Comma),

    #[token(":", token_callback)]
    Colon(token::Colon),

    #[token(";", token_callback)]
    Semicolon(token::Semicolon),

    #[token("_", token_callback)]
    Underscore(token::Underscore),

    #[token("@", token_callback)]
    AtSign(token::AtSign),

    #[token("=", token_callback)]
    Equal(token::Equal),

    #[regex(
        r#"[a-zA-Z][a-zA-Z0-9_]*(\/[a-zA-Z][a-zA-Z0-9_]*)*"#,
        simple_name_callback
    )]
    SimpleNameChain(token::SimpleNameChain),

    #[regex(
        r#""([^"\\\u{0}-\u{1F}\u{7F}]|(\\(["\\nt]|u\{[0-9a-fA-F]+\})))*""#,
        string_literal_callback
    )]
    StringLiteral(token::StringLiteral),

    #[regex(r"\$\$[0-9]+", deb_callback)]
    UnnamedDeb(token::UnnamedDeb),

    #[regex(r"\$[0-9]+", to_be_named_deb_callback)]
    ToBeNamedDeb(token::ToBeNamedDeb),

    #[regex(r"(Set|Prop)[0-9]*", universe_callback)]
    Universe(token::Universe),

    #[regex(r"[0-9]+", number_callback)]
    Number(token::Number),

    #[regex(r"\/\/[^\n]*", span_callback)]
    SingleLineComment(Span),

    #[regex(r"[ \t\n\f]+", whitespace_callback)]
    Whitespace(WhitespaceSummary),

    #[regex(r".", illegal_character_callback, priority = 0)]
    IllegalCharacter(IllegalCharToken),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LogosTokenKind {
    DefKw,
    IndKw,
    VconKw,
    ForKw,
    FuncKw,
    DecKw,
    MatchKw,
    ReturnKw,
    CaseKw,
    StubKw,
    SymbolKw,
    LParen,
    RParen,
    LAngle,
    RAngle,
    LCurly,
    RCurly,
    LSquare,
    RSquare,
    Comma,
    Colon,
    Semicolon,
    Underscore,
    AtSign,
    Equal,
    SimpleNameChain,
    StringLiteral,
    UnnamedDeb,
    ToBeNamedDeb,
    Universe,
    Number,
    SingleLineComment,
    Whitespace,
    IllegalCharacter,
}

impl LogosToken {
    pub fn kind(&self) -> LogosTokenKind {
        match self {
            LogosToken::DefKw(_) => LogosTokenKind::DefKw,
            LogosToken::IndKw(_) => LogosTokenKind::IndKw,
            LogosToken::VconKw(_) => LogosTokenKind::VconKw,
            LogosToken::ForKw(_) => LogosTokenKind::ForKw,
            LogosToken::FuncKw(_) => LogosTokenKind::FuncKw,
            LogosToken::DecKw(_) => LogosTokenKind::DecKw,
            LogosToken::MatchKw(_) => LogosTokenKind::MatchKw,
            LogosToken::ReturnKw(_) => LogosTokenKind::ReturnKw,
            LogosToken::CaseKw(_) => LogosTokenKind::CaseKw,
            LogosToken::StubKw(_) => LogosTokenKind::StubKw,
            LogosToken::SymbolKw(_) => LogosTokenKind::SymbolKw,
            LogosToken::LParen(_) => LogosTokenKind::LParen,
            LogosToken::RParen(_) => LogosTokenKind::RParen,
            LogosToken::LAngle(_) => LogosTokenKind::LAngle,
            LogosToken::RAngle(_) => LogosTokenKind::RAngle,
            LogosToken::LCurly(_) => LogosTokenKind::LCurly,
            LogosToken::RCurly(_) => LogosTokenKind::RCurly,
            LogosToken::LSquare(_) => LogosTokenKind::LSquare,
            LogosToken::RSquare(_) => LogosTokenKind::RSquare,
            LogosToken::Comma(_) => LogosTokenKind::Comma,
            LogosToken::Colon(_) => LogosTokenKind::Colon,
            LogosToken::Semicolon(_) => LogosTokenKind::Semicolon,
            LogosToken::Underscore(_) => LogosTokenKind::Underscore,
            LogosToken::AtSign(_) => LogosTokenKind::AtSign,
            LogosToken::Equal(_) => LogosTokenKind::Equal,
            LogosToken::SimpleNameChain(_) => LogosTokenKind::SimpleNameChain,
            LogosToken::StringLiteral(_) => LogosTokenKind::StringLiteral,
            LogosToken::UnnamedDeb(_) => LogosTokenKind::UnnamedDeb,
            LogosToken::ToBeNamedDeb(_) => LogosTokenKind::ToBeNamedDeb,
            LogosToken::Universe(_) => LogosTokenKind::Universe,
            LogosToken::Number(_) => LogosTokenKind::Number,
            LogosToken::SingleLineComment(_) => LogosTokenKind::SingleLineComment,
            LogosToken::Whitespace(_) => LogosTokenKind::Whitespace,
            LogosToken::IllegalCharacter(_) => LogosTokenKind::IllegalCharacter,
        }
    }
}

#[derive(Clone, Copy)]
enum StartOfInputOrLogosTokenSummary<'a> {
    StartOfInput,
    LogosTokenSummary(LogosTokenSummary<'a>),
}

#[derive(Clone, Copy)]
struct LogosTokenSummary<'a> {
    kind: LogosTokenKind,
    source: &'a str,
    file_id: &'a FileId,
}

#[derive(Clone, Copy)]
enum EndOfInputOrLogosToken<'a> {
    EndOfInput,
    LogosToken(&'a LogosToken),
}

#[derive(Clone, Debug)]
enum LogosTokenNotConvertibleError {
    Comment,
    Whitespace,
    IllegalCharacter(IllegalCharToken),
}

impl TryFrom<LogosToken> for Token {
    type Error = LogosTokenNotConvertibleError;

    fn try_from(value: LogosToken) -> Result<Self, Self::Error> {
        Ok(match value {
            LogosToken::DefKw(t) => Token::DefKw(t),
            LogosToken::IndKw(t) => Token::IndKw(t),
            LogosToken::VconKw(t) => Token::VconKw(t),
            LogosToken::ForKw(t) => Token::ForKw(t),
            LogosToken::FuncKw(t) => Token::FuncKw(t),
            LogosToken::DecKw(t) => Token::DecKw(t),
            LogosToken::MatchKw(t) => Token::MatchKw(t),
            LogosToken::ReturnKw(t) => Token::ReturnKw(t),
            LogosToken::CaseKw(t) => Token::CaseKw(t),
            LogosToken::StubKw(t) => Token::StubKw(t),
            LogosToken::SymbolKw(t) => Token::SymbolKw(t),
            LogosToken::LParen(t) => Token::LParen(t),
            LogosToken::RParen(t) => Token::RParen(t),
            LogosToken::LAngle(t) => Token::LAngle(t),
            LogosToken::RAngle(t) => Token::RAngle(t),
            LogosToken::LCurly(t) => Token::LCurly(t),
            LogosToken::RCurly(t) => Token::RCurly(t),
            LogosToken::LSquare(t) => Token::LSquare(t),
            LogosToken::RSquare(t) => Token::RSquare(t),
            LogosToken::Comma(t) => Token::Comma(t),
            LogosToken::Colon(t) => Token::Colon(t),
            LogosToken::Semicolon(t) => Token::Semicolon(t),
            LogosToken::Underscore(t) => Token::Underscore(t),
            LogosToken::AtSign(t) => Token::AtSign(t),
            LogosToken::Equal(t) => Token::Equal(t),
            LogosToken::SimpleNameChain(t) => Token::SimpleNameChain(t),
            LogosToken::StringLiteral(t) => Token::StringLiteral(t),
            LogosToken::UnnamedDeb(t) => Token::UnnamedDeb(t),
            LogosToken::ToBeNamedDeb(t) => Token::ToBeNamedDeb(t),
            LogosToken::Universe(t) => Token::Universe(t),
            LogosToken::Number(t) => Token::Number(t),

            LogosToken::SingleLineComment(_) => return Err(LogosTokenNotConvertibleError::Comment),

            LogosToken::Whitespace(_) => return Err(LogosTokenNotConvertibleError::Whitespace),

            LogosToken::IllegalCharacter(t) => {
                return Err(LogosTokenNotConvertibleError::IllegalCharacter(t));
            }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WhitespaceSummary {
    pub first_char: char,
    pub start: TextPosition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IllegalCharToken {
    pub character: char,
    pub span: Span,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Span {
    pub file_id: FileId,
    pub start: TextPosition,
    pub end: TextPosition,
}

impl Debug for Span {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Span {
            file_id,
            start,
            end,
        } = self;
        write!(
            f,
            "{}:({},{},[{}] to {},{},[{}])",
            file_id.value,
            start.zline + 1,
            start.zcolumn + 1,
            start.byte_index,
            end.zline + 1,
            end.zcolumn + 1,
            end.byte_index
        )
    }
}

impl Span {
    pub fn merge(&self, end: &Self) -> Result<Self, SpanMergeError> {
        if self.file_id != end.file_id {
            return Err(SpanMergeError {
                start_file_id: self.file_id.clone(),
                end_file_id: end.file_id.clone(),
            });
        }
        Ok(Self {
            file_id: self.file_id.clone(),
            start: self.start,
            end: end.end,
        })
    }
}

#[derive(Clone, Debug)]
pub struct SpanMergeError {
    pub start_file_id: FileId,
    pub end_file_id: FileId,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileId {
    pub value: Rc<str>,
}

impl Debug for FileId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "FileId({})", self.value)
    }
}

impl FileId {
    pub fn from_str(s: &str) -> Self {
        FileId { value: Rc::from(s) }
    }
}

/// All fields are zero-based (i.e., the first line is line 0).
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct TextPosition {
    /// Zero-based line number
    pub zline: usize,

    /// Zero-based column number
    pub zcolumn: usize,

    pub byte_index: usize,
}

impl Debug for TextPosition {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "TextPosition({},{},[{}])",
            self.zline + 1,
            self.zcolumn + 1,
            self.byte_index
        )
    }
}

#[derive(Clone, Debug)]
pub struct LexError {
    pub character: UnexpectedCharOrEndOfInput,
    pub position: TextPosition,
    pub file_id: FileId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnexpectedCharOrEndOfInput {
    EndOfInput,
    Char(char),
}

fn token_callback<Tag>(lex: &mut Lexer<LogosToken>) -> token::SpanToken<Tag> {
    let span = span_callback(lex);
    token::SpanToken::new(span)
}

fn span_callback(lex: &mut Lexer<LogosToken>) -> Span {
    let file_id = lex.extras.expect_file_id();
    let start = lex.extras.position;
    advance_extras(lex);
    let end = lex.extras.position;
    Span {
        file_id,
        start,
        end,
    }
}

fn simple_name_callback(lex: &mut Lexer<LogosToken>) -> token::SimpleNameChain {
    let file_id = lex.extras.expect_file_id();

    let value = NameCore {
        value: lex.slice().to_string(),
    };

    let span = {
        let start = lex.extras.position;
        advance_extras(lex);
        let end = lex.extras.position;
        Span {
            file_id,
            start,
            end,
        }
    };

    token::SimpleNameChain { value, span }
}

fn string_literal_callback(lex: &mut Lexer<LogosToken>) -> token::StringLiteral {
    let file_id = lex.extras.expect_file_id();

    let source = lex.slice().to_string();
    // TODO: This `.unwrap()` is actually unsound.
    // We need to properly handle bad Unicode escapes.
    // See Kai's lexer for more info (Kai v5).
    let value = parse_string_literal(&source).unwrap();

    let span = {
        let start = lex.extras.position;
        advance_extras(lex);
        let end = lex.extras.position;
        Span {
            file_id,
            start,
            end,
        }
    };

    token::StringLiteral {
        source,
        value,
        span,
    }
}

/// If the parse succeeds, this returns `Ok(v)` where `v` is the value of the string.
///
/// If an unexpected character is encountered, this returns `Err(Some(i))` where
/// `i` is the index of the unexpected character.
///
/// If an invalid Unicode hexadecimal escape sequence is encountered,
/// this returns `Err(Some(i))` where `i` is the index of the escape sequence's `'}'` character.
///
/// If an unexpected end of input is encountered, this returns `Err(None)`.
fn parse_string_literal(s: &str) -> Result<String, Option<usize>> {
    let mut char_indices = s.char_indices();

    // Check that the first character is a double quote.
    {
        let Some((i, first_char)) = char_indices.next() else {
            return Err(None);
        };

        if first_char != '"' {
            return Err(Some(i));
        }
    }

    let mut out = String::new();

    while let Some((i, c)) = char_indices.next() {
        match c {
            '"' => {
                return if let Some((i, _)) = char_indices.next() {
                    // If the string literal continues beyond the closing quote,
                    // return an error.
                    Err(Some(i))
                } else {
                    Ok(out)
                };
            }

            '\\' => match char_indices.next() {
                None => return Err(None),
                Some((_, '\"')) => out.push('"'),
                Some((_, '\\')) => out.push('\\'),
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),

                Some((_, 'u')) => {
                    // Check that the next character is '{'.
                    {
                        let Some((i, c)) = char_indices.next() else {
                            return Err(None);
                        };

                        if c != '{' {
                            return Err(Some(i));
                        }
                    }

                    let hex_substr_start_index = {
                        let Some((i, c)) = char_indices.next() else {
                            return Err(None);
                        };

                        if !c.is_ascii_hexdigit() {
                            return Err(Some(i));
                        }

                        i
                    };

                    let parsed_escape = loop {
                        let Some((i, c)) = char_indices.next() else {
                            return Err(None);
                        };

                        if c == '}' {
                            let Ok(n) = u32::from_str_radix(&s[hex_substr_start_index..i], 16)
                            else {
                                return Err(Some(i));
                            };

                            let Some(c) = char::from_u32(n) else {
                                return Err(Some(i));
                            };

                            break c;
                        }

                        if !c.is_ascii_hexdigit() {
                            return Err(Some(i));
                        }
                    };

                    out.push(parsed_escape);
                }

                // If the escape sequence is not recognized, return an error.
                Some((i, _)) => return Err(Some(i)),
            },

            '\u{0}'..='\u{1F}' | '\u{7F}' => {
                // If the character is a control character, return an error.
                return Err(Some(i));
            }

            _ => out.push(c),
        }
    }

    Err(None)
}

fn deb_callback(lex: &mut Lexer<LogosToken>) -> token::UnnamedDeb {
    let deb = Deb::new(lex.slice()["$$".len()..].parse().unwrap());

    let file_id = lex.extras.expect_file_id();
    let start = lex.extras.position;
    advance_extras(lex);
    let end = lex.extras.position;
    let span = Span {
        file_id,
        start,
        end,
    };

    token::UnnamedDeb { deb, span }
}

fn to_be_named_deb_callback(lex: &mut Lexer<LogosToken>) -> token::ToBeNamedDeb {
    let deb = Deb::new(lex.slice()["$".len()..].parse().unwrap());

    let file_id = lex.extras.expect_file_id();
    let start = lex.extras.position;
    advance_extras(lex);
    let end = lex.extras.position;
    let span = Span {
        file_id,
        start,
        end,
    };

    token::ToBeNamedDeb { deb, span }
}

fn universe_callback(lex: &mut Lexer<LogosToken>) -> token::Universe {
    let universe = parse_universe(lex.slice()).unwrap();

    let file_id = lex.extras.expect_file_id();
    let start = lex.extras.position;
    advance_extras(lex);
    let end = lex.extras.position;
    let span = Span {
        file_id,
        start,
        end,
    };

    token::Universe { universe, span }
}

fn number_callback(lex: &mut Lexer<LogosToken>) -> token::Number {
    let number: usize = lex.slice().parse().unwrap();

    let file_id = lex.extras.expect_file_id();
    let start = lex.extras.position;
    advance_extras(lex);
    let end = lex.extras.position;
    let span = Span {
        file_id,
        start,
        end,
    };

    token::Number { number, span }
}

fn whitespace_callback(lex: &mut Lexer<LogosToken>) -> WhitespaceSummary {
    let first_char = lex.slice().chars().next().unwrap();

    let start = lex.extras.position;
    advance_extras(lex);

    WhitespaceSummary { first_char, start }
}

fn illegal_character_callback(lex: &mut Lexer<LogosToken>) -> IllegalCharToken {
    let character = lex.slice().chars().next().unwrap();

    let file_id = lex.extras.expect_file_id();
    let start = lex.extras.position;
    advance_extras(lex);
    let end = lex.extras.position;
    let span = Span {
        file_id,
        start,
        end,
    };

    IllegalCharToken { character, span }
}

fn advance_extras(lex: &mut Lexer<LogosToken>) {
    for c in lex.slice().chars() {
        if c == '\n' {
            lex.extras.position.zline += 1;
            lex.extras.position.zcolumn = 0;
        } else {
            lex.extras.position.zcolumn += 1;
        }
    }

    lex.extras.position.byte_index += lex.slice().len();
}

fn parse_universe(s: &str) -> Option<Universe> {
    if s.starts_with("Set") {
        let level = s["Set".len()..].parse().unwrap_or(0);
        return Some(Universe {
            erasable: false,
            level,
        });
    }

    if s.starts_with("Prop") {
        let level = s["Prop".len()..].parse().unwrap_or(0);
        return Some(Universe {
            erasable: true,
            level,
        });
    }

    None
}

impl Token {
    pub fn span(&self) -> Span {
        match self {
            Token::DefKw(s) => s.span.clone(),
            Token::IndKw(s) => s.span.clone(),
            Token::VconKw(s) => s.span.clone(),
            Token::ForKw(s) => s.span.clone(),
            Token::FuncKw(s) => s.span.clone(),
            Token::DecKw(s) => s.span.clone(),
            Token::MatchKw(s) => s.span.clone(),
            Token::ReturnKw(s) => s.span.clone(),
            Token::CaseKw(s) => s.span.clone(),
            Token::StubKw(s) => s.span.clone(),
            Token::SymbolKw(s) => s.span.clone(),
            Token::LParen(s) => s.span.clone(),
            Token::RParen(s) => s.span.clone(),
            Token::LAngle(s) => s.span.clone(),
            Token::RAngle(s) => s.span.clone(),
            Token::LCurly(s) => s.span.clone(),
            Token::RCurly(s) => s.span.clone(),
            Token::LSquare(s) => s.span.clone(),
            Token::RSquare(s) => s.span.clone(),
            Token::Comma(s) => s.span.clone(),
            Token::Colon(s) => s.span.clone(),
            Token::Semicolon(s) => s.span.clone(),
            Token::Underscore(s) => s.span.clone(),
            Token::AtSign(s) => s.span.clone(),
            Token::Equal(s) => s.span.clone(),

            Token::SimpleNameChain(t) => t.span.clone(),
            Token::StringLiteral(t) => t.span.clone(),
            Token::UnnamedDeb(t) => t.span.clone(),
            Token::ToBeNamedDeb(t) => t.span.clone(),
            Token::Universe(t) => t.span.clone(),
            Token::Number(t) => t.span.clone(),
        }
    }
}

fn get_most_significant_base_10_digit(n: usize) -> u8 {
    let mut n = n;
    while n >= 10 {
        n /= 10;
    }
    n as u8
}

/// We forbid certain characters from appearing after certain tokens.
/// Otherwise, the lexer would erroneously accept inputs like `"123hi"`
/// (in this case, it would be lexed as `[Number(123), SimpleNameChain("hi")]`,
/// even though it _should_ result in a LexError).
///
/// Normally, we would use regex lookarounds for this purpose.
/// However, the `logos` crate has little to no support for lookarounds.
/// Therefore, we manually implement lookaround validation logic here.
mod lookarounds {
    use super::*;

    impl LogosToken {
        pub fn validate_lookbehind(
            &self,
            previous: StartOfInputOrLogosTokenSummary,
            file_id: &FileId,
        ) -> Result<(), LexError> {
            match self.kind() {
                LogosTokenKind::DefKw
                | LogosTokenKind::IndKw
                | LogosTokenKind::VconKw
                | LogosTokenKind::ForKw
                | LogosTokenKind::FuncKw
                | LogosTokenKind::DecKw
                | LogosTokenKind::MatchKw
                | LogosTokenKind::ReturnKw
                | LogosTokenKind::CaseKw
                | LogosTokenKind::StubKw
                | LogosTokenKind::SymbolKw
                | LogosTokenKind::Underscore
                | LogosTokenKind::SimpleNameChain
                | LogosTokenKind::UnnamedDeb
                | LogosTokenKind::Universe
                | LogosTokenKind::Number => {
                    if previous.ends_with_letter_digit_underscore_slash_or_backslash() {
                        return Err(LexError {
                            character: UnexpectedCharOrEndOfInput::Char(self.first_char()),
                            position: self.span_start(),
                            file_id: file_id.clone(),
                        });
                    }

                    Ok(())
                }

                LogosTokenKind::StringLiteral | LogosTokenKind::ToBeNamedDeb => Ok(()),

                LogosTokenKind::LParen
                | LogosTokenKind::RParen
                | LogosTokenKind::LAngle
                | LogosTokenKind::RAngle
                | LogosTokenKind::LCurly
                | LogosTokenKind::RCurly
                | LogosTokenKind::LSquare
                | LogosTokenKind::RSquare
                | LogosTokenKind::Comma
                | LogosTokenKind::Colon
                | LogosTokenKind::Semicolon
                | LogosTokenKind::Equal
                | LogosTokenKind::SingleLineComment
                | LogosTokenKind::Whitespace
                | LogosTokenKind::IllegalCharacter
                | LogosTokenKind::AtSign => Ok(()),
            }
        }
    }

    impl StartOfInputOrLogosTokenSummary<'_> {
        fn ends_with_letter_digit_underscore_slash_or_backslash(&self) -> bool {
            match self {
                StartOfInputOrLogosTokenSummary::StartOfInput => false,

                StartOfInputOrLogosTokenSummary::LogosTokenSummary(token) => {
                    matches!( token.last_char(),'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '/' | '\\'  )
                }
            }
        }
    }

    impl StartOfInputOrLogosTokenSummary<'_> {
        pub fn validate_lookahead(&self, next: EndOfInputOrLogosToken) -> Result<(), LexError> {
            match self {
                Self::StartOfInput => Ok(()),
                Self::LogosTokenSummary(summary) => summary.validate_lookahead(next),
            }
        }
    }

    impl LogosTokenSummary<'_> {
        pub fn validate_lookahead(&self, next: EndOfInputOrLogosToken) -> Result<(), LexError> {
            match self.kind {
                LogosTokenKind::DefKw
                | LogosTokenKind::IndKw
                | LogosTokenKind::VconKw
                | LogosTokenKind::ForKw
                | LogosTokenKind::FuncKw
                | LogosTokenKind::DecKw
                | LogosTokenKind::MatchKw
                | LogosTokenKind::ReturnKw
                | LogosTokenKind::CaseKw
                | LogosTokenKind::StubKw
                | LogosTokenKind::SymbolKw
                | LogosTokenKind::Underscore
                | LogosTokenKind::SimpleNameChain
                | LogosTokenKind::StringLiteral
                | LogosTokenKind::UnnamedDeb
                | LogosTokenKind::ToBeNamedDeb
                | LogosTokenKind::Universe
                | LogosTokenKind::Number => match next {
                    EndOfInputOrLogosToken::EndOfInput => Ok(()),
                    EndOfInputOrLogosToken::LogosToken(next) => {
                        if next.starts_with_letter_digit_underscore_slash_or_backslash() {
                            return Err(LexError {
                                character: UnexpectedCharOrEndOfInput::Char(next.first_char()),
                                position: next.span_start(),
                                file_id: self.file_id.clone(),
                            });
                        }

                        Ok(())
                    }
                },

                LogosTokenKind::LParen
                | LogosTokenKind::RParen
                | LogosTokenKind::LAngle
                | LogosTokenKind::RAngle
                | LogosTokenKind::LCurly
                | LogosTokenKind::RCurly
                | LogosTokenKind::LSquare
                | LogosTokenKind::RSquare
                | LogosTokenKind::Comma
                | LogosTokenKind::Colon
                | LogosTokenKind::Semicolon
                | LogosTokenKind::Equal
                | LogosTokenKind::SingleLineComment
                | LogosTokenKind::Whitespace
                | LogosTokenKind::IllegalCharacter
                | LogosTokenKind::AtSign => Ok(()),
            }
        }
    }

    impl LogosToken {
        fn starts_with_letter_digit_underscore_slash_or_backslash(&self) -> bool {
            matches!(self.first_char(),  'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | '/' | '\\')
        }
    }
}

mod token_edge_chars {
    use super::*;

    impl LogosToken {
        pub fn first_char(&self) -> char {
            match self {
                LogosToken::DefKw(_) => 'd',
                LogosToken::IndKw(_) => 'i',
                LogosToken::VconKw(_) => 'v',
                LogosToken::ForKw(_) => 'F',
                LogosToken::FuncKw(_) => 'f',
                LogosToken::DecKw(_) => 'd',
                LogosToken::MatchKw(_) => 'm',
                LogosToken::ReturnKw(_) => 'r',
                LogosToken::CaseKw(_) => 'c',
                LogosToken::StubKw(_) => 's',
                LogosToken::SymbolKw(_) => 's',
                LogosToken::LParen(_) => '(',
                LogosToken::RParen(_) => ')',
                LogosToken::LAngle(_) => '<',
                LogosToken::RAngle(_) => '>',
                LogosToken::LCurly(_) => '{',
                LogosToken::RCurly(_) => '}',
                LogosToken::LSquare(_) => '[',
                LogosToken::RSquare(_) => ']',
                LogosToken::Comma(_) => ',',
                LogosToken::Colon(_) => ':',
                LogosToken::Semicolon(_) => ';',
                LogosToken::Underscore(_) => '_',
                LogosToken::AtSign(_) => '@',
                LogosToken::Equal(_) => '=',
                LogosToken::SimpleNameChain(t) => t.value.value.chars().next().unwrap(),
                LogosToken::StringLiteral(_) => '"',
                LogosToken::UnnamedDeb(_) => '$',
                LogosToken::ToBeNamedDeb(_) => '$',
                LogosToken::Universe(t) => {
                    if t.universe.erasable {
                        'P'
                    } else {
                        'S'
                    }
                }
                LogosToken::Number(t) => char::from_u32(
                    u32::from('0') + u32::from(get_most_significant_base_10_digit(t.number)),
                )
                .unwrap(),
                LogosToken::SingleLineComment(_) => '/',
                LogosToken::Whitespace(r) => r.first_char,
                LogosToken::IllegalCharacter(t) => t.character,
            }
        }
    }

    impl LogosTokenSummary<'_> {
        pub fn last_char(&self) -> char {
            self.source
                .chars()
                .next_back()
                .expect("Token source should never be empty")
        }
    }
}

mod spans {
    use super::*;

    impl LogosToken {
        pub fn span_start(&self) -> TextPosition {
            match self {
                LogosToken::DefKw(s) => s.span.start,
                LogosToken::IndKw(s) => s.span.start,
                LogosToken::VconKw(s) => s.span.start,
                LogosToken::ForKw(s) => s.span.start,
                LogosToken::FuncKw(s) => s.span.start,
                LogosToken::DecKw(s) => s.span.start,
                LogosToken::MatchKw(s) => s.span.start,
                LogosToken::ReturnKw(s) => s.span.start,
                LogosToken::CaseKw(s) => s.span.start,
                LogosToken::StubKw(s) => s.span.start,
                LogosToken::SymbolKw(s) => s.span.start,
                LogosToken::LParen(s) => s.span.start,
                LogosToken::RParen(s) => s.span.start,
                LogosToken::LAngle(s) => s.span.start,
                LogosToken::RAngle(s) => s.span.start,
                LogosToken::LCurly(s) => s.span.start,
                LogosToken::RCurly(s) => s.span.start,
                LogosToken::LSquare(s) => s.span.start,
                LogosToken::RSquare(s) => s.span.start,
                LogosToken::Comma(s) => s.span.start,
                LogosToken::Colon(s) => s.span.start,
                LogosToken::Semicolon(s) => s.span.start,
                LogosToken::Underscore(s) => s.span.start,
                LogosToken::AtSign(s) => s.span.start,
                LogosToken::Equal(s) => s.span.start,

                LogosToken::SimpleNameChain(t) => t.span.start,
                LogosToken::StringLiteral(t) => t.span.start,
                LogosToken::UnnamedDeb(t) => t.span.start,
                LogosToken::ToBeNamedDeb(t) => t.span.start,
                LogosToken::Universe(t) => t.span.start,
                LogosToken::Number(t) => t.span.start,
                LogosToken::SingleLineComment(s) => s.start,
                LogosToken::Whitespace(t) => t.start,
                LogosToken::IllegalCharacter(t) => t.span.start,
            }
        }
    }
}

pub mod token {
    use super::*;

    use span_token_newtype_tags as ntt;

    // #[derive(Clone, PartialEq, Eq)]
    #[derive(Derivative)]
    #[derivative(Clone, PartialEq, Eq)]
    pub struct SpanToken<Tag> {
        pub span: Span,
        pub phantom: PhantomData<Tag>,
    }

    impl<Tag> SpanToken<Tag> {
        pub const fn new(span: Span) -> Self {
            Self {
                span,
                phantom: PhantomData,
            }
        }
    }

    impl<Tag> Debug for SpanToken<Tag> {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            let tag_name = short_type_name::<Tag>();
            write!(f, "token::{tag_name}(at: {:?})", self.span)
        }
    }

    fn short_type_name<T>() -> &'static str {
        let full = std::any::type_name::<T>();
        full.rsplit("::").next().unwrap()
    }

    pub type DefKw = SpanToken<ntt::DefKw>;
    pub type IndKw = SpanToken<ntt::IndKw>;
    pub type VconKw = SpanToken<ntt::VconKw>;
    pub type ForKw = SpanToken<ntt::ForKw>;
    pub type FuncKw = SpanToken<ntt::FuncKw>;
    pub type DecKw = SpanToken<ntt::DecKw>;
    pub type MatchKw = SpanToken<ntt::MatchKw>;
    pub type ReturnKw = SpanToken<ntt::ReturnKw>;
    pub type CaseKw = SpanToken<ntt::CaseKw>;
    pub type StubKw = SpanToken<ntt::StubKw>;
    pub type SymbolKw = SpanToken<ntt::SymbolKw>;
    pub type LParen = SpanToken<ntt::LParen>;
    pub type RParen = SpanToken<ntt::RParen>;
    pub type LAngle = SpanToken<ntt::LAngle>;
    pub type RAngle = SpanToken<ntt::RAngle>;
    pub type LCurly = SpanToken<ntt::LCurly>;
    pub type RCurly = SpanToken<ntt::RCurly>;
    pub type LSquare = SpanToken<ntt::LSquare>;
    pub type RSquare = SpanToken<ntt::RSquare>;
    pub type Comma = SpanToken<ntt::Comma>;
    pub type Colon = SpanToken<ntt::Colon>;
    pub type Semicolon = SpanToken<ntt::Semicolon>;
    pub type Underscore = SpanToken<ntt::Underscore>;
    pub type AtSign = SpanToken<ntt::AtSign>;
    pub type Equal = SpanToken<ntt::Equal>;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct SimpleNameChain {
        pub value: NameCore,
        pub span: Span,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct StringLiteral {
        pub source: String,
        pub value: String,
        pub span: Span,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct UnnamedDeb {
        pub deb: Deb,
        pub span: Span,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ToBeNamedDeb {
        pub deb: Deb,
        pub span: Span,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Universe {
        pub universe: crate::term::Universe,
        pub span: Span,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Number {
        pub number: usize,
        pub span: Span,
    }

    impl GetSemanticValue for token::Universe {
        type Output = SharedUniverse;

        fn value(&self, env: &mut Env) -> Self::Output {
            self.universe.wrap_core(env)
        }
    }
}

pub mod span_token_newtype_tags {
    pub struct DefKw;
    pub struct IndKw;
    pub struct VconKw;
    pub struct ForKw;
    pub struct FuncKw;
    pub struct DecKw;
    pub struct MatchKw;
    pub struct ReturnKw;
    pub struct CaseKw;
    pub struct StubKw;
    pub struct SymbolKw;
    pub struct LParen;
    pub struct RParen;

    pub struct LAngle;
    pub struct RAngle;
    pub struct LCurly;
    pub struct RCurly;
    pub struct LSquare;
    pub struct RSquare;
    pub struct Comma;
    pub struct Colon;
    pub struct Semicolon;
    pub struct Underscore;
    pub struct AtSign;
    pub struct Equal;
}

#[cfg(test)]
mod tests {
    use super::*;

    use insta::assert_debug_snapshot;

    fn test_file_id() -> FileId {
        FileId::from_str("testFile.octo")
    }

    #[test]
    fn accepts_empty_string() {
        let source = "";
        assert_debug_snapshot!(source.lex(test_file_id()).unwrap());
    }

    #[test]
    fn accepts_simple_name() {
        assert_lexer_produces_one_name_token_with_value_equal_to_source("foobar123");
    }

    fn assert_lexer_produces_one_name_token_with_value_equal_to_source(source: &str) {
        let tokens = source.lex(test_file_id()).unwrap();
        assert_eq!(1, tokens.len());
        let Token::SimpleNameChain(name_token) = &tokens[0] else {
            panic!("Expected a Name token");
        };
        let expected_value = source;
        assert_eq!(expected_value, name_token.value.value.as_str());
    }

    #[test]
    fn accepts_generalized_name() {
        let source = r#"symbol"あいうえお\"\\\n\t\u{0} hello! 🍛""#;
        let tokens = source.lex(test_file_id()).unwrap();
        assert_eq!(2, tokens.len());
        let Token::SymbolKw(_) = &tokens[0] else {
            panic!("Expected a SymbolKw token");
        };
        let Token::StringLiteral(string_literal) = &tokens[1] else {
            panic!("Expected a StringLiteral token");
        };
        let expected_value = "あいうえお\"\\\n\t\u{0} hello! 🍛";
        assert_eq!(expected_value, string_literal.value.as_str());
    }

    #[test]
    fn rejects_caret() {
        let source = "this is a bad symbol ^ this is also bad ~";
        assert_debug_snapshot!(source.lex(test_file_id()).unwrap_err());
    }

    #[test]
    fn rejects_alphabet_after_number() {
        let source = "123hi";
        assert_debug_snapshot!(source.lex(test_file_id()).unwrap_err());
    }

    #[test]
    fn rejects_alphabet_after_unnamed_deb() {
        let source = "$$5hi";
        assert_debug_snapshot!(source.lex(test_file_id()).unwrap_err());
    }

    #[test]
    fn rejects_digit_after_underscore() {
        let source = "_5";
        assert_debug_snapshot!(source.lex(test_file_id()).unwrap_err());
    }

    #[test]
    fn rejects_underscore_after_number() {
        let source = "9_";
        assert_debug_snapshot!(source.lex(test_file_id()).unwrap_err());
    }

    /// A naive parser might parse this as ["match", "a"],
    /// since "match" is a keyword.
    /// This test ensures "matcha" is properly lexed as a single token.
    #[test]
    fn accepts_matcha_as_one_token() {
        let source = "matcha";

        assert_eq!(1, source.lex(test_file_id()).as_ref().unwrap().len());

        assert_debug_snapshot!(source.lex(test_file_id()).unwrap());
    }

    #[test]
    fn comments_example() {
        let source = include_str!("../examples/comments.octo");

        assert_debug_snapshot!(source.lex(test_file_id()).unwrap());
    }

    #[test]
    fn accepts_tour_example() {
        let source = include_str!("../examples/tour.octo");
        assert_debug_snapshot!(source.lex(test_file_id()).unwrap());
    }
}
