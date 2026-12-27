use crate::internal_prelude::*;

use bitvec::prelude::*;

#[derive(Clone)]
pub struct DebSet {
    reach: usize,
    buf: Buf,
}

#[derive(Clone)]
enum Buf {
    Small(SmallBuf),
    Big(BigBuf),
}

#[derive(Clone, Copy)]
struct SmallBuf(RawSmallBuf);

type RawSmallBuf = u128;

impl SmallBuf {
    const BITS: usize = RawSmallBuf::BITS as usize;
}

#[derive(Clone)]
struct BigBuf {
    superbuf: Rc<BitVec<u64, Lsb0>>,
    start: usize,
}

impl Deref for BigBuf {
    type Target = BitSlice<u64, Lsb0>;

    fn deref(&self) -> &Self::Target {
        &self.superbuf[self.start..]
    }
}

impl Debug for DebSet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        struct AsList<'a>(&'a DebSet);

        impl Debug for AsList<'_> {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                let mut list = f.debug_list();

                for deb in (0..self.0.reach()).map(Deb::new) {
                    if self.0.contains(deb) {
                        list.entry(&deb);
                    }
                }

                list.finish()
            }
        }
        f.debug_tuple("DebSet").field(&AsList(self)).finish()
    }
}

impl DebSet {
    pub const EMPTY: Self = Self {
        reach: 0,
        buf: Buf::EMPTY,
    };

    pub fn rightshift(&self, amount: usize) -> Self {
        if amount == 0 {
            return self.clone();
        }

        let new_reach = self.reach.saturating_sub(amount);

        if new_reach == 0 {
            return DebSet::EMPTY;
        }

        let new_buf = match &self.buf {
            Buf::Small(buf) => Buf::Small(SmallBuf(buf.0 >> amount)),

            Buf::Big(buf) => {
                if new_reach <= SmallBuf::BITS {
                    let raw_buf = buf.load_le::<RawSmallBuf>();
                    Buf::Small(SmallBuf(raw_buf))
                } else {
                    let new_start = buf.len().min(buf.start + amount);
                    Buf::Big(BigBuf {
                        superbuf: buf.superbuf.clone(),
                        start: new_start,
                    })
                }
            }
        };
        Self {
            reach: new_reach,
            buf: new_buf,
        }
    }

    pub const fn reach(&self) -> usize {
        self.reach
    }

    pub const fn is_empty(&self) -> bool {
        self.reach() == 0
    }

    pub fn contains(&self, d: Deb) -> bool {
        self.buf.contains(d)
    }

    pub fn singleton(d: Deb) -> Self {
        Self {
            reach: d.index_from_right + 1,
            buf: Buf::singleton(d),
        }
    }

    fn array_union<'a, const N: usize>(sets: [&'a DebSet; N]) -> Self {
        if sets.is_empty() {
            return DebSet::EMPTY;
        }

        let max_reach = sets.iter().copied().map(DebSet::reach).max().unwrap();

        if max_reach <= SmallBuf::BITS {
            let mut out_buf = SmallBuf::EMPTY;

            for set in sets {
                out_buf = out_buf.union(set.buf.small().unwrap());
            }

            return DebSet {
                reach: max_reach,
                buf: Buf::Small(out_buf),
            };
        }

        let mut out_buf = bitvec![u64, Lsb0; 0u64; max_reach];

        for set in sets {
            match &set.buf {
                Buf::Small(buf) => {
                    let new_le = out_buf.load_le::<RawSmallBuf>() | buf.0;
                    out_buf.store_le::<RawSmallBuf>(new_le)
                }

                Buf::Big(buf) => out_buf |= buf.deref(),
            }
        }

        DebSet {
            reach: max_reach,
            buf: Buf::Big(BigBuf::from_bitvec(out_buf)),
        }
    }

    /// Prefer using `array_union` when possible, since it's more performant.
    fn iter_union<I: IntoIterator<Item = DebSet>>(sets: I) -> Self {
        let sets: Vec<DebSet> = sets.into_iter().collect();

        if sets.is_empty() {
            return DebSet::EMPTY;
        }

        let max_reach = sets.iter().map(DebSet::reach).max().unwrap();

        if max_reach <= SmallBuf::BITS {
            let mut out_buf = SmallBuf::EMPTY;

            for set in sets {
                out_buf = out_buf.union(set.buf.small().unwrap());
            }

            return DebSet {
                reach: max_reach,
                buf: Buf::Small(out_buf),
            };
        }

        let mut out_buf = bitvec![u64, Lsb0; 0u64; max_reach];

        for set in sets {
            match &set.buf {
                Buf::Small(buf) => {
                    let new_le = out_buf.load_le::<RawSmallBuf>() | buf.0;
                    out_buf.store_le::<RawSmallBuf>(new_le)
                }

                Buf::Big(buf) => out_buf |= buf.deref(),
            }
        }

        DebSet {
            reach: max_reach,
            buf: Buf::Big(BigBuf::from_bitvec(out_buf)),
        }
    }
}

impl Buf {
    const EMPTY: Self = Self::Small(SmallBuf::EMPTY);

    fn singleton(d: Deb) -> Self {
        if d.index_from_right < SmallBuf::BITS {
            return Self::Small(SmallBuf(1u128 << d.index_from_right));
        }

        let mut out = bitvec![u64, Lsb0; 0u64; d.index_from_right + 1];
        out.set(d.index_from_right, true);
        Self::Big(BigBuf::from_bitvec(out))
    }

    fn small(&self) -> Option<SmallBuf> {
        match self {
            Self::Small(buf) => Some(*buf),
            Self::Big(_) => None,
        }
    }

    fn contains(&self, d: Deb) -> bool {
        match self {
            Self::Small(buf) => buf.contains(d),
            Self::Big(buf) => buf.contains(d),
        }
    }
}

impl SmallBuf {
    const EMPTY: Self = Self(0);

    const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    const fn contains(&self, d: Deb) -> bool {
        if d.index_from_right >= Self::BITS {
            return false;
        }

        let mask = 1u128 << d.index_from_right;
        (self.0 & mask) != 0
    }
}

impl BigBuf {
    fn from_bitvec(v: BitVec<u64, Lsb0>) -> Self {
        Self {
            superbuf: Rc::new(v),
            start: 0,
        }
    }

    fn contains(&self, d: Deb) -> bool {
        self.get(d.index_from_right)
            .as_deref()
            .copied()
            .unwrap_or(false)
    }
}

impl Term {
    pub fn deb_set(&self) -> &DebSet {
        match self {
            Self::Deb(t) => &t.deb_set,
            Self::Universe(_) => &DebSet::EMPTY,
            Self::Ind(t) => &t.deb_set,
            Self::Vcon(t) => t.type_family.deb_set(),
            Self::Forall(t) => &t.deb_set,
            Self::Func(t) => &t.deb_set,
            Self::Match(t) => &t.deb_set,
            Self::Call(t) => &t.deb_set,
            Self::Stub(t) => t.type_.deb_set(),
        }
    }
}

pub trait ComputeDebSet {
    fn compute_deb_set(&self) -> DebSet;
}

impl ComputeDebSet for Deb {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::singleton(*self)
    }
}

impl ComputeDebSet for IndCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::array_union([
            &self.tags.deb_set,
            &self.selector_params.deb_set,
            &self.vcon_defs.deb_set.rightshift(1),
        ])
    }
}

impl ComputeDebSet for ForallCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::array_union([
            &self.params.deb_set,
            &self.output_type.deb_set().rightshift(self.params.len()),
        ])
    }
}

impl ComputeDebSet for FuncCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::array_union([
            &self.params.deb_set,
            &self.output_type.deb_set().rightshift(self.params.len()),
            &self.output.deb_set().rightshift(self.params.len() + 1),
        ])
    }
}

impl ComputeDebSet for MatchCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::array_union([
            self.matchee.deb_set(),
            &self
                .output_type
                .deb_set()
                .rightshift(self.asserted_output_type_arity()),
            &self.cases.deb_set,
        ])
    }
}

impl ComputeDebSet for CallCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::array_union([self.callee.deb_set(), &self.args.deb_set])
    }
}

impl ComputeDebSet for VconDefsCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::iter_union(self.iter().map(|vcon_def| {
            DebSet::array_union([
                &vcon_def.params.deb_set,
                &vcon_def
                    .selector_args
                    .deb_set
                    .rightshift(vcon_def.params.len()),
            ])
        }))
    }
}

impl ComputeDebSet for MatchCasesCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::iter_union(
            self.iter()
                .map(|case| case.output.deb_set().rightshift(case.field_reads.len())),
        )
    }
}

impl ComputeDebSet for ParamsCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::iter_union(
            self.iter()
                .enumerate()
                .map(|(i, param)| param.type_.deb_set().rightshift(i)),
        )
    }
}

impl ComputeDebSet for ArgsCore {
    fn compute_deb_set(&self) -> DebSet {
        DebSet::iter_union(self.iter().map(|arg| arg.value.deb_set().clone()))
    }
}
