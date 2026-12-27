use super::*;

use unparse::*;

use WithNonPrintedDebNameContextRef as WithNames;

pub struct AstFmtParams {
    pub abbreviate_inds: bool,
    pub abbreviate_vcons: bool,
    pub abbreviate_funcs: bool,
    pub omit_ind_tags: bool,
    pub omit_func_output_type_clause: bool,
    pub omit_match_return_clause: bool,
}

pub const DEFAULT_AST_FMT_PARAMS: AstFmtParams = AstFmtParams {
    abbreviate_inds: false,
    abbreviate_vcons: false,
    abbreviate_funcs: false,
    omit_ind_tags: false,
    omit_func_output_type_clause: false,
    omit_match_return_clause: false,
};

impl Default for AstFmtParams {
    fn default() -> Self {
        DEFAULT_AST_FMT_PARAMS
    }
}

macro_rules! impl_single_with_names {
    ($T:ty) => {
        impl FormatWithParams<&AstFmtParams> for WithNames<'_, &$T> {
            fn fmt_with_params(&self, fmt_params: &AstFmtParams, f: &mut Formatter) -> fmt::Result {
                write!(f, "{}", self.unparse(fmt_params))
            }
        }
        impl<Preset> FormatWithParams<PresetFmtParams<Preset>> for WithNames<'_, &$T>
        where
            Preset: SimpleFormattingPreset,
            for<'a> WithNames<'a, &'a $T>: FormatWithParams<Preset::NodeFmtParams>,
        {
            fn fmt_with_params(
                &self,
                _: PresetFmtParams<Preset>,
                f: &mut Formatter,
            ) -> fmt::Result {
                self.fmt_with_params(Preset::node_fmt_params(), f)
            }
        }
    };
}

impl_single_with_names!(Term);
impl_single_with_names!(Deb);
impl_single_with_names!(SharedInd);
impl_single_with_names!(SharedVcon);
impl_single_with_names!(SharedForall);
impl_single_with_names!(SharedFunc);
impl_single_with_names!(SharedMatch);
impl_single_with_names!(SharedCall);
impl_single_with_names!(SharedStub);
impl_single_with_names!(VconDef);
impl_single_with_names!(MatchCase);
impl_single_with_names!(Param);
impl_single_with_names!(Arg);

impl<F> FormatWithParams<F> for WithNames<'_, &SharedDeb>
where
    F: Copy,
    for<'a> WithNames<'a, &'a Deb>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        (&self.without_context.core)
            .with_non_printed_context(self.context)
            .fmt_with_params(fmt_params, f)
    }
}

macro_rules! impl_single_without_names {
    ($T:ty) => {
        impl FormatWithParams<&AstFmtParams> for $T {
            fn fmt_with_params(&self, fmt_params: &AstFmtParams, f: &mut Formatter) -> fmt::Result {
                write!(f, "{}", self.unparse(fmt_params))
            }
        }
        impl<Preset> FormatWithParams<PresetFmtParams<Preset>> for $T
        where
            Preset: SimpleFormattingPreset,
            $T: FormatWithParams<Preset::NodeFmtParams>,
        {
            fn fmt_with_params(
                &self,
                _: PresetFmtParams<Preset>,
                f: &mut Formatter,
            ) -> fmt::Result {
                self.fmt_with_params(Preset::node_fmt_params(), f)
            }
        }
    };
}
impl_single_without_names!(Universe);
impl_single_without_names!(FieldRead);

impl<F> FormatWithParams<F> for SharedUniverse
where
    F: Copy,
    Universe: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        self.core.fmt_with_params(fmt_params, f)
    }
}

macro_rules! impl_sequence_with_names {
    ($T:ty, iter($self_:ident) := $iter:expr) => {
        impl FormatWithParams<&AstFmtParams> for WithNames<'_, &$T> {
            fn fmt_with_params(&self, fmt_params: &AstFmtParams, f: &mut Formatter) -> fmt::Result {
                let mut list = f.debug_list();
                let $self_ = self;
                for item in $iter {
                    list.entry(&item.with_fmt_params(fmt_params));
                }
                list.finish()
            }
        }
        impl<Preset> FormatWithParams<PresetFmtParams<Preset>> for WithNames<'_, &$T>
        where
            Preset: SimpleFormattingPreset,
            for<'a> WithNames<'a, &'a $T>: FormatWithParams<Preset::NodeFmtParams>,
        {
            fn fmt_with_params(
                &self,
                _: PresetFmtParams<Preset>,
                f: &mut Formatter,
            ) -> fmt::Result {
                self.with_fmt_params(Preset::node_fmt_params()).fmt(f)
            }
        }
    };
}
impl_sequence_with_names!(SharedVconDefs, iter(s) := *s);
impl_sequence_with_names!(SharedMatchCases, iter(s) := *s);
impl_sequence_with_names!(SharedParams, iter(s) := s);
impl_sequence_with_names!(SharedArgs, iter(s) := *s);

impl FormatWithParams<&AstFmtParams> for SharedFieldReads {
    fn fmt_with_params(&self, fmt_params: &AstFmtParams, f: &mut Formatter) -> fmt::Result {
        let mut list = f.debug_list();
        for item in self.iter() {
            list.entry(&item.with_fmt_params(fmt_params));
        }
        list.finish()
    }
}
impl<Preset> FormatWithParams<PresetFmtParams<Preset>> for SharedFieldReads
where
    Preset: SimpleFormattingPreset,
    SharedFieldReads: FormatWithParams<Preset::NodeFmtParams>,
{
    fn fmt_with_params(&self, _: PresetFmtParams<Preset>, f: &mut Formatter) -> fmt::Result {
        self.with_fmt_params(Preset::node_fmt_params()).fmt(f)
    }
}

#[derive(Clone, Copy)]
pub enum AstFormattee<'a> {
    Term(WithNames<'a, &'a Term>),
    Deb(WithNames<'a, &'a Deb>),
    Ind(WithNames<'a, &'a SharedInd>),
    Vcon(WithNames<'a, &'a SharedVcon>),
    Forall(WithNames<'a, &'a SharedForall>),
    Func(WithNames<'a, &'a SharedFunc>),
    Match(WithNames<'a, &'a SharedMatch>),
    Call(WithNames<'a, &'a SharedCall>),
    Stub(WithNames<'a, &'a SharedStub>),
    VconDef(WithNames<'a, &'a VconDef>),
    MatchCase(WithNames<'a, &'a MatchCase>),
    Param(WithNames<'a, &'a Param>),
    Arg(WithNames<'a, &'a Arg>),
    VconDefs(WithNames<'a, &'a SharedVconDefs>),
    MatchCases(WithNames<'a, &'a SharedMatchCases>),
    Params(WithNames<'a, &'a SharedParams>),
    Args(WithNames<'a, &'a SharedArgs>),
    ContextFreeUniverse(&'a Universe),
    ContextFreeFieldRead(&'a FieldRead),
    ContextFreeFieldReads(&'a SharedFieldReads),
}

impl<F> FormatWithParams<F> for AstFormattee<'_>
where
    F: Copy,
    for<'a> WithNames<'a, &'a Term>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a Deb>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedInd>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedVcon>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedForall>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedFunc>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedMatch>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedCall>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedStub>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a VconDef>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a MatchCase>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a Param>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a Arg>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedVconDefs>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedMatchCases>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedParams>: FormatWithParams<F>,
    for<'a> WithNames<'a, &'a SharedArgs>: FormatWithParams<F>,
    Universe: FormatWithParams<F>,
    FieldRead: FormatWithParams<F>,
    SharedFieldReads: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        match self {
            AstFormattee::Term(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Deb(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Ind(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Vcon(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Forall(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Func(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Match(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Call(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Stub(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::VconDef(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::MatchCase(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Param(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Arg(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::VconDefs(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::MatchCases(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Params(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::Args(t) => t.fmt_with_params(fmt_params, f),
            AstFormattee::ContextFreeUniverse(t) => (*t).fmt_with_params(fmt_params, f),
            AstFormattee::ContextFreeFieldRead(t) => (*t).fmt_with_params(fmt_params, f),
            AstFormattee::ContextFreeFieldReads(t) => (*t).fmt_with_params(fmt_params, f),
        }
    }
}

pub struct TermFormatteeTag;

macro_rules! impl_projection {
    ($T:ty, $Variant:ident, massage($self_:ident) := $massaged:expr) => {
        impl<F> FormatWithParams<FmtParamsProjection<F, TermFormatteeTag>> for $T
        where
            F: Copy,
            for<'a> AstFormattee<'a>: FormatWithParams<F>,
        {
            fn fmt_with_params(
                &self,
                fmt_params: FmtParamsProjection<F, TermFormatteeTag>,
                f: &mut Formatter,
            ) -> fmt::Result {
                let $self_ = self;
                AstFormattee::$Variant($massaged)
                    .with_fmt_params(fmt_params.projectee)
                    .fmt(f)
            }
        }
    };
}

impl_projection!(WithNames<'_, &'_ Term>, Term, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ Deb>, Deb, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedInd>, Ind, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedVcon>, Vcon, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedForall>, Forall, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedFunc>, Func, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedMatch>, Match, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedCall>, Call, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedStub>, Stub, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ VconDef>, VconDef, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ MatchCase>, MatchCase, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ Param>, Param, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ Arg>, Arg, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedVconDefs>, VconDefs, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedMatchCases>, MatchCases, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedParams>, Params, massage(s) := *s);
impl_projection!(WithNames<'_, &'_ SharedArgs>, Args, massage(s) := *s);
impl_projection!(Universe, ContextFreeUniverse, massage(s) := s);
impl_projection!(FieldRead, ContextFreeFieldRead, massage(s) := s);
impl_projection!(SharedFieldReads, ContextFreeFieldReads, massage(s) := s);
