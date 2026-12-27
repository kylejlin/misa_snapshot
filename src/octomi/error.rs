use super::*;

#[derive(Clone)]
pub enum TransformError {
    TypeError(SourceMappedTypeError),
    WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabels(
        SourceMappedWrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError,
    ),
    WrongMatchCaseFieldReadLabels(SourceMappedWrongMatchCaseFieldReadLabelsError),
    WrongDebName(WrongDebNameError),
    MultipleDecreasingParams(MultipleDecreasingParamsError),
    NameNotFound(NameNotFoundError),
}

#[derive(Clone)]
pub struct SourceMappedTypeError {
    pub original_term: WithContexts<CstTermOrLabelOnlyArg>,
    pub transformed_term: WithSourceMap<Term, TermSourceMap>,
    pub type_error: TypeError,
}

#[derive(Clone)]
pub enum CstTermOrLabelOnlyArg {
    Term(cst::Term),
    LabelOnlyArg(cst::HardNameNode),
}
impl Debug for CstTermOrLabelOnlyArg {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Term(t) => t.fmt(f),
            Self::LabelOnlyArg(t) => f.debug_tuple("LabelOnlyArg").field(&t).finish(),
        }
    }
}

impl From<SourceMappedTypeError> for TransformError {
    fn from(e: SourceMappedTypeError) -> Self {
        TransformError::TypeError(e)
    }
}

#[derive(Clone)]
pub struct SourceMappedWrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError
{
    pub original_term: WithContexts<Rc<cst::Match>>,
    pub transformed_matchee: SourceMappedTerm,
    pub transformed_output_type_selector_field_reads: SourceMappedFieldReads,
    pub type_error: WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError,
}

impl From<SourceMappedWrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError>
    for TransformError
{
    fn from(
        e: SourceMappedWrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError,
    ) -> Self {
        TransformError::WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabels(e)
    }
}

#[derive(Clone)]
pub struct SourceMappedWrongMatchCaseFieldReadLabelsError {
    pub original_term: WithContexts<Rc<cst::Match>>,
    pub transformed_matchee: SourceMappedTerm,
    pub transformed_output_type_selector_field_reads: SourceMappedFieldReads,
    pub type_error: WrongMatchCaseFieldReadLabelsError,
}

impl From<SourceMappedWrongMatchCaseFieldReadLabelsError> for TransformError {
    fn from(e: SourceMappedWrongMatchCaseFieldReadLabelsError) -> Self {
        TransformError::WrongMatchCaseFieldReadLabels(e)
    }
}

#[derive(Clone)]
pub struct WrongDebNameError {
    pub named_deb: WithContexts<cst::NamedDeb>,
    pub correct_name: SoftName,
}

impl From<WrongDebNameError> for TransformError {
    fn from(value: WrongDebNameError) -> Self {
        TransformError::WrongDebName(value)
    }
}

#[derive(Debug, Clone)]
pub struct MultipleDecreasingParamsError {
    pub func: Rc<cst::Func>,
}

impl From<MultipleDecreasingParamsError> for TransformError {
    fn from(value: MultipleDecreasingParamsError) -> Self {
        TransformError::MultipleDecreasingParams(value)
    }
}

#[derive(Clone)]
pub struct NameNotFoundError {
    pub name: WithContexts<SoftName>,
    pub name_span: Span,
}

impl From<NameNotFoundError> for TransformError {
    fn from(value: NameNotFoundError) -> Self {
        TransformError::NameNotFound(value)
    }
}

mod formatting {
    use super::*;

    impl<F> FormatWithParams<F> for TransformError
    where
        F: Copy,
        for<'a> AstFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            match self {
                TransformError::TypeError(e) => e.fmt_with_params(fmt_params, f),
                TransformError::WrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabels(e) => e.fmt_with_params(fmt_params, f),
                TransformError::WrongMatchCaseFieldReadLabels(e) => e.fmt_with_params(fmt_params, f),
                TransformError::WrongDebName(e) => e.fmt_with_params(fmt_params, f),
                TransformError::NameNotFound(e) => e.fmt_with_params(fmt_params, f),

                // The other variant fields all implement `Debug`, so we simply delegate to `Debug::fmt`.
                TransformError::MultipleDecreasingParams(e) => Debug::fmt(e, f),
            }
        }
    }

    impl<F> FormatWithParams<F> for SourceMappedTypeError
    where
        F: Copy,
        for<'a> AstFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let SourceMappedTypeError {
                original_term,
                transformed_term,
                type_error,
            } = self;

            let type_error =
            // We must provide the explicit type argument,
            // or else the compiler will infer the incorrect type.
            // If the compiler improves in the future, we should replace this
            // with the (more idiomatic) `.with_fmt_params` syntax.
                AttachFmtParams::<PavedNodeFmtParams<FmtParamsProjection<_, _>, _>>::with_fmt_params(
                    type_error,
                    PavedNodeFmtParams {
                        node_fmt_params: fmt_params.project(),
                        path_fmt_params: FormatNodePathUsingSourceMapSpan {
                            source_map: &transformed_term.source_map,
                        },
                    },
                );

            f.debug_struct("IllTypedTransformationOutputError")
                .field(
                    "original_term",
                    &original_term.with_fmt_params(fmt_params.project().debug_proj()),
                )
                .field(
                    "transformed_term",
                    &(&transformed_term.without_source_map)
                        .with_non_printed_context(
                            original_term.context.deb_context.to_deb_name_context(),
                        )
                        .with_fmt_params(fmt_params.project()),
                )
                .field("type_error", &type_error)
                .finish()
        }
    }

    impl<F> FormatWithParams<F>
        for SourceMappedWrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError
    where
        F: Copy,
        for<'a> AstFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let SourceMappedWrongMatchCaseVariantNamesOrWrongMatchOutputTypeSelectorFieldReadLabelsError {
                original_term,
                transformed_matchee,
                transformed_output_type_selector_field_reads,
                type_error,
            } = self;

            let partial_source_map = TermSourceMap::Match(Rc::new(MatchSourceMap {
                span: original_term.without_context.span(),
                output_type_selector_field_reads: transformed_output_type_selector_field_reads
                    .source_map
                    .clone(),
                matchee: transformed_matchee.source_map.clone(),

                // We put junk values here,
                // since the error should never have paths referencing these subtrees.
                output_type: TermSourceMap::JunkSentinel,
                cases: MatchCasesSourceMap { items: Rc::new([]) },
            }));

            let type_error =
            // We must provide the explicit type argument,
            // or else the compiler will infer the incorrect type.
            // If the compiler improves in the future, we should replace this
            // with the (more idiomatic) `.with_fmt_params` syntax.
                AttachFmtParams::<PavedNodeFmtParams<FmtParamsProjection<_, _>, _>>::with_fmt_params(
                    type_error,
                    PavedNodeFmtParams {
                        node_fmt_params: fmt_params.project(),
                        path_fmt_params: FormatNodePathUsingSourceMapSpan {
                            source_map: &partial_source_map,
                        },
                    },
                );

            f.debug_struct("IllTypedTransformationOutputError")
                .field(
                    "original_term",
                    &original_term.with_fmt_params(fmt_params.project().debug_proj()),
                )
                .field(
                    "transformed_matchee",
                    &(&transformed_matchee.without_source_map)
                        .with_non_printed_context(
                            original_term.context.deb_context.to_deb_name_context(),
                        )
                        .with_fmt_params(fmt_params.project()),
                )
                .field(
                    "transformed_output_type_selector_field_reads",
                    &(&transformed_output_type_selector_field_reads.without_source_map)
                        .with_fmt_params(fmt_params.project()),
                )
                .field("type_error", &type_error)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for SourceMappedWrongMatchCaseFieldReadLabelsError
    where
        F: Copy,
        for<'a> AstFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let SourceMappedWrongMatchCaseFieldReadLabelsError {
                original_term,
                transformed_matchee,
                transformed_output_type_selector_field_reads,
                type_error,
            } = self;

            let partial_cases_source_map = MatchCasesSourceMap {
                items: original_term
                    .without_context
                    .cases
                    .iter()
                    .map(|case| {
                        let field_reads_source_map = FieldReadsSourceMap {
                            items: case
                                .field_reads
                                .as_ref()
                                .map(|delimited| -> Rc<[FieldReadSourceMap]> {
                                    delimited
                                        .nodes
                                        .iter()
                                        .map(|fr: &cst::FieldRead| FieldReadSourceMap {
                                            span: fr.span(),
                                        })
                                        .collect()
                                })
                                .unwrap_or_else(|| Rc::new([])),
                        };
                        MatchCaseSourceMap {
                            span: case.span(),
                            field_reads: field_reads_source_map,

                            // We put a junk value here,
                            // since the error should never have paths referencing this subtree.
                            output: TermSourceMap::JunkSentinel,
                        }
                    })
                    .collect(),
            };

            let partial_source_map = TermSourceMap::Match(Rc::new(MatchSourceMap {
                span: original_term.without_context.span(),
                output_type_selector_field_reads: transformed_output_type_selector_field_reads
                    .source_map
                    .clone(),
                matchee: transformed_matchee.source_map.clone(),

                cases: partial_cases_source_map,

                // We put a junk value here,
                // since the error should never have paths referencing this subtree.
                output_type: TermSourceMap::JunkSentinel,
            }));

            let type_error =
            // We must provide the explicit type argument,
            // or else the compiler will infer the incorrect type.
            // If the compiler improves in the future, we should replace this
            // with the (more idiomatic) `.with_fmt_params` syntax.
                AttachFmtParams::<PavedNodeFmtParams<FmtParamsProjection<_, _>, _>>::with_fmt_params(
                    type_error,
                    PavedNodeFmtParams {
                        node_fmt_params: fmt_params.project(),
                        path_fmt_params: FormatNodePathUsingSourceMapSpan {
                            source_map: &partial_source_map,
                        },
                    },
                );

            f.debug_struct("IllTypedTransformationOutputError")
                .field(
                    "original_term",
                    &original_term.with_fmt_params(fmt_params.project().debug_proj()),
                )
                .field(
                    "transformed_matchee",
                    &(&transformed_matchee.without_source_map)
                        .with_non_printed_context(
                            original_term.context.deb_context.to_deb_name_context(),
                        )
                        .with_fmt_params(fmt_params.project()),
                )
                .field(
                    "transformed_output_type_selector_field_reads",
                    &(&transformed_output_type_selector_field_reads.without_source_map)
                        .with_fmt_params(fmt_params.project()),
                )
                .field("type_error", &type_error)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for WrongDebNameError
    where
        F: Copy,
        for<'a> AstFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let WrongDebNameError {
                named_deb,
                correct_name,
            } = self;
            f.debug_struct("WrongDebNameError")
                .field(
                    "named_deb",
                    &named_deb.with_fmt_params(fmt_params.project().debug_proj()),
                )
                .field("correct_name", correct_name)
                .finish()
        }
    }

    impl<F> FormatWithParams<F> for NameNotFoundError
    where
        F: Copy,
        for<'a> AstFormattee<'a>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let NameNotFoundError { name, name_span } = self;
            f.debug_struct("NameNotFoundError")
                .field(
                    "name",
                    &name.with_fmt_params(fmt_params.project().debug_proj()),
                )
                .field("name_span", name_span)
                .finish()
        }
    }
}
