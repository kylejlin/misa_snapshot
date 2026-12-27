use super::*;

#[derive(Default)]
pub struct Counts<'a> {
    pub term: DigestMap<WithCount<&'a Term>>,
    pub vcon_defs: DigestMap<WithCount<&'a SharedVconDefs>>,
    pub match_cases: DigestMap<WithCount<&'a SharedMatchCases>>,
    pub params: DigestMap<WithCount<&'a SharedParams>>,
    pub args: DigestMap<WithCount<&'a SharedArgs>>,
    pub field_reads: DigestMap<WithCount<&'a SharedFieldReads>>,
    pub name: DigestMap<WithCount<&'a SharedName>>,
}

impl<'a> Counts<'a> {
    pub fn for_term(t: &'a Term) -> Self {
        let mut out = Counts::default();
        t.write_counts(Depth::ZERO, &mut out);
        out
    }
}

#[derive(Clone)]
pub struct WithCount<T> {
    pub without_count: T,
    pub count: Count,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Count {
    pub total_occurrences: usize,
    pub max_depth: Depth,
}

/// Represents the depth of a node in the AST.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Depth {
    raw: usize,
}
impl Depth {
    const ZERO: Self = Self { raw: 0 };
}

impl Count {
    fn record_occurrence(&mut self, depth: OwnDepth) {
        self.total_occurrences += 1;
        self.max_depth = self.max_depth.max(depth.raw);
    }

    fn first_occurrence(depth: OwnDepth) -> Self {
        Self {
            total_occurrences: 1,
            max_depth: depth.raw,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct OwnDepth {
    raw: Depth,
}

trait WriteCounts: ShallowWriteOwnCount + WriteDescendantCounts {
    fn write_counts<'a>(&'a self, depth: Depth, out: &mut Counts<'a>) {
        self.shallow_write_own_count(OwnDepth { raw: depth }, out);
        self.write_descendant_counts(Depth { raw: depth.raw + 1 }, out);
    }
}
impl<T> WriteCounts for T where T: ShallowWriteOwnCount + WriteDescendantCounts {}

trait ShallowWriteOwnCount {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>);
}

trait WriteDescendantCounts {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>);
}

impl ShallowWriteOwnCount for Term {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        out.term
            .entry(self.digest())
            .and_modify(|existing| existing.count.record_occurrence(depth))
            .or_insert(self.with_count(Count::first_occurrence(depth)));
    }
}

impl ShallowWriteOwnCount for SharedVconDefs {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        out.vcon_defs
            .entry(self.digest)
            .and_modify(|existing| existing.count.record_occurrence(depth))
            .or_insert(self.with_count(Count::first_occurrence(depth)));
    }
}

impl ShallowWriteOwnCount for SharedMatchCases {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        out.match_cases
            .entry(self.digest)
            .and_modify(|existing| existing.count.record_occurrence(depth))
            .or_insert(self.with_count(Count::first_occurrence(depth)));
    }
}

impl ShallowWriteOwnCount for SharedParams {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        out.params
            .entry(self.digest)
            .and_modify(|existing| existing.count.record_occurrence(depth))
            .or_insert(self.with_count(Count::first_occurrence(depth)));
    }
}

impl ShallowWriteOwnCount for SharedArgs {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        out.args
            .entry(self.digest)
            .and_modify(|existing| existing.count.record_occurrence(depth))
            .or_insert(self.with_count(Count::first_occurrence(depth)));
    }
}

impl ShallowWriteOwnCount for SharedFieldReads {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        out.field_reads
            .entry(self.digest)
            .and_modify(|existing| existing.count.record_occurrence(depth))
            .or_insert(self.with_count(Count::first_occurrence(depth)));
    }
}

impl ShallowWriteOwnCount for HardName {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        self.raw.shallow_write_own_count(depth, out);
    }
}
impl ShallowWriteOwnCount for SoftName {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        self.raw.shallow_write_own_count(depth, out);
    }
}
impl ShallowWriteOwnCount for SharedName {
    fn shallow_write_own_count<'a>(&'a self, depth: OwnDepth, out: &mut Counts<'a>) {
        out.name
            .entry(self.digest)
            .and_modify(|existing| existing.count.record_occurrence(depth))
            .or_insert(self.with_count(Count::first_occurrence(depth)));
    }
}

impl WriteDescendantCounts for Term {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        match self {
            Term::Ind(t) => t.write_descendant_counts(descendant_depth, out),
            Term::Vcon(t) => t.write_descendant_counts(descendant_depth, out),
            Term::Forall(t) => t.write_descendant_counts(descendant_depth, out),
            Term::Func(t) => t.write_descendant_counts(descendant_depth, out),
            Term::Match(t) => t.write_descendant_counts(descendant_depth, out),
            Term::Call(t) => t.write_descendant_counts(descendant_depth, out),
            Term::Stub(t) => t.write_descendant_counts(descendant_depth, out),

            // Debs and Universes are leaf nodes (i.e., they have no descendants).
            Term::Deb(_) | Term::Universe(_) => {}
        }
    }
}

impl WriteDescendantCounts for SharedDeb {
    fn write_descendant_counts<'a>(&'a self, _: Depth, _: &mut Counts<'a>) {
        // SharedDeb is a leaf node.
    }
}

impl WriteDescendantCounts for SharedUniverse {
    fn write_descendant_counts<'a>(&'a self, _: Depth, _: &mut Counts<'a>) {
        // SharedUniverse is a leaf node.
    }
}

impl WriteDescendantCounts for SharedInd {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        self.tags.write_counts(descendant_depth, out);
        self.hard_name.write_counts(descendant_depth, out);
        self.recursor_name.write_counts(descendant_depth, out);
        self.selector_params.write_counts(descendant_depth, out);
        self.vcon_defs.write_counts(descendant_depth, out);
    }
}

impl WriteDescendantCounts for SharedVcon {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        self.asserted_variant_name
            .write_counts(descendant_depth, out);
        self.type_family.write_counts(descendant_depth, out);
    }
}

impl WriteDescendantCounts for SharedForall {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        self.params.write_counts(descendant_depth, out);
        self.output_type.write_counts(descendant_depth, out);
    }
}

impl WriteDescendantCounts for SharedFunc {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        self.recursor_name.write_counts(descendant_depth, out);
        self.params.write_counts(descendant_depth, out);
        self.output_type.write_counts(descendant_depth, out);
        self.output.write_counts(descendant_depth, out);
    }
}

impl WriteDescendantCounts for SharedMatch {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        self.matchee.write_counts(descendant_depth, out);
        self.output_type_selector_field_reads
            .write_counts(descendant_depth, out);
        self.output_type_matchee_param_name
            .write_counts(descendant_depth, out);
        self.output_type.write_counts(descendant_depth, out);
        self.cases.write_counts(descendant_depth, out);
    }
}

impl WriteDescendantCounts for SharedCall {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        self.callee.write_counts(descendant_depth, out);
        self.args.write_counts(descendant_depth, out);
    }
}

impl WriteDescendantCounts for SharedStub {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        self.type_.write_counts(descendant_depth, out);
    }
}

impl WriteDescendantCounts for SharedVconDefs {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        for vcon_def in self.as_slice() {
            vcon_def.variant_name.write_counts(descendant_depth, out);
            vcon_def.params.write_counts(descendant_depth, out);
            vcon_def.selector_args.write_counts(descendant_depth, out);
        }
    }
}

impl WriteDescendantCounts for SharedMatchCases {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        for case in self.as_slice() {
            case.asserted_variant_name
                .write_counts(descendant_depth, out);
            case.field_reads.write_counts(descendant_depth, out);
            case.output.write_counts(descendant_depth, out);
        }
    }
}

impl WriteDescendantCounts for SharedParams {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        for param in self.as_slice() {
            param.label.write_counts(descendant_depth, out);
            param.name.write_counts(descendant_depth, out);
            param.type_.write_counts(descendant_depth, out);
        }
    }
}

impl WriteDescendantCounts for SharedArgs {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        for arg in self.as_slice() {
            arg.asserted_label.write_counts(descendant_depth, out);
            arg.value.write_counts(descendant_depth, out);
        }
    }
}

impl WriteDescendantCounts for SharedFieldReads {
    fn write_descendant_counts<'a>(&'a self, descendant_depth: Depth, out: &mut Counts<'a>) {
        for field_read in self.as_slice() {
            field_read
                .asserted_label
                .write_counts(descendant_depth, out);
            field_read.name.write_counts(descendant_depth, out);
        }
    }
}

impl WriteDescendantCounts for HardName {
    fn write_descendant_counts<'a>(&'a self, _: Depth, _: &mut Counts<'a>) {
        // HardName is a leaf node.
    }
}
impl WriteDescendantCounts for SoftName {
    fn write_descendant_counts<'a>(&'a self, _: Depth, _: &mut Counts<'a>) {
        // SoftName is a leaf node.
    }
}
impl WriteDescendantCounts for SharedName {
    fn write_descendant_counts<'a>(&'a self, _: Depth, _: &mut Counts<'a>) {
        // SharedName is a leaf node.
    }
}
