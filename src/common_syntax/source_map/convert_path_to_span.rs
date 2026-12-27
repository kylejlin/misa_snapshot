use super::*;

pub trait ConvertPathToSpan<P> {
    fn path_to_span(&self, path: P) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError>;
}

#[derive(Debug, Clone)]
pub enum SpanOrParentSpan {
    OwnSpan(Span),
    ParentSpan(Span),
}

pub struct CouldNotConvertPathToSpanError;

impl ConvertPathToSpan<&TermPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &TermPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        self.follow(path)
            .and_then(|map| map.span())
            .map(|s| SpanOrParentSpan::OwnSpan(s.clone()))
            .ok_or_else(|| CouldNotConvertPathToSpanError)
    }
}

impl ConvertPathToSpan<&VconDefsPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &VconDefsPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        let map = self
            .follow(path)
            .ok_or_else(|| CouldNotConvertPathToSpanError)?;

        let (sequence_map, parent_map) = match map {
            RefOrAliasSpan::NonAlias(m) => m,
            RefOrAliasSpan::AliasSpan(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
        };

        let span = sequence_map
            .span()
            .map(SpanOrParentSpan::OwnSpan)
            .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(parent_map.span.clone()));

        Ok(span)
    }
}
impl ConvertPathToSpan<&MatchCasesPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &MatchCasesPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        let map = self
            .follow(path)
            .ok_or_else(|| CouldNotConvertPathToSpanError)?;

        let (sequence_map, parent_map) = match map {
            RefOrAliasSpan::NonAlias(m) => m,
            RefOrAliasSpan::AliasSpan(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
        };

        let span = sequence_map
            .span()
            .map(SpanOrParentSpan::OwnSpan)
            .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(parent_map.span.clone()));

        Ok(span)
    }
}
impl ConvertPathToSpan<&ParamsPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &ParamsPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        match path {
            ParamsPath::IndSelectors(ind_path) => {
                let ind_map = self
                    .follow(ind_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let ind_map = match ind_map {
                    TermSourceMap::Ind(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &ind_map.selector_params;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(ind_map.span.clone()));
                Ok(span)
            }

            ParamsPath::VconDef(vcon_def_path) => {
                let vcon_def_map = self
                    .follow(vcon_def_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let vcon_def_map = match vcon_def_map {
                    RefOrAliasSpan::NonAlias(m) => m,
                    RefOrAliasSpan::AliasSpan(s) => {
                        return Ok(SpanOrParentSpan::OwnSpan(s.clone()));
                    }
                };
                let sequence_map = &vcon_def_map.params;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(vcon_def_map.span.clone()));
                Ok(span)
            }

            ParamsPath::Forall(forall_path) => {
                let forall_map = self
                    .follow(forall_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let forall_map = match forall_map {
                    TermSourceMap::Forall(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &forall_map.params;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(forall_map.span.clone()));
                Ok(span)
            }

            ParamsPath::Func(func_path) => {
                let func_map = self
                    .follow(func_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let func_map = match func_map {
                    TermSourceMap::Func(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &func_map.params;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(func_map.span.clone()));
                Ok(span)
            }
        }
    }
}
impl ConvertPathToSpan<&ArgsPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &ArgsPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        match path {
            ArgsPath::IndTags(ind_path) => {
                let ind_map = self
                    .follow(ind_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let ind_map = match ind_map {
                    TermSourceMap::Ind(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &ind_map.tags;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(ind_map.span.clone()));
                Ok(span)
            }

            ArgsPath::VconDefSelectors(vcon_def_path) => {
                let vcon_def_map = self
                    .follow(vcon_def_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let vcon_def_map = match vcon_def_map {
                    RefOrAliasSpan::NonAlias(m) => m,
                    RefOrAliasSpan::AliasSpan(s) => {
                        return Ok(SpanOrParentSpan::OwnSpan(s.clone()));
                    }
                };
                let sequence_map = &vcon_def_map.selector_args;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(vcon_def_map.span.clone()));
                Ok(span)
            }

            ArgsPath::Call(call_path) => {
                let call_map = self
                    .follow(call_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let call_map = match call_map {
                    TermSourceMap::Call(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &call_map.args;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(call_map.span.clone()));
                Ok(span)
            }
        }
    }
}
impl ConvertPathToSpan<&FieldReadsPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &FieldReadsPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        match path {
            FieldReadsPath::MatchOutputType(match_path) => {
                let match_map = self
                    .follow(match_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let match_map = match match_map {
                    TermSourceMap::Match(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &match_map.output_type_selector_field_reads;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(match_map.span.clone()));
                Ok(span)
            }

            FieldReadsPath::MatchCase(case_path) => {
                let case_map = self
                    .follow(case_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let case_map = match case_map {
                    RefOrAliasSpan::NonAlias(m) => m,
                    RefOrAliasSpan::AliasSpan(s) => {
                        return Ok(SpanOrParentSpan::OwnSpan(s.clone()));
                    }
                };
                let sequence_map = &case_map.field_reads;

                let span = sequence_map
                    .span()
                    .map(SpanOrParentSpan::OwnSpan)
                    .unwrap_or_else(|| SpanOrParentSpan::ParentSpan(case_map.span.clone()));
                Ok(span)
            }
        }
    }
}

impl ConvertPathToSpan<&VconDefPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &VconDefPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        let map = self
            .follow(path)
            .ok_or_else(|| CouldNotConvertPathToSpanError)?;

        let map = match map {
            RefOrAliasSpan::NonAlias(m) => m,
            RefOrAliasSpan::AliasSpan(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
        };

        Ok(SpanOrParentSpan::OwnSpan(map.span()))
    }
}
impl ConvertPathToSpan<&MatchCasePath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &MatchCasePath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        let map = self
            .follow(path)
            .ok_or_else(|| CouldNotConvertPathToSpanError)?;

        let map = match map {
            RefOrAliasSpan::NonAlias(m) => m,
            RefOrAliasSpan::AliasSpan(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
        };

        Ok(SpanOrParentSpan::OwnSpan(map.span()))
    }
}
impl ConvertPathToSpan<&ParamPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &ParamPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        match &path.sequence_path {
            ParamsPath::IndSelectors(ind_path) => {
                let ind_map = self
                    .follow(ind_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let ind_map = match ind_map {
                    TermSourceMap::Ind(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &ind_map.selector_params;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }

            ParamsPath::VconDef(vcon_def_path) => {
                let vcon_def_map = self
                    .follow(vcon_def_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let vcon_def_map = match vcon_def_map {
                    RefOrAliasSpan::NonAlias(m) => m,
                    RefOrAliasSpan::AliasSpan(s) => {
                        return Ok(SpanOrParentSpan::OwnSpan(s.clone()));
                    }
                };
                let sequence_map = &vcon_def_map.params;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }

            ParamsPath::Forall(forall_path) => {
                let forall_map = self
                    .follow(forall_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let forall_map = match forall_map {
                    TermSourceMap::Forall(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &forall_map.params;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }

            ParamsPath::Func(func_path) => {
                let func_map = self
                    .follow(func_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let func_map = match func_map {
                    TermSourceMap::Func(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &func_map.params;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }
        }
    }
}
impl ConvertPathToSpan<&ArgPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &ArgPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        match &path.sequence_path {
            ArgsPath::IndTags(ind_path) => {
                let ind_map = self
                    .follow(ind_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let ind_map = match ind_map {
                    TermSourceMap::Ind(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &ind_map.tags;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }

            ArgsPath::VconDefSelectors(vcon_def_path) => {
                let vcon_def_map = self
                    .follow(vcon_def_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let vcon_def_map = match vcon_def_map {
                    RefOrAliasSpan::NonAlias(m) => m,
                    RefOrAliasSpan::AliasSpan(s) => {
                        return Ok(SpanOrParentSpan::OwnSpan(s.clone()));
                    }
                };
                let sequence_map = &vcon_def_map.selector_args;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }

            ArgsPath::Call(call_path) => {
                let call_map = self
                    .follow(call_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let call_map = match call_map {
                    TermSourceMap::Call(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &call_map.args;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }
        }
    }
}
impl ConvertPathToSpan<&FieldReadPath> for TermSourceMap {
    fn path_to_span(
        &self,
        path: &FieldReadPath,
    ) -> Result<SpanOrParentSpan, CouldNotConvertPathToSpanError> {
        match &path.sequence_path {
            FieldReadsPath::MatchOutputType(match_path) => {
                let match_map = self
                    .follow(match_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let match_map = match match_map {
                    TermSourceMap::Match(m) => m,
                    TermSourceMap::Alias(s) => return Ok(SpanOrParentSpan::OwnSpan(s.clone())),
                    _ => return Err(CouldNotConvertPathToSpanError),
                };
                let sequence_map = &match_map.output_type_selector_field_reads;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }

            FieldReadsPath::MatchCase(case_path) => {
                let case_map = self
                    .follow(case_path)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?;
                let case_map = match case_map {
                    RefOrAliasSpan::NonAlias(m) => m,
                    RefOrAliasSpan::AliasSpan(s) => {
                        return Ok(SpanOrParentSpan::OwnSpan(s.clone()));
                    }
                };
                let sequence_map = &case_map.field_reads;

                let span = sequence_map
                    .items
                    .get(path.index)
                    .ok_or_else(|| CouldNotConvertPathToSpanError)?
                    .span
                    .clone();
                Ok(SpanOrParentSpan::OwnSpan(span))
            }
        }
    }
}

impl<T> SequenceSourceMap<T>
where
    T: GetSpan,
{
    fn span(&self) -> Option<Span> {
        if self.items.is_empty() {
            return None;
        }

        let first = self.items[0].span();
        let last = self.items.last().unwrap().span();
        Some(first.merge(&last).unwrap())
    }
}
macro_rules! impl_simple_get_span {
    ($T:ty) => {
        impl GetSpan for $T {
            fn span(&self) -> Span {
                self.span.clone()
            }
        }
    };
}
impl_simple_get_span!(VconDefSourceMap);
impl_simple_get_span!(MatchCaseSourceMap);
impl_simple_get_span!(ParamSourceMap);
impl_simple_get_span!(ArgSourceMap);
impl_simple_get_span!(FieldReadSourceMap);

trait FollowPath<'a, P> {
    type Out;

    fn follow(&'a self, path: P) -> Option<Self::Out>;
}

impl<'a, 'e, M> FollowPath<'a, &'e TermPath> for M
where
    M: FollowPath<'a, &'e [TermPathEdge]>,
{
    type Out = <M as FollowPath<'a, &'e [TermPathEdge]>>::Out;

    fn follow(&'a self, path: &'e TermPath) -> Option<Self::Out> {
        self.follow(path.edges.as_slice())
    }
}

impl<'a> FollowPath<'a, &[TermPathEdge]> for TermSourceMap {
    type Out = &'a TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        match self {
            TermSourceMap::JunkSentinel => None,

            TermSourceMap::Leaf(_) => {
                if path.is_empty() {
                    Some(self)
                } else {
                    None
                }
            }

            TermSourceMap::Alias(_) => Some(self),

            TermSourceMap::Ind(m) => m.deref().with_upcasted(self).follow(path),
            TermSourceMap::Vcon(m) => m.deref().with_upcasted(self).follow(path),
            TermSourceMap::Forall(m) => m.deref().with_upcasted(self).follow(path),
            TermSourceMap::Func(m) => m.deref().with_upcasted(self).follow(path),
            TermSourceMap::Match(m) => m.deref().with_upcasted(self).follow(path),
            TermSourceMap::Call(m) => m.deref().with_upcasted(self).follow(path),
            TermSourceMap::Stub(m) => m.deref().with_upcasted(self).follow(path),
        }
    }
}

#[derive(Clone, Copy)]
struct WithUpcasted<D, U> {
    without_upcasted: D,
    upcasted: U,
}
trait AttachUpcast<U>: Sized {
    fn with_upcasted(self, upcasted: U) -> WithUpcasted<Self, U> {
        WithUpcasted {
            without_upcasted: self,
            upcasted,
        }
    }
}
impl<D, U> AttachUpcast<U> for D {}

impl<'a, 'b> FollowPath<'a, &[TermPathEdge]> for WithUpcasted<&'b IndSourceMap, &'b TermSourceMap> {
    type Out = &'b TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        let [head, tail @ ..] = path else {
            return Some(self.upcasted);
        };
        let term = self.without_upcasted;

        // Shadow `path` so we don't accidentally pass it into something
        // we intended to pass `tail` to.
        #[allow(unused_variables)]
        let path = ();

        match head {
            &TermPathEdge::IndTagValue(arg_index) => {
                term.tags.items.get(arg_index)?.value.follow(tail)
            }

            &TermPathEdge::IndSelectorParamType(param_index) => term
                .selector_params
                .items
                .get(param_index)?
                .type_
                .follow(tail),

            &TermPathEdge::IndVconDefParamType {
                variant_index,
                param_index,
            } => term
                .vcon_defs
                .items
                .get(variant_index)?
                .params
                .items
                .get(param_index)?
                .type_
                .follow(tail),

            &TermPathEdge::IndVconDefSelectorArgValue {
                variant_index,
                arg_index,
            } => term
                .vcon_defs
                .items
                .get(variant_index)?
                .selector_args
                .items
                .get(arg_index)?
                .value
                .follow(tail),

            _ => None,
        }
    }
}

impl<'a, 'b> FollowPath<'a, &[TermPathEdge]>
    for WithUpcasted<&'b VconSourceMap, &'b TermSourceMap>
{
    type Out = &'b TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        let [head, tail @ ..] = path else {
            return Some(self.upcasted);
        };
        let term = self.without_upcasted;

        // Shadow `path` so we don't accidentally pass it into something
        // we intended to pass `tail` to.
        #[allow(unused_variables)]
        let path = ();

        match head {
            TermPathEdge::VconTypeFamily => term.type_family.follow(tail),
            _ => None,
        }
    }
}

impl<'a, 'b> FollowPath<'a, &[TermPathEdge]>
    for WithUpcasted<&'b ForallSourceMap, &'b TermSourceMap>
{
    type Out = &'b TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        let [head, tail @ ..] = path else {
            return Some(self.upcasted);
        };
        let term = self.without_upcasted;

        // Shadow `path` so we don't accidentally pass it into something
        // we intended to pass `tail` to.
        #[allow(unused_variables)]
        let path = ();

        match head {
            &TermPathEdge::ForallParamType(param_index) => {
                term.params.items.get(param_index)?.type_.follow(tail)
            }
            TermPathEdge::ForallOutputType => term.output_type.follow(tail),
            _ => None,
        }
    }
}

impl<'a, 'b> FollowPath<'a, &[TermPathEdge]>
    for WithUpcasted<&'b FuncSourceMap, &'b TermSourceMap>
{
    type Out = &'b TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        let [head, tail @ ..] = path else {
            return Some(self.upcasted);
        };
        let term = self.without_upcasted;

        // Shadow `path` so we don't accidentally pass it into something
        // we intended to pass `tail` to.
        #[allow(unused_variables)]
        let path = ();

        match head {
            &TermPathEdge::FuncParamType(param_index) => {
                term.params.items.get(param_index)?.type_.follow(tail)
            }
            TermPathEdge::FuncOutputType => term.output_type.follow(tail),
            TermPathEdge::FuncOutput => term.output.follow(tail),
            _ => None,
        }
    }
}

impl<'a, 'b> FollowPath<'a, &[TermPathEdge]>
    for WithUpcasted<&'b MatchSourceMap, &'b TermSourceMap>
{
    type Out = &'b TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        let [head, tail @ ..] = path else {
            return Some(self.upcasted);
        };
        let term = self.without_upcasted;

        // Shadow `path` so we don't accidentally pass it into something
        // we intended to pass `tail` to.
        #[allow(unused_variables)]
        let path = ();

        match head {
            TermPathEdge::MatchMatchee => term.matchee.follow(tail),
            TermPathEdge::MatchOutputType => term.output_type.follow(tail),
            &TermPathEdge::MatchCaseOutput(case_index) => {
                term.cases.items.get(case_index)?.output.follow(tail)
            }
            _ => None,
        }
    }
}

impl<'a, 'b> FollowPath<'a, &[TermPathEdge]>
    for WithUpcasted<&'b CallSourceMap, &'b TermSourceMap>
{
    type Out = &'b TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        let [head, tail @ ..] = path else {
            return Some(self.upcasted);
        };
        let term = self.without_upcasted;

        // Shadow `path` so we don't accidentally pass it into something
        // we intended to pass `tail` to.
        #[allow(unused_variables)]
        let path = ();

        match head {
            TermPathEdge::CallCallee => term.callee.follow(tail),
            &TermPathEdge::CallArgValue(arg_index) => {
                term.args.items.get(arg_index)?.value.follow(tail)
            }
            _ => None,
        }
    }
}

impl<'a, 'b> FollowPath<'a, &[TermPathEdge]>
    for WithUpcasted<&'b StubSourceMap, &'b TermSourceMap>
{
    type Out = &'b TermSourceMap;

    fn follow(&'a self, path: &[TermPathEdge]) -> Option<Self::Out> {
        let [head, tail @ ..] = path else {
            return Some(self.upcasted);
        };
        let term = self.without_upcasted;

        // Shadow `path` so we don't accidentally pass it into something
        // we intended to pass `tail` to.
        #[allow(unused_variables)]
        let path = ();

        match head {
            TermPathEdge::StubType => term.type_.follow(tail),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum RefOrAliasSpan<'a, T> {
    NonAlias(T),
    AliasSpan(&'a Span),
}

impl<'a> FollowPath<'a, &VconDefsPath> for TermSourceMap {
    type Out = RefOrAliasSpan<'a, (&'a VconDefsSourceMap, &'a IndSourceMap)>;

    fn follow(&'a self, path: &VconDefsPath) -> Option<Self::Out> {
        let map = self.follow(&path.ind_path)?;

        let ind_map = match map {
            TermSourceMap::Ind(m) => m,

            TermSourceMap::Alias(s) => return Some(RefOrAliasSpan::AliasSpan(s)),

            _ => return None,
        };

        Some(RefOrAliasSpan::NonAlias((&ind_map.vcon_defs, ind_map)))
    }
}
impl<'a> FollowPath<'a, &VconDefPath> for TermSourceMap {
    type Out = RefOrAliasSpan<'a, &'a VconDefSourceMap>;

    fn follow(&'a self, path: &VconDefPath) -> Option<Self::Out> {
        let map = self.follow(&path.sequence_path)?;

        let (sequence_map, _) = match map {
            RefOrAliasSpan::NonAlias(m) => m,
            RefOrAliasSpan::AliasSpan(s) => return Some(RefOrAliasSpan::AliasSpan(s)),
        };

        Some(RefOrAliasSpan::NonAlias(
            sequence_map.items.get(path.index)?,
        ))
    }
}

impl<'a> FollowPath<'a, &MatchCasesPath> for TermSourceMap {
    type Out = RefOrAliasSpan<'a, (&'a MatchCasesSourceMap, &'a MatchSourceMap)>;

    fn follow(&'a self, path: &MatchCasesPath) -> Option<Self::Out> {
        let map = self.follow(&path.match_path)?;

        let match_map = match map {
            TermSourceMap::Match(m) => m,

            TermSourceMap::Alias(s) => return Some(RefOrAliasSpan::AliasSpan(s)),

            _ => return None,
        };

        Some(RefOrAliasSpan::NonAlias((&match_map.cases, match_map)))
    }
}
impl<'a> FollowPath<'a, &MatchCasePath> for TermSourceMap {
    type Out = RefOrAliasSpan<'a, &'a MatchCaseSourceMap>;

    fn follow(&'a self, path: &MatchCasePath) -> Option<Self::Out> {
        let map = self.follow(&path.sequence_path)?;

        let (sequence_map, _) = match map {
            RefOrAliasSpan::NonAlias(m) => m,
            RefOrAliasSpan::AliasSpan(s) => return Some(RefOrAliasSpan::AliasSpan(s)),
        };

        Some(RefOrAliasSpan::NonAlias(
            sequence_map.items.get(path.index)?,
        ))
    }
}
