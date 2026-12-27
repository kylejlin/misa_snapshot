use super::*;

pub struct KozoTermBuilder {
    bytes: KozoTermBuilderBytes,
    indices: KozoTermBuilderIndices,
}

pub struct ByteWriter<'a, T> {
    out: &'a mut TaggedByteVec<T>,
    indices: &'a KozoTermBuilderIndices,
}

struct KozoTermBuilderBytes {
    term: TaggedByteVec<Term>,
    vcon_defs: TaggedByteVec<SharedVconDefs>,
    match_cases: TaggedByteVec<SharedMatchCases>,
    params: TaggedByteVec<SharedParams>,
    args: TaggedByteVec<SharedArgs>,
    field_reads: TaggedByteVec<SharedFieldReads>,
    name: TaggedByteVec<SharedName>,
}

struct TaggedByteVec<T> {
    raw_bytes: Vec<u8>,
    _phantom: PhantomData<T>,
}
impl<T> TaggedByteVec<T> {
    fn new() -> Self {
        Self {
            raw_bytes: vec![],
            _phantom: PhantomData,
        }
    }
}

struct KozoTermBuilderIndices {
    term: DigestMap<TermIndex>,
    vcon_defs: DigestMap<VconDefsIndex>,
    match_cases: DigestMap<MatchCasesIndex>,
    params: DigestMap<ParamsIndex>,
    args: DigestMap<ArgsIndex>,
    field_reads: DigestMap<FieldReadsIndex>,
    name: DigestMap<NameIndex>,
}

impl KozoTermBuilder {
    pub fn new() -> Self {
        Self {
            bytes: KozoTermBuilderBytes::new(),
            indices: KozoTermBuilderIndices::new(),
        }
    }

    pub fn create_index_for_name(&mut self, name: &SharedName) {
        create_index_for_digest(&mut self.indices.name, name.digest);
    }

    pub fn create_index_for_field_reads(&mut self, field_reads: &SharedFieldReads) {
        create_index_for_digest(&mut self.indices.field_reads, field_reads.digest);
    }

    pub fn create_index_for_interleavable_node(&mut self, node: InterleavableAstNodeRef) {
        match node {
            InterleavableAstNodeRef::Term(t) => {
                create_index_for_digest(&mut self.indices.term, t.digest())
            }
            InterleavableAstNodeRef::VconDefs(t) => {
                create_index_for_digest(&mut self.indices.vcon_defs, t.digest)
            }
            InterleavableAstNodeRef::MatchCases(t) => {
                create_index_for_digest(&mut self.indices.match_cases, t.digest)
            }
            InterleavableAstNodeRef::Params(t) => {
                create_index_for_digest(&mut self.indices.params, t.digest)
            }
            InterleavableAstNodeRef::Args(t) => {
                create_index_for_digest(&mut self.indices.args, t.digest)
            }
        }
    }

    pub fn term_writer(&mut self) -> ByteWriter<Term> {
        ByteWriter {
            out: &mut self.bytes.term,
            indices: &self.indices,
        }
    }

    pub fn vcon_defs_writer(&mut self) -> ByteWriter<SharedVconDefs> {
        ByteWriter {
            out: &mut self.bytes.vcon_defs,
            indices: &self.indices,
        }
    }

    pub fn match_cases_writer(&mut self) -> ByteWriter<SharedMatchCases> {
        ByteWriter {
            out: &mut self.bytes.match_cases,
            indices: &self.indices,
        }
    }

    pub fn params_writer(&mut self) -> ByteWriter<SharedParams> {
        ByteWriter {
            out: &mut self.bytes.params,
            indices: &self.indices,
        }
    }

    pub fn args_writer(&mut self) -> ByteWriter<SharedArgs> {
        ByteWriter {
            out: &mut self.bytes.args,
            indices: &self.indices,
        }
    }

    pub fn field_reads_writer(&mut self) -> ByteWriter<SharedFieldReads> {
        ByteWriter {
            out: &mut self.bytes.field_reads,
            indices: &self.indices,
        }
    }

    pub fn name_writer(&mut self) -> ByteWriter<SharedName> {
        ByteWriter {
            out: &mut self.bytes.name,
            indices: &self.indices,
        }
    }

    pub fn build(self) -> KozoTerm {
        let mut owned_output_bytes = Vec::new();
        let out = &mut owned_output_bytes;

        CurrentFileHeader.write_content_to(out);

        let subvecs = &self.bytes;

        subvecs.name.raw_bytes.len().write_content_to(out);
        subvecs.field_reads.raw_bytes.len().write_content_to(out);

        subvecs.term.raw_bytes.len().write_content_to(out);
        subvecs.vcon_defs.raw_bytes.len().write_content_to(out);
        subvecs.match_cases.raw_bytes.len().write_content_to(out);
        subvecs.params.raw_bytes.len().write_content_to(out);
        subvecs.args.raw_bytes.len().write_content_to(out);

        out.extend_from_slice(&subvecs.name.raw_bytes);
        out.extend_from_slice(&subvecs.field_reads.raw_bytes);

        out.extend_from_slice(&subvecs.term.raw_bytes);
        out.extend_from_slice(&subvecs.vcon_defs.raw_bytes);
        out.extend_from_slice(&subvecs.match_cases.raw_bytes);
        out.extend_from_slice(&subvecs.params.raw_bytes);
        out.extend_from_slice(&subvecs.args.raw_bytes);

        KozoTerm {
            bytes: owned_output_bytes,
        }
    }
}

fn create_index_for_digest<T>(indices: &mut DigestMap<TaggedIndex<T>>, digest: Digest) {
    let raw = indices.len();
    let new_index = TaggedIndex::new(raw);
    let existing_index = indices.insert(digest, new_index);

    if let Some(existing_index) = existing_index {
        panic!(
            "attempted to assign {digest:?} two indices. first index: {existing_index:?}. second index: {new_index:?}"
        )
    }
}

impl KozoTermBuilderBytes {
    fn new() -> Self {
        Self {
            term: TaggedByteVec::new(),
            vcon_defs: TaggedByteVec::new(),
            match_cases: TaggedByteVec::new(),
            params: TaggedByteVec::new(),
            args: TaggedByteVec::new(),
            field_reads: TaggedByteVec::new(),
            name: TaggedByteVec::new(),
        }
    }
}

impl KozoTermBuilderIndices {
    fn new() -> Self {
        Self {
            term: DigestMap::default(),
            vcon_defs: DigestMap::default(),
            match_cases: DigestMap::default(),
            params: DigestMap::default(),
            args: DigestMap::default(),
            field_reads: DigestMap::default(),
            name: DigestMap::default(),
        }
    }
}

pub trait WriteContentTo<Out> {
    fn write_content_to(&self, out: &mut Out);
}

impl WriteContentTo<ByteWriter<'_, SharedName>> for SharedName {
    fn write_content_to(&self, registry: &mut ByteWriter<SharedName>) {
        self.value.write_content_to(registry);
    }
}

impl WriteContentTo<KozoTermBuilder> for InterleavableAstNodeRef<'_> {
    fn write_content_to(&self, builder: &mut KozoTermBuilder) {
        match *self {
            Self::Term(t) => t.write_content_to(&mut builder.term_writer()),
            Self::VconDefs(t) => t.write_content_to(&mut builder.vcon_defs_writer()),
            Self::MatchCases(t) => t.write_content_to(&mut builder.match_cases_writer()),
            Self::Params(t) => t.write_content_to(&mut builder.params_writer()),
            Self::Args(t) => t.write_content_to(&mut builder.args_writer()),
        }
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for Term {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        match self {
            Self::Deb(t) => {
                TermKind::Deb.write_content_to(writer);
                t.write_content_to(writer);
            }
            Self::Universe(t) => {
                TermKind::Universe.write_content_to(writer);
                t.write_content_to(writer);
            }

            Self::Ind(t) => t.write_content_to(writer),
            Self::Vcon(t) => t.write_content_to(writer),
            Self::Forall(t) => t.write_content_to(writer),
            Self::Func(t) => t.write_content_to(writer),
            Self::Match(t) => t.write_content_to(writer),
            Self::Call(t) => t.write_content_to(writer),
            Self::Stub(t) => t.write_content_to(writer),
        }
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for SharedInd {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        TermKind::Ind.write_content_to(writer);

        let IndCore {
            tags,
            hard_name,
            selector_params,
            universe,
            recursor_name,
            vcon_defs,
        } = &self.core;

        tags.write_index_to(writer);
        hard_name.write_index_to(writer);
        selector_params.write_index_to(writer);
        universe.core.write_content_to(writer);
        recursor_name.write_index_to(writer);
        vcon_defs.write_index_to(writer);
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for SharedVcon {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        TermKind::Vcon.write_content_to(writer);

        let VconCore {
            variant_index,
            asserted_variant_name,
            type_family,
        } = &self.core;

        variant_index.write_content_to(writer);
        asserted_variant_name.write_index_to(writer);
        type_family.write_index_to(writer);
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for SharedForall {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        TermKind::Forall.write_content_to(writer);

        let ForallCore {
            params,
            output_type,
        } = &self.core;

        params.write_index_to(writer);
        output_type.write_index_to(writer);
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for SharedFunc {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        TermKind::Func.write_content_to(writer);

        let FuncCore {
            params,
            decreasing_index,
            output_type,
            recursor_name,
            output,
        } = &self.core;

        params.write_index_to(writer);
        decreasing_index.write_content_to(writer);
        output_type.write_index_to(writer);
        recursor_name.write_index_to(writer);
        output.write_index_to(writer);
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for SharedMatch {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        TermKind::Match.write_content_to(writer);

        let MatchCore {
            matchee,
            output_type_selector_field_reads,
            output_type_matchee_param_name,
            output_type,
            cases,
        } = &self.core;

        matchee.write_index_to(writer);
        output_type_selector_field_reads.write_index_to(writer);
        output_type_matchee_param_name.write_index_to(writer);
        output_type.write_index_to(writer);
        cases.write_index_to(writer);
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for SharedCall {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        TermKind::Call.write_content_to(writer);

        let CallCore { callee, args } = &self.core;

        callee.write_index_to(writer);
        args.write_index_to(writer);
    }
}

impl WriteContentTo<ByteWriter<'_, Term>> for SharedStub {
    fn write_content_to(&self, writer: &mut ByteWriter<Term>) {
        TermKind::Stub.write_content_to(writer);

        let StubCore { type_ } = &self.core;

        type_.write_index_to(writer);
    }
}

impl WriteContentTo<ByteWriter<'_, SharedVconDefs>> for SharedVconDefs {
    fn write_content_to(&self, writer: &mut ByteWriter<SharedVconDefs>) {
        self.len().write_content_to(writer);

        for vcon_def in self.iter() {
            let VconDef {
                variant_name,
                params,
                selector_args,
            } = vcon_def;

            variant_name.write_index_to(writer);
            params.write_index_to(writer);
            selector_args.write_index_to(writer);
        }
    }
}

impl WriteContentTo<ByteWriter<'_, SharedMatchCases>> for SharedMatchCases {
    fn write_content_to(&self, writer: &mut ByteWriter<SharedMatchCases>) {
        self.len().write_content_to(writer);

        for case in self.iter() {
            let MatchCase {
                asserted_variant_name,
                field_reads,
                output,
            } = case;

            asserted_variant_name.write_index_to(writer);
            field_reads.write_index_to(writer);
            output.write_index_to(writer);
        }
    }
}

impl WriteContentTo<ByteWriter<'_, SharedParams>> for SharedParams {
    fn write_content_to(&self, writer: &mut ByteWriter<SharedParams>) {
        self.len().write_content_to(writer);

        for param in self.iter() {
            let Param { label, name, type_ } = param;

            label.write_index_to(writer);
            name.write_index_to(writer);
            type_.write_index_to(writer);
        }
    }
}

impl WriteContentTo<ByteWriter<'_, SharedArgs>> for SharedArgs {
    fn write_content_to(&self, writer: &mut ByteWriter<SharedArgs>) {
        self.len().write_content_to(writer);

        for arg in self.iter() {
            let Arg {
                asserted_label,
                value,
            } = arg;

            asserted_label.write_index_to(writer);
            value.write_index_to(writer);
        }
    }
}

impl WriteContentTo<ByteWriter<'_, SharedFieldReads>> for SharedFieldReads {
    fn write_content_to(&self, writer: &mut ByteWriter<SharedFieldReads>) {
        self.len().write_content_to(writer);

        for field_read in self.iter() {
            let FieldRead {
                asserted_label,
                name,
            } = field_read;

            asserted_label.write_index_to(writer);
            name.write_index_to(writer);
        }
    }
}

impl<T, U> WriteContentTo<ByteWriter<'_, T>> for U
where
    U: ?Sized + WriteContentTo<Vec<u8>>,
{
    fn write_content_to(&self, writer: &mut ByteWriter<T>) {
        self.write_content_to(&mut writer.out.raw_bytes);
    }
}

impl WriteContentTo<Vec<u8>> for TermKind {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        v.push(self.as_u8());
    }
}

impl WriteContentTo<Vec<u8>> for Deb {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        self.index_from_right.write_content_to(v);
    }
}
impl WriteContentTo<Vec<u8>> for Universe {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        self.level.write_content_to(v);
        self.erasable.write_content_to(v);
    }
}

impl WriteContentTo<Vec<u8>> for usize {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        v.extend(self.force_into_u64().into_uleb128_bytes());
    }
}
impl WriteContentTo<Vec<u8>> for bool {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        v.push(u8::from(*self));
    }
}
impl WriteContentTo<Vec<u8>> for Option<usize> {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        let adjusted = match *self {
            None => 0,
            Some(n) => n.checked_add(1).unwrap(),
        };

        adjusted.write_content_to(v);
    }
}
impl WriteContentTo<Vec<u8>> for str {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        self.len().write_content_to(v);
        v.extend_from_slice(self.as_bytes());
    }
}

trait ForceIntoU64 {
    /// Panics if `self` is too large to fit into a `u64`.
    fn force_into_u64(self) -> u64;
}

impl ForceIntoU64 for usize {
    fn force_into_u64(self) -> u64 {
        if let Ok(n) = self.try_into() {
            n
        } else {
            panic!(
                "tried to convert {} from type `usize` to type `u64`, but it is too large",
                self
            );
        }
    }
}

trait WriteIndexTo {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>);
}

impl WriteIndexTo for Term {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for SharedVconDefs {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for SharedMatchCases {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for SharedParams {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for SharedArgs {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for SharedFieldReads {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for SharedName {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for HardName {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}
impl WriteIndexTo for SoftName {
    fn write_index_to<T>(&self, writer: &mut ByteWriter<T>) {
        let i = writer.indices[self];
        i.raw.write_content_to(writer);
    }
}

impl Index<&Term> for KozoTermBuilderIndices {
    type Output = TermIndex;

    fn index(&self, t: &Term) -> &Self::Output {
        self.term.get(&t.digest()).unwrap()
    }
}
impl Index<&SharedVconDefs> for KozoTermBuilderIndices {
    type Output = VconDefsIndex;

    fn index(&self, t: &SharedVconDefs) -> &Self::Output {
        self.vcon_defs.get(&t.digest).unwrap()
    }
}
impl Index<&SharedMatchCases> for KozoTermBuilderIndices {
    type Output = MatchCasesIndex;

    fn index(&self, t: &SharedMatchCases) -> &Self::Output {
        self.match_cases.get(&t.digest).unwrap()
    }
}
impl Index<&SharedParams> for KozoTermBuilderIndices {
    type Output = ParamsIndex;

    fn index(&self, t: &SharedParams) -> &Self::Output {
        self.params.get(&t.digest).unwrap()
    }
}
impl Index<&SharedArgs> for KozoTermBuilderIndices {
    type Output = ArgsIndex;

    fn index(&self, t: &SharedArgs) -> &Self::Output {
        self.args.get(&t.digest).unwrap()
    }
}
impl Index<&SharedFieldReads> for KozoTermBuilderIndices {
    type Output = FieldReadsIndex;

    fn index(&self, t: &SharedFieldReads) -> &Self::Output {
        self.field_reads.get(&t.digest).unwrap()
    }
}
impl Index<&SharedName> for KozoTermBuilderIndices {
    type Output = NameIndex;

    fn index(&self, t: &SharedName) -> &Self::Output {
        self.name.get(&t.digest).unwrap()
    }
}
impl Index<&HardName> for KozoTermBuilderIndices {
    type Output = NameIndex;

    fn index(&self, t: &HardName) -> &Self::Output {
        &self[&t.raw]
    }
}
impl Index<&SoftName> for KozoTermBuilderIndices {
    type Output = NameIndex;

    fn index(&self, t: &SoftName) -> &Self::Output {
        &self[&t.raw]
    }
}
