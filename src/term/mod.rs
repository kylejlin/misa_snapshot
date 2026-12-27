use crate::internal_prelude::*;

pub use core_wrappers::*;
pub use formatting::*;
pub use leaf_node::*;
pub use non_term_node::*;
pub use shared::*;
pub use upcast::*;
pub use weak_term::*;

mod core_wrappers;
mod downcast;
mod formatting;
mod leaf_node;
mod non_term_node;
mod shared;
mod unparse;
mod upcast;
mod weak_term;

#[derive(Clone, PartialEq, Eq)]
pub enum Term {
    Deb(SharedDeb),
    Universe(SharedUniverse),
    Ind(SharedInd),
    Vcon(SharedVcon),
    Forall(SharedForall),
    Func(SharedFunc),
    Match(SharedMatch),
    Call(SharedCall),
    Stub(SharedStub),
}

pub type SharedDeb = Shared<WithDebSetAndDigest<Deb>>;
pub type SharedUniverse = Shared<WithDigest<Universe>>;
pub type SharedInd = Shared<Ind>;
pub type SharedVcon = Shared<Vcon>;
pub type SharedForall = Shared<Forall>;
pub type SharedFunc = Shared<Func>;
pub type SharedMatch = Shared<Match>;
pub type SharedCall = Shared<Call>;
pub type SharedStub = Shared<Stub>;

pub type Ind = WithDebSetAndDigest<IndCore>;
pub type Vcon = WithDigest<VconCore>;
pub type Forall = WithDebSetAndDigest<ForallCore>;
pub type Func = WithDebSetAndDigest<FuncCore>;
pub type Match = WithDebSetAndDigest<MatchCore>;
pub type Call = WithDebSetAndDigest<CallCore>;
pub type Stub = WithDigest<StubCore>;

#[derive(Clone)]
pub struct IndCore {
    pub tags: SharedArgs,
    pub hard_name: HardName,
    pub selector_params: SharedParams,
    pub universe: SharedUniverse,
    pub recursor_name: SoftName,
    pub vcon_defs: SharedVconDefs,
}

#[derive(Clone)]
pub struct VconCore {
    pub variant_index: usize,
    pub asserted_variant_name: HardName,
    pub type_family: Term,
}

#[derive(Clone)]
pub struct ForallCore {
    pub params: SharedParams,
    pub output_type: Term,
}

#[derive(Clone)]
pub struct FuncCore {
    pub params: SharedParams,
    pub decreasing_index: Option<usize>,
    pub output_type: Term,
    pub recursor_name: SoftName,
    pub output: Term,
}

#[derive(Clone)]
pub struct MatchCore {
    pub matchee: Term,
    pub output_type_selector_field_reads: SharedFieldReads,
    pub output_type_matchee_param_name: SoftName,
    pub output_type: Term,
    pub cases: SharedMatchCases,
}

impl MatchCore {
    pub fn asserted_output_type_arity(&self) -> usize {
        self.output_type_selector_field_reads.len() + 1
    }
}

#[derive(Clone)]
pub struct CallCore {
    pub callee: Term,
    pub args: SharedArgs,
}

#[derive(Clone)]
pub struct StubCore {
    pub type_: Term,
}

impl Term {
    pub fn digest(&self) -> Digest {
        match self {
            Term::Deb(t) => t.digest,
            Term::Universe(t) => t.digest,
            Term::Ind(t) => t.digest,
            Term::Vcon(t) => t.digest,
            Term::Forall(t) => t.digest,
            Term::Func(t) => t.digest,
            Term::Match(t) => t.digest,
            Term::Call(t) => t.digest,
            Term::Stub(t) => t.digest,
        }
    }
}
