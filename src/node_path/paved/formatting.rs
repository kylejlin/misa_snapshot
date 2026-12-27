use super::*;

use WithNonPrintedDebNameContextRef as WithNames;

#[derive(Clone, Copy)]
pub enum PavedNodeFormattee<'a> {
    Node(AstFormattee<'a>),
    Path(NodePathFormattee<'a>),
}

impl<F> FormatWithParams<F> for PavedNodeFormattee<'_>
where
    F: Copy,
    for<'a> AstFormattee<'a>: FormatWithParams<F>,
    for<'a> NodePathFormattee<'a>: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
        match self {
            PavedNodeFormattee::Node(t) => t.fmt_with_params(fmt_params, f),
            PavedNodeFormattee::Path(t) => t.fmt_with_params(fmt_params, f),
        }
    }
}

pub struct PavedNodeFormatteeTag;

macro_rules! impl_projection {
    ($T:ty, $Variant:ident, wrapped($self_:ident) := $val:expr) => {
        impl<F> FormatWithParams<FmtParamsProjection<F, PavedNodeFormatteeTag>> for $T
        where
            F: Copy,
            for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
        {
            fn fmt_with_params(
                &self,
                fmt_params: FmtParamsProjection<F, PavedNodeFormatteeTag>,
                f: &mut Formatter,
            ) -> fmt::Result {
                let $self_ = self;
                PavedNodeFormattee::$Variant($val)
                    .with_fmt_params(fmt_params.projectee)
                    .fmt(f)
            }
        }
    };
}

impl_projection!(WithNames<'_, &Term>, Node, wrapped(s) := AstFormattee::Term(*s));
impl_projection!(WithNames<'_, &Deb>, Node, wrapped(s) := AstFormattee::Deb(*s));
impl_projection!(WithNames<'_, &SharedInd>, Node, wrapped(s) := AstFormattee::Ind(*s));
impl_projection!(WithNames<'_, &SharedVcon>, Node, wrapped(s) := AstFormattee::Vcon(*s));
impl_projection!(WithNames<'_, &SharedForall>, Node, wrapped(s) := AstFormattee::Forall(*s));
impl_projection!(WithNames<'_, &SharedFunc>, Node, wrapped(s) := AstFormattee::Func(*s));
impl_projection!(WithNames<'_, &SharedMatch>, Node, wrapped(s) := AstFormattee::Match(*s));
impl_projection!(WithNames<'_, &SharedCall>, Node, wrapped(s) := AstFormattee::Call(*s));
impl_projection!(WithNames<'_, &SharedStub>, Node, wrapped(s) := AstFormattee::Stub(*s));
impl_projection!(WithNames<'_, &VconDef>, Node, wrapped(s) := AstFormattee::VconDef(*s));
impl_projection!(WithNames<'_, &MatchCase>, Node, wrapped(s) := AstFormattee::MatchCase(*s));
impl_projection!(WithNames<'_, &Param>, Node, wrapped(s) := AstFormattee::Param(*s));
impl_projection!(WithNames<'_, &Arg>, Node, wrapped(s) := AstFormattee::Arg(*s));
impl_projection!(WithNames<'_, &SharedVconDefs>, Node, wrapped(s) := AstFormattee::VconDefs(*s));
impl_projection!(WithNames<'_, &SharedMatchCases>, Node, wrapped(s) := AstFormattee::MatchCases(*s));
impl_projection!(WithNames<'_, &SharedParams>, Node, wrapped(s) := AstFormattee::Params(*s));
impl_projection!(WithNames<'_, &SharedArgs>, Node, wrapped(s) := AstFormattee::Args(*s));
impl_projection!(Universe, Node, wrapped(s) := AstFormattee::ContextFreeUniverse(s));
impl_projection!(FieldRead, Node, wrapped(s) := AstFormattee::ContextFreeFieldRead(s));
impl_projection!(SharedFieldReads, Node, wrapped(s) := AstFormattee::ContextFreeFieldReads(s));

impl_projection!(TermPathRef<'_>, Path, wrapped(s) := NodePathFormattee::TermPath(*s));
impl_projection!(VconDefsPathRef<'_>, Path, wrapped(s) := NodePathFormattee::VconDefsPath(*s));
impl_projection!(MatchCasesPathRef<'_>, Path, wrapped(s) := NodePathFormattee::MatchCasesPath(*s));
impl_projection!(ParamsPathRef<'_>, Path, wrapped(s) := NodePathFormattee::ParamsPath(*s));
impl_projection!(ArgsPathRef<'_>, Path, wrapped(s) := NodePathFormattee::ArgsPath(*s));
impl_projection!(FieldReadsPathRef<'_>, Path, wrapped(s) := NodePathFormattee::FieldReadsPath(*s));
impl_projection!(VconDefPathRef<'_>, Path, wrapped(s) := NodePathFormattee::VconDefPath(*s));
impl_projection!(MatchCasePathRef<'_>, Path, wrapped(s) := NodePathFormattee::MatchCasePath(*s));
impl_projection!(ParamPathRef<'_>, Path, wrapped(s) := NodePathFormattee::ParamPath(*s));
impl_projection!(ArgPathRef<'_>, Path, wrapped(s) := NodePathFormattee::ArgPath(*s));
impl_projection!(FieldReadPathRef<'_>, Path, wrapped(s) := NodePathFormattee::FieldReadPath(*s));

macro_rules! impl_with_names {
    ($struct_name:expr, $T:ty) => {
        impl<F> FormatWithParams<F> for WithNames<'_, $T>
        where
            F: Copy,
            for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
        {
            fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
                let context = self.context;
                let node = self
                    .without_context
                    .without_path
                    .with_non_printed_context(context);
                let path = self.without_context.path;
                f.debug_struct($struct_name)
                    .field(
                        "path_explanation",
                        &path.with_fmt_params(fmt_params.project()),
                    )
                    .field("without_path", &node.with_fmt_params(fmt_params.project()))
                    .finish()
            }
        }
    };
}
impl_with_names!("PavedTerm", PavedTermRef<'_>);
impl_with_names!("PavedDeb", PavedDebRef<'_>);
impl_with_names!("PavedInd", PavedIndRef<'_>);
impl_with_names!("PavedVcon", PavedVconRef<'_>);
impl_with_names!("PavedForall", PavedForallRef<'_>);
impl_with_names!("PavedFunc", PavedFuncRef<'_>);
impl_with_names!("PavedMatch", PavedMatchRef<'_>);
impl_with_names!("PavedCall", PavedCallRef<'_>);
impl_with_names!("PavedStub", PavedStubRef<'_>);
impl_with_names!("PavedVconDef", PavedVconDefRef<'_>);
impl_with_names!("PavedMatchCase", PavedMatchCaseRef<'_>);
impl_with_names!("PavedParam", PavedParamRef<'_>);
impl_with_names!("PavedArg", PavedArgRef<'_>);
impl_with_names!("PavedVconDefs", PavedVconDefsRef<'_>);
impl_with_names!("PavedMatchCases", PavedMatchCasesRef<'_>);
impl_with_names!("PavedParams", PavedParamsRef<'_>);
impl_with_names!("PavedArgs", PavedArgsRef<'_>);

macro_rules! impl_without_names {
    ($struct_name:expr, $T:ty) => {
        impl<F> FormatWithParams<F> for $T
        where
            F: Copy,
            for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
        {
            fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
                let node = self.without_path;
                let path = self.path;
                f.debug_struct($struct_name)
                    .field(
                        "path_explanation",
                        &path.with_fmt_params(fmt_params.project()),
                    )
                    .field("without_path", &node.with_fmt_params(fmt_params.project()))
                    .finish()
            }
        }
    };
}
impl_without_names!("PavedUniverse", PavedUniverseRef<'_>);
impl_without_names!("PavedFieldRead", PavedFieldReadRef<'_>);
impl_without_names!("PavedFieldReads", PavedFieldReadsRef<'_>);

macro_rules! impl_owned_with_names {
    ($T:ty) => {
        impl<F> FormatWithParams<F> for WithNonPrintedDebNameContextRef<'_, &$T>
        where
            F: Copy,
            for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
        {
            fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
                let path = self.without_context.path.as_path_ref();
                (&self.without_context.without_path)
                    .with_path(path)
                    .with_non_printed_context(self.context)
                    .fmt_with_params(fmt_params, f)
            }
        }
    };
}
impl_owned_with_names!(PavedTerm);
impl_owned_with_names!(PavedDeb);
impl_owned_with_names!(PavedInd);
impl_owned_with_names!(PavedVcon);
impl_owned_with_names!(PavedForall);
impl_owned_with_names!(PavedFunc);
impl_owned_with_names!(PavedMatch);
impl_owned_with_names!(PavedCall);
impl_owned_with_names!(PavedStub);
impl_owned_with_names!(PavedVconDef);
impl_owned_with_names!(PavedMatchCase);
impl_owned_with_names!(PavedParam);
impl_owned_with_names!(PavedArg);
impl_owned_with_names!(PavedVconDefs);
impl_owned_with_names!(PavedMatchCases);
impl_owned_with_names!(PavedParams);
impl_owned_with_names!(PavedArgs);

macro_rules! impl_owned_without_names {
    ($T:ty) => {
        impl<F> FormatWithParams<F> for $T
        where
            F: Copy,
            for<'a> PavedNodeFormattee<'a>: FormatWithParams<F>,
        {
            fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result {
                let path = self.path.as_path_ref();
                (&self.without_path)
                    .with_path(path)
                    .fmt_with_params(fmt_params, f)
            }
        }
    };
}
impl_owned_without_names!(PavedUniverse);
impl_owned_without_names!(PavedFieldRead);
impl_owned_without_names!(PavedFieldReads);

#[derive(Clone, Copy)]
pub struct PavedNodeFmtParams<Nfp, Pfp> {
    pub node_fmt_params: Nfp,
    pub path_fmt_params: Pfp,
}

macro_rules! impl_for_node {
    ($a:lifetime, $T:ty) => {
        impl<$a, Nfp, Pfp> FormatWithParams<PavedNodeFmtParams<Nfp, Pfp>> for $T
        where
            Nfp: Copy,
            Pfp: Copy,
            $T: FormatWithParams<Nfp>,
        {
            fn fmt_with_params(
                &self,
                fmt_params: PavedNodeFmtParams<Nfp, Pfp>,
                f: &mut Formatter,
            ) -> fmt::Result {
                self.fmt_with_params(fmt_params.node_fmt_params, f)
            }
        }
    };

    ($T:ty) => {
        impl<Nfp, Pfp> FormatWithParams<PavedNodeFmtParams<Nfp, Pfp>> for $T
        where
            Nfp: Copy,
            Pfp: Copy,
            $T: FormatWithParams<Nfp>,
        {
            fn fmt_with_params(
                &self,
                fmt_params: PavedNodeFmtParams<Nfp, Pfp>,
                f: &mut Formatter,
            ) -> fmt::Result {
                self.fmt_with_params(fmt_params.node_fmt_params, f)
            }
        }
    };
}
impl_for_node!('a, WithNames<'a, &'a Term>);
impl_for_node!('a, WithNames<'a, &'a Deb>);
impl_for_node!('a, WithNames<'a, &'a SharedInd>);
impl_for_node!('a, WithNames<'a, &'a SharedVcon>);
impl_for_node!('a, WithNames<'a, &'a SharedForall>);
impl_for_node!('a, WithNames<'a, &'a SharedFunc>);
impl_for_node!('a, WithNames<'a, &'a SharedMatch>);
impl_for_node!('a, WithNames<'a, &'a SharedCall>);
impl_for_node!('a, WithNames<'a, &'a SharedStub>);
impl_for_node!('a, WithNames<'a, &'a VconDef>);
impl_for_node!('a, WithNames<'a, &'a MatchCase>);
impl_for_node!('a, WithNames<'a, &'a Param>);
impl_for_node!('a, WithNames<'a, &'a Arg>);
impl_for_node!('a, WithNames<'a, &'a SharedVconDefs>);
impl_for_node!('a, WithNames<'a, &'a SharedMatchCases>);
impl_for_node!('a, WithNames<'a, &'a SharedParams>);
impl_for_node!('a, WithNames<'a, &'a SharedArgs>);
impl_for_node!(Universe);
impl_for_node!(FieldRead);
impl_for_node!(SharedFieldReads);

macro_rules! impl_node_path {
    ($name:expr, $a:lifetime, $T:ty) => {
        impl<$a, Nfp, Pfp> FormatWithParams<PavedNodeFmtParams<Nfp, Pfp>> for $T
        where
            Nfp: Copy,
            Pfp: Copy,
            $T: FormatWithParams<Pfp>,
        {
            fn fmt_with_params(
                &self,
                fmt_params: PavedNodeFmtParams<Nfp, Pfp>,
                f: &mut Formatter,
            ) -> fmt::Result {
                self.fmt_with_params(fmt_params.path_fmt_params, f)
            }
        }
    };
}
impl_node_path!("TermPathWithSpan", 'a, TermPathRef<'a>);
impl_node_path!("VconDefsPathWithSpan", 'a, VconDefsPathRef<'a>);
impl_node_path!("MatchCasesPathWithSpan", 'a, MatchCasesPathRef<'a>);
impl_node_path!("ParamsPathWithSpan", 'a, ParamsPathRef<'a>);
impl_node_path!("ArgsPathWithSpan", 'a, ArgsPathRef<'a>);
impl_node_path!("FieldReadsPathWithSpan", 'a, FieldReadsPathRef<'a>);
impl_node_path!("VconDefPathWithSpan", 'a, VconDefPathRef<'a>);
impl_node_path!("MatchCasePathWithSpan", 'a, MatchCasePathRef<'a>);
impl_node_path!("ParamPathWithSpan", 'a, ParamPathRef<'a>);
impl_node_path!("ArgPathWithSpan", 'a, ArgPathRef<'a>);
impl_node_path!("FieldReadPathWithSpan", 'a, FieldReadPathRef<'a>);
