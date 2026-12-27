use super::*;

#[derive(Debug, Clone, Copy)]
pub struct FormatNodePathUsingSourceMapSpan<M> {
    pub source_map: M,
}

macro_rules! impl_node_path {
    ($name:expr,  $T:ty) => {
        impl FormatWithParams<FormatNodePathUsingSourceMapSpan<&TermSourceMap>> for $T {
            fn fmt_with_params(
                &self,
                fmt_params: FormatNodePathUsingSourceMapSpan<&TermSourceMap>,
                f: &mut Formatter,
            ) -> fmt::Result {
                let path = self.to_owned_path();
                let Ok(span) = fmt_params.source_map.path_to_span(&path) else {
                    return f
                        .debug_struct("TriedToConvertBadPathToSpanError")
                        .field("path", &path)
                        .field("source_map", &fmt_params.source_map)
                        .finish();
                };

                f.debug_struct($name)
                    .field("span", &span)
                    .field("path", &path)
                    .finish()
            }
        }
    };
}
impl_node_path!("TermPathWithSpan", TermPathRef<'_>);
impl_node_path!("VconDefsPathWithSpan", VconDefsPathRef<'_>);
impl_node_path!("MatchCasesPathWithSpan", MatchCasesPathRef<'_>);
impl_node_path!("ParamsPathWithSpan", ParamsPathRef<'_>);
impl_node_path!("ArgsPathWithSpan", ArgsPathRef<'_>);
impl_node_path!("FieldReadsPathWithSpan", FieldReadsPathRef<'_>);
impl_node_path!("VconDefPathWithSpan", VconDefPathRef<'_>);
impl_node_path!("MatchCasePathWithSpan", MatchCasePathRef<'_>);
impl_node_path!("ParamPathWithSpan", ParamPathRef<'_>);
impl_node_path!("ArgPathWithSpan", ArgPathRef<'_>);
impl_node_path!("FieldReadPathWithSpan", FieldReadPathRef<'_>);
