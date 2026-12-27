//! This diff is "soft" in the sense that it
//! considers all SoftNames to be equivalent.

use crate::internal_prelude::*;

impl Term {
    pub fn soft_diff(&self, rhs: &Self) -> Option<Diff> {
        self.with_path(TermPathRef::EMPTY).soft_diff(rhs)
    }
}

#[derive(Debug, Clone)]
pub enum Diff {
    TermKind(TermPath),

    Deb(TermPath),
    Universe(TermPath),
    IndHardName(TermPath),
    IndUniverse(TermPath),
    VconVariantIndex(TermPath),
    VconAssertedVariantName(TermPath),

    VconDefVariantName(VconDefPath),
    MatchCaseAssertedVariantName(MatchCasePath),
    ParamLabel(ParamPath),
    ArgAssertedLabel(ArgPath),
    FieldReadAssertedLabel(FieldReadPath),

    VconDefCount(VconDefsPath),
    MatchCaseCount(MatchCasesPath),
    ParamCount(ParamsPath),
    ArgCount(ArgsPath),
    FieldReadCount(FieldReadsPath),
}

trait SoftDiff<Rhs: ?Sized> {
    fn soft_diff(&self, rhs: &Rhs) -> Option<Diff>;
}

impl SoftDiff<Term> for PavedTermRef<'_> {
    fn soft_diff(&self, rhs: &Term) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        match (lhs, rhs) {
            (Term::Deb(lhs), Term::Deb(rhs)) => lhs.with_path(path).soft_diff(&rhs),
            (Term::Universe(lhs), Term::Universe(rhs)) => lhs.with_path(path).soft_diff(&rhs),
            (Term::Ind(lhs), Term::Ind(rhs)) => lhs.with_path(path).soft_diff(rhs),
            (Term::Vcon(lhs), Term::Vcon(rhs)) => lhs.with_path(path).soft_diff(rhs),
            (Term::Forall(lhs), Term::Forall(rhs)) => lhs.with_path(path).soft_diff(rhs),
            (Term::Func(lhs), Term::Func(rhs)) => lhs.with_path(path).soft_diff(rhs),
            (Term::Match(lhs), Term::Match(rhs)) => lhs.with_path(path).soft_diff(rhs),
            (Term::Call(lhs), Term::Call(rhs)) => lhs.with_path(path).soft_diff(rhs),
            (Term::Stub(lhs), Term::Stub(rhs)) => lhs.with_path(path).soft_diff(rhs),

            _ => Some(Diff::TermKind(path.to_owned_path())),
        }
    }
}

use Diff::*;

/// Since we have a `use Diff::*;` statement,
/// `Deb` (and `Universe`) no longer refer to `crate::term::Deb`
/// (and `crate::term::Universe`).
/// Thus, to avoid ambiguity, we create this `impl_leaves`
/// mod, in order to create a new name scope.
/// Inside, we do NOT `use Diff::*;`, which means now `Deb` (and `Universe`)
/// unambiguously refer to `crate::term::Deb` (and `crate::term::Universe`).
mod impl_leaves {
    use crate::internal_prelude::*;

    use super::SoftDiff;

    impl SoftDiff<Deb> for PavedDebRef<'_> {
        fn soft_diff(&self, rhs: &Deb) -> Option<Diff> {
            let lhs = self.without_path;
            let path = self.path;

            if ***lhs != *rhs {
                return Some(Diff::Deb(path.to_owned_path()));
            }

            None
        }
    }

    impl SoftDiff<Universe> for PavedUniverseRef<'_> {
        fn soft_diff(&self, rhs: &Universe) -> Option<Diff> {
            let lhs = self.without_path;
            let path = self.path;

            if ***lhs != *rhs {
                return Some(Diff::Universe(path.to_owned_path()));
            }

            None
        }
    }
}

impl SoftDiff<Ind> for PavedIndRef<'_> {
    fn soft_diff(&self, rhs: &Ind) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        if lhs.hard_name != rhs.hard_name {
            return Some(IndHardName(path.to_owned_path()));
        }

        if lhs.universe != rhs.universe {
            return Some(IndUniverse(path.to_owned_path()));
        }

        if let Some(d) = self.vcon_defs().soft_diff(&rhs.vcon_defs) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Vcon> for PavedVconRef<'_> {
    fn soft_diff(&self, rhs: &Vcon) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        if lhs.variant_index != rhs.variant_index {
            return Some(VconVariantIndex(path.to_owned_path()));
        }

        if lhs.asserted_variant_name != rhs.asserted_variant_name {
            return Some(VconAssertedVariantName(path.to_owned_path()));
        }

        if let Some(d) = self.type_family().soft_diff(&rhs.type_family) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Forall> for PavedForallRef<'_> {
    fn soft_diff(&self, rhs: &Forall) -> Option<Diff> {
        if let Some(d) = self.params().soft_diff(&rhs.params) {
            return Some(d);
        }

        if let Some(d) = self.output_type().soft_diff(&rhs.output_type) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Func> for PavedFuncRef<'_> {
    fn soft_diff(&self, rhs: &Func) -> Option<Diff> {
        if let Some(d) = self.params().soft_diff(&rhs.params) {
            return Some(d);
        }

        if let Some(d) = self.output_type().soft_diff(&rhs.output_type) {
            return Some(d);
        }

        if let Some(d) = self.output().soft_diff(&rhs.output) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Match> for PavedMatchRef<'_> {
    fn soft_diff(&self, rhs: &Match) -> Option<Diff> {
        if let Some(d) = self.matchee().soft_diff(&rhs.matchee) {
            return Some(d);
        }

        if let Some(d) = self
            .output_type_selector_field_reads()
            .soft_diff(&rhs.output_type_selector_field_reads)
        {
            return Some(d);
        }

        if let Some(d) = self.output_type().soft_diff(&rhs.output_type) {
            return Some(d);
        }

        if let Some(d) = self.cases().soft_diff(&rhs.cases) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Call> for PavedCallRef<'_> {
    fn soft_diff(&self, rhs: &Call) -> Option<Diff> {
        if let Some(d) = self.callee().soft_diff(&rhs.callee) {
            return Some(d);
        }

        if let Some(d) = self.args().soft_diff(&rhs.args) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Stub> for PavedStubRef<'_> {
    fn soft_diff(&self, rhs: &Stub) -> Option<Diff> {
        self.type_().soft_diff(&rhs.type_)
    }
}

impl SoftDiff<VconDef> for PavedVconDefRef<'_> {
    fn soft_diff(&self, rhs: &VconDef) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        if lhs.variant_name != rhs.variant_name {
            return Some(VconDefVariantName(path.to_owned_path()));
        }

        if let Some(d) = self.params().soft_diff(&rhs.params) {
            return Some(d);
        }

        if let Some(d) = self.selector_args().soft_diff(&rhs.selector_args) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<MatchCase> for PavedMatchCaseRef<'_> {
    fn soft_diff(&self, rhs: &MatchCase) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        if lhs.asserted_variant_name != rhs.asserted_variant_name {
            return Some(MatchCaseAssertedVariantName(path.to_owned_path()));
        }

        if let Some(d) = self.field_reads().soft_diff(&rhs.field_reads) {
            return Some(d);
        }

        if let Some(d) = self.output().soft_diff(&rhs.output) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Param> for PavedParamRef<'_> {
    fn soft_diff(&self, rhs: &Param) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        if lhs.label != rhs.label {
            return Some(ParamLabel(path.to_owned_path()));
        }

        if let Some(d) = self.type_().soft_diff(&rhs.type_) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<Arg> for PavedArgRef<'_> {
    fn soft_diff(&self, rhs: &Arg) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        if lhs.asserted_label != rhs.asserted_label {
            return Some(ArgAssertedLabel(path.to_owned_path()));
        }

        if let Some(d) = self.value().soft_diff(&rhs.value) {
            return Some(d);
        }

        None
    }
}

impl SoftDiff<FieldRead> for PavedFieldReadRef<'_> {
    fn soft_diff(&self, rhs: &FieldRead) -> Option<Diff> {
        let lhs = self.without_path;
        let path = self.path;

        if lhs.asserted_label != rhs.asserted_label {
            return Some(FieldReadAssertedLabel(path.to_owned_path()));
        }

        None
    }
}

macro_rules! impl_sequence {
    ($Sequence:ident, $Rhs:ident, $Error:ident) => {
        impl SoftDiff<[$Rhs]> for $Sequence<'_> {
            fn soft_diff(&self, rhs: &[$Rhs]) -> Option<Diff> {
                let lhs = self.without_path;
                let path = self.path;

                if lhs.len() != rhs.len() {
                    return Some($Error(path.to_owned_path()));
                }

                for (a, b) in self.into_iter().zip(rhs.iter()) {
                    if let Some(d) = a.soft_diff(&b) {
                        return Some(d);
                    }
                }

                None
            }
        }
    };
}

impl_sequence!(PavedVconDefsRef, VconDef, VconDefCount);
impl_sequence!(PavedMatchCasesRef, MatchCase, MatchCaseCount);
impl_sequence!(PavedParamsRef, Param, ParamCount);
impl_sequence!(PavedArgsRef, Arg, ArgCount);
impl_sequence!(PavedFieldReadsRef, FieldRead, FieldReadCount);
