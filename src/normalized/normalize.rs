use super::*;

pub fn normalize_unchecked_i_know_what_im_doing(t: &Term, env: &mut Env) -> NormalizedTerm {
    t.normalize_unchecked(env)
}

pub(crate) trait NormalizeUnchecked {
    type Output;

    fn normalize_unchecked(&self, env: &mut Env) -> Self::Output;
}

impl NormalizeUnchecked for Term {
    type Output = Normalized<Self>;

    fn normalize_unchecked(&self, env: &mut Env) -> Self::Output {
        if let Term::Deb(_) | Term::Universe(_) = self {
            return self.clone().mark_as_normalized_unchecked();
        }

        let digest = self.digest();

        let cached = env.normalized_term_cache.get(&digest);
        if let Some(normalized) = cached {
            return normalized.clone();
        }

        let normalized = self.compute_normal(env);
        env.normalized_term_cache.insert(digest, normalized.clone());
        normalized
    }
}

impl NormalizeUnchecked for SharedVconDefs {
    type Output = Normalized<Self>;

    fn normalize_unchecked(&self, env: &mut Env) -> Self::Output {
        let digest = self.digest;

        let cached = env.normalized_vcon_defs_cache.get(&digest);
        if let Some(normalized) = cached {
            return normalized.clone();
        }

        let normalized = self.compute_normal(env);
        env.normalized_vcon_defs_cache
            .insert(digest, normalized.clone());
        normalized
    }
}

impl NormalizeUnchecked for SharedMatchCases {
    type Output = Normalized<Self>;

    fn normalize_unchecked(&self, env: &mut Env) -> Self::Output {
        let digest = self.digest;

        let cached = env.normalized_match_cases_cache.get(&digest);
        if let Some(normalized) = cached {
            return normalized.clone();
        }

        let normalized = self.compute_normal(env);
        env.normalized_match_cases_cache
            .insert(digest, normalized.clone());
        normalized
    }
}

impl NormalizeUnchecked for SharedParams {
    type Output = Normalized<Self>;

    fn normalize_unchecked(&self, env: &mut Env) -> Self::Output {
        let digest = self.digest;

        let cached = env.normalized_params_cache.get(&digest);
        if let Some(normalized) = cached {
            return normalized.clone();
        }

        let normalized = self.compute_normal(env);
        env.normalized_params_cache
            .insert(digest, normalized.clone());
        normalized
    }
}

impl NormalizeUnchecked for SharedArgs {
    type Output = Normalized<Self>;

    fn normalize_unchecked(&self, env: &mut Env) -> Self::Output {
        let digest = self.digest;

        let cached = env.normalized_args_cache.get(&digest);
        if let Some(normalized) = cached {
            return normalized.clone();
        }

        let normalized = self.compute_normal(env);
        env.normalized_args_cache.insert(digest, normalized.clone());
        normalized
    }
}

macro_rules! impl_normalize_assuming_normalization_preserves_discriminant {
    ($T:ident) => {
        impl NormalizeUnchecked for Shared<$T> {
            type Output = Normalized<Self>;

            fn normalize_unchecked(&self, env: &mut Env) -> Self::Output {
                let digest = self.digest;

                let cached = env.normalized_term_cache.get(&digest);
                if let Some(t) = cached {
                    if let Term::$T(t) = t.inner() {
                        return t.clone().mark_as_normalized_unchecked();
                    }
                }

                let normalized = self.compute_normal(env);
                env.normalized_term_cache.insert(
                    digest,
                    normalized
                        .clone()
                        .into_inner()
                        .upcast()
                        .mark_as_normalized_unchecked(),
                );
                normalized
            }
        }
    };
}

impl_normalize_assuming_normalization_preserves_discriminant!(Ind);
impl_normalize_assuming_normalization_preserves_discriminant!(Vcon);

macro_rules! impl_normalize_assuming_normalization_may_change_discriminant {
    ($T:ident) => {
        impl NormalizeUnchecked for Shared<$T> {
            type Output = NormalizedTerm;

            fn normalize_unchecked(&self, env: &mut Env) -> Self::Output {
                let digest = self.digest;

                let cached = env.normalized_term_cache.get(&digest);
                if let Some(t) = cached {
                    return t.clone();
                }

                let normalized = self.compute_normal(env);
                env.normalized_term_cache
                    .insert(digest, normalized.clone().into());
                normalized
            }
        }
    };
}

impl_normalize_assuming_normalization_may_change_discriminant!(Forall);
impl_normalize_assuming_normalization_may_change_discriminant!(Func);
impl_normalize_assuming_normalization_may_change_discriminant!(Match);
impl_normalize_assuming_normalization_may_change_discriminant!(Call);

trait ComputeNormal {
    type Output;

    fn compute_normal(&self, env: &mut Env) -> Self::Output;
}

impl ComputeNormal for Term {
    type Output = NormalizedTerm;

    fn compute_normal(&self, env: &mut Env) -> NormalizedTerm {
        match self {
            Term::Deb(_) | Term::Universe(_) => self.clone().mark_as_normalized_unchecked(),

            Term::Ind(t) => t
                .compute_normal(env)
                .into_inner()
                .upcast()
                .mark_as_normalized_unchecked(),
            Term::Vcon(t) => t
                .compute_normal(env)
                .into_inner()
                .upcast()
                .mark_as_normalized_unchecked(),
            Term::Forall(t) => t
                .compute_normal(env)
                .into_inner()
                .mark_as_normalized_unchecked(),
            Term::Func(t) => t
                .compute_normal(env)
                .into_inner()
                .upcast()
                .mark_as_normalized_unchecked(),
            Term::Stub(t) => t
                .compute_normal(env)
                .into_inner()
                .upcast()
                .mark_as_normalized_unchecked(),

            Term::Match(t) => t.compute_normal(env),
            Term::Call(t) => t.compute_normal(env),
        }
    }
}

impl ComputeNormal for SharedInd {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        IndCore {
            tags: self.tags.normalize_unchecked(env).into_inner(),
            hard_name: self.hard_name.clone(),
            selector_params: self.selector_params.normalize_unchecked(env).into_inner(),
            universe: self.universe.clone(),
            recursor_name: self.recursor_name.clone(),
            vcon_defs: self.vcon_defs.normalize_unchecked(env).into_inner(),
        }
        .wrap_core(env)
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedVcon {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        VconCore {
            variant_index: self.variant_index,
            asserted_variant_name: self.asserted_variant_name.clone(),
            type_family: self.type_family.normalize_unchecked(env).into_inner(),
        }
        .wrap_core(env)
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedForall {
    type Output = NormalizedTerm;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        ForallCore {
            params: self.params.normalize_unchecked(env).into_inner(),
            output_type: self.output_type.normalize_unchecked(env).into_inner(),
        }
        .simplify_if_niladic(env)
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedFunc {
    type Output = NormalizedTerm;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        if self.params.is_empty() {
            return self
                .output
                // Downshift by 1 to account for the recursor.
                .try_downshift_debs(1, env)
                .unwrap()
                .normalize_unchecked(env);
        }

        FuncCore {
            params: self.params.normalize_unchecked(env).into_inner(),
            output_type: self.output_type.normalize_unchecked(env).into_inner(),
            decreasing_index: self.decreasing_index,
            recursor_name: self.recursor_name.clone(),
            output: self.output.normalize_unchecked(env).into_inner(),
        }
        .wrap_core(env)
        .upcast()
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedStub {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        StubCore {
            type_: self.type_.normalize_unchecked(env).into_inner(),
        }
        .wrap_core(env)
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedMatch {
    type Output = NormalizedTerm;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        let normalized_matchee = self.matchee.normalize_unchecked(env);

        if let Some((vcon, args)) = normalized_matchee.inner().as_vcon_or_vcon_call() {
            let arg_count = args.map(|args| args.len()).unwrap_or(0);
            if let Some(case) = self.cases.get(vcon.variant_index) {
                if case.field_reads.len() == arg_count {
                    return case
                        .output
                        .substitute_debs(
                            MatchCaseSubstitutions {
                                matchee_vcon_call_args: args.map(|args| args.as_slice()),
                            },
                            env,
                        )
                        .normalize_unchecked(env);
                }
            }
        }

        MatchCore {
            matchee: normalized_matchee.into_inner(),
            output_type_selector_field_reads: self.output_type_selector_field_reads.clone(),
            output_type_matchee_param_name: self.output_type_matchee_param_name.clone(),
            output_type: self.output_type.normalize_unchecked(env).into_inner(),
            cases: self.cases.normalize_unchecked(env).into_inner(),
        }
        .wrap_core(env)
        .upcast()
        .mark_as_normalized_unchecked()
    }
}

#[derive(Clone, Copy)]
struct MatchCaseSubstitutions<'a> {
    matchee_vcon_call_args: Option<&'a [Arg]>,
}

impl TermSequence for MatchCaseSubstitutions<'_> {
    fn len(self) -> usize {
        let args = self.matchee_vcon_call_args;
        args.map(|args| args.len()).unwrap_or(0)
    }

    fn get_or_panic(self, index: usize, _: &mut Env) -> Term {
        self.matchee_vcon_call_args
            .unwrap()
            .get(index)
            .unwrap()
            .value
            .clone()
    }
}

impl ComputeNormal for MatchCase {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        MatchCase {
            asserted_variant_name: self.asserted_variant_name.clone(),
            field_reads: self.field_reads.clone(),
            output: self.output.normalize_unchecked(env).into_inner(),
        }
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedCall {
    type Output = NormalizedTerm;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        let normalized_callee = self.callee.normalize_unchecked(env);
        let normalized_args = self.args.normalize_unchecked(env);

        if let Term::Func(callee_func) = normalized_callee.inner() {
            assert!(
                !callee_func.params.is_empty(),
                "a niladic Func should have been reduced by now (into a term that is not a niladic Func"
            );

            if callee_func.do_args_permit_application(&normalized_args)
                && callee_func.params.len() == normalized_args.inner().len()
            {
                return callee_func
                    .output
                    .substitute_debs(
                        CallSubstitutions {
                            callee: &normalized_callee,
                            args: &normalized_args,
                        },
                        env,
                    )
                    .normalize_unchecked(env);
            }
        }

        CallCore {
            callee: normalized_callee.into_inner(),
            args: normalized_args.into_inner(),
        }
        .simplify_if_niladic(env)
        .mark_as_normalized_unchecked()
    }
}

#[derive(Clone, Copy)]
struct CallSubstitutions<'a> {
    callee: &'a NormalizedTerm,
    args: &'a NormalizedArgs,
}

impl TermSequence for CallSubstitutions<'_> {
    fn len(self) -> usize {
        self.args.inner().len() + 1
    }

    fn get_or_panic(self, index: usize, _: &mut Env) -> Term {
        if index == self.args.inner().len() {
            return self.callee.inner().clone();
        }

        self.args.inner()[index].value.clone()
    }
}

impl SharedFunc {
    fn do_args_permit_application(&self, args: &NormalizedArgs) -> bool {
        let Some(decreasing_index) = self.decreasing_index else {
            return true;
        };

        if decreasing_index >= args.inner().len() {
            return false;
        }

        args.inner()[decreasing_index].value.is_vcon_or_vcon_call()
    }
}

impl ComputeNormal for SharedVconDefs {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        self.iter()
            .map(|t| t.compute_normal(env).into_inner())
            .collect::<Vec<_>>()
            .wrap_core(env)
            .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for VconDef {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        VconDef {
            variant_name: self.variant_name.clone(),
            params: self.params.normalize_unchecked(env).into_inner(),
            selector_args: self.selector_args.normalize_unchecked(env).into_inner(),
        }
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedMatchCases {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        self.iter()
            .map(|t| t.compute_normal(env).into_inner())
            .collect::<Vec<_>>()
            .wrap_core(env)
            .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedParams {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        self.iter()
            .map(|t| t.compute_normal(env).into_inner())
            .collect::<Vec<_>>()
            .wrap_core(env)
            .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for Param {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        Param {
            label: self.label.clone(),
            name: self.name.clone(),
            type_: self.type_.normalize_unchecked(env).into_inner(),
        }
        .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for SharedArgs {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        self.iter()
            .map(|t| t.compute_normal(env).into_inner())
            .collect::<Vec<_>>()
            .wrap_core(env)
            .mark_as_normalized_unchecked()
    }
}

impl ComputeNormal for Arg {
    type Output = Normalized<Self>;

    fn compute_normal(&self, env: &mut Env) -> Self::Output {
        Arg {
            asserted_label: self.asserted_label.clone(),
            value: self.value.normalize_unchecked(env).into_inner(),
        }
        .mark_as_normalized_unchecked()
    }
}
