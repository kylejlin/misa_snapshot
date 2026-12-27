use super::*;

impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, &NormalizedType>
where
    F: Copy,
    for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        self.without_context
            .normalized_inner
            .as_ref()
            .with_non_printed_context(self.context)
            .fmt_with_params(fmt_params, f)
    }
}

impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, &NormalizedInductiveType>
where
    F: Copy,
    for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        (&self.without_context.upcasted)
            .with_non_printed_context(self.context)
            .fmt_with_params(fmt_params, f)
    }
}

impl<F> FormatWithParams<F> for Judgment
where
    F: Copy,
    for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        let deb_name_context = self.context.to_deb_name_context();
        f.debug_struct("Judgment")
            .field(
                "term",
                &(&self.term)
                    .with_path(self.term_path.as_path_ref())
                    .with_non_printed_context(deb_name_context)
                    .with_fmt_params(fmt_params),
            )
            .field(
                "type_",
                &(&self.type_)
                    .with_non_printed_context(deb_name_context)
                    .with_fmt_params(fmt_params.project()),
            )
            .finish()
    }
}

impl<F> FormatWithParams<F> for Judgment<NormalizedInductiveType>
where
    F: Copy,
    for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        let deb_name_context = self.context.to_deb_name_context();
        f.debug_struct("Judgment")
            .field(
                "term",
                &(&self.term)
                    .with_path(self.term_path.as_path_ref())
                    .with_non_printed_context(deb_name_context)
                    .with_fmt_params(fmt_params),
            )
            .field(
                "type_",
                &(&self.type_)
                    .with_non_printed_context(deb_name_context)
                    .with_fmt_params(fmt_params.project()),
            )
            .finish()
    }
}
