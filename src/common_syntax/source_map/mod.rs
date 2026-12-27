use crate::common_syntax::internal_prelude::*;

pub use convert_path_to_span::*;
pub use format_node_path_using_source_map_span::*;
pub use with_source_map::*;

mod convert_path_to_span;
mod format_node_path_using_source_map_span;
mod with_source_map;

#[derive(Debug, Clone)]
pub enum TermSourceMap {
    JunkSentinel,
    Leaf(Span),
    Ind(Rc<IndSourceMap>),
    Vcon(Rc<VconSourceMap>),
    Forall(Rc<ForallSourceMap>),
    Func(Rc<FuncSourceMap>),
    Match(Rc<MatchSourceMap>),
    Call(Rc<CallSourceMap>),
    Stub(Rc<StubSourceMap>),
    Alias(Span),
}

#[derive(Debug, Clone)]
pub struct IndSourceMap {
    pub span: Span,
    pub tags: ArgsSourceMap,
    pub selector_params: ParamsSourceMap,
    pub vcon_defs: VconDefsSourceMap,
}

#[derive(Debug, Clone)]
pub struct VconSourceMap {
    pub span: Span,
    pub type_family: TermSourceMap,
}

#[derive(Debug, Clone)]
pub struct ForallSourceMap {
    pub span: Span,
    pub params: ParamsSourceMap,
    pub output_type: TermSourceMap,
}

#[derive(Debug, Clone)]
pub struct FuncSourceMap {
    pub span: Span,
    pub params: ParamsSourceMap,
    pub output_type: TermSourceMap,
    pub output: TermSourceMap,
}

#[derive(Debug, Clone)]
pub struct MatchSourceMap {
    pub span: Span,
    pub matchee: TermSourceMap,
    pub output_type_selector_field_reads: FieldReadsSourceMap,
    pub output_type: TermSourceMap,
    pub cases: MatchCasesSourceMap,
}

#[derive(Debug, Clone)]
pub struct CallSourceMap {
    pub span: Span,
    pub callee: TermSourceMap,
    pub args: ArgsSourceMap,
}

#[derive(Debug, Clone)]
pub struct StubSourceMap {
    pub span: Span,
    pub type_: TermSourceMap,
}

#[derive(Debug, Clone)]
pub struct VconDefSourceMap {
    pub span: Span,
    pub params: ParamsSourceMap,
    pub selector_args: ArgsSourceMap,
}
#[derive(Debug, Clone)]
pub struct MatchCaseSourceMap {
    pub span: Span,
    pub field_reads: FieldReadsSourceMap,
    pub output: TermSourceMap,
}
#[derive(Debug, Clone)]
pub struct ParamSourceMap {
    pub span: Span,
    pub type_: TermSourceMap,
}
#[derive(Debug, Clone)]
pub struct ArgSourceMap {
    pub span: Span,
    pub value: TermSourceMap,
}
#[derive(Debug, Clone)]
pub struct FieldReadSourceMap {
    pub span: Span,
}

pub type ParamsSourceMap = SequenceSourceMap<ParamSourceMap>;
pub type ArgsSourceMap = SequenceSourceMap<ArgSourceMap>;
pub type VconDefsSourceMap = SequenceSourceMap<VconDefSourceMap>;
pub type MatchCasesSourceMap = SequenceSourceMap<MatchCaseSourceMap>;
pub type FieldReadsSourceMap = SequenceSourceMap<FieldReadSourceMap>;

#[derive(Debug, Clone)]
pub struct SequenceSourceMap<T> {
    pub items: Rc<[T]>,
}

impl<T> SequenceSourceMap<T> {
    pub fn empty() -> Self {
        Self { items: Rc::new([]) }
    }
}

impl TermSourceMap {
    pub fn span(&self) -> Option<&Span> {
        match self {
            Self::JunkSentinel => None,
            Self::Leaf(s) | Self::Alias(s) => Some(s),
            Self::Ind(t) => Some(&t.span),
            Self::Vcon(t) => Some(&t.span),
            Self::Forall(t) => Some(&t.span),
            Self::Func(t) => Some(&t.span),
            Self::Match(t) => Some(&t.span),
            Self::Call(t) => Some(&t.span),
            Self::Stub(t) => Some(&t.span),
        }
    }
}
