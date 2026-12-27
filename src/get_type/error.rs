use super::*;

#[derive(Clone)]
pub enum TypeError {
    BadDeb(BadDebError),
    ExpectedTypeButGotNontype(ExpectedTypeButGotNontypeError),
    InconsistentUniverse(InconsistentUniverseError),
    WrongType(WrongTypeError),
    WrongArgLabels(WrongArgLabelsError),
    NonStrictlyPositiveIndRecursorInVconDefParam(NonStrictlyPositiveIndRecursorInVconDefParamError),
    IndRecursorInVconDefSelectorArg(IndRecursorInVconDefSelectorArgError),
    VconTypeFamilyWasNotInd(VconTypeFamilyWasNotIndError),
    BadVariantIndex(BadVariantIndexError),
    WrongVconVariantName(WrongVconVariantNameError),
    BadDecreasingIndex(BadDecreasingIndexError),
    IllegalFuncRecursorOccurrence(IllegalFuncRecursorOccurrenceError),
    NonInductiveMatcheeType(NonInductiveMatcheeTypeError),
    WrongMatchCaseVariantNames(WrongMatchCaseVariantNamesError),
    WrongMatchOutputTypeSelectorFieldReadLabels(WrongMatchOutputTypeSelectorFieldReadLabelsError),
    WrongMatchCaseFieldReadLabels(WrongMatchCaseFieldReadLabelsError),
    InconsistentErasability(InconsistentErasabilityError),
    UncallableCalleeType(UncallableCalleeTypeError),
}

#[derive(Clone)]
pub struct BadDebError {
    pub bad_deb: WithDebContext<PavedDeb>,
}

impl From<BadDebError> for TypeError {
    fn from(err: BadDebError) -> Self {
        TypeError::BadDeb(err)
    }
}

#[derive(Clone)]
pub struct ExpectedTypeButGotNontypeError {
    pub judgment: Judgment,
}

impl From<ExpectedTypeButGotNontypeError> for TypeError {
    fn from(err: ExpectedTypeButGotNontypeError) -> Self {
        TypeError::ExpectedTypeButGotNontype(err)
    }
}

#[derive(Clone)]
pub struct InconsistentUniverseError {
    pub param: WithDebContext<PavedParam>,
    pub param_type_type: SharedUniverse,
    pub ind: WithDebContext<PavedInd>,
}

impl From<InconsistentUniverseError> for TypeError {
    fn from(err: InconsistentUniverseError) -> Self {
        TypeError::InconsistentUniverse(err)
    }
}

#[derive(Clone)]
pub struct WrongTypeError {
    pub judgment: Judgment,
    pub expected_type: WithDebContext<NormalizedType>,
    pub diff: Diff,
}

impl From<WrongTypeError> for TypeError {
    fn from(err: WrongTypeError) -> Self {
        TypeError::WrongType(err)
    }
}

#[derive(Clone)]
pub struct WrongArgLabelsError {
    pub args: WithDebContext<PavedArgs>,
    pub correct_labels: Vec<HardName>,
}

impl From<WrongArgLabelsError> for TypeError {
    fn from(err: WrongArgLabelsError) -> Self {
        TypeError::WrongArgLabels(err)
    }
}

#[derive(Clone)]
pub struct NonStrictlyPositiveIndRecursorInVconDefParamError {
    pub original_param: WithDebContext<PavedParam>,
    pub normalized_param_type: WithDebContext<NormalizedType>,
    pub illegal_recursor_occurrences_relative_to_normalized_param_type: Vec<PavedDeb>,
}

impl From<NonStrictlyPositiveIndRecursorInVconDefParamError> for TypeError {
    fn from(err: NonStrictlyPositiveIndRecursorInVconDefParamError) -> Self {
        TypeError::NonStrictlyPositiveIndRecursorInVconDefParam(err)
    }
}

#[derive(Clone)]
pub struct IndRecursorInVconDefSelectorArgError {
    pub original_arg: WithDebContext<PavedArg>,
    pub normalized_arg_value: WithDebContext<NormalizedTerm>,
    pub illegal_recursor_occurrences_relative_to_normalized_param_type: Vec<PavedDeb>,
}

impl From<IndRecursorInVconDefSelectorArgError> for TypeError {
    fn from(err: IndRecursorInVconDefSelectorArgError) -> Self {
        TypeError::IndRecursorInVconDefSelectorArg(err)
    }
}

#[derive(Clone)]
pub struct VconTypeFamilyWasNotIndError {
    pub vcon: WithDebContext<PavedVcon>,
    pub normalized_type_family: WithDebContext<NormalizedTerm>,
}

impl From<VconTypeFamilyWasNotIndError> for TypeError {
    fn from(err: VconTypeFamilyWasNotIndError) -> Self {
        TypeError::VconTypeFamilyWasNotInd(err)
    }
}

#[derive(Clone)]
pub struct BadVariantIndexError {
    pub vcon: WithDebContext<PavedVcon>,
    pub normalized_type_family: WithDebContext<Normalized<SharedInd>>,
}

impl From<BadVariantIndexError> for TypeError {
    fn from(err: BadVariantIndexError) -> Self {
        TypeError::BadVariantIndex(err)
    }
}

#[derive(Clone)]
pub struct WrongVconVariantNameError {
    pub vcon: WithDebContext<PavedVcon>,
    pub normalized_type_family: WithDebContext<Normalized<SharedInd>>,
}

impl From<WrongVconVariantNameError> for TypeError {
    fn from(err: WrongVconVariantNameError) -> Self {
        TypeError::WrongVconVariantName(err)
    }
}

#[derive(Clone)]
pub struct BadDecreasingIndexError {
    pub func: WithDebContext<PavedFunc>,
}

impl From<BadDecreasingIndexError> for TypeError {
    fn from(err: BadDecreasingIndexError) -> Self {
        TypeError::BadDecreasingIndex(err)
    }
}

#[derive(Clone)]
pub struct IllegalFuncRecursorOccurrenceError {
    pub func: WithDebContext<PavedFunc>,
    pub normalized_output: WithDebContext<NormalizedTerm>,
    pub illegal_func_recursor_occurences_relative_to_normalized_output:
        Vec<IllegalFuncRecursorOccurrence>,
}

impl From<IllegalFuncRecursorOccurrenceError> for TypeError {
    fn from(err: IllegalFuncRecursorOccurrenceError) -> Self {
        TypeError::IllegalFuncRecursorOccurrence(err)
    }
}

#[derive(Clone)]
pub struct NonInductiveMatcheeTypeError {
    pub matchee_judgment: Judgment,
}

impl From<NonInductiveMatcheeTypeError> for TypeError {
    fn from(err: NonInductiveMatcheeTypeError) -> Self {
        TypeError::NonInductiveMatcheeType(err)
    }
}

#[derive(Clone)]
pub struct WrongMatchCaseVariantNamesError {
    pub matchee_judgment: Judgment<NormalizedInductiveType>,
    pub asserted_variant_names: Vec<HardName>,
    pub correct_variant_names: Vec<HardName>,
}

impl From<WrongMatchCaseVariantNamesError> for TypeError {
    fn from(err: WrongMatchCaseVariantNamesError) -> Self {
        TypeError::WrongMatchCaseVariantNames(err)
    }
}

#[derive(Clone)]
pub struct WrongMatchOutputTypeSelectorFieldReadLabelsError {
    pub matchee_judgment: Judgment<NormalizedInductiveType>,
    pub field_reads: PavedFieldReads,
    pub correct_labels: Vec<HardName>,
}

impl From<WrongMatchOutputTypeSelectorFieldReadLabelsError> for TypeError {
    fn from(err: WrongMatchOutputTypeSelectorFieldReadLabelsError) -> Self {
        TypeError::WrongMatchOutputTypeSelectorFieldReadLabels(err)
    }
}

#[derive(Clone)]
pub struct WrongMatchCaseFieldReadLabelsError {
    pub matchee_judgment: Judgment<NormalizedInductiveType>,
    pub case_index: usize,
    pub case_field_reads: PavedFieldReads,
    pub correct_labels: Vec<HardName>,
}

impl From<WrongMatchCaseFieldReadLabelsError> for TypeError {
    fn from(err: WrongMatchCaseFieldReadLabelsError) -> Self {
        TypeError::WrongMatchCaseFieldReadLabels(err)
    }
}

#[derive(Clone)]
pub struct InconsistentErasabilityError {
    pub matchee_judgment: Judgment<NormalizedInductiveType>,
    pub match_output_type: WithDebContext<NormalizedType>,
    pub match_output_type_type: SharedUniverse,
}

impl From<InconsistentErasabilityError> for TypeError {
    fn from(err: InconsistentErasabilityError) -> Self {
        TypeError::InconsistentErasability(err)
    }
}

#[derive(Clone)]
pub struct UncallableCalleeTypeError {
    pub call: WithDebContext<PavedCall>,
    pub callee_judgment: Judgment,
}

impl From<UncallableCalleeTypeError> for TypeError {
    fn from(err: UncallableCalleeTypeError) -> Self {
        TypeError::UncallableCalleeType(err)
    }
}

pub use wrong_match_case_variant_names_or_wrong_output_type_selector_field_read_labels_error::*;
mod wrong_match_case_variant_names_or_wrong_output_type_selector_field_read_labels_error {
    use super::*;

    #[derive(Clone)]
    pub enum WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError {
        WrongMatchCaseVariantNames(WrongMatchCaseVariantNamesError),
        WrongMatchOutputTypeSelectorFieldReadLabels(
            WrongMatchOutputTypeSelectorFieldReadLabelsError,
        ),
    }

    impl From<WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError>
        for TypeError
    {
        fn from(
            value: WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError,
        ) -> Self {
            use WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError as E;
            match value {
                E::WrongMatchCaseVariantNames(e) => e.into(),
                E::WrongMatchOutputTypeSelectorFieldReadLabels(e) => e.into(),
            }
        }
    }

    impl From<WrongMatchCaseVariantNamesError>
        for WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError
    {
        fn from(value: WrongMatchCaseVariantNamesError) -> Self {
            Self::WrongMatchCaseVariantNames(value)
        }
    }

    impl From<WrongMatchOutputTypeSelectorFieldReadLabelsError>
        for WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError
    {
        fn from(value: WrongMatchOutputTypeSelectorFieldReadLabelsError) -> Self {
            Self::WrongMatchOutputTypeSelectorFieldReadLabels(value)
        }
    }
}

mod formatting {
    use super::*;

    impl<F> FormatWithParams<F> for TypeError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            match self {
                TypeError::BadDeb(err) => err.fmt_with_params(fmt_params, f),
                TypeError::ExpectedTypeButGotNontype(err) => err.fmt_with_params(fmt_params, f),
                TypeError::InconsistentUniverse(err) => err.fmt_with_params(fmt_params, f),
                TypeError::WrongType(err) => err.fmt_with_params(fmt_params, f),
                TypeError::WrongArgLabels(err) => err.fmt_with_params(fmt_params, f),
                TypeError::NonStrictlyPositiveIndRecursorInVconDefParam(err) => {
                    err.fmt_with_params(fmt_params, f)
                }
                TypeError::IndRecursorInVconDefSelectorArg(err) => {
                    err.fmt_with_params(fmt_params, f)
                }
                TypeError::VconTypeFamilyWasNotInd(err) => err.fmt_with_params(fmt_params, f),
                TypeError::BadVariantIndex(err) => err.fmt_with_params(fmt_params, f),
                TypeError::WrongVconVariantName(err) => err.fmt_with_params(fmt_params, f),
                TypeError::BadDecreasingIndex(err) => err.fmt_with_params(fmt_params, f),
                TypeError::IllegalFuncRecursorOccurrence(err) => err.fmt_with_params(fmt_params, f),
                TypeError::NonInductiveMatcheeType(err) => err.fmt_with_params(fmt_params, f),
                TypeError::WrongMatchCaseVariantNames(err) => err.fmt_with_params(fmt_params, f),
                TypeError::WrongMatchOutputTypeSelectorFieldReadLabels(err) => {
                    err.fmt_with_params(fmt_params, f)
                }
                TypeError::WrongMatchCaseFieldReadLabels(err) => err.fmt_with_params(fmt_params, f),
                TypeError::InconsistentErasability(err) => err.fmt_with_params(fmt_params, f),
                TypeError::UncallableCalleeType(err) => err.fmt_with_params(fmt_params, f),
            }
        }
    }

    impl<F> FormatWithParams<F>
        for WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            use WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError as E;
            match self {
                E::WrongMatchCaseVariantNames(e) => e.fmt_with_params(fmt_params, f),
                E::WrongMatchOutputTypeSelectorFieldReadLabels(e) => {
                    e.fmt_with_params(fmt_params, f)
                }
            }
        }
    }

    impl<F> FormatWithParams<F> for BadDebError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let BadDebError { bad_deb } = self;

            f.debug_struct("TypeError::BadDeb")
                .field(
                    "deb",
                    &bad_deb.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for ExpectedTypeButGotNontypeError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let ExpectedTypeButGotNontypeError { judgment } = self;

            f.debug_struct("TypeError::ExpectedTypeButGotNontype")
                .field("judgment", &judgment.with_fmt_params(fmt_params))
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for InconsistentUniverseError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let InconsistentUniverseError {
                param,
                param_type_type,
                ind,
            } = self;

            f.debug_struct("TypeError::InconsistentUniverse")
                .field(
                    "param",
                    &param.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "param_type_type",
                    &param_type_type.with_fmt_params(fmt_params.project()),
                )
                .field(
                    "ind",
                    &ind.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for WrongTypeError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let WrongTypeError {
                judgment,
                expected_type,
                diff,
            } = self;

            f.debug_struct("TypeError::WrongType")
                .field("judgment", &judgment.with_fmt_params(fmt_params))
                .field(
                    "expected_type",
                    &expected_type.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .field("diff", diff)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for WrongArgLabelsError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let WrongArgLabelsError {
                args,
                correct_labels,
            } = self;

            f.debug_struct("TypeError::WrongArgLabels")
                .field(
                    "args",
                    &args.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field("correct_labels", correct_labels)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for NonStrictlyPositiveIndRecursorInVconDefParamError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let NonStrictlyPositiveIndRecursorInVconDefParamError {
                original_param,
                normalized_param_type,
                illegal_recursor_occurrences_relative_to_normalized_param_type,
            } = self;

            f.debug_struct("TypeError::NonStrictlyPositiveIndRecursorInVconDefParam")
                .field(
                    "original_param",
                    &original_param.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "normalized_param_type",
                    &normalized_param_type.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .field(
                    "illegal_recursor_occurrences",
                    &PrintPaths(
                        illegal_recursor_occurrences_relative_to_normalized_param_type.as_slice(),
                    )
                    .with_fmt_params(fmt_params.project()),
                )
                .finish()
        }
    }

    struct PrintPaths<T>(T);

    impl<F> FormatWithParams<F> for PrintPaths<&[PavedDeb]>
    where
        F: Copy,
        for<'a> NodePathFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let mut list = f.debug_list();

            for paved_deb in self.0 {
                list.entry(
                    &paved_deb
                        .path
                        .as_path_ref()
                        .with_fmt_params(fmt_params.project()),
                );
            }

            list.finish()
        }
    }

    impl<F> FormatWithParams<F> for IndRecursorInVconDefSelectorArgError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let IndRecursorInVconDefSelectorArgError {
                original_arg,
                normalized_arg_value,
                illegal_recursor_occurrences_relative_to_normalized_param_type,
            } = self;

            f.debug_struct("TypeError::IndRecursorInVconDefSelectorArg")
                .field(
                    "original_arg",
                    &original_arg.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "normalized_arg_value",
                    &normalized_arg_value.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .field(
                    "illegal_recursor_occurrences",
                    &PrintPaths(
                        illegal_recursor_occurrences_relative_to_normalized_param_type.as_slice(),
                    )
                    .with_fmt_params(fmt_params.project()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for VconTypeFamilyWasNotIndError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let VconTypeFamilyWasNotIndError {
                vcon,
                normalized_type_family,
            } = self;

            f.debug_struct("TypeError::VconTypeFamilyWasNotInd")
                .field(
                    "vcon",
                    &vcon.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "normalized_type_family",
                    &normalized_type_family.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for BadVariantIndexError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let BadVariantIndexError {
                vcon,
                normalized_type_family,
            } = self;

            f.debug_struct("TypeError::BadVariantIndex")
                .field(
                    "vcon",
                    &vcon.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "normalized_type_family",
                    &normalized_type_family.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for WrongVconVariantNameError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let WrongVconVariantNameError {
                vcon,
                normalized_type_family,
            } = self;

            f.debug_struct("TypeError::WrongVconVariantName")
                .field(
                    "vcon",
                    &vcon.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "normalized_type_family",
                    &normalized_type_family.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for BadDecreasingIndexError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let BadDecreasingIndexError { func } = self;

            f.debug_struct("TypeError::BadDecreasingIndex")
                .field(
                    "func",
                    &func.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for IllegalFuncRecursorOccurrenceError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let IllegalFuncRecursorOccurrenceError {
                func,
                normalized_output,
                illegal_func_recursor_occurences_relative_to_normalized_output,
            } = self;

            f.debug_struct("TypeError::IllegalFuncRecursorOccurrence")
                .field(
                    "func",
                    &func.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "normalized_output",
                    &normalized_output.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .field(
                    "illegal_func_recursor_occurences",
                    &PrintPaths(
                        illegal_func_recursor_occurences_relative_to_normalized_output.as_slice(),
                    )
                    .with_fmt_params(fmt_params.project()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for PrintPaths<&[IllegalFuncRecursorOccurrence]>
    where
        F: Copy,
        for<'a> NodePathFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let mut list = f.debug_list();

            for occurrence in self.0 {
                list.entry(&PrintPaths(occurrence).with_fmt_params(fmt_params));
            }

            list.finish()
        }
    }

    impl<F> FormatWithParams<F> for PrintPaths<&IllegalFuncRecursorOccurrence>
    where
        F: Copy,
        for<'a> NodePathFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            match self.0 {
                IllegalFuncRecursorOccurrence::FuncRecursorNotCallee(paved_deb) => f
                    .debug_tuple("IllegalFuncRecursorOccurrence::FuncRecursorNotCallee")
                    .field(
                        &paved_deb
                            .path
                            .as_path_ref()
                            .with_fmt_params(fmt_params.project()),
                    )
                    .finish(),

                IllegalFuncRecursorOccurrence::FuncRecursorInNonRecursiveFunc(paved_deb) => f
                    .debug_tuple("IllegalFuncRecursorOccurrence::FuncRecursorInNonRecursiveFunc")
                    .field(
                        &paved_deb
                            .path
                            .as_path_ref()
                            .with_fmt_params(fmt_params.project()),
                    )
                    .finish(),

                IllegalFuncRecursorOccurrence::FuncRecursorCalledWithNonSmallerArg {
                    func_recursor,
                    arg,
                } => f
                    .debug_struct(
                        "IllegalFuncRecursorOccurrence::FuncRecursorCalledWithNonSmallerArg",
                    )
                    .field(
                        "func_recursor",
                        &func_recursor
                            .path
                            .as_path_ref()
                            .with_fmt_params(fmt_params.project()),
                    )
                    .field(
                        "arg",
                        &arg.path.as_path_ref().with_fmt_params(fmt_params.project()),
                    )
                    .finish(),
            }
        }
    }

    impl<F> FormatWithParams<F> for NonInductiveMatcheeTypeError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let NonInductiveMatcheeTypeError { matchee_judgment } = self;

            f.debug_struct("TypeError::NonInductiveMatcheeType")
                .field(
                    "matchee_judgment",
                    &matchee_judgment.with_fmt_params(fmt_params),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for WrongMatchCaseVariantNamesError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let WrongMatchCaseVariantNamesError {
                matchee_judgment,
                asserted_variant_names,
                correct_variant_names,
            } = self;

            f.debug_struct("TypeError::WrongMatchCaseVariantNames")
                .field(
                    "matchee_judgment",
                    &matchee_judgment.with_fmt_params(fmt_params),
                )
                .field("asserted_variant_names", asserted_variant_names)
                .field("correct_variant_names", correct_variant_names)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for WrongMatchOutputTypeSelectorFieldReadLabelsError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let WrongMatchOutputTypeSelectorFieldReadLabelsError {
                matchee_judgment,
                field_reads,
                correct_labels,
            } = self;

            f.debug_struct("TypeError::WrongMatchOutputTypeSelectorFieldReadLabels")
                .field(
                    "matchee_judgment",
                    &matchee_judgment.with_fmt_params(fmt_params),
                )
                .field("field_reads", &field_reads.with_fmt_params(fmt_params))
                .field("correct_labels", correct_labels)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for WrongMatchCaseFieldReadLabelsError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let WrongMatchCaseFieldReadLabelsError {
                matchee_judgment,
                case_index,
                case_field_reads,
                correct_labels,
            } = self;

            f.debug_struct("TypeError::WrongMatchCaseFieldReadLabels")
                .field(
                    "matchee_judgment",
                    &matchee_judgment.with_fmt_params(fmt_params),
                )
                .field("case_index", case_index)
                .field(
                    "case_field_reads",
                    &case_field_reads.with_fmt_params(fmt_params),
                )
                .field("correct_labels", correct_labels)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for InconsistentErasabilityError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let InconsistentErasabilityError {
                matchee_judgment,
                match_output_type,
                match_output_type_type,
            } = self;

            f.debug_struct("TypeError::InconsistentErasability")
                .field(
                    "matchee_judgment",
                    &matchee_judgment.with_fmt_params(fmt_params),
                )
                .field(
                    "match_output_type",
                    &match_output_type.with_fmt_params(fmt_params.project().proj_proj_named()),
                )
                .field(
                    "match_output_type_type",
                    &match_output_type_type.with_fmt_params(fmt_params.project()),
                )
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for UncallableCalleeTypeError
    where
        F: Copy,
        for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let UncallableCalleeTypeError {
                call,
                callee_judgment,
            } = self;

            f.debug_struct("TypeError::UncallableCalleeType")
                .field(
                    "call",
                    &call.with_fmt_params(fmt_params.project().noproj_proj_named()),
                )
                .field(
                    "callee_judgment",
                    &callee_judgment.with_fmt_params(fmt_params),
                )
                .finish()
        }
    }
}
