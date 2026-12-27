use crate::internal_prelude::*;

pub use error::*;

mod error;
mod formatting;

#[derive(Clone)]
pub struct WellTyped<T> {
    inner: T,
}

impl<T> WellTyped<T> {
    pub const fn unchecked_new(inner: T) -> Self {
        Self { inner }
    }

    pub const fn inner(&self) -> &T {
        &self.inner
    }

    pub fn into_inner(self) -> T {
        self.inner
    }
}

#[derive(Clone)]
pub struct NormalizedType {
    normalized_inner: NormalizedTerm,
}

impl NormalizedType {
    pub const fn unchecked_new(normalized_inner: NormalizedTerm) -> Self {
        Self { normalized_inner }
    }

    pub const fn normalized_inner(&self) -> &NormalizedTerm {
        &self.normalized_inner
    }

    pub fn into_normalized_inner(self) -> NormalizedTerm {
        self.normalized_inner
    }
}

impl SharedUniverse {
    pub fn into_normalized_type(self) -> NormalizedType {
        NormalizedType::unchecked_new(self.into_normalized().upcast())
    }
}

impl UpshiftDebs for NormalizedType {
    type Out = Self;

    fn upshift_debs_with_cutoff(&self, amount: usize, cutoff: usize, env: &mut Env) -> Self {
        Self {
            normalized_inner: self
                .normalized_inner
                .upshift_debs_with_cutoff(amount, cutoff, env),
        }
    }
}

impl TryDownshiftDebs for NormalizedType {
    type Out = Self;

    fn try_downshift_debs_with_cutoff(
        &self,
        amount: usize,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self, DebTooSmallToDownshiftError> {
        Ok(Self {
            normalized_inner: self
                .normalized_inner
                .try_downshift_debs_with_cutoff(amount, cutoff, env)?,
        })
    }
}

pub type TypeResult = Result<NormalizedType, TypeError>;

#[derive(Clone)]
pub struct Judgment<Type = NormalizedType> {
    pub context: DebContext,
    pub term: Term,
    pub term_path: TermPath,
    pub type_: Type,
}

pub trait GetType {
    fn type_(self, env: &mut Env) -> TypeResult;
}

impl GetType for WithDebContextRef<'_, PavedTermRef<'_>> {
    fn type_(self, env: &mut Env) -> TypeResult {
        let digest = {
            let term = self.without_context.without_path;

            (
                RightmostNTypesOf {
                    context: self.context,
                    n: term.deb_set().reach(),
                },
                term,
            )
                .compute_digest(env)
        };

        if let Some(existing_type) = env.type_cache.get(&digest) {
            return Ok(existing_type.clone());
        }

        let result = self.compute_type(env);
        if let Ok(type_) = result.as_ref() {
            env.type_cache.insert(digest, type_.clone());
        }

        result
    }
}

pub(crate) struct RightmostNTypesOf<'a> {
    pub context: DebContextRef<'a>,
    pub n: usize,
}

pub trait ComputeType {
    fn compute_type(self, env: &mut Env) -> TypeResult;
}

impl ComputeType for WithDebContextRef<'_, PavedTermRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let path = self.without_context.path;
        let context = self.context;
        match self.without_context.without_path {
            Term::Deb(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Universe(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Ind(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Vcon(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Forall(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Func(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Match(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Call(t) => t.with_path(path).with_context(context).compute_type(env),
            Term::Stub(t) => t.with_path(path).with_context(context).compute_type(env),
        }
    }
}

impl ComputeType for WithDebContextRef<'_, PavedDebRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let context = self.context;
        let term = self.without_context.without_path;

        let Some(entry) = context.get_shifted(***term, env) else {
            return Err(BadDebError {
                bad_deb: self.to_owned_cnode(),
            }
            .into());
        };

        Ok(entry.type_.clone())
    }
}

impl ComputeType for WithDebContextRef<'_, PavedUniverseRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        Ok(self.without_context.without_path.type_(env))
    }
}

impl Universe {
    pub fn type_(self, env: &mut Env) -> NormalizedType {
        Universe {
            level: self.level + 1,
            erasable: true,
        }
        .wrap_core(env)
        .into_normalized_type()
    }
}

impl ComputeType for WithDebContextRef<'_, PavedIndRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let outer_context_c0 = self.context;
        let term = self.without_context;

        term.tags().with_context(outer_context_c0).types(env)?;

        let (selector_param_deb_defs, selector_param_type_types) = term
            .selector_params()
            .with_context(outer_context_c0)
            .get_deb_defs_and_param_type_types(env)?;

        UniverseConsistencyChecker {
            ind: &self,
            params: &term.selector_params().with_context(outer_context_c0),
            param_deb_defs: &selector_param_deb_defs,
            param_type_types: &selector_param_type_types,
        }
        .check()?;

        let partially_checked_self = IndWithWellTypedSelectorParams {
            ind: &self,
            selector_param_deb_defs: &selector_param_deb_defs,
        };
        for def in term.vcon_defs() {
            partially_checked_self.check_vcon_def(def, env)?;
        }

        let type_ = partially_checked_self.get_only_possible_type(env);

        Ok(type_)
    }
}

struct UniverseConsistencyChecker<'a> {
    ind: &'a WithDebContextRef<'a, PavedIndRef<'a>>,
    params: &'a WithDebContextRef<'a, PavedParamsRef<'a>>,
    param_deb_defs: &'a [DebDef],
    param_type_types: &'a [SharedUniverse],
}

impl UniverseConsistencyChecker<'_> {
    fn check(&self) -> Result<(), TypeError> {
        let UniverseConsistencyChecker {
            ind,
            params,
            param_deb_defs,
            param_type_types,
        } = self;

        assert_eq!(
            params.without_context.len(),
            param_deb_defs.len(),
            "params.len() is {}, but param_deb_defs.len() is {}. The lengths must match.",
            params.without_context.len(),
            param_deb_defs.len(),
        );

        assert_eq!(
            params.without_context.len(),
            param_type_types.len(),
            "params.len() is {}, but param_type_types.len() is {}. The lengths must match.",
            params.without_context.len(),
            param_type_types.len(),
        );

        let max_allowed_level = ind.without_context.without_path.universe.level;

        for (i, (param, param_type_type)) in params
            .without_context
            .into_iter()
            .zip(param_type_types.iter())
            .enumerate()
        {
            if param_type_type.level > max_allowed_level {
                let param_context = params.context.extend(&param_deb_defs[..i]);

                return Err(InconsistentUniverseError {
                    param: param.with_context(param_context).to_owned_cnode(),
                    param_type_type: param_type_type.clone(),
                    ind: ind.to_owned_cnode(),
                }
                .into());
            }
        }

        Ok(())
    }
}

struct IndWithWellTypedSelectorParams<'a> {
    ind: &'a WithDebContextRef<'a, PavedIndRef<'a>>,
    selector_param_deb_defs: &'a [DebDef],
}

impl IndWithWellTypedSelectorParams<'_> {
    fn check_vcon_def(&self, vcon_def: PavedVconDefRef, env: &mut Env) -> Result<(), TypeError> {
        let context_c0 = self.ind.context;
        let ind = self.ind.without_context;

        let ind_recursor_deb_def = self.get_ind_recursor_deb_def(env);
        let vcon_def_context_c1 = self.ind.context.extend_single(&ind_recursor_deb_def);

        let vcon_def_params = vcon_def.params().with_context(vcon_def_context_c1);
        let (vcon_def_param_deb_defs_c1, vcon_def_param_type_types_c1) =
            vcon_def_params.get_deb_defs_and_param_type_types(env)?;

        UniverseConsistencyChecker {
            ind: self.ind,
            params: &vcon_def_params,
            param_deb_defs: &vcon_def_param_deb_defs_c1,
            param_type_types: &vcon_def_param_type_types_c1,
        }
        .check()?;

        let vcon_def_selector_args_context_c2 =
            vcon_def_context_c1.extend(&vcon_def_param_deb_defs_c1);

        let vcon_def_selector_arg_value_types_c2 = vcon_def
            .selector_args()
            .with_context(vcon_def_selector_args_context_c2)
            .types(env)?;

        let selector_param_types_c2: Vec<NormalizedType> = self
            .selector_param_deb_defs
            .iter()
            .enumerate()
            .map(|(i, deb_def)| {
                deb_def
                    .type_
                    .upshift_debs_with_cutoff(1 + vcon_def.params().len(), i, env)
            })
            .collect();

        ArgTypesComparer {
            params: &(&ind.without_path.selector_params).with_context(context_c0),
            non_substituted_param_types: selector_param_types_c2,
            args: &vcon_def
                .selector_args()
                .with_context(vcon_def_selector_args_context_c2),
            arg_value_types: &vcon_def_selector_arg_value_types_c2,
        }
        .check(env)?;

        let normalized_selector_args = vcon_def.without_path.selector_args.normalize_unchecked(env);

        PositivityChecker {
            vcon_def: &vcon_def.with_context(vcon_def_context_c1),
            vcon_def_param_deb_defs: &vcon_def_param_deb_defs_c1,
            vcon_def_normalized_selector_args: &normalized_selector_args,
        }
        .check()?;

        Ok(())
    }

    fn get_ind_recursor_deb_def(&self, env: &mut Env) -> DebDef {
        self.as_incomplete().get_ind_recursor_deb_def(env)
    }

    fn get_only_possible_type(&self, env: &mut Env) -> NormalizedType {
        self.as_incomplete().get_only_possible_type(env)
    }
}

impl<'a> IndWithWellTypedSelectorParams<'a> {
    fn as_incomplete(&self) -> IncompleteIndWithWellTypedSelectorParams<'a> {
        let ind = self.ind.without_context.without_path;
        IncompleteIndWithWellTypedSelectorParams {
            selector_params: &ind.selector_params,
            selector_param_deb_defs: &self.selector_param_deb_defs,
            universe: &ind.universe,
            recursor_name: &ind.recursor_name,
        }
    }
}

pub struct IncompleteIndWithWellTypedSelectorParams<'a> {
    pub selector_params: &'a [Param],
    pub selector_param_deb_defs: &'a [DebDef],
    pub universe: &'a SharedUniverse,
    pub recursor_name: &'a SoftName,
}

impl IncompleteIndWithWellTypedSelectorParams<'_> {
    pub fn get_ind_recursor_deb_def(&self, env: &mut Env) -> DebDef {
        DebDef {
            name: self.recursor_name.clone(),
            type_: self.get_only_possible_type(env),
        }
    }

    pub fn get_only_possible_type(&self, env: &mut Env) -> NormalizedType {
        NormalizedType {
            normalized_inner: ForallCore {
                params: self
                    .selector_params
                    .iter()
                    .zip(self.selector_param_deb_defs.iter())
                    .map(|(param, deb_def)| Param {
                        label: param.label.clone(),
                        name: param.name.clone(),
                        type_: deb_def.type_.normalized_inner().inner().clone(),
                    })
                    .collect::<Vec<_>>()
                    .wrap_core(env),
                output_type: self.universe.clone().upcast(),
            }
            .simplify_if_niladic(env)
            .normalize_unchecked(env),
        }
    }
}

struct PositivityChecker<'a> {
    vcon_def: &'a WithDebContextRef<'a, PavedVconDefRef<'a>>,
    vcon_def_param_deb_defs: &'a [DebDef],
    vcon_def_normalized_selector_args: &'a Normalized<SharedArgs>,
}

impl PositivityChecker<'_> {
    fn check(&self) -> Result<(), TypeError> {
        self.check_params()?;
        self.check_selector_args()?;
        Ok(())
    }

    fn check_params(&self) -> Result<(), TypeError> {
        let &PositivityChecker {
            vcon_def,
            vcon_def_param_deb_defs: vcon_def_param_extension,
            ..
        } = self;

        for (param_index, (original_param, param_deb_def)) in vcon_def
            .without_context
            .params()
            .into_iter()
            .zip(vcon_def_param_extension.iter())
            .enumerate()
        {
            let ind_recursor = Deb::new(param_index);
            let illegal_occurrences = param_deb_def
                .type_
                .normalized_inner()
                .inner()
                .with_path(TermPathRef::EMPTY)
                .find_non_strictly_positive_occurrences_of(ind_recursor);
            if !illegal_occurrences.is_empty() {
                let param_context = vcon_def
                    .context
                    .extend(&vcon_def_param_extension[..param_index]);
                return Err(NonStrictlyPositiveIndRecursorInVconDefParamError {
                    original_param: original_param.with_context(param_context).to_owned_cnode(),
                    normalized_param_type: param_deb_def
                        .type_
                        .clone()
                        .with_context(param_context.into_owned_context()),
                    illegal_recursor_occurrences_relative_to_normalized_param_type:
                        illegal_occurrences,
                }
                .into());
            }
        }

        Ok(())
    }

    fn check_selector_args(&self) -> Result<(), TypeError> {
        let &PositivityChecker {
            vcon_def,
            vcon_def_param_deb_defs,
            vcon_def_normalized_selector_args: normalized_args,
        } = self;

        for (original_arg, normalized_arg) in vcon_def
            .without_context
            .selector_args()
            .into_iter()
            .zip(normalized_args.as_ref())
        {
            let ind_recursor = Deb::new(vcon_def.without_context.without_path.params.len());
            let illegal_occurrences = normalized_arg
                .value()
                .into_inner()
                .with_path(TermPathRef::EMPTY)
                .find_occurrences_of(ind_recursor);
            if !illegal_occurrences.is_empty() {
                let vcon_def_selector_args_context =
                    vcon_def.context.extend(vcon_def_param_deb_defs);

                return Err(IndRecursorInVconDefSelectorArgError {
                    original_arg: original_arg
                        .with_context(vcon_def_selector_args_context)
                        .to_owned_cnode(),
                    normalized_arg_value: normalized_arg
                        .value()
                        .cloned()
                        .with_context(vcon_def_selector_args_context.into_owned_context()),
                    illegal_recursor_occurrences_relative_to_normalized_param_type:
                        illegal_occurrences,
                }
                .into());
            }
        }

        Ok(())
    }
}

impl ComputeType for WithDebContextRef<'_, PavedVconRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let context = self.context;
        let paved_vcon = self.without_context;
        let vcon = &paved_vcon.without_path;

        let (_, upcast_normalized_type_family) = paved_vcon
            .type_family()
            .with_context(context)
            .typecheck_and_normalize(env)?;

        let Some(wrapped_normalized_type_family) = upcast_normalized_type_family.as_ref().as_ind()
        else {
            return Err(VconTypeFamilyWasNotIndError {
                vcon: self.to_owned_cnode(),
                normalized_type_family: upcast_normalized_type_family
                    .with_context(context.into_owned_context()),
            }
            .into());
        };
        let normalized_type_family = &wrapped_normalized_type_family.inner();

        if vcon.variant_index >= normalized_type_family.vcon_defs.len() {
            return Err(BadVariantIndexError {
                vcon: self.to_owned_cnode(),
                normalized_type_family: wrapped_normalized_type_family
                    .cloned()
                    .with_context(context.into_owned_context()),
            }
            .into());
        }

        let vcon_def = &normalized_type_family.vcon_defs[vcon.variant_index];

        if vcon.asserted_variant_name != vcon_def.variant_name {
            return Err(WrongVconVariantNameError {
                vcon: self.to_owned_cnode(),
                normalized_type_family: wrapped_normalized_type_family
                    .cloned()
                    .with_context(context.into_owned_context()),
            }
            .into());
        }

        let ind_recursor_in_selector_arg_context =
            Deb::new(vcon_def.params.len()).wrap_core(env).upcast();

        Ok(NormalizedType::unchecked_new(
            ForallCore {
                params: vcon_def.params.clone(),
                output_type: CallCore {
                    callee: ind_recursor_in_selector_arg_context,
                    args: vcon_def.selector_args.clone(),
                }
                .simplify_if_niladic(env),
            }
            .simplify_if_niladic(env)
            .substitute_debs(
                SingletonTermSequence(upcast_normalized_type_family.inner()),
                env,
            )
            .normalize_unchecked(env),
        ))
    }
}

#[derive(Clone, Copy)]
struct SingletonTermSequence<'a>(&'a Term);

impl TermSequence for SingletonTermSequence<'_> {
    fn len(self) -> usize {
        1
    }

    fn get_or_panic(self, index: usize, _: &mut Env) -> Term {
        assert_eq!(index, 0);
        self.0.clone()
    }
}

impl ComputeType for WithDebContextRef<'_, PavedForallRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let outer_context_c0 = self.context;
        let paved_forall = self.without_context;

        let (param_deb_defs, param_type_types) = paved_forall
            .params()
            .with_context(outer_context_c0)
            .get_deb_defs_and_param_type_types(env)?;

        let output_type_context_c1 = outer_context_c0.extend(&param_deb_defs);
        let (_, output_type_type) = paved_forall
            .output_type()
            .with_context(output_type_context_c1)
            .try_into_normalized_type(env)?;

        let max_universe_level = param_type_types
            .iter()
            .chain(iter::once(&output_type_type))
            .map(|u| u.level)
            .max()
            .unwrap();

        Ok(Universe {
            level: max_universe_level,
            erasable: output_type_type.erasable,
        }
        .wrap_core(env)
        .into_normalized_type())
    }
}

impl ComputeType for WithDebContextRef<'_, PavedFuncRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let outer_context_c0 = self.context;
        let paved_func = self.without_context;
        let func = &paved_func.without_path;

        if let Some(decreasing_index) = func.decreasing_index {
            if decreasing_index >= func.params.len() {
                return Err(BadDecreasingIndexError {
                    func: self.to_owned_cnode(),
                }
                .into());
            }
        }

        let (param_deb_defs, _) = paved_func
            .params()
            .with_context(outer_context_c0)
            .get_deb_defs_and_param_type_types(env)?;

        let output_type_context_c1 = outer_context_c0.extend(&param_deb_defs);
        let (normalized_output_type_c1, _) = paved_func
            .output_type()
            .with_context(output_type_context_c1)
            .try_into_normalized_type(env)?;

        let func_type_c0 = FuncWithWellTypedParamsAndOutputType {
            params: &paved_func.params().with_context(outer_context_c0),
            param_deb_defs: &param_deb_defs,
            output_type: &normalized_output_type_c1,
        }
        .get_only_possible_type(env);
        let func_recursor_def = DebDef {
            name: func.recursor_name.clone(),
            type_: func_type_c0.clone().upshift_debs(func.params.len(), env),
        };
        let output_context_c2 = output_type_context_c1.extend_single(&func_recursor_def);

        let contextualized_output = paved_func.output().with_context(output_context_c2);
        let (actual_output_type, normalized_output) =
            contextualized_output.typecheck_and_normalize(env)?;

        TypeComparer {
            term: &contextualized_output,
            actual_type: &actual_output_type,
            expected_type: &normalized_output_type_c1.upshift_debs(1, env),
        }
        .check()?;

        let recursion_checker = FuncRecursionChecker {
            decreasing_index: func.decreasing_index,
            arity: func.params.len(),
            output: normalized_output.as_ref(),
        };
        let illegal_func_recursor_occurences =
            recursion_checker.illegal_occurrences_of_current_func_recursor();
        if !illegal_func_recursor_occurences.is_empty() {
            return Err(IllegalFuncRecursorOccurrenceError {
                func: self.to_owned_cnode(),
                normalized_output: normalized_output
                    .with_context(output_context_c2.into_owned_context()),
                illegal_func_recursor_occurences_relative_to_normalized_output:
                    illegal_func_recursor_occurences,
            }
            .into());
        }

        Ok(func_type_c0)
    }
}

pub struct FuncWithWellTypedParamsAndOutputType<'a> {
    pub params: &'a WithDebContextRef<'a, PavedParamsRef<'a>>,
    pub param_deb_defs: &'a [DebDef],
    pub output_type: &'a NormalizedType,
}

impl FuncWithWellTypedParamsAndOutputType<'_> {
    pub fn get_only_possible_type(&self, env: &mut Env) -> NormalizedType {
        let params = NormalizedParamsBuilder(
            self.params
                .without_context
                .without_path
                .iter()
                .zip(self.param_deb_defs)
                .map(|(param, param_deb_def)| {
                    NormalizedParamBuilder {
                        label: param.label.clone(),
                        name: param.name.clone(),
                        type_: param_deb_def.type_.normalized_inner().clone(),
                    }
                    .build()
                }),
        )
        .build(env);

        NormalizedType::unchecked_new(
            NormalizedForallBuilder {
                params,
                output_type: self.output_type.normalized_inner().clone(),
            }
            .build(env)
            .upcast(),
        )
    }
}

impl ComputeType for WithDebContextRef<'_, PavedMatchRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let outer_context_c0 = self.context;
        let paved_match = self.without_context;
        let match_ = &paved_match.without_path;

        let matchee_type = paved_match
            .matchee()
            .with_context(outer_context_c0)
            .require_inductive_type()
            .type_(env)?;

        let asserted_variant_names: Vec<HardName> = match_
            .cases
            .iter()
            .map(|case| case.asserted_variant_name.clone())
            .collect();

        let partially_checked_self = MatchWithWellTypedMatchee {
            context: &outer_context_c0,
            matchee: &paved_match.matchee(),
            matchee_type: &matchee_type,
            output_type_selector_field_reads: &paved_match.output_type_selector_field_reads(),
            output_type_matchee_param_name: &match_.output_type_matchee_param_name,
            asserted_variant_names: &asserted_variant_names,
        };

        let partially_checked_self =
            partially_checked_self.check_case_variant_names_and_output_type_field_read_labels()?;

        let output_type_context_extension =
            partially_checked_self.get_output_type_context_extension(env);
        let output_type_context_c1 = outer_context_c0.extend(&output_type_context_extension);

        let (output_type_c1, output_type_type) = paved_match
            .output_type()
            .with_context(output_type_context_c1)
            .try_into_normalized_type(env)?;

        let partially_checked_self = MatchWithWellTypedOutputType {
            base: partially_checked_self,
            output_type: &output_type_c1,
            output_type_type: &output_type_type,
        };

        partially_checked_self.check_erasability_consistency(env)?;

        for (case_index, case) in paved_match.cases().into_iter().enumerate() {
            partially_checked_self.check_case(
                case_index,
                case.field_reads(),
                case.output(),
                env,
            )?;
        }

        Ok(partially_checked_self.get_only_possible_type(env))
    }
}

pub struct MatchWithWellTypedMatchee<'a> {
    pub context: &'a DebContextRef<'a>,
    pub matchee: &'a PavedTermRef<'a>,
    pub matchee_type: &'a NormalizedInductiveType,
    pub output_type_selector_field_reads: &'a PavedFieldReadsRef<'a>,
    pub output_type_matchee_param_name: &'a SoftName,
    pub asserted_variant_names: &'a [HardName],
}

pub struct MatchWithCorrectCaseVariantNamesAndOutputTypeSelectorFieldReadLabels<'a> {
    pub base: MatchWithWellTypedMatchee<'a>,
}

impl<'a> MatchWithWellTypedMatchee<'a> {
    pub fn check_case_variant_names_and_output_type_field_read_labels(
        self,
    ) -> Result<
        MatchWithCorrectCaseVariantNamesAndOutputTypeSelectorFieldReadLabels<'a>,
        WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError,
    > {
        self.check_case_variant_names()?;
        self.check_output_type_field_read_labels()?;

        Ok(MatchWithCorrectCaseVariantNamesAndOutputTypeSelectorFieldReadLabels { base: self })
    }

    fn check_case_variant_names(&self) -> Result<(), WrongMatchCaseVariantNamesError> {
        let &MatchWithWellTypedMatchee {
            context: outer_context_c0,
            matchee,
            matchee_type,
            asserted_variant_names,
            ..
        } = self;

        let correct_variant_names = matchee_type
            .ind
            .inner()
            .vcon_defs
            .iter()
            .map(|vcon_def| &vcon_def.variant_name);

        let are_asserted_variant_names_correct = {
            asserted_variant_names
                .iter()
                .eq(correct_variant_names.clone())
        };
        if !are_asserted_variant_names_correct {
            return Err(WrongMatchCaseVariantNamesError {
                matchee_judgment: (*matchee)
                    .with_context(*outer_context_c0)
                    .get_judgment_assuming_inductive_type_is(matchee_type.clone()),
                asserted_variant_names: asserted_variant_names.iter().cloned().collect(),
                correct_variant_names: correct_variant_names.cloned().collect(),
            }
            .into());
        }

        Ok(())
    }

    fn check_output_type_field_read_labels(
        &self,
    ) -> Result<(), WrongMatchOutputTypeSelectorFieldReadLabelsError> {
        let &MatchWithWellTypedMatchee {
            context: outer_context_c0,
            matchee,
            matchee_type,
            output_type_selector_field_reads,
            ..
        } = self;

        let asserted_labels = output_type_selector_field_reads
            .without_path
            .iter()
            .map(|read| &read.asserted_label);

        let matchee_type_ind = matchee_type.ind.as_ref();

        let correct_labels = matchee_type_ind
            .inner()
            .selector_params
            .iter()
            .map(|param| &param.label);

        if asserted_labels.ne(correct_labels.clone()) {
            return Err(WrongMatchOutputTypeSelectorFieldReadLabelsError {
                matchee_judgment: (*matchee)
                    .with_context(*outer_context_c0)
                    .get_judgment_assuming_inductive_type_is(matchee_type.clone()),
                field_reads: output_type_selector_field_reads.to_owned_paved(),
                correct_labels: correct_labels.cloned().collect(),
            }
            .into());
        }

        Ok(())
    }
}

impl<'a> MatchWithCorrectCaseVariantNamesAndOutputTypeSelectorFieldReadLabels<'a> {
    pub fn get_output_type_context_extension(&self, env: &mut Env) -> Vec<DebDef> {
        let &MatchWithWellTypedMatchee {
            matchee_type,
            output_type_selector_field_reads,
            output_type_matchee_param_name,
            ..
        } = &self.base;

        let matchee_type_ind = matchee_type.ind.as_ref();

        let selector_count = matchee_type_ind.selector_params().len();

        let selector_param_deb_defs = matchee_type_ind
            .selector_params()
            .into_iter()
            .zip(output_type_selector_field_reads.without_path.iter())
            .map(|(param, field_read)| DebDef {
                name: field_read.name.clone(),
                type_: NormalizedType::unchecked_new(param.type_().cloned()),
            });

        let matchee_param_deb_def = DebDef {
            name: output_type_matchee_param_name.clone(),
            type_: NormalizedType::unchecked_new(
                NormalizedIndCallBuilder {
                    callee: matchee_type_ind.cloned().upshift_debs(selector_count, env),
                    args: NormalizedArgsBuilder(
                        (0..selector_count)
                            .rev()
                            .map(Deb::new)
                            .zip(
                                matchee_type_ind
                                    .inner()
                                    .selector_params
                                    .iter()
                                    .map(|param| &param.label),
                            )
                            .map(|(deb, label)| {
                                NormalizedArgBuilder {
                                    asserted_label: label.clone(),
                                    value: deb.wrap_core(env).into_normalized().upcast(),
                                }
                                .build()
                            }),
                    )
                    .build_core()
                    .wrap_core(env),
                }
                .simplify_if_niladic(env),
            ),
        };

        selector_param_deb_defs
            .chain(iter::once(matchee_param_deb_def))
            .collect()
    }

    pub fn get_case_output_context_extension(
        &self,
        case_index: usize,
        case_field_reads: PavedFieldReadsRef<'_>,
        env: &mut Env,
    ) -> Result<Vec<DebDef>, WrongMatchCaseFieldReadLabelsError> {
        self.assert_case_index_is_valid(case_index);

        self.check_case_field_read_labels(case_index, case_field_reads)?;

        let &MatchWithWellTypedMatchee { matchee_type, .. } = &self.base;

        let matchee_type_ind = matchee_type.ind.as_ref();

        let vcon_def = &matchee_type_ind.inner().vcon_defs[case_index];

        let substituted_params = vcon_def
            .params
            .substitute_debs(
                SingletonTermSequence(&matchee_type_ind.into_inner().clone().upcast()),
                env,
            )
            .normalize_unchecked(env);

        Ok(substituted_params
            .as_ref()
            .into_iter()
            .zip(case_field_reads.without_path.iter())
            .map(|(substituted_param, field_read)| DebDef {
                name: field_read.name.clone(),
                type_: NormalizedType::unchecked_new(substituted_param.type_().cloned()),
            })
            .collect())
    }

    fn assert_case_index_is_valid(&self, case_index: usize) {
        assert!(
            case_index < self.base.asserted_variant_names.len(),
            "case_index was {} but asserted_variant_names.len() was {}",
            case_index,
            self.base.asserted_variant_names.len()
        );
    }

    fn check_case_field_read_labels(
        &self,
        case_index: usize,
        case_field_reads: PavedFieldReadsRef<'_>,
    ) -> Result<(), WrongMatchCaseFieldReadLabelsError> {
        self.assert_case_index_is_valid(case_index);

        let &MatchWithWellTypedMatchee {
            context: outer_context_c0,
            matchee,
            matchee_type,
            ..
        } = &self.base;

        let matchee_type_ind = matchee_type.ind.as_ref();

        let vcon_def = &matchee_type_ind.inner().vcon_defs[case_index];

        let correct_labels = vcon_def.params.iter().map(|param| &param.label);

        let are_asserted_field_read_labels_correct = {
            let asserted_labels = case_field_reads
                .without_path
                .iter()
                .map(|read| &read.asserted_label);

            asserted_labels.eq(correct_labels.clone())
        };
        if !are_asserted_field_read_labels_correct {
            return Err(WrongMatchCaseFieldReadLabelsError {
                matchee_judgment: (*matchee)
                    .with_context(*outer_context_c0)
                    .get_judgment_assuming_inductive_type_is(matchee_type.clone()),
                case_index,
                case_field_reads: case_field_reads.to_owned_paved(),
                correct_labels: correct_labels.cloned().collect(),
            });
        }

        Ok(())
    }

    pub fn get_output_type_selector_arg_values_for_case(
        &self,
        case_index: usize,
        env: &mut Env,
    ) -> ArgValuesIter {
        self.assert_case_index_is_valid(case_index);

        let matchee_type = &self.base.matchee_type;

        let upcast_matchee_type_ind = matchee_type.ind.inner().clone().upcast();

        let vcon_def = &matchee_type.ind.inner().vcon_defs[case_index];

        let vcon_def_selector_args_in_case_output_context =
            vcon_def.selector_args.substitute_debs_with_cutoff(
                SingletonTermSequence(&upcast_matchee_type_ind),
                vcon_def.params.len(),
                env,
            );

        ArgValuesIter::from_args(vcon_def_selector_args_in_case_output_context)
    }

    pub fn get_output_type_matchee_arg_value_for_case(
        &self,
        case_index: usize,
        env: &mut Env,
    ) -> Term {
        self.assert_case_index_is_valid(case_index);

        let matchee_type = &self.base.matchee_type;

        let upcast_matchee_type_ind = matchee_type.ind.inner().clone().upcast();

        let vcon_def = &matchee_type.ind.inner().vcon_defs[case_index];

        let case_arity = vcon_def.params.len();

        CallCore {
            callee: VconCore {
                variant_index: case_index,
                asserted_variant_name: vcon_def.variant_name.clone(),
                type_family: upcast_matchee_type_ind,
            }
            .wrap_core(env)
            .upcast()
            .upshift_debs(case_arity, env),
            args: (0..case_arity)
                .rev()
                .map(Deb::new)
                .zip(vcon_def.params.iter().map(|param| &param.label))
                .map(|(deb, label)| Arg {
                    asserted_label: label.clone(),
                    value: deb.wrap_core(env).upcast(),
                })
                .collect::<ArgsCore>()
                .wrap_core(env),
        }
        .simplify_if_niladic(env)
    }
}

pub struct MatchWithWellTypedOutputType<'a> {
    pub base: MatchWithCorrectCaseVariantNamesAndOutputTypeSelectorFieldReadLabels<'a>,
    pub output_type: &'a NormalizedType,
    pub output_type_type: &'a SharedUniverse,
}

impl MatchWithWellTypedOutputType<'_> {
    pub fn check_erasability_consistency(&self, env: &mut Env) -> Result<(), TypeError> {
        let &MatchWithWellTypedOutputType {
            output_type_type, ..
        } = self;

        let &MatchWithWellTypedMatchee {
            context: outer_context,
            matchee_type,
            ..
        } = &self.base.base;

        let get_error = |env| {
            let &MatchWithWellTypedMatchee { matchee, .. } = &self.base.base;

            let output_type_context_extension = self.base.get_output_type_context_extension(env);
            let output_type_context_c1 = outer_context.extend(&output_type_context_extension);

            let &MatchWithWellTypedOutputType { output_type, .. } = self;

            InconsistentErasabilityError {
                matchee_judgment: (*matchee)
                    .with_context(*outer_context)
                    .get_judgment_assuming_inductive_type_is(matchee_type.clone()),
                match_output_type: output_type
                    .clone()
                    .with_context(output_type_context_c1.into_owned_context()),
                match_output_type_type: output_type_type.clone(),
            }
        };

        // We always allow the elimination of a matchee whose type's type is some `Set<n>`.
        if !matchee_type.type_().erasable {
            return Ok(());
        }

        // We always allow an output whose type's type is some `Prop<n>`.
        if output_type_type.erasable {
            return Ok(());
        }

        if matchee_type.ind.as_ref().vcon_defs().len() >= 2 {
            return Err(get_error(env).into());
        }

        let Some(vcon_def) = matchee_type.ind.as_ref().vcon_defs().get(0) else {
            // We allow matchees whose type is an Ind with zero Vcon Defs.
            return Ok(());
        };

        let is_every_vcon_def_param_type_type_erasable = {
            // TODO: Instead of checking the substituted params in the outer context,
            // we should check the original params in the vcon def context.
            // This should improve cache efficiency.

            let substituted_params = vcon_def.inner().params.substitute_debs(
                SingletonTermSequence(&matchee_type.ind.inner().clone().upcast()),
                env,
            );

            let (_, param_type_types) = substituted_params
                .with_path(ParamsPathRef::VconDef(SequenceElementPath {
                    sequence_path: VconDefsPathRef {
                        ind_path: TermPathRef::EMPTY,
                    },
                    index: 0,
                }))
                .with_context(*outer_context)
                .get_deb_defs_and_param_type_types(env)
                .unwrap_using_default_fmt_params();

            param_type_types.iter().all(|u| u.erasable)
        };

        if is_every_vcon_def_param_type_type_erasable {
            return Ok(());
        }

        Err(get_error(env).into())
    }

    pub fn check_case(
        &self,
        case_index: usize,
        case_field_reads: PavedFieldReadsRef,
        case_output: PavedTermRef,
        env: &mut Env,
    ) -> Result<(), TypeError> {
        self.base.assert_case_index_is_valid(case_index);

        let outer_context_c0 = &self.base.base.context;

        let case_output_context_extension =
            self.base
                .get_case_output_context_extension(case_index, case_field_reads, env)?;
        let case_output_context_c1 = outer_context_c0.extend(&case_output_context_extension);
        let case_output = case_output.with_context(case_output_context_c1);
        let case_output_type = case_output.type_(env)?;

        let expected_type = self.get_expected_case_output_type(case_index, env);

        TypeComparer {
            term: &case_output,
            actual_type: &case_output_type,
            expected_type: &expected_type,
        }
        .check()?;

        Ok(())
    }

    pub fn get_expected_case_output_type(
        &self,
        case_index: usize,
        env: &mut Env,
    ) -> NormalizedType {
        self.base.assert_case_index_is_valid(case_index);

        let matchee_type = &self.base.base.matchee_type;

        let output_type_arity = matchee_type.ind.inner().selector_params.len() + 1;

        let vcon_def = &matchee_type.ind.inner().vcon_defs[case_index];

        let case_arity = vcon_def.params.len();

        let selector_arg_values = self
            .base
            .get_output_type_selector_arg_values_for_case(case_index, env);

        let matchee_arg_value = self
            .base
            .get_output_type_matchee_arg_value_for_case(case_index, env);

        let substitutions_in_case_output_context = selector_arg_values
            .chain(iter::once(matchee_arg_value))
            .collect::<Vec<_>>();

        let expected_type = NormalizedType::unchecked_new(
            self.output_type
                .normalized_inner()
                .inner()
                .upshift_debs_with_cutoff(case_arity, output_type_arity, env)
                .substitute_debs(
                    // TODO: Replace SliceBasedTermSequence() with an optimized (probably lazy) implementation.
                    SliceBasedTermSequence(&substitutions_in_case_output_context),
                    env,
                )
                .normalize_unchecked(env),
        );

        expected_type
    }

    pub fn get_only_possible_type(&self, env: &mut Env) -> NormalizedType {
        let output_type_substitutions: Vec<Term> = self
            .base
            .base
            .matchee_type
            .selector_args
            .inner()
            .iter()
            .map(|arg| arg.value.clone())
            .chain(iter::once(self.base.base.matchee.without_path.clone()))
            .collect();

        NormalizedType::unchecked_new(
            self.output_type
                .normalized_inner()
                .inner()
                // TODO: Replace SliceBasedTermSequence() with an optimized implementation.
                .substitute_debs(SliceBasedTermSequence(&output_type_substitutions), env)
                .normalize_unchecked(env),
        )
    }
}

pub struct ArgValuesIter {
    args: SharedArgs,
    next_arg_index: usize,
}

impl ArgValuesIter {
    const fn from_args(args: SharedArgs) -> Self {
        Self {
            args,
            next_arg_index: 0,
        }
    }
}

impl Iterator for ArgValuesIter {
    type Item = Term;

    fn next(&mut self) -> Option<Self::Item> {
        let out = self.args.get(self.next_arg_index)?.value.clone();
        self.next_arg_index += 1;
        Some(out)
    }
}

#[derive(Clone, Copy)]
struct SliceBasedTermSequence<'a>(&'a [Term]);

impl TermSequence for SliceBasedTermSequence<'_> {
    fn len(self) -> usize {
        self.0.len()
    }

    fn get_or_panic(self, index: usize, _: &mut Env) -> Term {
        self.0.get(index).unwrap().clone()
    }
}

impl ComputeType for WithDebContextRef<'_, PavedCallRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let context = self.context;
        let paved_call = self.without_context;
        let call = paved_call.without_path;

        let callee_type = paved_call.callee().with_context(context).type_(env)?;

        if call.args.is_empty() {
            return Ok(callee_type);
        }

        let Some(callee_type) = callee_type.normalized_inner().as_ref().as_forall() else {
            return Err(UncallableCalleeTypeError {
                call: self.to_owned_cnode(),
                callee_judgment: paved_call
                    .callee()
                    .with_context(context)
                    .get_judgment_assuming_type_is(callee_type),
            }
            .into());
        };

        let arg_value_types = paved_call.args().with_context(context).types(env)?;

        ArgTypesComparer {
            params: &(&callee_type.inner().params).with_context(context),
            non_substituted_param_types: NormalizedParamTypes(callee_type.params()),
            args: &paved_call.args().with_context(context),
            arg_value_types: &arg_value_types,
        }
        .check(env)?;

        Ok(NormalizedType::unchecked_new(
            callee_type
                .output_type()
                .inner()
                .substitute_debs(LazilyNormalizedUncheckedArgValues(&call.args), env)
                .normalize_unchecked(env),
        ))
    }
}

struct NormalizedParamTypes<'a>(Normalized<&'a SharedParams>);

struct NormalizedParamTypesIterator<'a> {
    sequence: NormalizedParamTypes<'a>,
    next_index: usize,
}

impl Iterator for NormalizedParamTypesIterator<'_> {
    type Item = NormalizedType;

    fn next(&mut self) -> Option<Self::Item> {
        let param = self.sequence.0.get(self.next_index)?;
        self.next_index += 1;

        Some(NormalizedType::unchecked_new(param.type_().cloned()))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.remaining_item_count();
        (n, Some(n))
    }
}

impl ExactSizeIterator for NormalizedParamTypesIterator<'_> {}

impl NormalizedParamTypesIterator<'_> {
    fn remaining_item_count(&self) -> usize {
        self.sequence.0.len().saturating_sub(self.next_index)
    }
}

impl<'a> IntoIterator for NormalizedParamTypes<'a> {
    type Item = NormalizedType;
    type IntoIter = NormalizedParamTypesIterator<'a>;

    fn into_iter(self) -> Self::IntoIter {
        NormalizedParamTypesIterator {
            sequence: self,
            next_index: 0,
        }
    }
}

impl ComputeType for WithDebContextRef<'_, PavedStubRef<'_>> {
    fn compute_type(self, env: &mut Env) -> TypeResult {
        let context = self.context;
        let paved_stub = self.without_context;
        let (type_, _) = paved_stub
            .type_()
            .with_context(context)
            .try_into_normalized_type(env)?;
        Ok(type_)
    }
}

impl WithDebContextRef<'_, PavedArgsRef<'_>> {
    fn types(self, env: &mut Env) -> Result<Vec<NormalizedType>, TypeError> {
        let args = self.without_context;
        let context = self.context;
        args.into_iter()
            .map(|arg| arg.value().with_context(context).type_(env))
            .collect()
    }
}

impl WithDebContextRef<'_, PavedParamsRef<'_>> {
    pub fn get_deb_defs_and_param_type_types(
        self,
        env: &mut Env,
    ) -> Result<(Vec<DebDef>, Vec<SharedUniverse>), TypeError> {
        let params = self.without_context;
        let outer_context_c0 = self.context;
        let mut added_defs = Vec::with_capacity(params.len());
        let mut type_types = Vec::with_capacity(params.len());

        for param in params {
            let extended_context_c1 = outer_context_c0.extend(&added_defs);
            let (type_, type_type) = param
                .type_()
                .with_context(extended_context_c1)
                .try_into_normalized_type(env)?;

            added_defs.push(DebDef {
                name: param.without_path.name.clone(),
                type_,
            });
            type_types.push(type_type);
        }

        Ok((added_defs, type_types))
    }
}

impl WithDebContextRef<'_, PavedTermRef<'_>> {
    pub fn typecheck_and_normalize(
        self,
        env: &mut Env,
    ) -> Result<(NormalizedType, NormalizedTerm), TypeError> {
        let type_ = self.type_(env)?;
        let normalized_term = self.without_context.without_path.normalize_unchecked(env);
        Ok((type_, normalized_term))
    }

    pub fn try_into_normalized_type(
        self,
        env: &mut Env,
    ) -> Result<(NormalizedType, SharedUniverse), TypeError> {
        let (type_, normalized_term) = self.typecheck_and_normalize(env)?;

        let Some(universe) = type_.normalized_inner().inner().as_universe() else {
            return Err(ExpectedTypeButGotNontypeError {
                judgment: self.get_judgment_assuming_type_is(type_),
            }
            .into());
        };

        let type_ = NormalizedType {
            normalized_inner: normalized_term,
        };

        Ok((type_, universe.clone()))
    }

    fn get_judgment_assuming_type_is(self, assumed_type: NormalizedType) -> Judgment {
        Judgment {
            context: self.context.into_owned_context(),
            term: self.without_context.without_path.clone(),
            term_path: self.without_context.path.to_owned_path(),
            type_: assumed_type,
        }
    }

    fn get_judgment_assuming_inductive_type_is(
        self,
        assumed_type: NormalizedInductiveType,
    ) -> Judgment<NormalizedInductiveType> {
        Judgment {
            context: self.context.into_owned_context(),
            term: self.without_context.without_path.clone(),
            term_path: self.without_context.path.to_owned_path(),
            type_: assumed_type,
        }
    }
}

#[must_use]
struct ArgTypesComparer<'a, I> {
    params: &'a WithDebContextRef<'a, &'a SharedParams>,
    non_substituted_param_types: I,
    args: &'a WithDebContextRef<'a, PavedArgsRef<'a>>,
    arg_value_types: &'a [NormalizedType],
}

impl<I> ArgTypesComparer<'_, I>
where
    I: IntoIterator<Item = NormalizedType>,
    I::IntoIter: ExactSizeIterator,
{
    fn check(self, env: &mut Env) -> Result<(), TypeError> {
        let ArgTypesComparer {
            params,
            non_substituted_param_types,
            args,
            arg_value_types,
        } = self;

        let non_substituted_param_types = non_substituted_param_types.into_iter();

        assert_eq!(
            params.without_context.len(),
            non_substituted_param_types.len(),
            "params.len() is {}, but non_substituted_param_types.len() is {}. The lengths must match.",
            params.without_context.len(),
            non_substituted_param_types.len(),
        );

        assert_eq!(
            args.without_context.len(),
            arg_value_types.len(),
            "args.len() is {}, but arg_value_type_judgments.len() is {}. The lengths must match.",
            args.without_context.len(),
            arg_value_types.len(),
        );

        let param_labels = || params.without_context.iter().map(|param| &param.label);
        let arg_labels = args
            .without_context
            .without_path
            .iter()
            .map(|arg| &arg.asserted_label);
        if param_labels().ne(arg_labels) {
            return Err(WrongArgLabelsError {
                args: args.to_owned_cnode(),
                correct_labels: param_labels().cloned().collect(),
            }
            .into());
        }

        for (i, ((non_substituted_param_type, arg_value_type), arg)) in non_substituted_param_types
            .zip(arg_value_types.iter())
            .zip(args.without_context)
            .enumerate()
        {
            let substituted_param_type = NormalizedType::unchecked_new(
                non_substituted_param_type
                    .normalized_inner()
                    .inner()
                    .substitute_debs(
                        LazilyNormalizedUncheckedArgValues(&args.without_context.without_path[..i]),
                        env,
                    )
                    .normalize_unchecked(env),
            );

            TypeComparer {
                term: &arg.value().with_context(args.context),
                actual_type: arg_value_type,
                expected_type: &substituted_param_type,
            }
            .check()?;
        }

        Ok(())
    }
}

#[derive(Clone, Copy)]
struct LazilyNormalizedUncheckedArgValues<'a>(&'a [Arg]);

impl TermSequence for LazilyNormalizedUncheckedArgValues<'_> {
    fn len(self) -> usize {
        self.0.len()
    }

    fn get_or_panic(self, index: usize, env: &mut Env) -> Term {
        self.0
            .get(index)
            .unwrap()
            .value
            .normalize_unchecked(env)
            .into_inner()
    }
}

#[must_use]
struct TypeComparer<'a> {
    term: &'a WithDebContextRef<'a, PavedTermRef<'a>>,
    actual_type: &'a NormalizedType,
    expected_type: &'a NormalizedType,
}

impl TypeComparer<'_> {
    fn check(&self) -> Result<(), TypeError> {
        if let Some(diff) = self
            .expected_type
            .normalized_inner()
            .inner()
            .soft_diff(self.actual_type.normalized_inner().inner())
        {
            return Err(WrongTypeError {
                judgment: self
                    .term
                    .get_judgment_assuming_type_is(self.actual_type.clone()),
                expected_type: self
                    .expected_type
                    .clone()
                    .with_context(self.term.context.into_owned_context()),
                diff,
            }
            .into());
        }

        Ok(())
    }
}

impl WithDebContextRef<'_, PavedTermRef<'_>> {
    pub fn require_inductive_type(self) -> RequireInductiveType<Self> {
        RequireInductiveType(self)
    }
}

#[derive(Clone, Copy)]
pub struct RequireInductiveType<T>(pub T);

#[derive(Clone)]
pub struct NormalizedInductiveType {
    pub upcasted: NormalizedType,
    pub ind: Normalized<SharedInd>,
    pub selector_args: Normalized<SharedArgs>,
}

impl NormalizedInductiveType {
    pub fn type_(&self) -> &SharedUniverse {
        &self.ind.inner().universe
    }
}

impl RequireInductiveType<WithDebContextRef<'_, PavedTermRef<'_>>> {
    pub fn type_(self, env: &mut Env) -> Result<NormalizedInductiveType, TypeError> {
        let type_ = GetType::type_(self.0, env)?;

        if let Some(ind) = type_.normalized_inner().as_ref().as_ind() {
            let ind = ind.cloned();
            return Ok(NormalizedInductiveType {
                upcasted: type_,
                ind,
                selector_args: env.normalized_empty_arg_sequence(),
            });
        }

        if let Some(call) = type_.normalized_inner().as_ref().as_call() {
            if let Some(ind) = call.callee().as_ind() {
                let ind = ind.cloned();
                let args = call.args().cloned();
                return Ok(NormalizedInductiveType {
                    upcasted: type_,
                    ind,
                    selector_args: args,
                });
            }
        }

        Err(NonInductiveMatcheeTypeError {
            matchee_judgment: self.0.get_judgment_assuming_type_is(type_),
        }
        .into())
    }
}

trait ToOwnedContextualizedNode {
    type Out;

    fn to_owned_cnode(&self) -> Self::Out;
}

impl<T, P> ToOwnedContextualizedNode for WithDebContextRef<'_, WithPath<&T, P>>
where
    T: Clone,
    P: ToOwnedPath,
{
    type Out = WithDebContext<WithPath<T, P::Owned>>;

    fn to_owned_cnode(&self) -> Self::Out {
        WithDebContext {
            without_context: self.without_context.to_owned_paved(),
            context: self.context.into_owned_context(),
        }
    }
}
