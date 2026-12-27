use super::*;

impl<'a> Counts<'a> {
    pub fn sorted_interleavable_nodes(&self) -> Vec<WithCount<InterleavableAstNodeRef<'a>>> {
        fn frequent_deep_before_infrequent_shallow(
            a: &WithCount<InterleavableAstNodeRef>,
            b: &WithCount<InterleavableAstNodeRef>,
        ) -> Ordering {
            let by_count = a
                .count
                .total_occurrences
                .cmp(&b.count.total_occurrences)
                .reverse()
                .then_with(|| a.count.max_depth.cmp(&b.count.max_depth).reverse());

            by_count.then_with(|| a.without_count.digest().cmp(&b.without_count.digest()))
        }

        let terms = self
            .term
            .values()
            .map(|t| InterleavableAstNodeRef::Term(t.without_count).with_count(t.count.clone()));

        let vcon_defs = self.vcon_defs.values().map(|t| {
            InterleavableAstNodeRef::VconDefs(t.without_count).with_count(t.count.clone())
        });

        let match_cases = self.match_cases.values().map(|t| {
            InterleavableAstNodeRef::MatchCases(t.without_count).with_count(t.count.clone())
        });

        let params = self
            .params
            .values()
            .map(|t| InterleavableAstNodeRef::Params(t.without_count).with_count(t.count.clone()));

        let args = self
            .args
            .values()
            .map(|t| InterleavableAstNodeRef::Args(t.without_count).with_count(t.count.clone()));

        let mut out: Vec<_> = terms
            .chain(vcon_defs)
            .chain(match_cases)
            .chain(params)
            .chain(args)
            .collect();

        out.sort_unstable_by(frequent_deep_before_infrequent_shallow);

        out
    }

    pub fn sorted_non_interleavable_nodes(
        &self,
    ) -> (
        Vec<WithCount<&'a SharedName>>,
        Vec<WithCount<&'a SharedFieldReads>>,
    ) {
        fn frequent_deep_before_infrequent_shallow<T>(
            a: &WithCount<&Shared<WithDigest<T>>>,
            b: &WithCount<&Shared<WithDigest<T>>>,
        ) -> Ordering {
            let by_count = a
                .count
                .total_occurrences
                .cmp(&b.count.total_occurrences)
                .reverse()
                .then_with(|| a.count.max_depth.cmp(&b.count.max_depth).reverse());

            by_count.then_with(|| a.without_count.digest.cmp(&b.without_count.digest))
        }

        let mut names: Vec<_> = self.name.values().cloned().collect();
        names.sort_unstable_by(frequent_deep_before_infrequent_shallow);

        let mut field_reads: Vec<_> = self.field_reads.values().cloned().collect();
        field_reads.sort_unstable_by(frequent_deep_before_infrequent_shallow);

        (names, field_reads)
    }
}

#[derive(Clone, Copy)]
pub enum InterleavableAstNodeRef<'a> {
    Term(&'a Term),
    VconDefs(&'a SharedVconDefs),
    MatchCases(&'a SharedMatchCases),
    Params(&'a SharedParams),
    Args(&'a SharedArgs),
}

impl InterleavableAstNodeRef<'_> {
    fn digest(self) -> Digest {
        match self {
            Self::Term(t) => t.digest(),
            Self::VconDefs(t) => t.digest,
            Self::MatchCases(t) => t.digest,
            Self::Params(t) => t.digest,
            Self::Args(t) => t.digest,
        }
    }
}

impl<'a> InterleavableAstNodeRef<'a> {
    pub fn as_term(self) -> Option<&'a Term> {
        match self {
            InterleavableAstNodeRef::Term(t) => Some(t),
            _ => None,
        }
    }
}
