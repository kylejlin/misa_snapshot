use crate::internal_prelude::*;

pub use normalize::normalize_unchecked_i_know_what_im_doing;
pub(crate) use normalize::*;
mod normalize;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Normalized<T> {
    inner: T,
}

pub type NormalizedTerm = Normalized<Term>;
pub type NormalizedVconDefs = Normalized<SharedVconDefs>;
pub type NormalizedMatchCases = Normalized<SharedMatchCases>;
pub type NormalizedParams = Normalized<SharedParams>;
pub type NormalizedArgs = Normalized<SharedArgs>;

impl<T> Normalized<T> {
    pub fn inner(&self) -> &T {
        &self.inner
    }

    pub fn into_inner(self) -> T {
        self.inner
    }

    pub fn unchecked_new(inner: T) -> Self {
        Self { inner }
    }

    pub fn as_ref(&self) -> Normalized<&T> {
        (&self.inner).mark_as_normalized_unchecked()
    }
}

impl<T> Normalized<&T>
where
    T: Clone,
{
    pub fn cloned(self) -> Normalized<T> {
        self.inner.clone().mark_as_normalized_unchecked()
    }
}

impl<T> Debug for Normalized<T>
where
    T: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.inner, f)
    }
}

trait MarkAsNormalizedUnchecked {
    fn mark_as_normalized_unchecked(self) -> Normalized<Self>
    where
        Self: Sized,
    {
        Normalized { inner: self }
    }
}

impl<T> MarkAsNormalizedUnchecked for T {}

impl<T> UpshiftDebs for Normalized<T>
where
    T: UpshiftDebs<Out = T>,
{
    type Out = Self;

    fn upshift_debs_with_cutoff(&self, amount: usize, cutoff: usize, env: &mut Env) -> Self {
        self.inner()
            .upshift_debs_with_cutoff(amount, cutoff, env)
            .mark_as_normalized_unchecked()
    }
}

impl<T> TryDownshiftDebs for Normalized<T>
where
    T: TryDownshiftDebs<Out = T>,
{
    type Out = Self;

    fn try_downshift_debs_with_cutoff(
        &self,
        amount: usize,
        cutoff: usize,
        env: &mut Env,
    ) -> Result<Self, DebTooSmallToDownshiftError> {
        Ok(self
            .inner()
            .try_downshift_debs_with_cutoff(amount, cutoff, env)?
            .mark_as_normalized_unchecked())
    }
}

impl<T> UpcastIntoTerm for Normalized<T>
where
    T: UpcastIntoTerm<Out = Term>,
{
    type Out = NormalizedTerm;

    fn upcast(self) -> Self::Out {
        self.into_inner().upcast().mark_as_normalized_unchecked()
    }
}

impl<T> WrapCore for Normalized<T>
where
    T: WrapCore,
{
    type Output = Normalized<T::Output>;

    fn wrap_core(self, env: &mut Env) -> Self::Output {
        self.into_inner()
            .wrap_core(env)
            .mark_as_normalized_unchecked()
    }
}

pub use compose::*;
mod compose {
    use super::*;

    impl SharedDeb {
        pub fn into_normalized(self) -> Normalized<Self> {
            self.mark_as_normalized_unchecked()
        }
    }

    impl SharedUniverse {
        pub fn into_normalized(self) -> Normalized<Self> {
            self.mark_as_normalized_unchecked()
        }

        pub fn to_normalized(&self) -> Normalized<&Self> {
            self.mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedIndBuilder {
        pub tags: Normalized<SharedArgs>,
        pub hard_name: HardName,
        pub selector_params: Normalized<SharedParams>,
        pub universe: SharedUniverse,
        pub recursor_name: SoftName,
        pub vcon_defs: Normalized<SharedVconDefs>,
    }

    impl NormalizedIndBuilder {
        pub fn build(self, env: &mut Env) -> Normalized<SharedInd> {
            IndCore {
                tags: self.tags.into_inner(),
                hard_name: self.hard_name,
                selector_params: self.selector_params.into_inner(),
                universe: self.universe,
                recursor_name: self.recursor_name,
                vcon_defs: self.vcon_defs.into_inner(),
            }
            .wrap_core(env)
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedVconBuilder {
        pub variant_index: usize,
        pub asserted_variant_name: HardName,
        pub type_family: NormalizedTerm,
    }

    impl NormalizedVconBuilder {
        pub fn build(self, env: &mut Env) -> Normalized<SharedVcon> {
            VconCore {
                variant_index: self.variant_index,
                asserted_variant_name: self.asserted_variant_name,
                type_family: self.type_family.into_inner(),
            }
            .wrap_core(env)
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedForallBuilder {
        pub params: Normalized<SharedParams>,
        pub output_type: NormalizedTerm,
    }

    impl NormalizedForallBuilder {
        pub fn build(self, env: &mut Env) -> NormalizedTerm {
            ForallCore {
                params: self.params.into_inner(),
                output_type: self.output_type.into_inner(),
            }
            .simplify_if_niladic(env)
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedFuncBuilder {
        pub params: Normalized<SharedParams>,
        pub decreasing_index: Option<usize>,
        pub output_type: NormalizedTerm,
        pub recursor_name: SoftName,
        pub output: NormalizedTerm,
    }

    impl NormalizedFuncBuilder {
        pub fn build(self, env: &mut Env) -> NormalizedTerm {
            if self.params.inner.is_empty() {
                // Downshift by 1 to account for the recursor.
                return self.output.try_downshift_debs(1, env).unwrap();
            }

            FuncCore {
                params: self.params.into_inner(),
                decreasing_index: self.decreasing_index,
                output_type: self.output_type.into_inner(),
                recursor_name: self.recursor_name,
                output: self.output.into_inner(),
            }
            .wrap_core(env)
            .upcast()
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedStubBuilder {
        pub type_: NormalizedTerm,
    }

    impl NormalizedStubBuilder {
        pub fn build(self, env: &mut Env) -> Normalized<SharedStub> {
            StubCore {
                type_: self.type_.into_inner(),
            }
            .wrap_core(env)
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedVconDefBuilder {
        pub variant_name: HardName,
        pub params: Normalized<SharedParams>,
        pub selector_args: Normalized<SharedArgs>,
    }

    impl NormalizedVconDefBuilder {
        pub fn build(self) -> Normalized<VconDef> {
            VconDef {
                variant_name: self.variant_name,
                params: self.params.into_inner(),
                selector_args: self.selector_args.into_inner(),
            }
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedMatchCaseBuilder {
        pub asserted_variant_name: HardName,
        pub field_reads: SharedFieldReads,
        pub output: NormalizedTerm,
    }

    impl NormalizedMatchCaseBuilder {
        pub fn build(self) -> Normalized<MatchCase> {
            MatchCase {
                asserted_variant_name: self.asserted_variant_name,
                field_reads: self.field_reads,
                output: self.output.into_inner(),
            }
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedParamBuilder {
        pub label: HardName,
        pub name: SoftName,
        pub type_: NormalizedTerm,
    }

    impl NormalizedParamBuilder {
        pub fn build(self) -> Normalized<Param> {
            Param {
                label: self.label,
                name: self.name,
                type_: self.type_.into_inner(),
            }
            .mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedArgBuilder {
        pub asserted_label: HardName,
        pub value: NormalizedTerm,
    }

    impl NormalizedArgBuilder {
        pub fn build(self) -> Normalized<Arg> {
            Arg {
                asserted_label: self.asserted_label,
                value: self.value.into_inner(),
            }
            .mark_as_normalized_unchecked()
        }
    }

    pub struct NormalizedVconDefsBuilder<I>(pub I);

    impl<I> NormalizedVconDefsBuilder<I> {
        pub fn build(self, env: &mut Env) -> Normalized<SharedVconDefs>
        where
            I: IntoIterator<Item = Normalized<VconDef>>,
        {
            let core: VconDefsCore = self.0.into_iter().map(|v| v.into_inner()).collect();
            core.wrap_core(env).mark_as_normalized_unchecked()
        }
    }

    pub struct NormalizedMatchCasesBuilder<I>(pub I);

    impl<I> NormalizedMatchCasesBuilder<I> {
        pub fn build(self, env: &mut Env) -> Normalized<SharedMatchCases>
        where
            I: IntoIterator<Item = Normalized<MatchCase>>,
        {
            let core: MatchCasesCore = self.0.into_iter().map(|v| v.into_inner()).collect();
            core.wrap_core(env).mark_as_normalized_unchecked()
        }
    }

    pub struct NormalizedParamsBuilder<I>(pub I);

    impl<I> NormalizedParamsBuilder<I> {
        pub fn build(self, env: &mut Env) -> Normalized<SharedParams>
        where
            I: IntoIterator<Item = Normalized<Param>>,
        {
            let core: ParamsCore = self.0.into_iter().map(|v| v.into_inner()).collect();
            core.wrap_core(env).mark_as_normalized_unchecked()
        }
    }

    pub struct NormalizedArgsBuilder<I>(pub I);

    impl<I> NormalizedArgsBuilder<I> {
        pub fn build_core(self) -> Normalized<ArgsCore>
        where
            I: IntoIterator<Item = Normalized<Arg>>,
        {
            let core: ArgsCore = self.0.into_iter().map(|v| v.into_inner()).collect();
            core.mark_as_normalized_unchecked()
        }
    }

    // TODO: Replace ther other `fn build(self, env)` with `fn build_core(self)`.

    impl Env {
        pub fn normalized_empty_vcon_def_sequence(&mut self) -> NormalizedVconDefs {
            self.empty_vcon_def_sequence()
                .mark_as_normalized_unchecked()
        }

        pub fn normalized_empty_match_case_sequence(&mut self) -> NormalizedMatchCases {
            self.empty_match_case_sequence()
                .mark_as_normalized_unchecked()
        }

        pub fn normalized_empty_param_sequence(&mut self) -> NormalizedParams {
            self.empty_param_sequence().mark_as_normalized_unchecked()
        }

        pub fn normalized_empty_arg_sequence(&mut self) -> NormalizedArgs {
            self.empty_arg_sequence().mark_as_normalized_unchecked()
        }
    }

    #[derive(Clone)]
    pub struct NormalizedIndCallBuilder {
        pub callee: Normalized<SharedInd>,
        pub args: Normalized<SharedArgs>,
    }

    impl NormalizedIndCallBuilder {
        pub fn simplify_if_niladic(self, env: &mut Env) -> NormalizedTerm {
            CallCore {
                callee: self.callee.upcast().into_inner(),
                args: self.args.into_inner(),
            }
            .simplify_if_niladic(env)
            .mark_as_normalized_unchecked()
        }
    }
}

mod decompose {
    use super::*;

    impl<'a> Normalized<&'a Term> {
        pub fn as_deb(self) -> Option<Normalized<&'a SharedDeb>> {
            Some(self.inner().as_deb()?.mark_as_normalized_unchecked())
        }

        pub fn as_universe(self) -> Option<Normalized<&'a SharedUniverse>> {
            Some(self.inner().as_universe()?.mark_as_normalized_unchecked())
        }

        pub fn as_ind(self) -> Option<Normalized<&'a SharedInd>> {
            Some(self.inner().as_ind()?.mark_as_normalized_unchecked())
        }

        pub fn as_vcon(self) -> Option<Normalized<&'a SharedVcon>> {
            Some(self.inner().as_vcon()?.mark_as_normalized_unchecked())
        }

        pub fn as_forall(self) -> Option<Normalized<&'a SharedForall>> {
            Some(self.inner().as_forall()?.mark_as_normalized_unchecked())
        }

        pub fn as_func(self) -> Option<Normalized<&'a SharedFunc>> {
            Some(self.inner().as_func()?.mark_as_normalized_unchecked())
        }

        pub fn as_match(self) -> Option<Normalized<&'a SharedMatch>> {
            Some(self.inner().as_match()?.mark_as_normalized_unchecked())
        }

        pub fn as_call(self) -> Option<Normalized<&'a SharedCall>> {
            Some(self.inner().as_call()?.mark_as_normalized_unchecked())
        }

        pub fn as_stub(self) -> Option<Normalized<&'a SharedStub>> {
            Some(self.inner().as_stub()?.mark_as_normalized_unchecked())
        }
    }

    impl<'a> Normalized<&'a SharedInd> {
        pub fn tags(self) -> Normalized<&'a SharedArgs> {
            (&self.inner().tags).mark_as_normalized_unchecked()
        }

        pub fn selector_params(self) -> Normalized<&'a SharedParams> {
            (&self.inner().selector_params).mark_as_normalized_unchecked()
        }

        pub fn vcon_defs(self) -> Normalized<&'a SharedVconDefs> {
            (&self.inner().vcon_defs).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a SharedVcon> {
        pub fn type_family(self) -> Normalized<&'a Term> {
            (&self.inner().type_family).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a SharedForall> {
        pub fn params(self) -> Normalized<&'a SharedParams> {
            (&self.inner().params).mark_as_normalized_unchecked()
        }

        pub fn output_type(self) -> Normalized<&'a Term> {
            (&self.inner().output_type).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a SharedFunc> {
        pub fn params(self) -> Normalized<&'a SharedParams> {
            (&self.inner().params).mark_as_normalized_unchecked()
        }

        pub fn output_type(self) -> Normalized<&'a Term> {
            (&self.inner().output_type).mark_as_normalized_unchecked()
        }

        pub fn output(self) -> Normalized<&'a Term> {
            (&self.inner().output).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a SharedMatch> {
        pub fn matchee(self) -> Normalized<&'a Term> {
            (&self.inner().matchee).mark_as_normalized_unchecked()
        }

        pub fn output_type(self) -> Normalized<&'a Term> {
            (&self.inner().output_type).mark_as_normalized_unchecked()
        }

        pub fn cases(self) -> Normalized<&'a SharedMatchCases> {
            (&self.inner().cases).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a SharedCall> {
        pub fn callee(self) -> Normalized<&'a Term> {
            (&self.inner().callee).mark_as_normalized_unchecked()
        }

        pub fn args(self) -> Normalized<&'a SharedArgs> {
            (&self.inner().args).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a SharedStub> {
        pub fn type_(self) -> Normalized<&'a Term> {
            (&self.inner().type_).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a VconDef> {
        pub fn params(self) -> Normalized<&'a SharedParams> {
            (&self.inner().params).mark_as_normalized_unchecked()
        }

        pub fn selector_args(self) -> Normalized<&'a SharedArgs> {
            (&self.inner().selector_args).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a MatchCase> {
        pub fn output(self) -> Normalized<&'a Term> {
            (&self.inner().output).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a Param> {
        pub fn type_(self) -> Normalized<&'a Term> {
            (&self.inner().type_).mark_as_normalized_unchecked()
        }
    }

    impl<'a> Normalized<&'a Arg> {
        pub fn value(self) -> Normalized<&'a Term> {
            (&self.inner().value).mark_as_normalized_unchecked()
        }
    }

    pub struct NormalizedSequenceIterator<S> {
        sequence: S,
        next_index: usize,
    }

    macro_rules! impl_sequence {
        ($Sequence:ty, $Item:ty) => {
            impl<'a> Normalized<&'a $Sequence> {
                pub fn len(self) -> usize {
                    self.inner().len()
                }

                pub fn get(self, index: usize) -> Option<Normalized<&'a $Item>> {
                    let item = self.inner().get(index)?;
                    Some(item.mark_as_normalized_unchecked())
                }
            }

            impl<'a> Iterator for NormalizedSequenceIterator<Normalized<&'a $Sequence>> {
                type Item = Normalized<&'a $Item>;

                fn next(&mut self) -> Option<Self::Item> {
                    let item = self.sequence.get(self.next_index)?;
                    self.next_index += 1;
                    Some(item)
                }

                fn size_hint(&self) -> (usize, Option<usize>) {
                    let n = self.remaining_item_count();
                    (n, Some(n))
                }
            }

            impl<'a> ExactSizeIterator for NormalizedSequenceIterator<Normalized<&'a $Sequence>> {}

            impl NormalizedSequenceIterator<Normalized<&$Sequence>> {
                fn remaining_item_count(&self) -> usize {
                    self.sequence.len().saturating_sub(self.next_index)
                }
            }

            impl<'a> IntoIterator for Normalized<&'a $Sequence> {
                type IntoIter = NormalizedSequenceIterator<Self>;
                type Item = Normalized<&'a $Item>;

                fn into_iter(self) -> Self::IntoIter {
                    NormalizedSequenceIterator {
                        sequence: self,
                        next_index: 0,
                    }
                }
            }
        };
    }

    impl_sequence!(SharedVconDefs, VconDef);
    impl_sequence!(SharedMatchCases, MatchCase);
    impl_sequence!(SharedParams, Param);
    impl_sequence!(SharedArgs, Arg);
}

mod formatting {
    use super::*;

    impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, &NormalizedTerm>
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            self.without_context
                .as_ref()
                .with_non_printed_context(self.context)
                .fmt_with_params(fmt_params, f)
        }
    }
    impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, Normalized<&Term>>
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            self.without_context
                .into_inner()
                .with_non_printed_context(self.context)
                .fmt_with_params(fmt_params, f)
        }
    }

    impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, &Normalized<SharedInd>>
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a SharedInd>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            self.without_context
                .as_ref()
                .with_non_printed_context(self.context)
                .fmt_with_params(fmt_params, f)
        }
    }
    impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, Normalized<&SharedInd>>
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a SharedInd>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            self.without_context
                .into_inner()
                .with_non_printed_context(self.context)
                .fmt_with_params(fmt_params, f)
        }
    }
}
