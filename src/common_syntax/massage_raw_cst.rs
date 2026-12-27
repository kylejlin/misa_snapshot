use crate::common_syntax::internal_prelude::*;

use crate::common_syntax::raw_parser as raw;

impl From<cst::Token> for raw::Token {
    fn from(token: cst::Token) -> Self {
        match token {
            cst::Token::DefKw(t) => raw::Token::DefKw(t),
            cst::Token::IndKw(t) => raw::Token::IndKw(t),
            cst::Token::VconKw(t) => raw::Token::VconKw(t),
            cst::Token::ForKw(t) => raw::Token::ForKw(t),
            cst::Token::FuncKw(t) => raw::Token::FuncKw(t),
            cst::Token::DecKw(t) => raw::Token::DecKw(t),
            cst::Token::MatchKw(t) => raw::Token::MatchKw(t),
            cst::Token::ReturnKw(t) => raw::Token::ReturnKw(t),
            cst::Token::CaseKw(t) => raw::Token::CaseKw(t),
            cst::Token::StubKw(t) => raw::Token::StubKw(t),
            cst::Token::SymbolKw(t) => raw::Token::SymbolKw(t),
            cst::Token::LParen(t) => raw::Token::LParen(t),
            cst::Token::RParen(t) => raw::Token::RParen(t),
            cst::Token::LAngle(t) => raw::Token::LAngle(t),
            cst::Token::RAngle(t) => raw::Token::RAngle(t),
            cst::Token::LCurly(t) => raw::Token::LCurly(t),
            cst::Token::RCurly(t) => raw::Token::RCurly(t),
            cst::Token::LSquare(t) => raw::Token::LSquare(t),
            cst::Token::RSquare(t) => raw::Token::RSquare(t),
            cst::Token::Comma(t) => raw::Token::Comma(t),
            cst::Token::Colon(t) => raw::Token::Colon(t),
            cst::Token::Semicolon(t) => raw::Token::Semicolon(t),
            cst::Token::Underscore(t) => raw::Token::Underscore(t),
            cst::Token::AtSign(t) => raw::Token::AtSign(t),
            cst::Token::Equal(t) => raw::Token::Equal(t),
            cst::Token::SimpleNameChain(t) => raw::Token::SimpleNameChain(t),
            cst::Token::StringLiteral(t) => raw::Token::StringLiteral(t),
            cst::Token::UnnamedDeb(t) => raw::Token::UnnamedDeb(t),
            cst::Token::ToBeNamedDeb(t) => raw::Token::ToBeNamedDeb(t),
            cst::Token::Universe(t) => raw::Token::Universe(t),
            cst::Token::Number(t) => raw::Token::Number(t),
        }
    }
}

impl From<raw::Token> for cst::Token {
    fn from(token: raw::Token) -> Self {
        match token {
            raw::Token::DefKw(t) => cst::Token::DefKw(t),
            raw::Token::IndKw(t) => cst::Token::IndKw(t),
            raw::Token::VconKw(t) => cst::Token::VconKw(t),
            raw::Token::ForKw(t) => cst::Token::ForKw(t),
            raw::Token::FuncKw(t) => cst::Token::FuncKw(t),
            raw::Token::DecKw(t) => cst::Token::DecKw(t),
            raw::Token::MatchKw(t) => cst::Token::MatchKw(t),
            raw::Token::ReturnKw(t) => cst::Token::ReturnKw(t),
            raw::Token::CaseKw(t) => cst::Token::CaseKw(t),
            raw::Token::StubKw(t) => cst::Token::StubKw(t),
            raw::Token::SymbolKw(t) => cst::Token::SymbolKw(t),
            raw::Token::LParen(t) => cst::Token::LParen(t),
            raw::Token::RParen(t) => cst::Token::RParen(t),
            raw::Token::LAngle(t) => cst::Token::LAngle(t),
            raw::Token::RAngle(t) => cst::Token::RAngle(t),
            raw::Token::LCurly(t) => cst::Token::LCurly(t),
            raw::Token::RCurly(t) => cst::Token::RCurly(t),
            raw::Token::LSquare(t) => cst::Token::LSquare(t),
            raw::Token::RSquare(t) => cst::Token::RSquare(t),
            raw::Token::Comma(t) => cst::Token::Comma(t),
            raw::Token::Colon(t) => cst::Token::Colon(t),
            raw::Token::Semicolon(t) => cst::Token::Semicolon(t),
            raw::Token::Underscore(t) => cst::Token::Underscore(t),
            raw::Token::AtSign(t) => cst::Token::AtSign(t),
            raw::Token::Equal(t) => cst::Token::Equal(t),
            raw::Token::SimpleNameChain(t) => cst::Token::SimpleNameChain(t),
            raw::Token::StringLiteral(t) => cst::Token::StringLiteral(t),
            raw::Token::UnnamedDeb(t) => cst::Token::UnnamedDeb(t),
            raw::Token::ToBeNamedDeb(t) => cst::Token::ToBeNamedDeb(t),
            raw::Token::Universe(t) => cst::Token::Universe(t),
            raw::Token::Number(t) => cst::Token::Number(t),
        }
    }
}

pub trait Massage {
    type Output;

    fn massage(self) -> Self::Output;
}

impl Massage for raw::Term {
    type Output = cst::Term;

    fn massage(self) -> Self::Output {
        match self {
            raw::Term::Callable(t) => t.massage(),
            raw::Term::Uncallable(t) => t.massage(),
        }
    }
}

impl Massage for raw::CallableTerm {
    type Output = cst::Term;

    fn massage(self) -> Self::Output {
        match self {
            raw::CallableTerm::Name(t) => cst::Term::Name(t.massage()),
            raw::CallableTerm::UnnamedDeb(t) => cst::Term::UnnamedDeb(t),
            raw::CallableTerm::NamedDeb(t) => cst::Term::NamedDeb(t.massage()),
            raw::CallableTerm::Universe(t) => cst::Term::Universe(t),
            raw::CallableTerm::Ind(t) => cst::Term::Ind(Rc::new(t.massage())),
            raw::CallableTerm::Vcon(t) => cst::Term::Vcon(Rc::new(t.massage())),
            raw::CallableTerm::Func(t) => cst::Term::Func(Rc::new(t.massage())),
            raw::CallableTerm::Match(t) => cst::Term::Match(Rc::new(t.massage())),
            raw::CallableTerm::Call(t) => cst::Term::Call(Rc::new(t.massage())),
            raw::CallableTerm::Stub(t) => cst::Term::Stub(Rc::new(t.massage())),
            raw::CallableTerm::Group(t) => cst::Term::Group(Rc::new(t.massage())),
        }
    }
}

impl Massage for raw::UncallableTerm {
    type Output = cst::Term;

    fn massage(self) -> Self::Output {
        match self {
            raw::UncallableTerm::AliasDef(t) => cst::Term::AliasDefTerm(Rc::new(t.massage())),
            raw::UncallableTerm::For(t) => cst::Term::Forall(Rc::new(t.massage())),
        }
    }
}

impl Massage for raw::AliasDefTerm {
    type Output = cst::AliasDefTerm;

    fn massage(self) -> Self::Output {
        cst::AliasDefTerm {
            def_kw: self.def_kw,
            name: self.name.massage(),
            equal: self.equal,
            value: self.value.massage(),
            semicolon: self.semicolon,
            next: self.next.massage(),
        }
    }
}

impl Massage for raw::NamedDeb {
    type Output = cst::NamedDeb;

    fn massage(self) -> Self::Output {
        cst::NamedDeb {
            name: self.name.massage(),
            deb: self.deb,
        }
    }
}

impl Massage for raw::Ind {
    type Output = cst::Ind;

    fn massage(self) -> Self::Output {
        cst::Ind {
            ind_kw: self.ind_kw,
            tags: self.tags.massage(),
            opt_recursor_rename: self.opt_recursor_rename.massage(),
            hard_name: self.name.massage(),
            selector_params: self.selector_params.massage(),
            colon: self.colon,
            universe: self.universe,
            curly_brackets: (self.lcurly, self.rcurly),
            vcon_defs: self.vcon_defs.massage(),
        }
    }
}

impl Massage for raw::OptAngleBracketedArgs {
    type Output = Option<cst::DelimitedCommaSeparatedNodes<token::LAngle, cst::Arg, token::RAngle>>;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptAngleBracketedArgs::None => None,
            raw::OptAngleBracketedArgs::Some(t) => Some(t.massage()),
        }
    }
}

impl Massage for raw::AngleBracketedArgs {
    type Output = cst::DelimitedCommaSeparatedNodes<token::LAngle, cst::Arg, token::RAngle>;

    fn massage(self) -> Self::Output {
        let (nodes, mut post_node_commas) = self.args.massage();
        if let raw::OptComma::Some(comma) = *self.opt_trailing_comma {
            post_node_commas.push(comma);
        }
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.langle, self.rangle),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::OneOrMoreCommaSeparatedArgs {
    type Output = (Vec<cst::Arg>, Vec<token::Comma>);

    fn massage(self) -> Self::Output {
        match self {
            raw::OneOrMoreCommaSeparatedArgs::One(t) => (vec![t.massage()], vec![]),
            raw::OneOrMoreCommaSeparatedArgs::Multiple(left, comma, right) => {
                let mut out = left.massage();
                out.0.push(right.massage());
                out.1.push(comma);
                out
            }
        }
    }
}

impl Massage for raw::Arg {
    type Output = cst::Arg;

    fn massage(self) -> Self::Output {
        match self {
            raw::Arg::Value(value) => cst::Arg::Value(value.massage()),
            raw::Arg::Label(label) => cst::Arg::Label(label.massage()),
            raw::Arg::LabelValue(label, colon, value) => {
                cst::Arg::LabelValue(label.massage(), colon, value.massage())
            }
        }
    }
}

impl Massage for raw::OptSquareBracketedParams {
    type Output =
        Option<cst::DelimitedCommaSeparatedNodes<token::LSquare, cst::Param, token::RSquare>>;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptSquareBracketedParams::None => None,
            raw::OptSquareBracketedParams::Some(t) => Some(t.massage()),
        }
    }
}

impl Massage for raw::SquareBracketedParams {
    type Output = cst::DelimitedCommaSeparatedNodes<token::LSquare, cst::Param, token::RSquare>;

    fn massage(self) -> Self::Output {
        let (nodes, mut post_node_commas) = self.defs.massage();
        if let raw::OptComma::Some(comma) = *self.opt_trailing_comma {
            post_node_commas.push(comma);
        }
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.lsquare, self.rsquare),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::ZeroOrMoreVconDefs {
    type Output = Vec<cst::VconDef>;

    fn massage(self) -> Self::Output {
        match self {
            raw::ZeroOrMoreVconDefs::Zero => vec![],
            raw::ZeroOrMoreVconDefs::Multiple(left, right) => {
                let mut v = left.massage();
                v.push(right.massage());
                v
            }
        }
    }
}

impl Massage for raw::VconDef {
    type Output = cst::VconDef;

    fn massage(self) -> Self::Output {
        cst::VconDef {
            variant_name: self.variant_name.massage(),
            params: self.params.massage(),
            selector_args: self.selector_args.massage(),
        }
    }
}

impl Massage for raw::OptSquareBracketedArgs {
    type Output =
        Option<cst::DelimitedCommaSeparatedNodes<token::LSquare, cst::Arg, token::RSquare>>;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptSquareBracketedArgs::None => None,
            raw::OptSquareBracketedArgs::Some(t) => Some(t.massage()),
        }
    }
}

impl Massage for raw::SquareBracketedArgs {
    type Output = cst::DelimitedCommaSeparatedNodes<token::LSquare, cst::Arg, token::RSquare>;

    fn massage(self) -> Self::Output {
        let (nodes, mut post_node_commas) = self.args.massage();
        if let raw::OptComma::Some(comma) = *self.opt_trailing_comma {
            post_node_commas.push(comma);
        }
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.lsquare, self.rsquare),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::Vcon {
    type Output = cst::Vcon;

    fn massage(self) -> Self::Output {
        cst::Vcon {
            vcon_kw: self.vcon_kw,
            parens: (self.lparen, self.rparen),
            variant_index: self.variant_index,
            comma_after_variant_index: self.comma_after_variant_index,
            asserted_variant_name: self.asserted_variant_name.massage(),
            comma_after_asserted_variant_name: self.comma_after_asserted_variant_name,
            type_family: self.type_family.massage(),
            opt_trailing_comma: match *self.opt_trailing_comma {
                raw::OptComma::None => None,
                raw::OptComma::Some(comma) => Some(comma),
            },
        }
    }
}

impl Massage for raw::For {
    type Output = cst::Forall;

    fn massage(self) -> Self::Output {
        cst::Forall {
            for_kw: self.for_kw,
            params: self.params.massage(),
            colon: self.colon,
            output_type: self.output_type.massage(),
        }
    }
}

impl Massage for raw::OptParenthesizedParams {
    type Output =
        Option<cst::DelimitedCommaSeparatedNodes<token::LParen, cst::Param, token::RParen>>;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptParenthesizedParams::None => None,
            raw::OptParenthesizedParams::Some(t) => Some(t.massage()),
        }
    }
}

impl Massage for raw::ParenthesizedParams {
    type Output = cst::DelimitedCommaSeparatedNodes<token::LParen, cst::Param, token::RParen>;

    fn massage(self) -> Self::Output {
        let (nodes, mut post_node_commas) = self.params.massage();
        if let raw::OptComma::Some(comma) = *self.opt_trailing_comma {
            post_node_commas.push(comma);
        }
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.lparen, self.rparen),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::OneOrMoreCommaSeparatedParams {
    type Output = (Vec<cst::Param>, Vec<token::Comma>);

    fn massage(self) -> Self::Output {
        match self {
            raw::OneOrMoreCommaSeparatedParams::One(t) => (vec![t.massage()], vec![]),
            raw::OneOrMoreCommaSeparatedParams::Multiple(left, comma, right) => {
                let mut out = left.massage();
                out.0.push(right.massage());
                out.1.push(comma);
                out
            }
        }
    }
}

impl Massage for raw::Param {
    type Output = cst::Param;

    fn massage(self) -> Self::Output {
        cst::Param {
            label_and_or_name: self.label_and_or_name.massage(),
            colon: self.colon,
            type_: self.type_.massage(),
        }
    }
}

impl Massage for raw::LabelAndOrName {
    type Output = cst::LabelAndOrName;

    fn massage(self) -> Self::Output {
        match self {
            raw::LabelAndOrName::Name(name) => cst::LabelAndOrName::Name(name.massage()),
            raw::LabelAndOrName::Label(label) => cst::LabelAndOrName::Label(label.massage()),
            raw::LabelAndOrName::LabelName(label, name) => {
                cst::LabelAndOrName::LabelName(label.massage(), name.massage())
            }
        }
    }
}

impl Massage for raw::Func {
    type Output = cst::Func;

    fn massage(self) -> Self::Output {
        cst::Func {
            func_kw: self.func_kw,
            recursor_name: self.recursor_name.massage(),
            params: self.params.massage(),
            colon: self.colon,
            output_type: self.output_type.massage(),
            curly_brackets: (self.lcurly, self.rcurly),
            output: self.output.massage(),
        }
    }
}

impl Massage for raw::OptParenthesizedPossiblyDecreasingParams {
    type Output = Option<
        cst::DelimitedCommaSeparatedNodes<
            token::LParen,
            cst::ParamWithDecreasingInfo,
            token::RParen,
        >,
    >;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptParenthesizedPossiblyDecreasingParams::None => None,
            raw::OptParenthesizedPossiblyDecreasingParams::Some(t) => Some(t.massage()),
        }
    }
}

impl Massage for raw::ParenthesizedPossiblyDecreasingParams {
    type Output = cst::DelimitedCommaSeparatedNodes<
        token::LParen,
        cst::ParamWithDecreasingInfo,
        token::RParen,
    >;

    fn massage(self) -> Self::Output {
        let (nodes, mut post_node_commas) = self.params.massage();
        if let raw::OptComma::Some(comma) = *self.opt_trailing_comma {
            post_node_commas.push(comma);
        }
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.lparen, self.rparen),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::OneOrMoreCommaSeparatedPossiblyDecreasingParams {
    type Output = (Vec<cst::ParamWithDecreasingInfo>, Vec<token::Comma>);

    fn massage(self) -> Self::Output {
        match self {
            raw::OneOrMoreCommaSeparatedPossiblyDecreasingParams::One(t) => {
                (vec![t.massage()], vec![])
            }
            raw::OneOrMoreCommaSeparatedPossiblyDecreasingParams::Multiple(left, comma, right) => {
                let mut out = left.massage();
                out.0.push(right.massage());
                out.1.push(comma);
                out
            }
        }
    }
}

impl Massage for raw::PossiblyDecreasingParam {
    type Output = cst::ParamWithDecreasingInfo;

    fn massage(self) -> Self::Output {
        cst::ParamWithDecreasingInfo {
            opt_dec_kw: match *self.opt_dec_kw {
                raw::OptDecKw::None => None,
                raw::OptDecKw::Some(dec_kw) => Some(dec_kw),
            },
            without_decreasing_info: self.without_decreasing_info.massage(),
        }
    }
}

impl Massage for raw::Match {
    type Output = cst::Match;

    fn massage(self) -> Self::Output {
        cst::Match {
            match_kw: self.match_kw,
            matchee: self.matchee.massage(),
            return_kw: self.return_kw,
            output_type_params_clause: self.output_type_params_clause.massage(),
            output_type_clause_curly_brackets: (
                self.output_type_clause_lcurly,
                self.output_type_clause_rcurly,
            ),
            output_type: self.output_type.massage(),
            cases: self.cases.massage(),
        }
    }
}

impl Massage for raw::OptParenthesizedMatchOutputTypeParamsClause {
    type Output = Option<cst::MatchOutputTypeParamsClause>;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptParenthesizedMatchOutputTypeParamsClause::None => None,
            raw::OptParenthesizedMatchOutputTypeParamsClause::Some(t) => Some(t.massage()),
        }
    }
}

impl Massage for raw::ParenthesizedMatchOutputTypeParamsClause {
    type Output = cst::MatchOutputTypeParamsClause;

    fn massage(self) -> Self::Output {
        let (selector_field_reads, comma_in_between, matchee_param_name) = self.clause.massage();
        cst::MatchOutputTypeParamsClause {
            parens: (self.lparen, self.rparen),
            selector_field_reads,
            comma_in_between,
            matchee_param_name,
        }
    }
}

impl Massage for raw::MatchOutputTypeParamsClause {
    type Output = (
        Option<cst::DelimitedCommaSeparatedNodes<token::LSquare, cst::FieldRead, token::RSquare>>,
        Option<token::Comma>,
        Option<cst::SoftNameNode>,
    );

    fn massage(self) -> Self::Output {
        match self {
            raw::MatchOutputTypeParamsClause::Selectors(t) => (Some(t.massage()), None, None),
            raw::MatchOutputTypeParamsClause::Matchee(t) => (None, None, Some(t.massage())),
            raw::MatchOutputTypeParamsClause::SelectorsAndMatchee(selectors, comma, matchee) => (
                Some(selectors.massage()),
                Some(comma),
                Some(matchee.massage()),
            ),
        }
    }
}

impl Massage for raw::SquareBracketedFieldReads {
    type Output = cst::DelimitedCommaSeparatedNodes<token::LSquare, cst::FieldRead, token::RSquare>;

    fn massage(self) -> Self::Output {
        let (nodes, mut post_node_commas) = self.reads.massage();
        if let raw::OptComma::Some(comma) = *self.opt_trailing_comma {
            post_node_commas.push(comma);
        }
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.lsquare, self.rsquare),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::OneOrMoreCommaSeparatedFieldReads {
    type Output = (Vec<cst::FieldRead>, Vec<token::Comma>);

    fn massage(self) -> Self::Output {
        match self {
            raw::OneOrMoreCommaSeparatedFieldReads::One(t) => (vec![t.massage()], vec![]),
            raw::OneOrMoreCommaSeparatedFieldReads::Multiple(left, comma, right) => {
                let mut out = left.massage();
                out.0.push(right.massage());
                out.1.push(comma);
                out
            }
        }
    }
}

impl Massage for raw::FieldRead {
    type Output = cst::FieldRead;

    fn massage(self) -> Self::Output {
        cst::FieldRead {
            label_and_or_name: self.label_and_or_name.massage(),
        }
    }
}

impl Massage for raw::ZeroOrMoreMatchCases {
    type Output = Vec<cst::MatchCase>;

    fn massage(self) -> Self::Output {
        match self {
            raw::ZeroOrMoreMatchCases::Zero => vec![],
            raw::ZeroOrMoreMatchCases::Multiple(left, right) => {
                let mut v = left.massage();
                v.push(right.massage());
                v
            }
        }
    }
}

impl Massage for raw::MatchCase {
    type Output = cst::MatchCase;

    fn massage(self) -> Self::Output {
        cst::MatchCase {
            case_kw: self.case_kw,
            asserted_variant_name: self.asserted_variant_name.massage(),
            field_reads: self.params.massage(),
            curly_brackets: (self.lcurly, self.rcurly),
            output: self.output.massage(),
        }
    }
}

impl Massage for raw::OptParenthesizedFieldReads {
    type Output =
        Option<cst::DelimitedCommaSeparatedNodes<token::LParen, cst::FieldRead, token::RParen>>;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptParenthesizedFieldReads::None => None,
            raw::OptParenthesizedFieldReads::Some(t) => Some(t.massage()),
        }
    }
}

impl Massage for raw::ParenthesizedFieldReads {
    type Output = cst::DelimitedCommaSeparatedNodes<token::LParen, cst::FieldRead, token::RParen>;

    fn massage(self) -> Self::Output {
        let (nodes, mut post_node_commas) = self.reads.massage();
        if let raw::OptComma::Some(comma) = *self.opt_trailing_comma {
            post_node_commas.push(comma);
        }
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.lparen, self.rparen),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::Call {
    type Output = cst::Call;

    fn massage(self) -> Self::Output {
        cst::Call {
            callee: self.callee.massage(),
            args: self.args.massage(),
        }
    }
}

impl Massage for raw::ParenthesizedOptArgs {
    type Output = cst::DelimitedCommaSeparatedNodes<token::LParen, cst::Arg, token::RParen>;

    fn massage(self) -> Self::Output {
        let (nodes, post_node_commas) = self.opt_args.massage();
        cst::DelimitedCommaSeparatedNodes {
            delimiters: (self.lparen, self.rparen),
            nodes,
            post_node_commas,
        }
    }
}

impl Massage for raw::OptArgs {
    type Output = (Vec<cst::Arg>, Vec<token::Comma>);

    fn massage(self) -> Self::Output {
        match self {
            raw::OptArgs::None => (vec![], vec![]),
            raw::OptArgs::Some(args, opt_comma) => {
                let (nodes, mut post_node_commas) = args.massage();
                if let raw::OptComma::Some(comma) = *opt_comma {
                    post_node_commas.push(comma);
                }
                (nodes, post_node_commas)
            }
        }
    }
}

impl Massage for raw::Stub {
    type Output = cst::Stub;

    fn massage(self) -> Self::Output {
        cst::Stub {
            stub_kw: self.stub_kw,
            parens: (self.lparen, self.rparen),
            type_: self.type_.massage(),
        }
    }
}

impl Massage for raw::Group {
    type Output = cst::Group;

    fn massage(self) -> Self::Output {
        cst::Group {
            parens: (self.lparen, self.rparen),
            term: self.term.massage(),
        }
    }
}

impl Massage for raw::NonUnderscoreName {
    type Output = cst::NonUnderscoreNameNode;

    fn massage(self) -> Self::Output {
        match self {
            raw::NonUnderscoreName::SimpleNameChain(t) => {
                cst::NonUnderscoreNameNode::SimpleNameChain(t)
            }
            raw::NonUnderscoreName::Generalized(symbol_kw, string_literal) => {
                cst::NonUnderscoreNameNode::Generalized(cst::GeneralizedNameNode {
                    symbol_kw: symbol_kw,
                    string_literal,
                })
            }
        }
    }
}

impl Massage for raw::Name {
    type Output = cst::NameNode;

    fn massage(self) -> Self::Output {
        match self {
            raw::Name::NonUnderscore(t) => cst::NameNode::NonUnderscore(t.massage()),
            raw::Name::Underscore(underscore) => cst::NameNode::Underscore(underscore),
        }
    }
}

impl Massage for raw::HardName {
    type Output = cst::HardNameNode;

    fn massage(self) -> Self::Output {
        cst::HardNameNode {
            at_sign: self.at_sign,
            name: self.name.massage(),
        }
    }
}

impl Massage for raw::SoftName {
    type Output = cst::SoftNameNode;

    fn massage(self) -> Self::Output {
        cst::SoftNameNode {
            raw: self.raw.massage(),
        }
    }
}

impl Massage for raw::OptSoftName {
    type Output = Option<cst::SoftNameNode>;

    fn massage(self) -> Self::Output {
        match self {
            raw::OptSoftName::None => None,
            raw::OptSoftName::Some(t) => Some(t.massage()),
        }
    }
}
