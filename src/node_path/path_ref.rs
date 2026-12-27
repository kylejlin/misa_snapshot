use super::*;

#[derive(Clone, Copy)]
pub enum TermPathRef<'a> {
    Base(&'a [TermPathEdge]),
    Extend(&'a Self, TermPathEdge),
}

impl TermPathRef<'static> {
    pub const EMPTY: Self = Self::Base(&[]);
}

#[derive(Debug, Clone, Copy)]
pub struct VconDefsPathRef<'a> {
    pub ind_path: TermPathRef<'a>,
}

#[derive(Debug, Clone, Copy)]
pub struct MatchCasesPathRef<'a> {
    pub match_path: TermPathRef<'a>,
}

#[derive(Debug, Clone, Copy)]
pub enum ParamsPathRef<'a> {
    IndSelectors(TermPathRef<'a>),
    VconDef(VconDefPathRef<'a>),
    Forall(TermPathRef<'a>),
    Func(TermPathRef<'a>),
}

#[derive(Debug, Clone, Copy)]
pub enum ArgsPathRef<'a> {
    IndTags(TermPathRef<'a>),
    VconDefSelectors(VconDefPathRef<'a>),
    Call(TermPathRef<'a>),
}

#[derive(Debug, Clone, Copy)]
pub enum FieldReadsPathRef<'a> {
    MatchOutputType(TermPathRef<'a>),
    MatchCase(MatchCasePathRef<'a>),
}

pub type VconDefPathRef<'a> = SequenceElementPath<VconDefsPathRef<'a>>;
pub type MatchCasePathRef<'a> = SequenceElementPath<MatchCasesPathRef<'a>>;
pub type ParamPathRef<'a> = SequenceElementPath<ParamsPathRef<'a>>;
pub type ArgPathRef<'a> = SequenceElementPath<ArgsPathRef<'a>>;
pub type FieldReadPathRef<'a> = SequenceElementPath<FieldReadsPathRef<'a>>;

impl<'a> TermPathRef<'a> {
    pub const fn extend(&'a self, edge: TermPathEdge) -> Self {
        Self::Extend(self, edge)
    }

    pub fn is_empty(self) -> bool {
        match self {
            Self::Base(edges) => edges.is_empty(),
            Self::Extend(_, _) => false,
        }
    }
}

impl Debug for TermPathRef<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.to_owned_path().fmt(f)
    }
}
