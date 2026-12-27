use super::*;

#[derive(Clone)]
pub enum WeakTerm {
    Deb(WeakDebTerm),
    Universe(WeakUniverseTerm),
    Ind(WeakInd),
    Vcon(WeakVcon),
    Forall(WeakForall),
    Func(WeakFunc),
    Match(WeakMatch),
    Call(WeakCall),
    Stub(WeakStub),
}

pub type WeakDebTerm = WeakShared<WithDebSetAndDigest<Deb>>;
pub type WeakUniverseTerm = WeakShared<WithDigest<Universe>>;
pub type WeakInd = WeakShared<Ind>;
pub type WeakVcon = WeakShared<Vcon>;
pub type WeakForall = WeakShared<Forall>;
pub type WeakFunc = WeakShared<Func>;
pub type WeakMatch = WeakShared<Match>;
pub type WeakCall = WeakShared<Call>;
pub type WeakStub = WeakShared<Stub>;

impl WeakTerm {
    pub fn upgrade(&self) -> Option<Term> {
        Some(match self {
            Self::Deb(t) => t.upgrade()?.upcast(),
            Self::Universe(t) => t.upgrade()?.upcast(),
            Self::Ind(t) => t.upgrade()?.upcast(),
            Self::Vcon(t) => t.upgrade()?.upcast(),
            Self::Forall(t) => t.upgrade()?.upcast(),
            Self::Func(t) => t.upgrade()?.upcast(),
            Self::Match(t) => t.upgrade()?.upcast(),
            Self::Call(t) => t.upgrade()?.upcast(),
            Self::Stub(t) => t.upgrade()?.upcast(),
        })
    }
}

pub type WeakVconDefs = WeakShared<VconDefs>;
pub type WeakMatchCases = WeakShared<MatchCases>;
pub type WeakParams = WeakShared<Params>;
pub type WeakArgs = WeakShared<Args>;
pub type WeakFieldReads = WeakShared<FieldReads>;
