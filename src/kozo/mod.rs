use crate::internal_prelude::*;

mod build_term;
mod count_occurrences;
mod parse_term;
mod sort_by_occurrence_count;
mod uleb_128;

use build_term::*;
use count_occurrences::*;
use parse_term::*;
use sort_by_occurrence_count::*;
use uleb_128::*;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone)]
pub struct KozoTerm {
    bytes: Vec<u8>,
}

struct CurrentFileHeader;
impl CurrentFileHeader {
    const fn fixed_len_magic_number(&self) -> &'static [u8; 4] {
        b"\0kzo"
    }

    const fn fixed_len_version_number(&self) -> &'static [u8; 4] {
        const VERSION: u32 = 1;

        const VERSION_BE_BYTES: [u8; 4] = VERSION.to_be_bytes();
        &VERSION_BE_BYTES
    }
}
impl WriteContentTo<Vec<u8>> for CurrentFileHeader {
    fn write_content_to(&self, v: &mut Vec<u8>) {
        v.extend_from_slice(self.fixed_len_magic_number());
        v.extend_from_slice(self.fixed_len_version_number());
    }
}

impl KozoTerm {
    pub const fn from_bytes_unchecked(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub fn from_term(root: &Term) -> Self {
        let counts = Counts::for_term(root);
        let sorted_interleavable_nodes = counts.sorted_interleavable_nodes();
        let (sorted_names, sorted_field_read_sequences) = counts.sorted_non_interleavable_nodes();

        assert_root_term_equals_last_node(root, &sorted_interleavable_nodes);

        let mut builder = KozoTermBuilder::new();

        for name in sorted_names.iter() {
            let name = name.without_count;
            builder.create_index_for_name(name);
            name.write_content_to(&mut builder.name_writer());
        }

        for field_reads in sorted_field_read_sequences.iter() {
            let field_reads = field_reads.without_count;
            builder.create_index_for_field_reads(field_reads);
            field_reads.write_content_to(&mut builder.field_reads_writer());
        }

        for node in sorted_interleavable_nodes.iter() {
            let node = node.without_count;
            builder.create_index_for_interleavable_node(node);
            node.write_content_to(&mut builder);
        }

        builder.build()
    }

    pub fn to_term(&self, env: &mut Env) -> Term {
        Self::parse_raw_bytes(&self.bytes, env).unwrap().0
    }

    pub fn parse_raw_bytes<'a>(
        bytes: &'a [u8],
        env: &mut Env,
    ) -> Result<(Term, KozoTermRef<'a>), KozoParseError> {
        let term = KozoParser::new(bytes)?.parse(env)?;
        let ktr = KozoTermRef::from_bytes_unchecked(bytes);
        Ok((term, ktr))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KozoTermRef<'a> {
    bytes: &'a [u8],
}
impl<'a> KozoTermRef<'a> {
    pub const fn from_bytes_unchecked(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub const fn raw_bytes(self) -> &'a [u8] {
        self.bytes
    }

    pub fn into_owned(self) -> KozoTerm {
        KozoTerm {
            bytes: self.bytes.to_vec(),
        }
    }
}

fn assert_root_term_equals_last_node(
    root: &Term,
    sorted_nodes: &[WithCount<InterleavableAstNodeRef>],
) {
    assert_eq!(
        root.digest(),
        sorted_nodes
            .last()
            .unwrap()
            .without_count
            .as_term()
            .unwrap()
            .digest(),
        "impossible: the root node did not appear last in `sorted_nodes`"
    );
}

pub struct TaggedIndex<T> {
    raw: usize,
    _phantom: PhantomData<T>,
}
impl<T> Clone for TaggedIndex<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for TaggedIndex<T> {}
impl<T> Debug for TaggedIndex<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.raw.fmt(f)
    }
}
impl<T> TaggedIndex<T> {
    const fn new(raw: usize) -> Self {
        Self {
            raw,
            _phantom: PhantomData,
        }
    }

    pub const fn raw(self) -> usize {
        self.raw
    }
}

pub type NameIndex = TaggedIndex<SharedName>;
pub type FieldReadsIndex = TaggedIndex<SharedFieldReads>;
pub type TermIndex = TaggedIndex<Term>;
pub type VconDefsIndex = TaggedIndex<SharedVconDefs>;
pub type MatchCasesIndex = TaggedIndex<SharedMatchCases>;
pub type ParamsIndex = TaggedIndex<SharedParams>;
pub type ArgsIndex = TaggedIndex<SharedArgs>;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum TermKind {
    Deb = 0,
    Universe = 1,
    Ind = 2,
    Vcon = 3,
    Forall = 4,
    Func = 5,
    Match = 6,
    Call = 7,
    Stub = 8,
}
impl TermKind {
    const fn as_u8(self) -> u8 {
        self as u8
    }

    const fn from_u8(n: u8) -> Option<Self> {
        match n {
            0 => Some(Self::Deb),
            1 => Some(Self::Universe),
            2 => Some(Self::Ind),
            3 => Some(Self::Vcon),
            4 => Some(Self::Forall),
            5 => Some(Self::Func),
            6 => Some(Self::Match),
            7 => Some(Self::Call),
            8 => Some(Self::Stub),
            _ => None,
        }
    }
}

trait AttachCount: Sized {
    fn with_count(self, count: Count) -> WithCount<Self> {
        WithCount {
            without_count: self,
            count,
        }
    }
}
impl<T> AttachCount for T {}
