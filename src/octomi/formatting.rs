use super::*;

impl<F> FormatWithParams<F> for Contexts
where
    F: Copy,
    for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        self.as_context_refs().fmt_with_params(fmt_params, f)
    }
}

impl<F> FormatWithParams<F> for ContextRefs<'_>
where
    F: Copy,
    for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        let &ContextRefs {
            deb_context,
            alias_context,
        } = self;
        f.debug_struct("OctomiContexts")
            .field("deb_context", &deb_context.with_fmt_params(fmt_params))
            .field(
                "alias_context",
                &alias_context
                    .with_context(deb_context)
                    .with_fmt_params(fmt_params),
            )
            .finish()
    }
}

impl<F> FormatWithParams<F> for WithDebContextRef<'_, AliasContextRef<'_>>
where
    F: Copy,
    for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        let deb_context = self.context;
        let deb_context_len = deb_context.len();
        let alias_context = &self.without_context;

        let mut current = alias_context;
        let mut out = f.debug_list();

        loop {
            match current {
                AliasContextRef::Empty => return out.finish(),
                AliasContextRef::Extend(left, right) => {
                    for alias_def in right.iter().rev() {
                        let skip_amount = deb_context_len
                            .checked_sub(alias_def.deb_context_len)
                            .unwrap();
                        let deb_subcontext = deb_context
                            .skip_rightmost_n(skip_amount)
                            .unwrap_or(DebContextRef::Empty);
                        let names = deb_subcontext.into_deb_name_context();
                        out.entry(
                            &alias_def
                                .with_non_printed_context(names)
                                .with_fmt_params(fmt_params),
                        );
                    }

                    current = left;
                    continue;
                }
            }
        }
    }
}

impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, &AliasDef>
where
    F: Copy,
    for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        let deb_name_context = self.context;
        let alias_def = &self.without_context;

        let span = alias_def.source.span();

        let name = &alias_def.name;

        let value = (&alias_def.value).with_non_printed_context(deb_name_context);
        let value = value.with_fmt_params(fmt_params);

        write!(f, "<at {span:?}>def {name:?} = {value:?};")
    }
}
