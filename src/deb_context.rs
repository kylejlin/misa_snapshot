use crate::internal_prelude::*;

#[derive(Clone)]
pub struct DebContext {
    pub defs: Vec<DebDef>,
}

#[derive(Clone, Copy)]
pub enum DebContextRef<'a> {
    Empty,
    Extend(&'a Self, &'a [DebDef]),
}

#[derive(Clone)]
pub struct DebDef {
    pub name: SoftName,
    pub type_: NormalizedType,
}

#[derive(Clone, Copy)]
pub struct WithContext<T, C> {
    pub without_context: T,
    pub context: C,
}

pub type WithDebContext<T> = WithContext<T, DebContext>;
pub type WithDebContextRef<'a, T> = WithContext<T, DebContextRef<'a>>;

/// Implement this marker trait to enable the usage of the `AttachContext::with_context` function.
pub trait EasilyAttachableContext {}

impl EasilyAttachableContext for DebContext {}
impl EasilyAttachableContext for DebContextRef<'_> {}

pub trait AttachContext<C>: Sized {
    fn with_context(self, context: C) -> WithContext<Self, C> {
        WithContext {
            without_context: self,
            context,
        }
    }
}
impl<T, C> AttachContext<C> for T where C: EasilyAttachableContext {}

impl DebContext {
    pub fn empty() -> Self {
        DebContext { defs: vec![] }
    }

    pub fn as_context_ref(&self) -> DebContextRef {
        DebContextRef::Empty.extend(&self.defs)
    }
}

impl<'a> DebContextRef<'a> {
    pub fn extend(&'a self, right: &'a [DebDef]) -> Self {
        Self::Extend(self, right)
    }

    pub fn extend_single(&'a self, right: &'a DebDef) -> Self {
        Self::Extend(self, std::slice::from_ref(right))
    }

    pub fn into_owned_context(self) -> DebContext {
        match self {
            Self::Empty => DebContext::empty(),

            Self::Extend(left, right) => {
                let mut out = left.into_owned_context();
                out.defs.extend(right.iter().cloned());
                out
            }
        }
    }

    pub fn get_non_shifted(self, needle: Deb) -> Option<&'a DebDef> {
        let DebContextRef::Extend(parent, extension) = self else {
            return None;
        };

        if needle.index_from_right < extension.len() {
            return Some(&extension[extension.len() - 1 - needle.index_from_right]);
        }

        parent.get_non_shifted(Deb::new(needle.index_from_right - extension.len()))
    }

    pub fn get_shifted(self, needle: Deb, env: &mut Env) -> Option<DebDef> {
        let non_shifted = self.get_non_shifted(needle)?;
        Some(DebDef {
            name: non_shifted.name.clone(),
            type_: non_shifted
                .type_
                .upshift_debs(needle.index_from_right + 1, env),
        })
    }

    pub fn get_deb(self, needle: &SoftName) -> Option<Deb> {
        match self {
            Self::Empty => None,
            Self::Extend(left, right) => {
                let in_right = right.iter().rev().enumerate().find_map(|(i, def)| {
                    if def.name == *needle {
                        Some(Deb::new(i))
                    } else {
                        None
                    }
                });

                if in_right.is_some() {
                    return in_right;
                }

                left.get_deb(needle).map(|d| d.upshift(right.len()))
            }
        }
    }

    pub fn len(self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Extend(left, right) => left.len() + right.len(),
        }
    }

    pub fn skip_rightmost_n(self, n: usize) -> Option<Self> {
        if n == 0 {
            return Some(self);
        }

        match self {
            Self::Empty => None,

            Self::Extend(left, right) => {
                if n >= right.len() {
                    return left.skip_rightmost_n(n - right.len());
                }

                Some(Self::Extend(left, &right[..(right.len() - n)]))
            }
        }
    }
}

#[derive(Clone, Copy)]
pub struct WithNonPrintedContext<T, C> {
    pub without_context: T,
    pub context: C,
}
pub trait AttachNonPrintedContext<C>: Sized {
    fn with_non_printed_context(self, context: C) -> WithNonPrintedContext<Self, C> {
        WithNonPrintedContext {
            without_context: self,
            context,
        }
    }
}
impl<T, C> AttachNonPrintedContext<C> for T where C: EasilyAttachableContext {}

pub use iter::*;
mod iter {
    use super::*;

    /// Iterates right-to-left.
    pub struct DebContextRefRtlIterator<'a> {
        context: DebContextRef<'a>,
    }

    impl<'a> Iterator for DebContextRefRtlIterator<'a> {
        type Item = &'a DebDef;

        fn next(&mut self) -> Option<Self::Item> {
            let old_context = self.context;
            match old_context {
                DebContextRef::Empty => None,
                DebContextRef::Extend(left, right) => {
                    if right.is_empty() {
                        self.context = *left;
                        return self.next();
                    }

                    let last_index = right.len() - 1;
                    self.context = DebContextRef::Extend(left, &right[..last_index]);
                    Some(&right[last_index])
                }
            }
        }
    }

    impl<'a> DebContextRef<'a> {
        /// Returns an iterator that iterates right-to-left.
        pub fn rtl(self) -> DebContextRefRtlIterator<'a> {
            DebContextRefRtlIterator { context: self }
        }
    }
}

pub use formatting::*;
mod formatting {
    use super::*;

    impl<F> FormatWithParams<F> for DebContext
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            self.as_context_ref().fmt_with_params(fmt_params, f)
        }
    }

    impl<F> FormatWithParams<F> for DebContextRef<'_>
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let mut current = self;
            let mut d = Deb::new(0);
            let mut out = f.debug_list();

            loop {
                match current {
                    DebContextRef::Empty => return out.finish(),
                    DebContextRef::Extend(left, right) => {
                        for (index_in_non_reversed_right, deb_def) in right.iter().enumerate().rev()
                        {
                            let subcontext = left.extend(&right[..index_in_non_reversed_right]);
                            let names = subcontext.into_deb_name_context();
                            out.entry(
                                &FormattableDebDef(d, deb_def.with_non_printed_context(names))
                                    .with_fmt_params(fmt_params),
                            );
                            d.index_from_right += 1;
                        }

                        current = left;
                        continue;
                    }
                }
            }
        }
    }

    struct FormattableDebDef<'a>(Deb, WithNonPrintedDebNameContextRef<'a, &'a DebDef>);

    impl<F> FormatWithParams<F> for FormattableDebDef<'_>
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let &FormattableDebDef(deb, deb_def) = self;
            deb.fmt(f)?;
            write!(f, " ~~> ")?;
            deb_def.fmt_with_params(fmt_params, f)
        }
    }

    impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, &DebDef>
    where
        F: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a Term>: FormatWithParams<F>,
    {
        fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
            let names = self.context;
            let deb_def = self.without_context;
            let name = &deb_def.name;
            let type_ = deb_def
                .type_
                .normalized_inner()
                .inner()
                .with_non_printed_context(names);

            name.fmt(f)?;
            write!(f, ": ")?;
            type_.fmt_with_params(fmt_params, f)
        }
    }

    #[derive(Clone, Copy)]
    pub struct ContextPairFmtParams<Ffp, Cfp> {
        pub foreground_fmt_params: Ffp,
        pub context_fmt_params: Cfp,
    }
    impl<Ffp, Cfp> ContextPairFmtParams<Ffp, Cfp> {
        pub fn require_deb_name_context_to_format_foreground(
            self,
        ) -> RequireDebNameContextToFormatForeground<Self> {
            RequireDebNameContextToFormatForeground { raw: self }
        }
    }

    #[derive(Clone, Copy)]
    pub struct RequireDebNameContextToFormatForeground<F> {
        pub raw: F,
    }

    impl<T, C, Ffp, Cfp> FormatWithParams<ContextPairFmtParams<Ffp, Cfp>> for WithContext<T, C>
    where
        Ffp: Copy,
        Cfp: Copy,
        T: FormatWithParams<Ffp>,
        C: FormatWithParams<Cfp>,
    {
        fn fmt_with_params(
            &self,
            fmt_params: ContextPairFmtParams<Ffp, Cfp>,
            f: &mut Formatter,
        ) -> fmt::Result {
            let WithContext {
                without_context,
                context,
            } = self;
            f.debug_struct("WithContext")
                .field(
                    "foreground",
                    &without_context.with_fmt_params(fmt_params.foreground_fmt_params),
                )
                .field(
                    "context",
                    &context.with_fmt_params(fmt_params.context_fmt_params),
                )
                .finish()
        }
    }

    impl<T, C, Ffp, Cfp>
        FormatWithParams<RequireDebNameContextToFormatForeground<ContextPairFmtParams<Ffp, Cfp>>>
        for WithContext<T, C>
    where
        Ffp: Copy,
        Cfp: Copy,
        for<'a> WithNonPrintedDebNameContextRef<'a, &'a T>: FormatWithParams<Ffp>,
        C: FormatWithParams<Cfp> + ToDebNameContext,
    {
        fn fmt_with_params(
            &self,
            fmt_params: RequireDebNameContextToFormatForeground<ContextPairFmtParams<Ffp, Cfp>>,
            f: &mut Formatter,
        ) -> fmt::Result {
            let WithContext {
                without_context,
                context,
            } = self;
            f.debug_struct("WithContext")
                .field(
                    "foreground",
                    &without_context
                        .with_non_printed_context(context.to_deb_name_context())
                        .with_fmt_params(fmt_params.raw.foreground_fmt_params),
                )
                .field(
                    "context",
                    &context.with_fmt_params(fmt_params.raw.context_fmt_params),
                )
                .finish()
        }
    }

    impl<F, Tag> FmtParamsProjection<F, Tag>
    where
        F: Copy,
    {
        pub fn noproj_noproj_named(
            self,
        ) -> RequireDebNameContextToFormatForeground<ContextPairFmtParams<F, F>> {
            self.noproj_noproj_unnamed()
                .require_deb_name_context_to_format_foreground()
        }
        pub fn noproj_noproj_unnamed(self) -> ContextPairFmtParams<F, F> {
            ContextPairFmtParams {
                foreground_fmt_params: self.projectee,
                context_fmt_params: self.projectee,
            }
        }

        pub fn noproj_proj_named(
            self,
        ) -> RequireDebNameContextToFormatForeground<ContextPairFmtParams<F, Self>> {
            self.noproj_proj_unnamed()
                .require_deb_name_context_to_format_foreground()
        }
        pub fn noproj_proj_unnamed(self) -> ContextPairFmtParams<F, Self> {
            ContextPairFmtParams {
                foreground_fmt_params: self.projectee,
                context_fmt_params: self,
            }
        }

        pub fn proj_noproj_named(
            self,
        ) -> RequireDebNameContextToFormatForeground<ContextPairFmtParams<Self, F>> {
            self.proj_noproj_unnamed()
                .require_deb_name_context_to_format_foreground()
        }
        pub fn proj_noproj_unnamed(self) -> ContextPairFmtParams<Self, F> {
            ContextPairFmtParams {
                foreground_fmt_params: self,
                context_fmt_params: self.projectee,
            }
        }

        pub fn proj_proj_named(
            self,
        ) -> RequireDebNameContextToFormatForeground<ContextPairFmtParams<Self, Self>> {
            self.proj_proj_unnamed()
                .require_deb_name_context_to_format_foreground()
        }
        pub fn proj_proj_unnamed(self) -> ContextPairFmtParams<Self, Self> {
            ContextPairFmtParams {
                foreground_fmt_params: self,
                context_fmt_params: self,
            }
        }

        pub fn debug_noproj(self) -> ContextPairFmtParams<UseStdDebug, F> {
            ContextPairFmtParams {
                foreground_fmt_params: UseStdDebug,
                context_fmt_params: self.projectee,
            }
        }

        pub fn debug_proj(self) -> ContextPairFmtParams<UseStdDebug, Self> {
            ContextPairFmtParams {
                foreground_fmt_params: UseStdDebug,
                context_fmt_params: self,
            }
        }
    }
}
