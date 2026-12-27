use super::*;

pub trait ToOwnedPath {
    type Owned;

    fn to_owned_path(&self) -> Self::Owned;
}

impl ToOwnedPath for TermPathRef<'_> {
    type Owned = TermPath;

    fn to_owned_path(&self) -> Self::Owned {
        match self {
            Self::Base(edges) => TermPath {
                edges: edges.to_vec(),
            },
            Self::Extend(left, right) => {
                let mut out = left.to_owned_path();
                out.edges.push(*right);
                out
            }
        }
    }
}

impl ToOwnedPath for VconDefsPathRef<'_> {
    type Owned = VconDefsPath;

    fn to_owned_path(&self) -> Self::Owned {
        VconDefsPath {
            ind_path: self.ind_path.to_owned_path(),
        }
    }
}

impl ToOwnedPath for MatchCasesPathRef<'_> {
    type Owned = MatchCasesPath;

    fn to_owned_path(&self) -> Self::Owned {
        MatchCasesPath {
            match_path: self.match_path.to_owned_path(),
        }
    }
}

impl ToOwnedPath for ParamsPathRef<'_> {
    type Owned = ParamsPath;

    fn to_owned_path(&self) -> Self::Owned {
        match self {
            Self::IndSelectors(path) => ParamsPath::IndSelectors(path.to_owned_path()),
            Self::VconDef(path) => ParamsPath::VconDef(path.to_owned_path()),
            Self::Forall(path) => ParamsPath::Forall(path.to_owned_path()),
            Self::Func(path) => ParamsPath::Func(path.to_owned_path()),
        }
    }
}

impl ToOwnedPath for ArgsPathRef<'_> {
    type Owned = ArgsPath;

    fn to_owned_path(&self) -> Self::Owned {
        match self {
            Self::IndTags(path) => ArgsPath::IndTags(path.to_owned_path()),
            Self::VconDefSelectors(path) => ArgsPath::VconDefSelectors(path.to_owned_path()),
            Self::Call(path) => ArgsPath::Call(path.to_owned_path()),
        }
    }
}

impl ToOwnedPath for FieldReadsPathRef<'_> {
    type Owned = FieldReadsPath;

    fn to_owned_path(&self) -> Self::Owned {
        match self {
            Self::MatchOutputType(path) => FieldReadsPath::MatchOutputType(path.to_owned_path()),
            Self::MatchCase(path) => FieldReadsPath::MatchCase(path.to_owned_path()),
        }
    }
}

impl<T: ToOwnedPath> ToOwnedPath for SequenceElementPath<T> {
    type Owned = SequenceElementPath<T::Owned>;

    fn to_owned_path(&self) -> Self::Owned {
        SequenceElementPath {
            sequence_path: self.sequence_path.to_owned_path(),
            index: self.index,
        }
    }
}
