use super::*;

pub type SharedVconDefs = Shared<VconDefs>;
pub type SharedMatchCases = Shared<MatchCases>;
pub type SharedParams = Shared<Params>;
pub type SharedArgs = Shared<Args>;
pub type SharedFieldReads = Shared<FieldReads>;

pub type VconDefs = WithDebSetAndDigest<VconDefsCore>;
pub type MatchCases = WithDebSetAndDigest<MatchCasesCore>;
pub type Params = WithDebSetAndDigest<ParamsCore>;
pub type Args = WithDebSetAndDigest<ArgsCore>;
pub type FieldReads = WithDigest<FieldReadsCore>;

pub type VconDefsCore = Vec<VconDef>;
pub type MatchCasesCore = Vec<MatchCase>;
pub type ParamsCore = Vec<Param>;
pub type ArgsCore = Vec<Arg>;
pub type FieldReadsCore = Vec<FieldRead>;

#[derive(Clone)]
pub struct VconDef {
    pub variant_name: HardName,
    pub params: SharedParams,
    pub selector_args: SharedArgs,
}

#[derive(Clone)]
pub struct MatchCase {
    pub asserted_variant_name: HardName,
    pub field_reads: SharedFieldReads,
    pub output: Term,
}

#[derive(Clone)]
pub struct Param {
    pub label: HardName,
    pub name: SoftName,
    pub type_: Term,
}

#[derive(Clone)]
pub struct Arg {
    pub asserted_label: HardName,
    pub value: Term,
}

#[derive(Clone)]
pub struct FieldRead {
    pub asserted_label: HardName,
    pub name: SoftName,
}
