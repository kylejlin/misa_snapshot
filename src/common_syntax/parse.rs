use crate::common_syntax::internal_prelude::*;

#[derive(Debug, Clone)]
pub enum ParseError {
    UnexpectedToken(cst::Token),
    UnexpectedEndOfInput,
}

impl cst::Term {
    pub fn parse<I>(tokens: I) -> Result<Self, ParseError>
    where
        I: IntoIterator<Item = cst::Token>,
    {
        let raw_result = raw_parser::parse(tokens.into_iter().map(raw_parser::Token::from));
        match raw_result {
            Ok(raw) => Ok(raw.massage()),
            Err(None) => Err(ParseError::UnexpectedEndOfInput),
            Err(Some(token)) => Err(ParseError::UnexpectedToken(token.into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::common_syntax::lex::{FileId, Lex};

    use insta::assert_debug_snapshot;

    fn parse_or_panic(file_short_name: &str, file_content: &str) -> cst::Term {
        let file_id = FileId::from_str(file_short_name);
        let tokens = file_content.lex(file_id).unwrap();
        cst::Term::parse(tokens).unwrap()
    }

    #[test]
    fn accepts_comments() {
        let source = include_str!("../examples/comments.octo");
        let term = parse_or_panic("comments.octo", source);
        assert_debug_snapshot!(term);
    }

    #[test]
    fn accepts_tour() {
        let source = include_str!("../examples/tour.octo");
        let term = parse_or_panic("tour.octo", source);
        assert_debug_snapshot!(term);
    }

    #[test]
    fn accepts_parenthesized_let() {
        let source = include_str!("../examples/parseTests/parenthesizedLet.octo");
        let term = parse_or_panic("parenthesizedLet.octo", source);
        assert_debug_snapshot!(term);
    }

    #[test]
    fn accepts_parenthesized_for() {
        let source = include_str!("../examples/parseTests/illTyped/parenthesizedFor.octo");
        let term = parse_or_panic("parenthesizedFor.octo", source);
        assert_debug_snapshot!(term);
    }
}
