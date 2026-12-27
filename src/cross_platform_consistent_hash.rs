use crate::internal_prelude::*;

/// This trait is similar to `std::hash::Hash`,
/// but it is guaranteed to be consistent across platforms,
/// whereas `std::hash::Hash` is not.
/// That is, `T::consistent_hash(t)` will always mutate the hasher in the same way
/// on all platforms, given the same `t`.
pub trait CrossPlatformConsistentHash {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H);
}

/// This trait is similar to `std::hash::Hasher`,
/// but it is guaranteed to be consistent across platforms,
/// whereas `std::hash::Hasher` is not.
/// For example, the default impl of `std::hash::Hasher::write_u64` uses `u64::to_ne_bytes`,
/// which is not consistent across platforms.
pub trait CrossPlatformConsistentHasher {
    fn finish(&self) -> u64;

    fn write(&mut self, bytes: &[u8]);
}

const TAG_PREFIX: u8 = 0xFD;
const START_SENTINEL: u8 = 0xFE;
const END_SENTINEL: u8 = 0xFF;

mod term_tags {
    pub const DEB: u8 = 0;
    pub const UNIVERSE: u8 = 1;
    pub const IND: u8 = 2;
    pub const VCON: u8 = 3;
    pub const FORALL: u8 = 4;
    pub const FUNC: u8 = 5;
    pub const MATCH: u8 = 6;
    pub const CALL: u8 = 7;
    pub const STUB: u8 = 8;
}

impl CrossPlatformConsistentHash for Deb {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::DEB]);
        self.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for Universe {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::UNIVERSE]);
        self.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for IndCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::IND]);
        self.tags.write_const_number_of_u7s_to(state);
        self.hard_name.write_const_number_of_u7s_to(state);
        self.selector_params.write_const_number_of_u7s_to(state);
        self.universe.write_const_number_of_u7s_to(state);
        self.vcon_defs.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for VconCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::VCON]);
        self.variant_index
            .force_into_u64()
            .write_const_number_of_u7s_to(state);
        self.asserted_variant_name
            .write_const_number_of_u7s_to(state);
        self.type_family.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for ForallCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::FORALL]);
        self.params.write_const_number_of_u7s_to(state);
        self.output_type.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for FuncCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::FUNC]);
        self.params.write_const_number_of_u7s_to(state);
        self.output_type.write_const_number_of_u7s_to(state);
        self.decreasing_index
            .as_ref()
            .map(|i| i.force_into_u64())
            .write_const_number_of_u7s_to(state);
        self.recursor_name.write_const_number_of_u7s_to(state);
        self.output.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for MatchCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::MATCH]);
        self.matchee.write_const_number_of_u7s_to(state);
        self.output_type_selector_field_reads
            .write_const_number_of_u7s_to(state);
        self.output_type_matchee_param_name
            .write_const_number_of_u7s_to(state);
        self.output_type.write_const_number_of_u7s_to(state);
        self.cases.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for CallCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::CALL]);
        self.callee.write_const_number_of_u7s_to(state);
        self.args.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for StubCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL, TAG_PREFIX, term_tags::STUB]);
        self.type_.write_const_number_of_u7s_to(state);
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for VconDefsCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL]);
        for vcon_def in self {
            vcon_def.write_const_number_of_u7s_to(state);
        }
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for MatchCasesCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL]);
        for case in self {
            case.write_const_number_of_u7s_to(state);
        }
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for ParamsCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL]);
        for arg in self {
            arg.write_const_number_of_u7s_to(state);
        }
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for ArgsCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL]);
        for arg in self {
            arg.write_const_number_of_u7s_to(state);
        }
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for FieldReadsCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL]);
        for arg in self {
            arg.write_const_number_of_u7s_to(state);
        }
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for NameCore {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL]);
        for b in self.value.as_bytes().iter() {
            b.write_const_number_of_u7s_to(state);
        }
        state.write(&[END_SENTINEL]);
    }
}

impl CrossPlatformConsistentHash for (RightmostNTypesOf<'_>, &Term) {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        let (subcontext, term) = self;
        subcontext.consistent_hash_without_delimiter_sentinels(state);
        term.write_const_number_of_u7s_to(state);
    }
}

impl CrossPlatformConsistentHash for RightmostNTypesOf<'_> {
    fn consistent_hash<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        state.write(&[START_SENTINEL]);
        self.consistent_hash_without_delimiter_sentinels(state);
        state.write(&[END_SENTINEL]);
    }
}

impl RightmostNTypesOf<'_> {
    fn consistent_hash_without_delimiter_sentinels<H: CrossPlatformConsistentHasher>(
        &self,
        state: &mut H,
    ) {
        state.write(&[START_SENTINEL]);
        let mut current = self.context;
        let mut n = self.n;
        if n == 0 {
            return;
        }

        loop {
            match current {
                DebContextRef::Empty => break,
                DebContextRef::Extend(left, right) => {
                    for def in right.iter().rev() {
                        def.type_
                            .normalized_inner()
                            .inner()
                            .write_const_number_of_u7s_to(state);

                        n -= 1;
                        if n == 0 {
                            return;
                        }
                    }

                    current = *left;
                    continue;
                }
            }
        }
        state.write(&[END_SENTINEL]);
    }
}

trait WriteConstNumberOfU7sTo {
    /// The number of `u7`s written must be the same for all values of `self`.
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H);
}

impl WriteConstNumberOfU7sTo for u64 {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        (false, *self).write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for Option<u64> {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        (self.is_none(), self.unwrap_or(0u64)).write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for (bool, u64) {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        let b = self.1.to_le_bytes();
        let bit = self.0;
        state.write(&[
            without_msb(b[0]),
            without_msb((b[0] >> 7) | (b[1] << 1)),
            without_msb((b[1] >> 6) | (b[2] << 2)),
            without_msb((b[2] >> 5) | (b[3] << 3)),
            without_msb((b[3] >> 4) | (b[4] << 4)),
            without_msb((b[4] >> 3) | (b[5] << 5)),
            without_msb((b[5] >> 2) | (b[6] << 6)),
            b[6] >> 1,
            without_msb(b[7]),
            ((b[7] >> 7) | (u8::from(bit) << 1)),
        ]);
    }
}

impl WriteConstNumberOfU7sTo for bool {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        // SAFETY: Since `bool` is either `0` or `1`, it is guaranteed to fit into a `u7`.
        state.write(&[u8::from(*self)])
    }
}

impl WriteConstNumberOfU7sTo for Term {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.digest().write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for Deb {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.index_from_right
            .force_into_u64()
            .write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for Universe {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        (self.erasable, self.level.force_into_u64()).write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for VconDef {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.variant_name.write_const_number_of_u7s_to(state);
        self.params.write_const_number_of_u7s_to(state);
        self.selector_args.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for MatchCase {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.asserted_variant_name
            .write_const_number_of_u7s_to(state);
        self.field_reads.write_const_number_of_u7s_to(state);
        self.output.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for Param {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.label.write_const_number_of_u7s_to(state);
        self.name.write_const_number_of_u7s_to(state);
        self.type_.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for Arg {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.asserted_label.write_const_number_of_u7s_to(state);
        self.value.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for FieldRead {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.asserted_label.write_const_number_of_u7s_to(state);
        self.name.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for HardName {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.raw.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for SoftName {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.raw.write_const_number_of_u7s_to(state);
    }
}

impl<T> WriteConstNumberOfU7sTo for WithDebSetAndDigest<T> {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.digest.write_const_number_of_u7s_to(state);
    }
}

impl<T> WriteConstNumberOfU7sTo for WithDigest<T> {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.digest.write_const_number_of_u7s_to(state);
    }
}

impl<T> WriteConstNumberOfU7sTo for DigestOf<T> {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.raw.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for Digest {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        self.bytes.write_const_number_of_u7s_to(state);
    }
}

impl WriteConstNumberOfU7sTo for [u8; 16] {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        let b = self;
        state.write(&[
            without_msb(b[0]),
            without_msb((b[0] >> 7) | (b[1] << 1)),
            without_msb((b[1] >> 6) | (b[2] << 2)),
            without_msb((b[2] >> 5) | (b[3] << 3)),
            without_msb((b[3] >> 4) | (b[4] << 4)),
            without_msb((b[4] >> 3) | (b[5] << 5)),
            without_msb((b[5] >> 2) | (b[6] << 6)),
            b[6] >> 1,
            without_msb(b[7]),
            without_msb((b[7] >> 7) | (b[8] << 1)),
            without_msb((b[8] >> 6) | (b[9] << 2)),
            without_msb((b[9] >> 5) | (b[10] << 3)),
            without_msb((b[10] >> 4) | (b[11] << 4)),
            without_msb((b[11] >> 3) | (b[12] << 5)),
            without_msb((b[12] >> 2) | (b[13] << 6)),
            b[13] >> 1,
            without_msb(b[14]),
            without_msb((b[14] >> 7) | (b[15] << 1)),
            without_msb(b[15] >> 6),
        ]);
    }
}

impl WriteConstNumberOfU7sTo for u8 {
    fn write_const_number_of_u7s_to<H: CrossPlatformConsistentHasher>(&self, state: &mut H) {
        let b = *self;
        state.write(&[without_msb(b), b >> 7]);
    }
}

#[inline]
const fn without_msb(b: u8) -> u8 {
    b & 0b0111_1111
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
