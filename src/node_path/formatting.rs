use super::*;

#[derive(Clone, Copy)]
pub enum NodePathFormattee<'a> {
    TermPath(TermPathRef<'a>),

    VconDefsPath(VconDefsPathRef<'a>),
    MatchCasesPath(MatchCasesPathRef<'a>),
    ParamsPath(ParamsPathRef<'a>),
    ArgsPath(ArgsPathRef<'a>),
    FieldReadsPath(FieldReadsPathRef<'a>),

    VconDefPath(VconDefPathRef<'a>),
    MatchCasePath(MatchCasePathRef<'a>),
    ParamPath(ParamPathRef<'a>),
    ArgPath(ArgPathRef<'a>),
    FieldReadPath(FieldReadPathRef<'a>),
}

impl<F> FormatWithParams<F> for NodePathFormattee<'_>
where
    F: Copy,
    for<'a> TermPathRef<'a>: FormatWithParams<F>,
    for<'a> VconDefsPathRef<'a>: FormatWithParams<F>,
    for<'a> MatchCasesPathRef<'a>: FormatWithParams<F>,
    for<'a> ParamsPathRef<'a>: FormatWithParams<F>,
    for<'a> ArgsPathRef<'a>: FormatWithParams<F>,
    for<'a> FieldReadsPathRef<'a>: FormatWithParams<F>,
    for<'a> VconDefPathRef<'a>: FormatWithParams<F>,
    for<'a> MatchCasePathRef<'a>: FormatWithParams<F>,
    for<'a> ParamPathRef<'a>: FormatWithParams<F>,
    for<'a> ArgPathRef<'a>: FormatWithParams<F>,
    for<'a> FieldReadPathRef<'a>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        match self {
            NodePathFormattee::TermPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::VconDefsPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::MatchCasesPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::ParamsPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::ArgsPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::FieldReadsPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::VconDefPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::MatchCasePath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::ParamPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::ArgPath(t) => t.fmt_with_params(fmt_params, f),
            NodePathFormattee::FieldReadPath(t) => t.fmt_with_params(fmt_params, f),
        }
    }
}

pub struct NodePathFormatteeTag;

macro_rules! impl_projection {
    ($T:ty, $Variant:ident) => {
        impl<F> FormatWithParams<FmtParamsProjection<F, NodePathFormatteeTag>> for $T
        where
            F: Copy,
            for<'a> NodePathFormattee<'a>: FormatWithParams<F>,
        {
            fn fmt_with_params(
                &self,
                fmt_params: FmtParamsProjection<F, NodePathFormatteeTag>,
                f: &mut Formatter,
            ) -> fmt::Result {
                NodePathFormattee::$Variant(*self)
                    .with_fmt_params(fmt_params.projectee)
                    .fmt(f)
            }
        }
    };
}

impl_projection!(TermPathRef<'_>, TermPath);
impl_projection!(VconDefsPathRef<'_>, VconDefsPath);
impl_projection!(MatchCasesPathRef<'_>, MatchCasesPath);
impl_projection!(ParamsPathRef<'_>, ParamsPath);
impl_projection!(ArgsPathRef<'_>, ArgsPath);
impl_projection!(FieldReadsPathRef<'_>, FieldReadsPath);
impl_projection!(VconDefPathRef<'_>, VconDefPath);
impl_projection!(MatchCasePathRef<'_>, MatchCasePath);
impl_projection!(ParamPathRef<'_>, ParamPath);
impl_projection!(ArgPathRef<'_>, ArgPath);
impl_projection!(FieldReadPathRef<'_>, FieldReadPath);

macro_rules! impl_format_with_default_fmt_params {
    ($a:lifetime, $T:ty) => {
        impl<$a, Preset> FormatWithParams<PresetFmtParams<Preset>> for $T
        where
            Preset: SimpleFormattingPreset,
            $T: FormatWithParams<Preset::PathFmtParams>,
        {
            fn fmt_with_params(
                &self,
                _: PresetFmtParams<Preset>,
                f: &mut Formatter,
            ) -> fmt::Result {
                self.fmt_with_params(Preset::path_fmt_params(), f)
            }
        }
    };
}
impl_format_with_default_fmt_params!('a, TermPathRef<'a>);
impl_format_with_default_fmt_params!('a, VconDefsPathRef<'a>);
impl_format_with_default_fmt_params!('a, MatchCasesPathRef<'a>);
impl_format_with_default_fmt_params!('a, ParamsPathRef<'a>);
impl_format_with_default_fmt_params!('a, ArgsPathRef<'a>);
impl_format_with_default_fmt_params!('a, FieldReadsPathRef<'a>);
impl_format_with_default_fmt_params!('a, VconDefPathRef<'a>);
impl_format_with_default_fmt_params!('a, MatchCasePathRef<'a>);
impl_format_with_default_fmt_params!('a, ParamPathRef<'a>);
impl_format_with_default_fmt_params!('a, ArgPathRef<'a>);
impl_format_with_default_fmt_params!('a, FieldReadPathRef<'a>);
