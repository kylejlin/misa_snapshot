use super::*;

pub trait AsPathRef<'a> {
    type Ref;

    fn as_path_ref(&'a self) -> Self::Ref;
}

impl<'a> AsPathRef<'a> for TermPath {
    type Ref = TermPathRef<'a>;

    fn as_path_ref(&'a self) -> Self::Ref {
        TermPathRef::Base(&self.edges)
    }
}

impl<'a> AsPathRef<'a> for VconDefsPath {
    type Ref = VconDefsPathRef<'a>;

    fn as_path_ref(&'a self) -> Self::Ref {
        VconDefsPathRef {
            ind_path: self.ind_path.as_path_ref(),
        }
    }
}

impl<'a> AsPathRef<'a> for MatchCasesPath {
    type Ref = MatchCasesPathRef<'a>;

    fn as_path_ref(&'a self) -> Self::Ref {
        MatchCasesPathRef {
            match_path: self.match_path.as_path_ref(),
        }
    }
}

impl<'a> AsPathRef<'a> for ParamsPath {
    type Ref = ParamsPathRef<'a>;

    fn as_path_ref(&'a self) -> Self::Ref {
        match self {
            ParamsPath::IndSelectors(path) => ParamsPathRef::IndSelectors(path.as_path_ref()),
            ParamsPath::VconDef(path) => ParamsPathRef::VconDef(path.as_path_ref()),
            ParamsPath::Forall(path) => ParamsPathRef::Forall(path.as_path_ref()),
            ParamsPath::Func(path) => ParamsPathRef::Func(path.as_path_ref()),
        }
    }
}

impl<'a> AsPathRef<'a> for ArgsPath {
    type Ref = ArgsPathRef<'a>;

    fn as_path_ref(&'a self) -> Self::Ref {
        match self {
            ArgsPath::IndTags(path) => ArgsPathRef::IndTags(path.as_path_ref()),
            ArgsPath::VconDefSelectors(path) => ArgsPathRef::VconDefSelectors(path.as_path_ref()),
            ArgsPath::Call(path) => ArgsPathRef::Call(path.as_path_ref()),
        }
    }
}

impl<'a> AsPathRef<'a> for FieldReadsPath {
    type Ref = FieldReadsPathRef<'a>;

    fn as_path_ref(&'a self) -> Self::Ref {
        match self {
            FieldReadsPath::MatchOutputType(path) => {
                FieldReadsPathRef::MatchOutputType(path.as_path_ref())
            }
            FieldReadsPath::MatchCase(path) => FieldReadsPathRef::MatchCase(path.as_path_ref()),
        }
    }
}

impl<'a, T> AsPathRef<'a> for SequenceElementPath<T>
where
    T: AsPathRef<'a>,
{
    type Ref = SequenceElementPath<T::Ref>;

    fn as_path_ref(&'a self) -> Self::Ref {
        SequenceElementPath {
            sequence_path: self.sequence_path.as_path_ref(),
            index: self.index,
        }
    }
}
