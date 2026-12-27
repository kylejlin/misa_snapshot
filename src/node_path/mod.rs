use crate::internal_prelude::*;

pub use as_path_ref::*;
pub use formatting::*;
pub use path_ref::*;
pub use paved::*;
pub use to_owned_path::*;

mod as_path_ref;
mod formatting;
mod path_ref;
mod paved;
mod to_owned_path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermPath {
    pub edges: Vec<TermPathEdge>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VconDefsPath {
    pub ind_path: TermPath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchCasesPath {
    pub match_path: TermPath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamsPath {
    IndSelectors(TermPath),
    VconDef(VconDefPath),
    Forall(TermPath),
    Func(TermPath),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgsPath {
    IndTags(TermPath),
    VconDefSelectors(VconDefPath),
    Call(TermPath),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldReadsPath {
    MatchOutputType(TermPath),
    MatchCase(MatchCasePath),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceElementPath<T> {
    pub sequence_path: T,
    pub index: usize,
}

pub type VconDefPath = SequenceElementPath<VconDefsPath>;
pub type MatchCasePath = SequenceElementPath<MatchCasesPath>;
pub type ParamPath = SequenceElementPath<ParamsPath>;
pub type ArgPath = SequenceElementPath<ArgsPath>;
pub type FieldReadPath = SequenceElementPath<FieldReadsPath>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermPathEdge {
    IndTagValue(usize),
    IndSelectorParamType(usize),
    IndVconDefParamType {
        variant_index: usize,
        param_index: usize,
    },
    IndVconDefSelectorArgValue {
        variant_index: usize,
        arg_index: usize,
    },

    VconTypeFamily,

    ForallParamType(usize),
    ForallOutputType,

    FuncParamType(usize),
    FuncOutputType,
    FuncOutput,

    MatchMatchee,
    MatchOutputType,
    MatchCaseOutput(usize),

    CallCallee,
    CallArgValue(usize),

    StubType,
}

impl TermPath {
    pub fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }

    pub fn len(&self) -> usize {
        self.edges.len()
    }
}
