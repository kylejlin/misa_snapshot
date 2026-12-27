use super::*;

pub use formatting::*;
mod formatting;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WithPath<T, P> {
    pub without_path: T,
    pub path: P,
}

pub trait AttachPath<P>: Sized {
    fn with_path(self, path: P) -> WithPath<Self, P> {
        WithPath {
            without_path: self,
            path,
        }
    }
}
impl AttachPath<TermPathRef<'_>> for &Term {}
impl AttachPath<TermPathRef<'_>> for &SharedDeb {}
impl AttachPath<TermPathRef<'_>> for &SharedUniverse {}
impl AttachPath<TermPathRef<'_>> for &SharedInd {}
impl AttachPath<TermPathRef<'_>> for &SharedVcon {}
impl AttachPath<TermPathRef<'_>> for &SharedForall {}
impl AttachPath<TermPathRef<'_>> for &SharedFunc {}
impl AttachPath<TermPathRef<'_>> for &SharedMatch {}
impl AttachPath<TermPathRef<'_>> for &SharedCall {}
impl AttachPath<TermPathRef<'_>> for &SharedStub {}
impl AttachPath<VconDefPathRef<'_>> for &VconDef {}
impl AttachPath<MatchCasePathRef<'_>> for &MatchCase {}
impl AttachPath<ParamPathRef<'_>> for &Param {}
impl AttachPath<ArgPathRef<'_>> for &Arg {}
impl AttachPath<FieldReadPathRef<'_>> for &FieldRead {}
impl AttachPath<VconDefsPathRef<'_>> for &SharedVconDefs {}
impl AttachPath<MatchCasesPathRef<'_>> for &SharedMatchCases {}
impl AttachPath<ParamsPathRef<'_>> for &SharedParams {}
impl AttachPath<ArgsPathRef<'_>> for &SharedArgs {}
impl AttachPath<FieldReadsPathRef<'_>> for &SharedFieldReads {}

pub type PavedTerm = WithPath<Term, TermPath>;
pub type PavedDeb = WithPath<SharedDeb, TermPath>;
pub type PavedUniverse = WithPath<SharedUniverse, TermPath>;
pub type PavedInd = WithPath<SharedInd, TermPath>;
pub type PavedVcon = WithPath<SharedVcon, TermPath>;
pub type PavedForall = WithPath<SharedForall, TermPath>;
pub type PavedFunc = WithPath<SharedFunc, TermPath>;
pub type PavedMatch = WithPath<SharedMatch, TermPath>;
pub type PavedCall = WithPath<SharedCall, TermPath>;
pub type PavedStub = WithPath<SharedStub, TermPath>;

pub type PavedVconDefs = WithPath<SharedVconDefs, VconDefsPath>;
pub type PavedMatchCases = WithPath<SharedMatchCases, MatchCasesPath>;
pub type PavedParams = WithPath<SharedParams, ParamsPath>;
pub type PavedArgs = WithPath<SharedArgs, ArgsPath>;
pub type PavedFieldReads = WithPath<SharedFieldReads, FieldReadsPath>;

pub type PavedVconDef = WithPath<VconDef, VconDefPath>;
pub type PavedMatchCase = WithPath<MatchCase, MatchCasePath>;
pub type PavedParam = WithPath<Param, ParamPath>;
pub type PavedArg = WithPath<Arg, ArgPath>;
pub type PavedFieldRead = WithPath<FieldRead, FieldReadPath>;

pub type PavedTermRef<'a> = WithPath<&'a Term, TermPathRef<'a>>;
pub type PavedDebRef<'a> = WithPath<&'a SharedDeb, TermPathRef<'a>>;
pub type PavedUniverseRef<'a> = WithPath<&'a SharedUniverse, TermPathRef<'a>>;
pub type PavedIndRef<'a> = WithPath<&'a SharedInd, TermPathRef<'a>>;
pub type PavedVconRef<'a> = WithPath<&'a SharedVcon, TermPathRef<'a>>;
pub type PavedForallRef<'a> = WithPath<&'a SharedForall, TermPathRef<'a>>;
pub type PavedFuncRef<'a> = WithPath<&'a SharedFunc, TermPathRef<'a>>;
pub type PavedMatchRef<'a> = WithPath<&'a SharedMatch, TermPathRef<'a>>;
pub type PavedCallRef<'a> = WithPath<&'a SharedCall, TermPathRef<'a>>;
pub type PavedStubRef<'a> = WithPath<&'a SharedStub, TermPathRef<'a>>;

pub type PavedVconDefsRef<'a> = WithPath<&'a SharedVconDefs, VconDefsPathRef<'a>>;
pub type PavedMatchCasesRef<'a> = WithPath<&'a SharedMatchCases, MatchCasesPathRef<'a>>;
pub type PavedParamsRef<'a> = WithPath<&'a SharedParams, ParamsPathRef<'a>>;
pub type PavedArgsRef<'a> = WithPath<&'a SharedArgs, ArgsPathRef<'a>>;
pub type PavedFieldReadsRef<'a> = WithPath<&'a SharedFieldReads, FieldReadsPathRef<'a>>;

pub type PavedVconDefRef<'a> = WithPath<&'a VconDef, VconDefPathRef<'a>>;
pub type PavedMatchCaseRef<'a> = WithPath<&'a MatchCase, MatchCasePathRef<'a>>;
pub type PavedParamRef<'a> = WithPath<&'a Param, ParamPathRef<'a>>;
pub type PavedArgRef<'a> = WithPath<&'a Arg, ArgPathRef<'a>>;
pub type PavedFieldReadRef<'a> = WithPath<&'a FieldRead, FieldReadPathRef<'a>>;

impl<'a> PavedTermRef<'a> {
    pub fn as_deb(self) -> Option<PavedDebRef<'a>> {
        Some(self.without_path.as_deb()?.with_path(self.path))
    }

    pub fn as_universe(self) -> Option<PavedUniverseRef<'a>> {
        Some(self.without_path.as_universe()?.with_path(self.path))
    }

    pub fn as_ind(self) -> Option<PavedIndRef<'a>> {
        Some(self.without_path.as_ind()?.with_path(self.path))
    }

    pub fn as_vcon(self) -> Option<PavedVconRef<'a>> {
        Some(self.without_path.as_vcon()?.with_path(self.path))
    }

    pub fn as_forall(self) -> Option<PavedForallRef<'a>> {
        Some(self.without_path.as_forall()?.with_path(self.path))
    }

    pub fn as_func(self) -> Option<PavedFuncRef<'a>> {
        Some(self.without_path.as_func()?.with_path(self.path))
    }

    pub fn as_match(self) -> Option<PavedMatchRef<'a>> {
        Some(self.without_path.as_match()?.with_path(self.path))
    }

    pub fn as_call(self) -> Option<PavedCallRef<'a>> {
        Some(self.without_path.as_call()?.with_path(self.path))
    }

    pub fn as_stub(self) -> Option<PavedStubRef<'a>> {
        Some(self.without_path.as_stub()?.with_path(self.path))
    }
}

impl<'a> PavedIndRef<'a> {
    pub fn tags(self) -> PavedArgsRef<'a> {
        let t = self.without_path;
        let t = &t.tags;

        let p = self.path;
        let p = ArgsPathRef::IndTags(p);

        t.with_path(p)
    }

    pub fn selector_params(self) -> PavedParamsRef<'a> {
        let t = self.without_path;
        let t = &t.selector_params;

        let p = self.path;
        let p = ParamsPathRef::IndSelectors(p);

        t.with_path(p)
    }

    pub fn vcon_defs(self) -> PavedVconDefsRef<'a> {
        let t = self.without_path;
        let t = &t.vcon_defs;

        let p = self.path;
        let p = VconDefsPathRef { ind_path: p };

        t.with_path(p)
    }
}

impl<'a> PavedVconRef<'a> {
    pub fn type_family(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.type_family;

        let p = &self.path;
        let p = p.extend(TermPathEdge::VconTypeFamily);

        t.with_path(p)
    }
}

impl<'a> PavedForallRef<'a> {
    pub fn params(self) -> PavedParamsRef<'a> {
        let t = self.without_path;
        let t = &t.params;

        let p = self.path;
        let p = ParamsPathRef::Forall(p);

        t.with_path(p)
    }

    pub fn output_type(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.output_type;

        let p = &self.path;
        let p = p.extend(TermPathEdge::ForallOutputType);

        t.with_path(p)
    }
}

impl<'a> PavedFuncRef<'a> {
    pub fn params(self) -> PavedParamsRef<'a> {
        let t = self.without_path;
        let t = &t.params;

        let p = self.path;
        let p = ParamsPathRef::Func(p);

        t.with_path(p)
    }

    pub fn output_type(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.output_type;

        let p = &self.path;
        let p = p.extend(TermPathEdge::FuncOutputType);

        t.with_path(p)
    }

    pub fn output(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.output;

        let p = &self.path;
        let p = p.extend(TermPathEdge::FuncOutput);

        t.with_path(p)
    }
}

impl<'a> PavedMatchRef<'a> {
    pub fn matchee(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.matchee;

        let p = &self.path;
        let p = p.extend(TermPathEdge::MatchMatchee);

        t.with_path(p)
    }

    pub fn output_type_selector_field_reads(self) -> PavedFieldReadsRef<'a> {
        let t = self.without_path;
        let t = &t.output_type_selector_field_reads;

        let p = self.path;
        let p = FieldReadsPathRef::MatchOutputType(p);

        t.with_path(p)
    }

    pub fn output_type(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.output_type;

        let p = &self.path;
        let p = p.extend(TermPathEdge::MatchOutputType);

        t.with_path(p)
    }

    pub fn cases(self) -> PavedMatchCasesRef<'a> {
        let t = self.without_path;
        let t = &t.cases;

        let p = self.path;
        let p = MatchCasesPathRef { match_path: p };

        t.with_path(p)
    }
}

impl<'a> PavedCallRef<'a> {
    pub fn callee(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.callee;

        let p = &self.path;
        let p = p.extend(TermPathEdge::CallCallee);

        t.with_path(p)
    }

    pub fn args(self) -> PavedArgsRef<'a> {
        let t = self.without_path;
        let t = &t.args;

        let p = self.path;
        let p = ArgsPathRef::Call(p);

        t.with_path(p)
    }
}

impl<'a> PavedStubRef<'a> {
    pub fn type_(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.type_;

        let p = &self.path;
        let p = p.extend(TermPathEdge::StubType);

        t.with_path(p)
    }
}

impl<'a> PavedVconDefRef<'a> {
    pub fn params(self) -> PavedParamsRef<'a> {
        let t = self.without_path;
        let t = &t.params;

        let p = self.path;
        let p = ParamsPathRef::VconDef(p);

        t.with_path(p)
    }

    pub fn selector_args(self) -> PavedArgsRef<'a> {
        let t = self.without_path;
        let t = &t.selector_args;

        let p = self.path;
        let p = ArgsPathRef::VconDefSelectors(p);

        t.with_path(p)
    }
}

impl<'a> PavedMatchCaseRef<'a> {
    pub fn field_reads(self) -> PavedFieldReadsRef<'a> {
        let t = self.without_path;
        let t = &t.field_reads;

        let p = self.path;
        let p = FieldReadsPathRef::MatchCase(p);

        t.with_path(p)
    }

    pub fn output(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.output;

        let p = &self.path;
        let p = p
            .sequence_path
            .match_path
            .extend(TermPathEdge::MatchCaseOutput(p.index));

        t.with_path(p)
    }
}

impl<'a> PavedParamRef<'a> {
    pub fn type_(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.type_;

        let p = &self.path;
        let param_index = p.index;
        let p = match &p.sequence_path {
            ParamsPathRef::IndSelectors(p) => {
                p.extend(TermPathEdge::IndSelectorParamType(param_index))
            }
            ParamsPathRef::Forall(p) => p.extend(TermPathEdge::ForallParamType(param_index)),
            ParamsPathRef::Func(p) => p.extend(TermPathEdge::FuncParamType(param_index)),
            ParamsPathRef::VconDef(p) => {
                let variant_index = p.index;
                p.sequence_path
                    .ind_path
                    .extend(TermPathEdge::IndVconDefParamType {
                        variant_index,
                        param_index,
                    })
            }
        };

        t.with_path(p)
    }
}

impl<'a> PavedArgRef<'a> {
    pub fn value(&'a self) -> PavedTermRef<'a> {
        let t = self.without_path;
        let t = &t.value;

        let p = &self.path;
        let arg_index = p.index;
        let p = match &p.sequence_path {
            ArgsPathRef::IndTags(p) => p.extend(TermPathEdge::IndTagValue(arg_index)),
            ArgsPathRef::VconDefSelectors(p) => {
                let variant_index = p.index;
                p.sequence_path
                    .ind_path
                    .extend(TermPathEdge::IndVconDefSelectorArgValue {
                        variant_index,
                        arg_index,
                    })
            }
            ArgsPathRef::Call(p) => p.extend(TermPathEdge::CallArgValue(arg_index)),
        };

        t.with_path(p)
    }
}

pub struct PavedSequenceRefIterator<S> {
    paved_sequence_ref: S,
    next_index: usize,
}

macro_rules! impl_sequence {
    ($Sequence:ident, $Item:ident) => {
        impl<'a> $Sequence<'a> {
            pub fn len(self) -> usize {
                let t = self.without_path;
                t.len()
            }

            pub fn get(self, index: usize) -> Option<$Item<'a>> {
                let t = self.without_path;
                let t = t.get(index)?;

                let p = self.path;
                let p = SequenceElementPath {
                    sequence_path: p,
                    index,
                };

                Some(t.with_path(p))
            }
        }

        impl<'a> IntoIterator for $Sequence<'a> {
            type Item = $Item<'a>;
            type IntoIter = PavedSequenceRefIterator<$Sequence<'a>>;

            fn into_iter(self) -> Self::IntoIter {
                PavedSequenceRefIterator {
                    paved_sequence_ref: self,
                    next_index: 0,
                }
            }
        }

        impl<'a> Iterator for PavedSequenceRefIterator<$Sequence<'a>> {
            type Item = $Item<'a>;

            fn next(&mut self) -> Option<Self::Item> {
                let seq = self.paved_sequence_ref;
                let out = seq.get(self.next_index)?;
                self.next_index += 1;
                Some(out)
            }

            fn size_hint(&self) -> (usize, Option<usize>) {
                let n = self.remaining_item_count();
                (n, Some(n))
            }
        }

        impl<'a> ExactSizeIterator for PavedSequenceRefIterator<$Sequence<'a>> {}

        impl<'a> PavedSequenceRefIterator<$Sequence<'a>> {
            fn remaining_item_count(&self) -> usize {
                let seq = self.paved_sequence_ref;
                seq.len().saturating_sub(self.next_index)
            }
        }
    };
}

impl_sequence!(PavedVconDefsRef, PavedVconDefRef);
impl_sequence!(PavedMatchCasesRef, PavedMatchCaseRef);
impl_sequence!(PavedParamsRef, PavedParamRef);
impl_sequence!(PavedArgsRef, PavedArgRef);
impl_sequence!(PavedFieldReadsRef, PavedFieldReadRef);

pub trait ToOwnedPaved {
    type Out;

    fn to_owned_paved(&self) -> Self::Out;
}

impl<T, P> ToOwnedPaved for WithPath<&T, P>
where
    T: Clone,
    P: ToOwnedPath,
{
    type Out = WithPath<T, P::Owned>;

    fn to_owned_paved(&self) -> Self::Out {
        let path = &self.path;
        let node = self.without_path;

        WithPath {
            without_path: node.clone(),
            path: path.to_owned_path(),
        }
    }
}
