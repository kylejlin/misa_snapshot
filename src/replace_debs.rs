use crate::internal_prelude::*;

pub trait SubstituteDebs {
    type Out;

    /// Replaces the variable with De Bruijn index 0 with the last element of in `new_terms`,
    /// the variable with De Bruijn index 1 with the second to last element,
    /// and so on.
    /// Free variables that are not replaced by an element of
    /// `new_terms` will be downshifted by the length of `new_terms`.
    fn substitute_debs<T>(&self, new_terms: T, env: &mut Env) -> Self::Out
    where
        T: TermSequence,
    {
        let cutoff = 0;
        self.substitute_debs_with_cutoff(new_terms, cutoff, env)
    }

    /// Replaces the variable with De Bruijn index 0 with the last element of in `new_terms`,
    /// the variable with De Bruijn index 1 with the second to last element,
    /// and so on.
    /// Free variables that are not replaced by an element of
    /// `new_terms` will be downshifted by the length of `new_terms`.
    fn substitute_debs_with_cutoff<T>(
        &self,
        new_terms: T,
        cutoff: usize,
        env: &mut Env,
    ) -> Self::Out
    where
        T: TermSequence;
}

impl SubstituteDebs for Term {
    type Out = Self;

    fn substitute_debs_with_cutoff<T>(&self, new_terms: T, cutoff: usize, env: &mut Env) -> Term
    where
        T: TermSequence,
    {
        let replacer = DebSubstituter { new_terms };
        self.apply_replacer(replacer, cutoff, env).static_unwrap()
    }
}

impl SubstituteDebs for SharedParams {
    type Out = Self;

    fn substitute_debs_with_cutoff<T>(
        &self,
        new_terms: T,
        cutoff: usize,
        env: &mut Env,
    ) -> SharedParams
    where
        T: TermSequence,
    {
        let replacer = DebSubstituter { new_terms };
        self.apply_replacer(replacer, cutoff, env).static_unwrap()
    }
}

impl SubstituteDebs for SharedArgs {
    type Out = Self;

    fn substitute_debs_with_cutoff<T>(
        &self,
        new_terms: T,
        cutoff: usize,
        env: &mut Env,
    ) -> SharedArgs
    where
        T: TermSequence,
    {
        let replacer = DebSubstituter { new_terms };
        self.apply_replacer(replacer, cutoff, env).static_unwrap()
    }
}

pub trait UpshiftDebs {
    type Out;

    fn upshift_debs(&self, amount: usize, env: &mut Env) -> Self::Out {
        let cutoff = 0;
        self.upshift_debs_with_cutoff(amount, cutoff, env)
    }

    fn upshift_debs_with_cutoff(&self, amount: usize, cutoff: usize, env: &mut Env) -> Self::Out;
}

impl UpshiftDebs for Term {
    type Out = Self;

    fn upshift_debs_with_cutoff(&self, amount: usize, cutoff: usize, env: &mut Env) -> Term {
        let replacer = DebUpshifter { amount };
        self.apply_replacer(replacer, cutoff, env).static_unwrap()
    }
}

impl UpshiftDebs for SharedParams {
    type Out = Self;

    fn upshift_debs_with_cutoff(
        &self,
        amount: usize,
        cutoff: usize,
        env: &mut Env,
    ) -> SharedParams {
        let replacer = DebUpshifter { amount };
        self.apply_replacer(replacer, cutoff, env).static_unwrap()
    }
}

impl UpshiftDebs for SharedArgs {
    type Out = Self;

    fn upshift_debs_with_cutoff(&self, amount: usize, cutoff: usize, env: &mut Env) -> SharedArgs {
        let replacer = DebUpshifter { amount };
        self.apply_replacer(replacer, cutoff, env).static_unwrap()
    }
}

impl UpshiftDebs for SharedInd {
    type Out = Self;

    fn upshift_debs_with_cutoff(&self, amount: usize, cutoff: usize, env: &mut Env) -> Self::Out {
        let replacer = DebUpshifter { amount };
        self.apply_replacer(replacer, cutoff, env).static_unwrap()
    }
}

pub trait TryDownshiftDebs {
    type Out;

    fn try_downshift_debs(
        &self,
        amount: usize,
        env: &mut Env,
    ) -> Result<Self::Out, DebTooSmallToDownshiftError> {
        let cutoff = 0;
        self.try_downshift_debs_with_cutoff(amount, cutoff, env)
    }

    fn try_downshift_debs_with_cutoff(
        &self,
        amount: usize,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Out, DebTooSmallToDownshiftError>;
}

#[derive(Debug, Clone)]
pub struct DebTooSmallToDownshiftError {
    pub deb: Deb,
    pub attempted_downshift_amount: usize,
}

impl TryDownshiftDebs for Term {
    type Out = Term;

    fn try_downshift_debs_with_cutoff(
        &self,
        amount: usize,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Out, DebTooSmallToDownshiftError> {
        let replacer = DebDownshifter { amount };
        self.apply_replacer(replacer, cutoff, env)
    }
}

pub trait TermSequence: Copy {
    fn len(self) -> usize;

    fn get_or_panic(self, index: usize, env: &mut Env) -> Term;
}

trait DebReplacer: Copy {
    type Error;

    fn replace_deb(
        self,
        original: &SharedDeb,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Term, Self::Error>;
}

#[derive(Clone, Copy, Debug)]
struct DebSubstituter<T> {
    new_terms: T,
}

#[derive(Clone, Copy, Debug)]
struct DebUpshifter {
    amount: usize,
}

#[derive(Clone, Copy, Debug)]
struct DebDownshifter {
    amount: usize,
}

impl<T> DebReplacer for DebSubstituter<T>
where
    T: TermSequence,
{
    type Error = Infallible;

    fn replace_deb(
        self,
        original: &SharedDeb,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Term, Self::Error> {
        if original.index_from_right < cutoff {
            return Ok(original.clone().upcast());
        }

        let adjusted = original.index_from_right - cutoff;
        let new_terms_len = self.new_terms.len();
        if adjusted < new_terms_len {
            let unshifted_new_term = self
                .new_terms
                .get_or_panic(new_terms_len - 1 - adjusted, env);
            return Ok(unshifted_new_term.upshift_debs(cutoff, env));
        }

        Ok(Deb::new(original.index_from_right - new_terms_len)
            .wrap_core(env)
            .upcast())
    }
}

impl DebReplacer for DebUpshifter {
    type Error = Infallible;

    fn replace_deb(
        self,
        original: &SharedDeb,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Term, Self::Error> {
        if original.index_from_right < cutoff {
            return Ok(original.clone().upcast());
        }

        Ok(Deb::new(original.index_from_right + self.amount)
            .wrap_core(env)
            .upcast())
    }
}

impl DebReplacer for DebDownshifter {
    type Error = DebTooSmallToDownshiftError;

    fn replace_deb(
        self,
        original: &SharedDeb,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Term, Self::Error> {
        if original.index_from_right < cutoff {
            return Ok(original.clone().upcast());
        }

        let Some(new_index) = original.index_from_right.checked_sub(self.amount) else {
            return Err(DebTooSmallToDownshiftError {
                deb: original.core,
                attempted_downshift_amount: self.amount,
            });
        };

        Ok(Deb::new(new_index).wrap_core(env).upcast())
    }
}

trait ApplyDebReplacer {
    type Output;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error>;
}

impl ApplyDebReplacer for SharedParams {
    type Output = SharedParams;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        if self.deb_set.reach() <= cutoff {
            return Ok(self.clone());
        }

        Ok(self
            .iter()
            .enumerate()
            .map(|(i, t)| t.apply_replacer(replacer, cutoff + i, env))
            .collect::<Result<Vec<_>, _>>()?
            .wrap_core(env))
    }
}

impl ApplyDebReplacer for Param {
    type Output = Param;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let type_ = self.type_.apply_replacer(replacer, cutoff, env)?;

        Ok(Param {
            label: self.label.clone(),
            name: self.name.clone(),
            type_,
        })
    }
}

impl ApplyDebReplacer for SharedArgs {
    type Output = SharedArgs;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        if self.deb_set.reach() <= cutoff {
            return Ok(self.clone());
        }

        Ok(self
            .iter()
            .map(|t| t.apply_replacer(replacer, cutoff, env))
            .collect::<Result<Vec<_>, _>>()?
            .wrap_core(env))
    }
}

impl ApplyDebReplacer for Arg {
    type Output = Arg;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let value = self.value.apply_replacer(replacer, cutoff, env)?;

        Ok(Arg {
            asserted_label: self.asserted_label.clone(),
            value,
        })
    }
}

impl ApplyDebReplacer for Term {
    type Output = Term;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        if self.deb_set().reach() <= cutoff {
            return Ok(self.clone());
        }

        Ok(match self {
            Term::Deb(t) => t.apply_replacer(replacer, cutoff, env)?,
            Term::Universe(_) => self.clone(),
            Term::Ind(t) => t.apply_replacer(replacer, cutoff, env)?.upcast(),
            Term::Vcon(t) => t.apply_replacer(replacer, cutoff, env)?.upcast(),
            Term::Forall(t) => t.apply_replacer(replacer, cutoff, env)?,
            Term::Func(t) => t.apply_replacer(replacer, cutoff, env)?.upcast(),
            Term::Match(t) => t.apply_replacer(replacer, cutoff, env)?.upcast(),
            Term::Call(t) => t.apply_replacer(replacer, cutoff, env)?,
            Term::Stub(t) => t.apply_replacer(replacer, cutoff, env)?.upcast(),
        })
    }
}

impl ApplyDebReplacer for SharedDeb {
    type Output = Term;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        replacer.replace_deb(self, cutoff, env)
    }
}

impl ApplyDebReplacer for Ind {
    type Output = SharedInd;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let tags = self.tags.apply_replacer(replacer, cutoff, env)?;

        let selector_params = self.selector_params.apply_replacer(replacer, cutoff, env)?;

        let vcon_defs = self.vcon_defs.apply_replacer(replacer, cutoff + 1, env)?;

        Ok(IndCore {
            tags,
            hard_name: self.hard_name.clone(),
            selector_params,
            universe: self.universe.clone(),
            recursor_name: self.recursor_name.clone(),
            vcon_defs,
        }
        .wrap_core(env))
    }
}

impl ApplyDebReplacer for SharedVconDefs {
    type Output = SharedVconDefs;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        if self.deb_set.reach() <= cutoff {
            return Ok(self.clone());
        }

        Ok(self
            .iter()
            .map(|vcon_def| {
                let param_types = vcon_def.params.apply_replacer(replacer, cutoff, env)?;

                let selectors = vcon_def.selector_args.apply_replacer(
                    replacer,
                    cutoff + vcon_def.params.len(),
                    env,
                )?;

                Ok(VconDef {
                    variant_name: vcon_def.variant_name.clone(),
                    params: param_types,
                    selector_args: selectors,
                })
            })
            .collect::<Result<Vec<_>, _>>()?
            .wrap_core(env))
    }
}

impl ApplyDebReplacer for Vcon {
    type Output = SharedVcon;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let type_family = self.type_family.apply_replacer(replacer, cutoff, env)?;

        Ok(VconCore {
            variant_index: self.variant_index,
            asserted_variant_name: self.asserted_variant_name.clone(),
            type_family,
        }
        .wrap_core(env))
    }
}

impl ApplyDebReplacer for Forall {
    type Output = Term;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let param_types = self.params.apply_replacer(replacer, cutoff, env)?;

        let output_type =
            self.output_type
                .apply_replacer(replacer, cutoff + self.params.len(), env)?;

        Ok(ForallCore {
            params: param_types,
            output_type,
        }
        .simplify_if_niladic(env))
    }
}

impl ApplyDebReplacer for Func {
    type Output = SharedFunc;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let param_types = self.params.apply_replacer(replacer, cutoff, env)?;

        let output_type =
            self.output_type
                .apply_replacer(replacer, cutoff + self.params.len(), env)?;

        let output = self
            .output
            .apply_replacer(replacer, cutoff + self.params.len() + 1, env)?;

        Ok(FuncCore {
            params: param_types,
            output_type,
            decreasing_index: self.decreasing_index,
            recursor_name: self.recursor_name.clone(),
            output,
        }
        .wrap_core(env))
    }
}

impl ApplyDebReplacer for Match {
    type Output = SharedMatch;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let matchee = self.matchee.apply_replacer(replacer, cutoff, env)?;

        let output_type_arity = self.asserted_output_type_arity();

        let output_type =
            self.output_type
                .apply_replacer(replacer, cutoff + output_type_arity, env)?;

        let cases = self.cases.apply_replacer(replacer, cutoff, env)?;

        Ok(MatchCore {
            matchee,
            output_type_selector_field_reads: self.output_type_selector_field_reads.clone(),
            output_type_matchee_param_name: self.output_type_matchee_param_name.clone(),
            output_type,
            cases,
        }
        .wrap_core(env))
    }
}

impl ApplyDebReplacer for SharedMatchCases {
    type Output = SharedMatchCases;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        if self.deb_set.reach() <= cutoff {
            return Ok(self.clone());
        }

        Ok(self
            .iter()
            .map(|case| {
                let case_arity = case.field_reads.len();

                let output = case
                    .output
                    .apply_replacer(replacer, cutoff + case_arity, env)?;

                let node = MatchCase {
                    asserted_variant_name: case.asserted_variant_name.clone(),
                    field_reads: case.field_reads.clone(),
                    output,
                };

                Ok(node)
            })
            .collect::<Result<Vec<_>, _>>()?
            .wrap_core(env))
    }
}

impl ApplyDebReplacer for Call {
    type Output = Term;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let callee = self.callee.apply_replacer(replacer, cutoff, env)?;

        let args = self.args.apply_replacer(replacer, cutoff, env)?;

        Ok(CallCore { callee, args }.simplify_if_niladic(env))
    }
}

impl ApplyDebReplacer for Stub {
    type Output = SharedStub;

    fn apply_replacer<R: DebReplacer>(
        &self,
        replacer: R,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self::Output, R::Error> {
        let type_ = self.type_.apply_replacer(replacer, cutoff, env)?;

        Ok(StubCore { type_ }.wrap_core(env))
    }
}

trait StaticUnwrap {
    type Output;

    fn static_unwrap(self) -> Self::Output;
}

impl<T> StaticUnwrap for Result<T, Infallible> {
    type Output = T;

    fn static_unwrap(self) -> T {
        match self {
            Ok(v) => v,
        }
    }
}
