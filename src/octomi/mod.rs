use crate::common_syntax::internal_prelude::*;

pub use error::*;

mod error;
mod formatting;

pub type WithContexts<T> = WithContext<T, Contexts>;
pub type WithContextRefs<'a, T> = WithContext<T, ContextRefs<'a>>;

#[derive(Clone)]
pub struct Contexts {
    pub deb_context: DebContext,
    pub alias_context: AliasContext,
}

#[derive(Clone, Copy)]
pub struct ContextRefs<'a> {
    pub deb_context: DebContextRef<'a>,
    pub alias_context: AliasContextRef<'a>,
}

impl EasilyAttachableContext for Contexts {}
impl EasilyAttachableContext for ContextRefs<'_> {}

#[derive(Clone)]
pub struct AliasContext {
    pub defs: Vec<AliasDef>,
}

#[derive(Clone, Copy)]
pub enum AliasContextRef<'a> {
    Empty,
    Extend(&'a Self, &'a [AliasDef]),
}

#[derive(Clone)]
pub struct AliasDef {
    pub source: Rc<cst::AliasDefTerm>,
    pub name: SoftName,
    pub value: Term,
    pub deb_context_len: usize,
}

impl ContextRefs<'static> {
    pub const EMPTY: Self = Self {
        deb_context: DebContextRef::Empty,
        alias_context: AliasContextRef::Empty,
    };
}

pub trait OctomiToMisa {
    type Output;

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError>;
}

pub trait OctomiToMisaInfallible {
    type Output;

    fn octomi_to_misa(&self, env: &mut Env) -> Self::Output;
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Term> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let term = self.without_context;

        match term {
            cst::Term::Name(t) => t.with_context(context).name_to_term(env),
            cst::Term::Universe(t) => Ok(t.octomi_to_misa(env)),
            cst::Term::Func(t) => t.with_context(context).octomi_to_misa(env),
            cst::Term::AliasDefTerm(t) => t.with_context(context).octomi_to_misa(env),

            cst::Term::UnnamedDeb(t) => t.with_context(context).octomi_to_misa(env),
            cst::Term::NamedDeb(t) => t.with_context(context).octomi_to_misa(env),
            cst::Term::Ind(t) => t.deref().with_context(context).octomi_to_misa(env),
            cst::Term::Vcon(t) => t.deref().with_context(context).octomi_to_misa(env),
            cst::Term::Forall(t) => t.deref().with_context(context).octomi_to_misa(env),
            cst::Term::Match(t) => t.deref().with_context(context).octomi_to_misa(env),
            cst::Term::Call(t) => t.deref().with_context(context).octomi_to_misa(env),
            cst::Term::Stub(t) => t.deref().with_context(context).octomi_to_misa(env),
            cst::Term::Group(t) => t.deref().with_context(context).octomi_to_misa(env),
        }
    }
}

impl OctomiToMisaInfallible for token::Universe {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Self::Output {
        let term = self.value(env);
        let type_ = term.type_(env);
        let term = term.upcast();
        let map = TermSourceMap::Leaf(self.span());
        (term.with_source_map(map), type_)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &token::UnnamedDeb> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_term = self.without_context;

        let term = original_term.deb.wrap_core(env).upcast();

        let source_map = TermSourceMap::Leaf(original_term.span());

        term.with_source_map(source_map)
            .with_context(context)
            .check(original_term, env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::NamedDeb> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_term = self.without_context;

        let deb = original_term.deb.deb;
        let term = deb.wrap_core(env).upcast();

        let source_map = TermSourceMap::Leaf(original_term.span());

        let checked_term = term
            .with_source_map(source_map)
            .with_context(context)
            .check(original_term, env)?;

        let asserted_name = original_term.name.value(env);
        let correct_name = &context
            .deb_context
            .get_non_shifted(deb)
            // SAFETY: When initializing `checked_term`, we called `.check()?`.
            // Had `check()` returned `Err()`, we would have exited early.
            // So, the fact that we're in this path means that
            // `check()` returned `Ok()`, which in turn implies that a context
            // entry exists.
            .unwrap()
            .name;
        if asserted_name != *correct_name {
            return Err(WrongDebNameError {
                named_deb: original_term
                    .clone()
                    .with_context(context.into_owned_contexts()),
                correct_name: correct_name.clone(),
            }
            .into());
        }

        Ok(checked_term)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Ind> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let outer_context_c0 = self.context;
        let original_term = self.without_context;

        let tags = original_term
            .tags
            .as_ref()
            .with_context(outer_context_c0)
            .octomi_to_misa(env)?;

        let (selector_params, selector_param_deb_defs) = original_term
            .selector_params
            .as_ref()
            .with_context(outer_context_c0)
            .octomi_to_misa(env)?;

        let universe = original_term.universe.value(env);

        let hard_name = original_term.hard_name.value(env);

        let recursor_name = if let Some(rename) = &original_term.opt_recursor_rename {
            rename.value(env)
        } else {
            SoftName {
                raw: hard_name.raw.clone(),
            }
        };

        let partially_checked = IncompleteIndWithWellTypedSelectorParams {
            selector_params: &selector_params.without_source_map,
            selector_param_deb_defs: &selector_param_deb_defs,
            universe: &universe,
            recursor_name: &recursor_name,
        };
        let recursor_deb_def = partially_checked.get_ind_recursor_deb_def(env);

        let vcon_def_context_c1 = outer_context_c0.extend_deb_context_single(&recursor_deb_def);

        let vcon_defs = original_term
            .vcon_defs
            .as_slice()
            .with_context(vcon_def_context_c1)
            .octomi_to_misa(env)?;

        let term = SourceMappedIndBuilder {
            tags,
            hard_name,
            selector_params,
            universe,
            recursor_name,
            vcon_defs,
        }
        .into_term(original_term.span(), env);

        term.with_context(outer_context_c0)
            .check(original_term, env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Vcon> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_term = self.without_context;

        let (type_family, _) = (&original_term.type_family)
            .with_context(context)
            .octomi_to_misa(env)?;

        let variant_index = original_term.variant_index.number;

        let asserted_variant_name = original_term.asserted_variant_name.value(env);

        let term = SourceMappedVconBuilder {
            variant_index,
            asserted_variant_name,
            type_family,
        }
        .into_term(original_term.span(), env);

        term.with_context(context).check(original_term, env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Forall> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let outer_context_c0 = self.context;
        let original_term = self.without_context;

        let (params, param_deb_defs) = original_term
            .params
            .as_ref()
            .with_context(outer_context_c0)
            .octomi_to_misa(env)?;

        let output_type_context_c1 = outer_context_c0.extend_deb_context(&param_deb_defs);
        let (output_type, _) = (&original_term.output_type)
            .with_context(output_type_context_c1)
            .octomi_to_misa(env)?;

        let term = SourceMappedForallBuilder {
            params,
            output_type,
        }
        .into_term(original_term.span(), env);

        term.with_context(outer_context_c0)
            .check(original_term, env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &Rc<cst::Func>> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let outer_context_c0 = self.context;
        let original_term = self.without_context;

        let (params, param_deb_defs) = original_term
            .params
            .as_ref()
            .with_context(outer_context_c0)
            .octomi_to_misa(env)?;

        let output_type_context_c1 = outer_context_c0.extend_deb_context(&param_deb_defs);
        let (output_type, _) = (&original_term.output_type)
            .with_context(output_type_context_c1)
            .octomi_to_misa(env)?;
        let (normalized_output_type, _) = (&output_type)
            .with_context(output_type_context_c1)
            .try_into_normalized_type(&original_term.output_type, env)?;

        let recursor_name = if let Some(recursor_name) = &original_term.recursor_name {
            recursor_name.value(env)
        } else {
            env.empty_soft_name()
        };

        let func_type_c0 = FuncWithWellTypedParamsAndOutputType {
            params: &(&params.without_source_map)
                .with_path(ParamsPathRef::Func(TermPathRef::EMPTY))
                .with_context(outer_context_c0.deb_context),
            param_deb_defs: &param_deb_defs,
            output_type: &normalized_output_type,
        }
        .get_only_possible_type(env);
        let recursor_def = DebDef {
            name: recursor_name.clone(),
            type_: func_type_c0
                .clone()
                .upshift_debs(params.without_source_map.len(), env),
        };
        let output_context_c2 = output_type_context_c1.extend_deb_context_single(&recursor_def);

        let (output, _) = (&original_term.output)
            .with_context(output_context_c2)
            .octomi_to_misa(env)?;

        let decreasing_index = original_term.decreasing_index()?;

        let term = SourceMappedFuncBuilder {
            params,
            decreasing_index,
            output_type,
            recursor_name,
            output,
        }
        .into_term(original_term.span(), env);

        term.with_context(outer_context_c0)
            .check(original_term.deref(), env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Match> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let outer_context_c0 = self.context;
        let original_term = self.without_context;

        let (matchee, _) = (&original_term.matchee)
            .with_context(outer_context_c0)
            .octomi_to_misa(env)?;

        let contextualized_matchee = matchee.with_context(outer_context_c0);
        let matchee_type = contextualized_matchee
            .require_inductive_type()
            .type_(&original_term.matchee, env)?;
        let matchee = contextualized_matchee.without_context;

        let (output_type_selector_field_reads, output_type_matchee_param_name) = original_term
            .output_type_params_clause
            .as_ref()
            .octomi_to_misa(env);

        let asserted_variant_names: Vec<HardName> = original_term
            .cases
            .iter()
            .map(|case| case.asserted_variant_name.value(env))
            .collect();

        let match_path = TermPathRef::EMPTY;
        let paved_matchee =
            (&matchee.without_source_map).with_path(match_path.extend(TermPathEdge::MatchMatchee));
        let paved_output_type_selector_field_reads = (&output_type_selector_field_reads
            .without_source_map)
            .with_path(FieldReadsPathRef::MatchOutputType(match_path));
        let partially_checked_self = MatchWithWellTypedMatchee {
            context: &outer_context_c0.deb_context,
            matchee: &paved_matchee,
            matchee_type: &matchee_type,
            output_type_selector_field_reads: &paved_output_type_selector_field_reads,
            output_type_matchee_param_name: &output_type_matchee_param_name,
            asserted_variant_names: &asserted_variant_names,
        };

        let case_variant_name_and_output_type_selector_field_read_label_check_result =
            partially_checked_self.check_case_variant_names_and_output_type_field_read_labels();
        let partially_checked_self =
            match case_variant_name_and_output_type_selector_field_read_label_check_result {
                Ok(t) => t,

                Err(type_error) => return Err(SourceMappedWrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError {
                    original_term: Rc::new(original_term.clone()).with_context(outer_context_c0.into_owned_contexts()),
                    transformed_matchee: matchee,
                    transformed_output_type_selector_field_reads: output_type_selector_field_reads,
                    type_error,
                }.into()),
            };

        let output_type_context_extension =
            partially_checked_self.get_output_type_context_extension(env);
        let output_type_context_c1 =
            outer_context_c0.extend_deb_context(&output_type_context_extension);

        let (output_type, _) = (&original_term.output_type)
            .with_context(output_type_context_c1)
            .octomi_to_misa(env)?;

        let (cases, case_source_maps) = original_term
            .cases
            .iter()
            .enumerate()
            .map(
                |(case_index, case)| -> Result<(MatchCase, MatchCaseSourceMap), TransformError> {
                    let asserted_variant_name = case.asserted_variant_name.value(env);

                    let field_reads = case.field_reads.as_ref().octomi_to_misa(env);

                    let case_path = MatchCasePathRef {
                        sequence_path: MatchCasesPathRef { match_path },
                        index: case_index,
                    };

                    let paved_field_reads = (&field_reads.without_source_map)
                        .with_path(FieldReadsPathRef::MatchCase(case_path));

                    let output_context_extension_result = partially_checked_self
                        .get_case_output_context_extension(case_index, paved_field_reads, env);

                    let output_context_extension = match output_context_extension_result {
                        Ok(t) => t,

                        Err(type_error) => {
                            return Err(SourceMappedWrongMatchCaseFieldReadLabelsError {
                                original_term: Rc::new(original_term.clone())
                                    .with_context(outer_context_c0.into_owned_contexts()),
                                transformed_matchee: matchee.clone(),
                                transformed_output_type_selector_field_reads:
                                    output_type_selector_field_reads.clone(),
                                type_error,
                            }
                            .into());
                        }
                    };
                    let output_context_c2 =
                        outer_context_c0.extend_deb_context(&output_context_extension);
                    let (output, _) = (&case.output)
                        .with_context(output_context_c2)
                        .octomi_to_misa(env)?;

                    let mapped_case = SourceMappedMatchCaseBuilder {
                        asserted_variant_name,
                        field_reads,
                        output,
                    }
                    .build(case.span());

                    Ok((mapped_case.without_source_map, mapped_case.source_map))
                },
            )
            .collect::<Result<(Vec<_>, Vec<_>), _>>()?;
        let cases = cases.wrap_core(env).with_source_map(MatchCasesSourceMap {
            items: case_source_maps.into(),
        });

        let term = SourceMappedMatchBuilder {
            matchee,
            output_type_selector_field_reads,
            output_type_matchee_param_name,
            output_type,
            cases,
        }
        .into_term(original_term.span(), env);

        term.with_context(outer_context_c0)
            .check(original_term, env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Call> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_term = self.without_context;

        let (callee, _) = (&original_term.callee)
            .with_context(context)
            .octomi_to_misa(env)?;

        let args = (&original_term.args)
            .with_context(context)
            .octomi_to_misa(env)?;

        let term = SourceMappedCallBuilder { callee, args }.into_term(original_term.span(), env);

        term.with_context(context).check(original_term, env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Stub> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_term = self.without_context;

        let (type_, _) = (&original_term.type_)
            .with_context(context)
            .octomi_to_misa(env)?;

        let term = SourceMappedStubBuilder { type_ }.into_term(original_term.span(), env);

        term.with_context(context).check(original_term, env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Group> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_term = self.without_context;

        (&original_term.term)
            .with_context(context)
            .octomi_to_misa(env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &Rc<cst::AliasDefTerm>> {
    type Output = (SourceMappedTerm, NormalizedType);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let outer_context_c0 = self.context;
        let original_term = self.without_context;

        let (value, _) = (&original_term.value)
            .with_context(outer_context_c0)
            .octomi_to_misa(env)?;

        let alias_def = AliasDef {
            source: original_term.clone(),
            name: original_term.name.value(env),
            value: value.without_source_map,
            deb_context_len: outer_context_c0.deb_context.len(),
        };

        let next_context_c1 = outer_context_c0.extend_alias_context_single(&alias_def);

        (&original_term.next)
            .with_context(next_context_c1)
            .octomi_to_misa(env)
    }
}

impl OctomiToMisa for WithContextRefs<'_, &[cst::VconDef]> {
    type Output = SourceMappedVconDefs;

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_defs = self.without_context;
        let (nodes, maps) = original_defs
            .iter()
            .map(|def| {
                def.with_context(context)
                    .octomi_to_misa(env)
                    .map(|def| (def.without_source_map, def.source_map))
            })
            .collect::<Result<(Vec<_>, Vec<_>), _>>()?;

        let node = nodes.wrap_core(env);
        let map = VconDefsSourceMap { items: maps.into() };
        Ok(node.with_source_map(map))
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::VconDef> {
    type Output = SourceMappedVconDef;

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let outer_context_c0 = self.context;
        let original_def = self.without_context;

        let (params, param_deb_defs) = original_def
            .params
            .as_ref()
            .with_context(outer_context_c0)
            .octomi_to_misa(env)?;

        let selector_args_context_c1 = outer_context_c0.extend_deb_context(&param_deb_defs);
        let selector_args = original_def
            .selector_args
            .as_ref()
            .with_context(selector_args_context_c1)
            .octomi_to_misa(env)?;

        let variant_name = original_def.variant_name.value(env);

        Ok(SourceMappedVconDefBuilder {
            variant_name,
            params,
            selector_args,
        }
        .build(original_def.span()))
    }
}

trait AsParam {
    fn as_param(&self) -> &cst::Param;
}
impl AsParam for cst::Param {
    fn as_param(&self) -> &cst::Param {
        self
    }
}
impl AsParam for cst::ParamWithDecreasingInfo {
    fn as_param(&self) -> &cst::Param {
        &self.without_decreasing_info
    }
}

impl<L, R, P> OctomiToMisa
    for WithContextRefs<'_, Option<&cst::DelimitedCommaSeparatedNodes<L, P, R>>>
where
    P: AsParam,
{
    type Output = (SourceMappedParams, Vec<DebDef>);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let Some(t) = self.without_context else {
            return Ok((
                env.empty_param_sequence()
                    .with_source_map(ParamsSourceMap::empty()),
                vec![],
            ));
        };

        t.with_context(self.context).octomi_to_misa(env)
    }
}

impl<L, P, R> OctomiToMisa for WithContextRefs<'_, &cst::DelimitedCommaSeparatedNodes<L, P, R>>
where
    P: AsParam,
{
    type Output = (SourceMappedParams, Vec<DebDef>);

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let outer_context_c0 = self.context;
        let original_params = self.without_context;

        let param_count = original_params.nodes.len();
        let mut params = Vec::with_capacity(param_count);
        let mut source_maps = Vec::with_capacity(param_count);
        let mut deb_defs = Vec::with_capacity(param_count);

        for original_param in original_params.nodes.iter() {
            let original_param = original_param.as_param();
            let param_context_c1 = outer_context_c0.extend_deb_context(&deb_defs);
            let (param_type, _) = (&original_param.type_)
                .with_context(param_context_c1)
                .octomi_to_misa(env)?;
            let (normalized_param_type, _) = (&param_type)
                .with_context(param_context_c1)
                .try_into_normalized_type(&original_param.type_, env)?;

            let label = original_param.label_and_or_name.label(env);
            let name = original_param.label_and_or_name.name(env);

            deb_defs.push(DebDef {
                name: name.clone(),
                type_: normalized_param_type,
            });

            params.push(Param {
                label,
                name,
                type_: param_type.without_source_map,
            });

            source_maps.push(ParamSourceMap {
                span: original_param.span(),
                type_: param_type.source_map,
            });
        }

        let params = params.wrap_core(env).with_source_map(ParamsSourceMap {
            items: source_maps.into(),
        });

        Ok((params, deb_defs))
    }
}

impl<L, R> OctomiToMisa
    for WithContextRefs<'_, Option<&cst::DelimitedCommaSeparatedNodes<L, cst::Arg, R>>>
{
    type Output = SourceMappedArgs;

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let Some(t) = self.without_context else {
            return Ok(env
                .empty_arg_sequence()
                .with_source_map(ArgsSourceMap::empty()));
        };

        t.with_context(self.context).octomi_to_misa(env)
    }
}

impl<L, R> OctomiToMisa
    for WithContextRefs<'_, &cst::DelimitedCommaSeparatedNodes<L, cst::Arg, R>>
{
    type Output = SourceMappedArgs;

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let args = self.without_context;

        let (nodes, maps) = args
            .nodes
            .iter()
            .map(|arg| {
                arg.with_context(context)
                    .octomi_to_misa(env)
                    .map(|arg| (arg.without_source_map, arg.source_map))
            })
            .collect::<Result<(Vec<_>, Vec<_>), _>>()?;

        let node = nodes.wrap_core(env);
        let map = ArgsSourceMap { items: maps.into() };

        Ok(node.with_source_map(map))
    }
}

impl OctomiToMisa for WithContextRefs<'_, &cst::Arg> {
    type Output = SourceMappedArg;

    fn octomi_to_misa(&self, env: &mut Env) -> Result<Self::Output, TransformError> {
        let context = self.context;
        let original_arg = self.without_context;

        let asserted_label = original_arg.asserted_label(env);
        let (value, _) = original_arg.with_context(context).value(env)?;
        let arg = Arg {
            asserted_label,
            value: value.without_source_map,
        };

        let map = ArgSourceMap {
            span: original_arg.span(),
            value: value.source_map,
        };

        Ok(arg.with_source_map(map))
    }
}

#[derive(Clone)]
struct LabelOnlyArg<'a>(&'a cst::HardNameNode);
impl UpcastIntoTermOrLabelOnlyArg for LabelOnlyArg<'_> {
    fn upcast(self) -> CstTermOrLabelOnlyArg {
        CstTermOrLabelOnlyArg::LabelOnlyArg(self.0.clone())
    }
}
impl GetSemanticValue for LabelOnlyArg<'_> {
    type Output = SharedName;

    fn value(&self, env: &mut Env) -> Self::Output {
        self.0.value(env).raw
    }
}
impl GetSpan for LabelOnlyArg<'_> {
    fn span(&self) -> Span {
        self.0.span()
    }
}

impl cst::Arg {
    fn asserted_label(&self, env: &mut Env) -> HardName {
        match self {
            Self::Label(label) | Self::LabelValue(label, _, _) => label.value(env),

            Self::Value(_) => env.empty_hard_name(),
        }
    }
}

impl WithContextRefs<'_, &cst::Arg> {
    fn value(&self, env: &mut Env) -> Result<(SourceMappedTerm, NormalizedType), TransformError> {
        let context = self.context;
        let original_arg = self.without_context;

        match original_arg {
            cst::Arg::Value(value) | cst::Arg::LabelValue(_, _, value) => {
                value.with_context(context).octomi_to_misa(env)
            }

            cst::Arg::Label(label) => (&LabelOnlyArg(label))
                .with_context(context)
                .name_to_term(env),
        }
    }
}

impl<L, R> OctomiToMisaInfallible
    for Option<&cst::DelimitedCommaSeparatedNodes<L, cst::FieldRead, R>>
{
    type Output = SourceMappedFieldReads;

    fn octomi_to_misa(&self, env: &mut Env) -> Self::Output {
        let Some(field_reads) = self else {
            return env
                .empty_field_read_sequence()
                .with_source_map(SequenceSourceMap::empty());
        };

        field_reads.octomi_to_misa(env)
    }
}

impl OctomiToMisaInfallible for Option<&cst::MatchOutputTypeParamsClause> {
    type Output = (SourceMappedFieldReads, SoftName);

    fn octomi_to_misa(&self, env: &mut Env) -> Self::Output {
        let Some(clause) = self else {
            return (
                env.empty_field_read_sequence()
                    .with_source_map(SequenceSourceMap::empty()),
                env.empty_soft_name(),
            );
        };

        clause.octomi_to_misa(env)
    }
}

impl OctomiToMisaInfallible for cst::MatchOutputTypeParamsClause {
    type Output = (SourceMappedFieldReads, SoftName);

    fn octomi_to_misa(&self, env: &mut Env) -> Self::Output {
        let selector_field_reads = self.selector_field_reads.as_ref().octomi_to_misa(env);

        let matchee_param_name = if let Some(name) = &self.matchee_param_name {
            name.value(env)
        } else {
            env.empty_soft_name()
        };

        (selector_field_reads, matchee_param_name)
    }
}

impl<L, R> OctomiToMisaInfallible for cst::DelimitedCommaSeparatedNodes<L, cst::FieldRead, R> {
    type Output = SourceMappedFieldReads;

    fn octomi_to_misa(&self, env: &mut Env) -> Self::Output {
        let (nodes, maps) = self
            .nodes
            .iter()
            .map(|fr| {
                let mapped_fr = fr.octomi_to_misa(env);
                (mapped_fr.without_source_map, mapped_fr.source_map)
            })
            .collect::<(Vec<_>, Vec<_>)>();

        let node = nodes.wrap_core(env);

        let map = SequenceSourceMap { items: maps.into() };

        node.with_source_map(map)
    }
}

impl OctomiToMisaInfallible for cst::FieldRead {
    type Output = SourceMappedFieldRead;

    fn octomi_to_misa(&self, env: &mut Env) -> Self::Output {
        let node = self.value(env);
        let map = FieldReadSourceMap { span: self.span() };
        node.with_source_map(map)
    }
}

trait GetDecreasingIndex {
    fn decreasing_index(&self) -> Result<Option<usize>, TransformError>;
}
impl GetDecreasingIndex for Rc<cst::Func> {
    fn decreasing_index(&self) -> Result<Option<usize>, TransformError> {
        let Some(params) = &self.params else {
            return Ok(None);
        };

        let mut out = None;

        for (i, param) in params.nodes.iter().enumerate() {
            let is_decreasing = param.opt_dec_kw.is_some();
            if !is_decreasing {
                continue;
            }

            if out.is_some() {
                return Err(MultipleDecreasingParamsError { func: self.clone() }.into());
            }

            out = Some(i);
        }

        Ok(out)
    }
}

trait UpcastIntoTermOrLabelOnlyArg {
    fn upcast(self) -> CstTermOrLabelOnlyArg;
}
impl<T> UpcastIntoTermOrLabelOnlyArg for T
where
    T: UpcastIntoTerm<Out = cst::Term>,
{
    fn upcast(self) -> CstTermOrLabelOnlyArg {
        CstTermOrLabelOnlyArg::Term(UpcastIntoTerm::upcast(self))
    }
}

impl WithContextRefs<'_, SourceMappedTerm> {
    fn check<T>(
        self,
        original: &T,
        env: &mut Env,
    ) -> Result<(SourceMappedTerm, NormalizedType), TransformError>
    where
        T: Clone + UpcastIntoTermOrLabelOnlyArg,
    {
        let context = self.context;
        let mapped_term = self.without_context;

        let type_result = (&mapped_term.without_source_map)
            .with_path(TermPathRef::EMPTY)
            .with_context(context.deb_context)
            .type_(env);

        let type_ = match type_result {
            Ok(t) => t,

            Err(type_error) => {
                return Err(SourceMappedTypeError {
                    original_term: original
                        .clone()
                        .upcast()
                        .with_context(context.into_owned_contexts()),
                    transformed_term: mapped_term,
                    type_error,
                }
                .into());
            }
        };

        Ok((mapped_term, type_))
    }

    fn require_inductive_type(&self) -> RequireInductiveType<&Self> {
        RequireInductiveType(self)
    }
}

impl WithContextRefs<'_, &SourceMappedTerm> {
    fn try_into_normalized_type<T>(
        self,
        original: &T,
        env: &mut Env,
    ) -> Result<(NormalizedType, SharedUniverse), TransformError>
    where
        T: Clone + UpcastIntoTermOrLabelOnlyArg,
    {
        let context = self.context;
        let mapped_term = self.without_context;

        let type_result = (&mapped_term.without_source_map)
            .with_path(TermPathRef::EMPTY)
            .with_context(context.deb_context)
            .try_into_normalized_type(env);

        let type_ = match type_result {
            Ok(t) => t,

            Err(type_error) => {
                return Err(SourceMappedTypeError {
                    original_term: original
                        .clone()
                        .upcast()
                        .with_context(context.into_owned_contexts()),
                    transformed_term: mapped_term.clone(),
                    type_error,
                }
                .into());
            }
        };

        Ok(type_)
    }
}

impl RequireInductiveType<&WithContextRefs<'_, SourceMappedTerm>> {
    fn type_<T>(
        self,
        original: &T,
        env: &mut Env,
    ) -> Result<NormalizedInductiveType, TransformError>
    where
        T: Clone + UpcastIntoTermOrLabelOnlyArg,
    {
        let context = self.0.context;
        let mapped_term = &self.0.without_context;

        let type_result = (&mapped_term.without_source_map)
            .with_path(TermPathRef::EMPTY)
            .with_context(context.deb_context)
            .require_inductive_type()
            .type_(env);

        let type_ = match type_result {
            Ok(t) => t,

            Err(type_error) => {
                return Err(SourceMappedTypeError {
                    original_term: original
                        .clone()
                        .upcast()
                        .with_context(context.into_owned_contexts()),
                    transformed_term: mapped_term.clone(),
                    type_error,
                }
                .into());
            }
        };

        Ok(type_)
    }
}

trait NameToTerm {
    fn name_to_term(
        &self,
        env: &mut Env,
    ) -> Result<(SourceMappedTerm, NormalizedType), TransformError>;
}

impl<Name> NameToTerm for WithContextRefs<'_, &Name>
where
    Name: GetSemanticValue<Output = SharedName> + GetSpan + Clone + UpcastIntoTermOrLabelOnlyArg,
{
    fn name_to_term(
        &self,
        env: &mut Env,
    ) -> Result<(SourceMappedTerm, NormalizedType), TransformError> {
        let context = self.context;
        let name_node = self.without_context;

        let name = SoftName {
            raw: name_node.value(env),
        };
        let deb = context.deb_context.get_deb(&name);
        let let_entry = context.alias_context.get(&name);

        let get_deb_term = |deb: Deb, env: &mut Env| deb.wrap_core(env).upcast();

        let get_let_value = |def: &AliasDef, env: &mut Env| {
            def.value
                .upshift_debs(context.deb_context.len() - def.deb_context_len, env)
        };

        let term: Term = match (deb, let_entry) {
            (Some(associated_deb), None) => get_deb_term(associated_deb, env),

            (None, Some(let_entry)) => get_let_value(let_entry, env),

            (Some(associated_deb), Some(let_entry)) => {
                let length_of_context_ending_with_associated_deb =
                    context.deb_context.len() - associated_deb.index_from_right;

                if let_entry.deb_context_len >= length_of_context_ending_with_associated_deb {
                    get_let_value(let_entry, env)
                } else {
                    get_deb_term(associated_deb, env)
                }
            }

            (None, None) => {
                return Err(NameNotFoundError {
                    name: name.with_context(context.into_owned_contexts()),
                    name_span: name_node.span(),
                }
                .into());
            }
        };

        let map = TermSourceMap::Alias(name_node.span());

        term.with_source_map(map)
            .with_context(context)
            .check(name_node, env)
    }
}

impl<'a> ContextRefs<'a> {
    pub fn extend_deb_context(&'a self, extension: &'a [DebDef]) -> Self {
        Self {
            deb_context: self.deb_context.extend(extension),
            alias_context: self.alias_context,
        }
    }

    pub fn extend_deb_context_single(&'a self, deb_def: &'a DebDef) -> Self {
        Self {
            deb_context: self.deb_context.extend_single(deb_def),
            alias_context: self.alias_context,
        }
    }

    pub fn extend_alias_context(&'a self, extension: &'a [AliasDef]) -> Self {
        Self {
            deb_context: self.deb_context,
            alias_context: self.alias_context.extend(extension),
        }
    }

    pub fn extend_alias_context_single(&'a self, extension: &'a AliasDef) -> Self {
        Self {
            deb_context: self.deb_context,
            alias_context: self.alias_context.extend_single(extension),
        }
    }

    pub fn into_owned_contexts(self) -> Contexts {
        Contexts {
            deb_context: self.deb_context.into_owned_context(),
            alias_context: self.alias_context.into_owned_context(),
        }
    }
}

impl<'a> AliasContextRef<'a> {
    pub fn extend(&'a self, extension: &'a [AliasDef]) -> Self {
        Self::Extend(self, extension)
    }

    pub fn extend_single(&'a self, extension: &'a AliasDef) -> Self {
        self.extend(std::slice::from_ref(extension))
    }

    pub fn get(self, needle: &SoftName) -> Option<&'a AliasDef> {
        match self {
            Self::Empty => None,

            Self::Extend(left, right) => {
                if let Some(entry) = right
                    .iter()
                    .rev()
                    .find(|candidate| candidate.name == *needle)
                {
                    return Some(entry);
                }

                left.get(needle)
            }
        }
    }

    pub fn into_owned_context(self) -> AliasContext {
        match self {
            Self::Empty => AliasContext { defs: vec![] },
            Self::Extend(left, right) => {
                let mut out = left.into_owned_context();
                out.defs.extend(right.iter().cloned());
                out
            }
        }
    }
}

impl Contexts {
    pub fn as_context_refs(&self) -> ContextRefs {
        ContextRefs {
            deb_context: self.deb_context.as_context_ref(),
            alias_context: self.alias_context.as_context_ref(),
        }
    }
}
impl AliasContext {
    pub fn as_context_ref(&self) -> AliasContextRef {
        AliasContextRef::Empty.extend(&self.defs)
    }
}
