use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Deb {
    pub index_from_right: usize,
}

impl Debug for Deb {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "$${}", self.index_from_right)
    }
}

impl Deb {
    pub const fn new(index: usize) -> Self {
        Self {
            index_from_right: index,
        }
    }

    pub const fn upshift(self, by: usize) -> Self {
        Self {
            index_from_right: self.index_from_right + by,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Universe {
    pub level: usize,
    pub erasable: bool,
}

impl Debug for Universe {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", if self.erasable { "Prop" } else { "Set" })?;

        if self.level >= 1 {
            write!(f, "{}", self.level)?;
        }

        Ok(())
    }
}

pub type SharedName = Shared<Name>;
pub type WeakName = WeakShared<Name>;
pub type Name = WithDigest<NameCore>;

#[derive(Clone, PartialEq, Eq)]
pub struct NameCore {
    pub value: String,
}

impl Debug for NameCore {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            return write!(f, "_");
        }

        if self.is_non_empty_simple_name_chain() {
            return write!(f, "{}", self.value);
        }

        write!(f, "{}", self.as_generalized_name())
    }
}

impl NameCore {
    pub fn empty() -> Self {
        Self {
            value: String::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }
}

impl NameCore {
    pub fn is_non_empty_simple_name_chain(&self) -> bool {
        SimpleNameChainValidator::new(&self.value).is_non_empty_simple_name_chain()
    }

    pub fn as_generalized_name(&self) -> String {
        let value = &self.value;

        let mut out = "symbol\"".to_string();

        for c in value.chars() {
            match c {
                '\\' => out.push_str(r#"\\"#),
                '"' => out.push_str(r#"\""#),
                '\n' => out.push_str(r#"\n"#),
                '\t' => out.push_str(r#"\t"#),

                c if c.is_ascii_control() => {
                    use fmt::Write;

                    write!(out, r#"\u{{{:x}}}"#, u32::from(c)).unwrap();
                }

                c => out.push(c),
            }
        }

        out.push('"');

        out
    }
}

use simple_name_chain_validator::SimpleNameChainValidator;
mod simple_name_chain_validator {

    pub struct SimpleNameChainValidator<'a> {
        original: &'a str,
        remaining: std::iter::Peekable<std::str::CharIndices<'a>>,
    }

    impl<'a> SimpleNameChainValidator<'a> {
        pub fn new(s: &'a str) -> Self {
            let remaining = s.char_indices().peekable();
            SimpleNameChainValidator {
                original: s,
                remaining,
            }
        }
    }

    impl SimpleNameChainValidator<'_> {
        pub fn is_non_empty_simple_name_chain(self) -> bool {
            self.validate().is_ok()
        }

        /// Returns `Ok(())` if and only if the string is a non-empty simple name chain.
        fn validate(mut self) -> Result<(), ()> {
            if self.remaining.peek().is_none() {
                // The string is empty.
                return Err(());
            }

            self.consume_simple_name()?;

            while self.remaining.peek().is_some() {
                self.consume_slash()?;
                self.consume_simple_name()?;
            }

            Ok(())
        }

        fn consume_simple_name(&mut self) -> Result<(), ()> {
            let Some((first_char_index, first_char)) = self.remaining.next() else {
                return Err(());
            };

            if !first_char.is_ascii_alphabetic() {
                return Err(());
            }

            let mut end = first_char_index + first_char.len_utf8();

            while let Some((i, c)) = self.remaining.peek().copied() {
                if c.is_ascii_alphanumeric() || c == '_' {
                    self.remaining.next();
                    end = i + c.len_utf8();
                } else {
                    break;
                }
            }

            let name = &self.original[first_char_index..end];
            if Self::is_reserved_word(name) {
                return Err(());
            }

            Ok(())
        }

        fn is_reserved_word(name: &str) -> bool {
            match name {
                "let" | "ind" | "vcon" | "For" | "func" | "dec" | "match" | "return" | "case"
                | "stub" | "symbol" => return true,

                _ => {}
            }

            if name.starts_with("Set") && name["Set".len()..].chars().all(|c| c.is_ascii_digit()) {
                return true;
            }

            if name.starts_with("Prop") && name["Prop".len()..].chars().all(|c| c.is_ascii_digit())
            {
                return true;
            }

            false
        }

        fn consume_slash(&mut self) -> Result<(), ()> {
            let Some((_, '/')) = self.remaining.next() else {
                return Err(());
            };

            Ok(())
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct HardName {
    pub raw: SharedName,
}

impl Debug for HardName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "@")?;
        Debug::fmt(&self.raw.core, f)?;
        Ok(())
    }
}

impl HardName {
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct SoftName {
    pub raw: SharedName,
}

impl Debug for SoftName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.raw.core, f)
    }
}

impl SoftName {
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
}

impl Hash for SharedName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.digest.hash(state)
    }
}
impl Hash for HardName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state)
    }
}
impl Hash for SoftName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state)
    }
}
