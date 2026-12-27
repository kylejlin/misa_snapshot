use crate::internal_prelude::Rc;

#[derive(Debug, Clone)]
pub enum Term {
    Name(NonUnderscoreNameNode),
    UnnamedDeb(token::UnnamedDeb),
    NamedDeb(NamedDeb),
    Universe(token::Universe),
    Ind(Rc<Ind>),
    Vcon(Rc<Vcon>),
    Forall(Rc<Forall>),
    Func(Rc<Func>),
    Match(Rc<Match>),
    Call(Rc<Call>),
    Stub(Rc<Stub>),
    Group(Rc<Group>),
    AliasDefTerm(Rc<AliasDefTerm>),
}

#[derive(Debug, Clone)]
pub struct NamedDeb {
    pub name: SoftNameNode,
    pub deb: token::ToBeNamedDeb,
}

#[derive(Debug, Clone)]
pub struct Ind {
    pub ind_kw: token::IndKw,
    pub tags: Option<DelimitedCommaSeparatedNodes<token::LAngle, Arg, token::RAngle>>,
    pub opt_recursor_rename: Option<SoftNameNode>,
    pub hard_name: HardNameNode,
    pub selector_params:
        Option<DelimitedCommaSeparatedNodes<token::LSquare, Param, token::RSquare>>,
    pub colon: token::Colon,
    pub universe: token::Universe,
    pub curly_brackets: (token::LCurly, token::RCurly),
    pub vcon_defs: Vec<VconDef>,
}

#[derive(Debug, Clone)]
pub struct VconDef {
    pub variant_name: HardNameNode,
    pub params: Option<DelimitedCommaSeparatedNodes<token::LParen, Param, token::RParen>>,
    pub selector_args: Option<DelimitedCommaSeparatedNodes<token::LSquare, Arg, token::RSquare>>,
}

#[derive(Debug, Clone)]
pub struct Vcon {
    pub vcon_kw: token::VconKw,
    pub parens: (token::LParen, token::RParen),
    pub variant_index: token::Number,
    pub comma_after_variant_index: token::Comma,
    pub asserted_variant_name: HardNameNode,
    pub comma_after_asserted_variant_name: token::Comma,
    pub type_family: Term,
    pub opt_trailing_comma: Option<token::Comma>,
}

#[derive(Debug, Clone)]
pub struct Forall {
    pub for_kw: token::ForKw,
    pub params: Option<DelimitedCommaSeparatedNodes<token::LParen, Param, token::RParen>>,
    pub colon: token::Colon,
    pub output_type: Term,
}

#[derive(Debug, Clone)]
pub struct Func {
    pub func_kw: token::FuncKw,
    pub recursor_name: Option<SoftNameNode>,
    pub params:
        Option<DelimitedCommaSeparatedNodes<token::LParen, ParamWithDecreasingInfo, token::RParen>>,
    pub colon: token::Colon,
    pub output_type: Term,
    pub curly_brackets: (token::LCurly, token::RCurly),
    pub output: Term,
}

#[derive(Debug, Clone)]
pub struct Match {
    pub match_kw: token::MatchKw,
    pub matchee: Term,
    pub return_kw: token::ReturnKw,
    pub output_type_params_clause: Option<MatchOutputTypeParamsClause>,
    pub output_type_clause_curly_brackets: (token::LCurly, token::RCurly),
    pub output_type: Term,
    pub cases: Vec<MatchCase>,
}

#[derive(Debug, Clone)]
pub struct MatchOutputTypeParamsClause {
    pub parens: (token::LParen, token::RParen),
    pub selector_field_reads:
        Option<DelimitedCommaSeparatedNodes<token::LSquare, FieldRead, token::RSquare>>,
    pub comma_in_between: Option<token::Comma>,
    pub matchee_param_name: Option<SoftNameNode>,
}

#[derive(Debug, Clone)]
pub struct MatchCase {
    pub case_kw: token::CaseKw,
    pub asserted_variant_name: HardNameNode,
    pub field_reads: Option<DelimitedCommaSeparatedNodes<token::LParen, FieldRead, token::RParen>>,
    pub curly_brackets: (token::LCurly, token::RCurly),
    pub output: Term,
}

#[derive(Debug, Clone)]
pub struct Call {
    pub callee: Term,
    pub args: DelimitedCommaSeparatedNodes<token::LParen, Arg, token::RParen>,
}

#[derive(Debug, Clone)]
pub struct Stub {
    pub stub_kw: token::StubKw,
    pub parens: (token::LParen, token::RParen),
    pub type_: Term,
}

#[derive(Debug, Clone)]
pub struct Group {
    pub parens: (token::LParen, token::RParen),
    pub term: Term,
}

#[derive(Debug, Clone)]
pub struct AliasDefTerm {
    pub def_kw: token::DefKw,
    pub name: SoftNameNode,
    pub equal: token::Equal,
    pub value: Term,
    pub semicolon: token::Semicolon,
    pub next: Term,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub label_and_or_name: LabelAndOrName,
    pub colon: token::Colon,
    pub type_: Term,
}

#[derive(Debug, Clone)]
pub enum LabelAndOrName {
    Name(SoftNameNode),
    Label(HardNameNode),
    LabelName(HardNameNode, SoftNameNode),
}

#[derive(Debug, Clone)]
pub struct ParamWithDecreasingInfo {
    pub opt_dec_kw: Option<token::DecKw>,
    pub without_decreasing_info: Param,
}

#[derive(Debug, Clone)]
pub enum Arg {
    Value(Term),
    Label(HardNameNode),
    LabelValue(HardNameNode, token::Colon, Term),
}

#[derive(Debug, Clone)]
pub struct FieldRead {
    pub label_and_or_name: LabelAndOrName,
}

#[derive(Debug, Clone)]
pub struct DelimitedCommaSeparatedNodes<L, T, R> {
    pub delimiters: (L, R),
    pub nodes: Vec<T>,
    pub post_node_commas: Vec<token::Comma>,
}

#[derive(Debug, Clone)]
pub struct HardNameNode {
    pub at_sign: token::AtSign,
    pub name: NameNode,
}

#[derive(Debug, Clone)]
pub struct SoftNameNode {
    pub raw: NameNode,
}

#[derive(Debug, Clone)]
pub enum NameNode {
    Underscore(token::Underscore),
    NonUnderscore(NonUnderscoreNameNode),
}

#[derive(Debug, Clone)]
pub enum NonUnderscoreNameNode {
    SimpleNameChain(token::SimpleNameChain),
    Generalized(GeneralizedNameNode),
}

#[derive(Debug, Clone)]
pub struct GeneralizedNameNode {
    pub symbol_kw: token::SymbolKw,
    pub string_literal: token::StringLiteral,
}

pub use crate::common_syntax::lex::{Span, Token, token};

pub use get_span::GetSpan;
mod get_span {
    use super::*;

    pub trait GetSpan {
        fn span(&self) -> Span;
    }

    impl GetSpan for Term {
        fn span(&self) -> Span {
            match self {
                Term::Name(t) => t.span(),
                Term::UnnamedDeb(t) => t.span(),
                Term::NamedDeb(t) => t.span(),
                Term::Universe(t) => t.span(),
                Term::Ind(t) => t.span(),
                Term::Vcon(t) => t.span(),
                Term::Forall(t) => t.span(),
                Term::Func(t) => t.span(),
                Term::Match(t) => t.span(),
                Term::Call(t) => t.span(),
                Term::Stub(t) => t.span(),
                Term::Group(t) => t.span(),
                Term::AliasDefTerm(t) => t.span(),
            }
        }
    }

    impl GetSpan for NamedDeb {
        fn span(&self) -> Span {
            let start = self.name.span();
            let end = self.deb.span.clone();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Ind {
        fn span(&self) -> Span {
            let start = self.ind_kw.span();
            let end = self.curly_brackets.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for VconDef {
        fn span(&self) -> Span {
            let start = self.variant_name.span();
            // prefer selector_args if present, then field_defs, else just variant_name
            let end = if let Some(sel) = &self.selector_args {
                sel.span()
            } else if let Some(fd) = &self.params {
                fd.span()
            } else {
                start.clone()
            };
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Vcon {
        fn span(&self) -> Span {
            let start = self.vcon_kw.span();
            let end = self.parens.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Forall {
        fn span(&self) -> Span {
            let start = self.for_kw.span();
            let end = self.output_type.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Func {
        fn span(&self) -> Span {
            let start = self.func_kw.span();
            let end = self.curly_brackets.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Match {
        fn span(&self) -> Span {
            let start = self.match_kw.span();
            let end = if let Some(last_case) = self.cases.last() {
                last_case.span()
            } else {
                self.output_type_clause_curly_brackets.1.span()
            };
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for MatchOutputTypeParamsClause {
        fn span(&self) -> Span {
            let start = self.parens.0.span();
            let end = self.parens.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for MatchCase {
        fn span(&self) -> Span {
            let start = self.case_kw.span();
            let end = self.curly_brackets.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Call {
        fn span(&self) -> Span {
            let start = self.callee.span();
            let end = self.args.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Stub {
        fn span(&self) -> Span {
            let start = self.stub_kw.span();
            let end = self.parens.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Group {
        fn span(&self) -> Span {
            let start = self.parens.0.span();
            let end = self.parens.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for AliasDefTerm {
        fn span(&self) -> Span {
            let start = self.def_kw.span();
            let end = self.next.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for Param {
        fn span(&self) -> Span {
            let start = self.label_and_or_name.span();
            let end = self.type_.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for LabelAndOrName {
        fn span(&self) -> Span {
            match self {
                LabelAndOrName::Name(t) => t.span(),
                LabelAndOrName::Label(t) => t.span(),
                LabelAndOrName::LabelName(h, s) => {
                    let start = h.span();
                    let end = s.span();
                    start.merge(&end).unwrap()
                }
            }
        }
    }

    impl GetSpan for ParamWithDecreasingInfo {
        fn span(&self) -> Span {
            if let Some(dec) = &self.opt_dec_kw {
                let start = dec.span();
                let end = self.without_decreasing_info.span();
                start.merge(&end).unwrap()
            } else {
                self.without_decreasing_info.span()
            }
        }
    }

    impl GetSpan for Arg {
        fn span(&self) -> Span {
            match self {
                Arg::Value(t) => t.span(),
                Arg::Label(h) => h.span(),
                Arg::LabelValue(h, _colon, t) => {
                    let start = h.span();
                    let end = t.span();
                    start.merge(&end).unwrap()
                }
            }
        }
    }

    impl GetSpan for FieldRead {
        fn span(&self) -> Span {
            self.label_and_or_name.span()
        }
    }

    impl<LeftNtt, T, RightNtt> GetSpan
        for DelimitedCommaSeparatedNodes<token::SpanToken<LeftNtt>, T, token::SpanToken<RightNtt>>
    {
        fn span(&self) -> Span {
            let start = self.delimiters.0.span();
            let end = self.delimiters.1.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for HardNameNode {
        fn span(&self) -> Span {
            let start = self.at_sign.span();
            let end = self.name.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for SoftNameNode {
        fn span(&self) -> Span {
            self.raw.span()
        }
    }

    impl GetSpan for NameNode {
        fn span(&self) -> Span {
            match self {
                NameNode::Underscore(u) => u.span(),
                NameNode::NonUnderscore(n) => n.span(),
            }
        }
    }

    impl GetSpan for NonUnderscoreNameNode {
        fn span(&self) -> Span {
            match self {
                NonUnderscoreNameNode::SimpleNameChain(t) => t.span(),
                NonUnderscoreNameNode::Generalized(g) => g.span(),
            }
        }
    }

    impl GetSpan for token::SimpleNameChain {
        fn span(&self) -> Span {
            self.span.clone()
        }
    }

    impl GetSpan for GeneralizedNameNode {
        fn span(&self) -> Span {
            let start = self.symbol_kw.span();
            let end = self.string_literal.span();
            start.merge(&end).unwrap()
        }
    }

    impl GetSpan for token::UnnamedDeb {
        fn span(&self) -> Span {
            self.span.clone()
        }
    }

    impl GetSpan for token::ToBeNamedDeb {
        fn span(&self) -> Span {
            self.span.clone()
        }
    }

    impl GetSpan for token::Universe {
        fn span(&self) -> Span {
            self.span.clone()
        }
    }

    impl GetSpan for token::StringLiteral {
        fn span(&self) -> Span {
            self.span.clone()
        }
    }

    impl<T> GetSpan for token::SpanToken<T> {
        fn span(&self) -> Span {
            self.span.clone()
        }
    }
}

mod get_value {
    use super::*;

    use crate::{
        common_syntax::semantic_value::GetSemanticValue,
        internal_prelude::{
            Env, HardName, NameCore, SharedFieldReads, SharedName, SoftName, WrapCore,
        },
    };

    impl GetSemanticValue for HardNameNode {
        type Output = HardName;

        fn value(&self, env: &mut Env) -> Self::Output {
            HardName {
                raw: self.name.value(env),
            }
        }
    }

    impl GetSemanticValue for SoftNameNode {
        type Output = SoftName;

        fn value(&self, env: &mut Env) -> Self::Output {
            SoftName {
                raw: self.raw.value(env),
            }
        }
    }

    impl GetSemanticValue for NameNode {
        type Output = SharedName;

        fn value(&self, env: &mut Env) -> Self::Output {
            match self {
                Self::Underscore(_) => env.empty_name(),
                Self::NonUnderscore(t) => t.value(env),
            }
        }
    }

    impl GetSemanticValue for NonUnderscoreNameNode {
        type Output = SharedName;

        fn value(&self, env: &mut Env) -> Self::Output {
            match self {
                Self::Generalized(t) => NameCore {
                    value: t.string_literal.value.clone(),
                }
                .wrap_core(env),

                Self::SimpleNameChain(t) => t.value.clone().wrap_core(env),
            }
        }
    }

    impl LabelAndOrName {
        pub fn label(&self, env: &mut Env) -> HardName {
            match self {
                Self::Name(_) => env.empty_hard_name(),
                Self::Label(t) | Self::LabelName(t, _) => t.value(env),
            }
        }

        pub fn name(&self, env: &mut Env) -> SoftName {
            match self {
                Self::Label(t) => SoftName {
                    raw: t.value(env).raw,
                },
                Self::Name(t) | Self::LabelName(_, t) => t.value(env),
            }
        }
    }

    impl<L, R> GetSemanticValue for DelimitedCommaSeparatedNodes<L, FieldRead, R> {
        type Output = SharedFieldReads;

        fn value(&self, env: &mut Env) -> Self::Output {
            self.nodes
                .iter()
                .map(|fr| fr.value(env))
                .collect::<Vec<_>>()
                .wrap_core(env)
        }
    }

    impl GetSemanticValue for FieldRead {
        type Output = crate::term::FieldRead;

        fn value(&self, env: &mut Env) -> Self::Output {
            crate::term::FieldRead {
                asserted_label: self.label_and_or_name.label(env),
                name: self.label_and_or_name.name(env),
            }
        }
    }
}

mod upcast_into_term {
    use super::*;
    use crate::internal_prelude::UpcastIntoTerm;

    impl UpcastIntoTerm for Term {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            self
        }
    }

    impl UpcastIntoTerm for NonUnderscoreNameNode {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Name(self)
        }
    }

    impl UpcastIntoTerm for token::UnnamedDeb {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::UnnamedDeb(self)
        }
    }

    impl UpcastIntoTerm for NamedDeb {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::NamedDeb(self)
        }
    }

    impl UpcastIntoTerm for token::Universe {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Universe(self)
        }
    }

    impl UpcastIntoTerm for Ind {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Ind(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for Vcon {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Vcon(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for Forall {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Forall(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for Func {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Func(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for Match {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Match(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for Call {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Call(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for Stub {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Stub(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for Group {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::Group(Rc::new(self))
        }
    }

    impl UpcastIntoTerm for AliasDefTerm {
        type Out = Term;

        fn upcast(self) -> Self::Out {
            Term::AliasDefTerm(Rc::new(self))
        }
    }
}
