use super::*;

#[derive(Clone, Copy)]
pub struct WithSourceMap<T, M> {
    pub without_source_map: T,
    pub source_map: M,
}

pub trait AttachSourceMap<M>: Sized {
    fn with_source_map(self, source_map: M) -> WithSourceMap<Self, M> {
        WithSourceMap {
            without_source_map: self,
            source_map,
        }
    }
}
impl AttachSourceMap<TermSourceMap> for Term {}
impl AttachSourceMap<VconDefSourceMap> for VconDef {}
impl AttachSourceMap<MatchCaseSourceMap> for MatchCase {}
impl AttachSourceMap<ParamSourceMap> for Param {}
impl AttachSourceMap<ArgSourceMap> for Arg {}
impl AttachSourceMap<FieldReadSourceMap> for FieldRead {}
impl AttachSourceMap<VconDefsSourceMap> for SharedVconDefs {}
impl AttachSourceMap<ArgsSourceMap> for SharedArgs {}
impl AttachSourceMap<ParamsSourceMap> for SharedParams {}
impl AttachSourceMap<FieldReadsSourceMap> for SharedFieldReads {}
impl AttachSourceMap<MatchCasesSourceMap> for SharedMatchCases {}

pub type SourceMappedTerm = WithSourceMap<Term, TermSourceMap>;
pub type SourceMappedVconDef = WithSourceMap<VconDef, VconDefSourceMap>;
pub type SourceMappedMatchCase = WithSourceMap<MatchCase, MatchCaseSourceMap>;
pub type SourceMappedParam = WithSourceMap<Param, ParamSourceMap>;
pub type SourceMappedArg = WithSourceMap<Arg, ArgSourceMap>;
pub type SourceMappedFieldRead = WithSourceMap<FieldRead, FieldReadSourceMap>;
pub type SourceMappedVconDefs = WithSourceMap<SharedVconDefs, VconDefsSourceMap>;
pub type SourceMappedMatchCases = WithSourceMap<SharedMatchCases, MatchCasesSourceMap>;
pub type SourceMappedParams = WithSourceMap<SharedParams, ParamsSourceMap>;
pub type SourceMappedArgs = WithSourceMap<SharedArgs, ArgsSourceMap>;
pub type SourceMappedFieldReads = WithSourceMap<SharedFieldReads, FieldReadsSourceMap>;

#[derive(Clone)]
pub struct SourceMappedIndBuilder {
    pub tags: SourceMappedArgs,
    pub hard_name: HardName,
    pub selector_params: SourceMappedParams,
    pub universe: SharedUniverse,
    pub recursor_name: SoftName,
    pub vcon_defs: SourceMappedVconDefs,
}

impl SourceMappedIndBuilder {
    pub fn into_term(self, overall_span: Span, env: &mut Env) -> SourceMappedTerm {
        let node = IndCore {
            tags: self.tags.without_source_map,
            hard_name: self.hard_name,
            selector_params: self.selector_params.without_source_map,
            universe: self.universe,
            recursor_name: self.recursor_name,
            vcon_defs: self.vcon_defs.without_source_map,
        }
        .wrap_core(env)
        .upcast();

        let map = TermSourceMap::Ind(Rc::new(IndSourceMap {
            span: overall_span,
            tags: self.tags.source_map,
            selector_params: self.selector_params.source_map,
            vcon_defs: self.vcon_defs.source_map,
        }));

        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedVconBuilder {
    pub variant_index: usize,
    pub asserted_variant_name: HardName,
    pub type_family: SourceMappedTerm,
}

impl SourceMappedVconBuilder {
    pub fn into_term(self, overall_span: Span, env: &mut Env) -> SourceMappedTerm {
        let node = VconCore {
            variant_index: self.variant_index,
            asserted_variant_name: self.asserted_variant_name,
            type_family: self.type_family.without_source_map,
        }
        .wrap_core(env)
        .upcast();

        let map = TermSourceMap::Vcon(Rc::new(VconSourceMap {
            span: overall_span,
            type_family: self.type_family.source_map,
        }));

        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedForallBuilder {
    pub params: SourceMappedParams,
    pub output_type: SourceMappedTerm,
}

impl SourceMappedForallBuilder {
    pub fn into_term(self, overall_span: Span, env: &mut Env) -> SourceMappedTerm {
        let node = ForallCore {
            params: self.params.without_source_map,
            output_type: self.output_type.without_source_map,
        }
        .without_niladic_check()
        .wrap_core(env)
        .upcast();

        let map = TermSourceMap::Forall(Rc::new(ForallSourceMap {
            span: overall_span,
            params: self.params.source_map,
            output_type: self.output_type.source_map,
        }));

        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedFuncBuilder {
    pub params: SourceMappedParams,
    pub decreasing_index: Option<usize>,
    pub output_type: SourceMappedTerm,
    pub recursor_name: SoftName,
    pub output: SourceMappedTerm,
}

impl SourceMappedFuncBuilder {
    pub fn into_term(self, overall_span: Span, env: &mut Env) -> SourceMappedTerm {
        let node = FuncCore {
            params: self.params.without_source_map,
            decreasing_index: self.decreasing_index,
            output_type: self.output_type.without_source_map,
            recursor_name: self.recursor_name,
            output: self.output.without_source_map,
        }
        .wrap_core(env)
        .upcast();

        let map = TermSourceMap::Func(Rc::new(FuncSourceMap {
            span: overall_span,
            params: self.params.source_map,
            output_type: self.output_type.source_map,
            output: self.output.source_map,
        }));

        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedMatchBuilder {
    pub matchee: SourceMappedTerm,
    pub output_type_selector_field_reads: SourceMappedFieldReads,
    pub output_type_matchee_param_name: SoftName,
    pub output_type: SourceMappedTerm,
    pub cases: SourceMappedMatchCases,
}

impl SourceMappedMatchBuilder {
    pub fn into_term(self, overall_span: Span, env: &mut Env) -> SourceMappedTerm {
        let node = MatchCore {
            matchee: self.matchee.without_source_map,
            output_type_selector_field_reads: self
                .output_type_selector_field_reads
                .without_source_map,
            output_type_matchee_param_name: self.output_type_matchee_param_name,
            output_type: self.output_type.without_source_map,
            cases: self.cases.without_source_map,
        }
        .wrap_core(env)
        .upcast();

        let map = TermSourceMap::Match(Rc::new(MatchSourceMap {
            span: overall_span,
            matchee: self.matchee.source_map,
            output_type_selector_field_reads: self.output_type_selector_field_reads.source_map,
            output_type: self.output_type.source_map,
            cases: self.cases.source_map,
        }));

        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedCallBuilder {
    pub callee: SourceMappedTerm,
    pub args: SourceMappedArgs,
}

impl SourceMappedCallBuilder {
    pub fn into_term(self, overall_span: Span, env: &mut Env) -> SourceMappedTerm {
        let node = CallCore {
            callee: self.callee.without_source_map,
            args: self.args.without_source_map,
        }
        .without_niladic_check()
        .wrap_core(env)
        .upcast();

        let map = TermSourceMap::Call(Rc::new(CallSourceMap {
            span: overall_span,
            callee: self.callee.source_map,
            args: self.args.source_map,
        }));

        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedStubBuilder {
    pub type_: SourceMappedTerm,
}

impl SourceMappedStubBuilder {
    pub fn into_term(self, overall_span: Span, env: &mut Env) -> SourceMappedTerm {
        let node = StubCore {
            type_: self.type_.without_source_map,
        }
        .wrap_core(env)
        .upcast();
        let map = TermSourceMap::Stub(Rc::new(StubSourceMap {
            span: overall_span,
            type_: self.type_.source_map,
        }));
        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedVconDefBuilder {
    pub variant_name: HardName,
    pub params: SourceMappedParams,
    pub selector_args: SourceMappedArgs,
}

impl SourceMappedVconDefBuilder {
    pub fn build(self, overall_span: Span) -> SourceMappedVconDef {
        let node = VconDef {
            variant_name: self.variant_name,
            params: self.params.without_source_map,
            selector_args: self.selector_args.without_source_map,
        };

        let map = VconDefSourceMap {
            span: overall_span,
            params: self.params.source_map,
            selector_args: self.selector_args.source_map,
        };

        node.with_source_map(map)
    }
}

#[derive(Clone)]
pub struct SourceMappedMatchCaseBuilder {
    pub asserted_variant_name: HardName,
    pub field_reads: SourceMappedFieldReads,
    pub output: SourceMappedTerm,
}

impl SourceMappedMatchCaseBuilder {
    pub fn build(self, overall_span: Span) -> SourceMappedMatchCase {
        let node = MatchCase {
            asserted_variant_name: self.asserted_variant_name,
            field_reads: self.field_reads.without_source_map,
            output: self.output.without_source_map,
        };

        let map = MatchCaseSourceMap {
            span: overall_span,
            field_reads: self.field_reads.source_map,
            output: self.output.source_map,
        };

        node.with_source_map(map)
    }
}

macro_rules! impl_iter {
    ($Seq:ty, $Item:ty) => {
        impl $Seq {
            pub fn iter(&self) -> impl Iterator<Item = $Item> {
                self.without_source_map
                    .iter()
                    .cloned()
                    .zip(self.source_map.items.iter().cloned())
                    .map(|(without_source_map, source_map)| {
                        without_source_map.with_source_map(source_map)
                    })
            }
        }
    };
}
macro_rules! impl_from_iter {
    ($Seq:ty, $Item:ty) => {
        impl $Seq {
            pub fn from_iter<T: IntoIterator<Item = $Item>>(iter: T, env: &mut Env) -> Self {
                let (nodes, maps) = iter
                    .into_iter()
                    .map(|mapped| (mapped.without_source_map, mapped.source_map))
                    .collect::<(Vec<_>, Vec<_>)>();
                let nodes = nodes.wrap_core(env);
                let map = SequenceSourceMap { items: maps.into() };
                nodes.with_source_map(map)
            }
        }
    };
}
macro_rules! impl_sequence {
    ($Seq:ty, $Item:ty) => {
        impl_iter!($Seq, $Item);
        impl_from_iter!($Seq, $Item);
    };
}
impl_sequence!(SourceMappedVconDefs, SourceMappedVconDef);
impl_sequence!(SourceMappedMatchCases, SourceMappedMatchCase);
impl_sequence!(SourceMappedParams, SourceMappedParam);
impl_sequence!(SourceMappedArgs, SourceMappedArg);
impl_sequence!(SourceMappedFieldReads, SourceMappedFieldRead);
