use crate::internal_prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Digest {
    pub bytes: [u8; 16],
}

impl Debug for Digest {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for byte in &self.bytes {
            write!(f, "{:02x?}", byte)?;
        }

        Ok(())
    }
}

impl Hash for Digest {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        hasher.write_u64(u64::from_le_bytes([
            self.bytes[0],
            self.bytes[1],
            self.bytes[2],
            self.bytes[3],
            self.bytes[4],
            self.bytes[5],
            self.bytes[6],
            self.bytes[7],
        ]))
    }
}

impl nohash_hasher::IsEnabled for Digest {}

pub struct DigestOf<T> {
    pub raw: Digest,
    pub phantom: PhantomData<T>,
}

impl<T> Clone for DigestOf<T> {
    fn clone(&self) -> Self {
        Self {
            raw: self.raw,
            phantom: PhantomData,
        }
    }
}

impl<T> Copy for DigestOf<T> {}

impl<T> Debug for DigestOf<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.raw, f)
    }
}

impl<T> PartialEq for DigestOf<T> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<T> Eq for DigestOf<T> {}

impl<T> PartialOrd for DigestOf<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.raw.partial_cmp(&other.raw)
    }
}

impl<T> Ord for DigestOf<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.raw.cmp(&other.raw)
    }
}

impl<T> Hash for DigestOf<T> {
    fn hash<H: Hasher>(&self, hasher: &mut H) {
        self.raw.hash(hasher)
    }
}

impl<T> DigestOf<T> {
    pub const fn new(raw: Digest) -> Self {
        Self {
            raw,
            phantom: PhantomData,
        }
    }
}

pub trait ComputeDigest {
    fn compute_digest(&self, env: &mut Env) -> Digest;
}

impl<T: CrossPlatformConsistentHash> ComputeDigest for T {
    fn compute_digest(&self, env: &mut Env) -> Digest {
        env.hasher.reset();

        self.consistent_hash(&mut env.hasher);

        env.hasher.digest()
    }
}

#[derive(Clone)]
pub struct StandardHasher {
    state: xxhash_rust::xxh3::Xxh3,
}

impl Default for StandardHasher {
    fn default() -> Self {
        Self {
            state: xxhash_rust::xxh3::Xxh3::new(),
        }
    }
}

impl CrossPlatformConsistentHasher for StandardHasher {
    fn finish(&self) -> u64 {
        self.state.digest()
    }

    fn write(&mut self, bytes: &[u8]) {
        self.state.update(bytes);
    }
}

impl StandardHasher {
    pub fn reset(&mut self) {
        self.state.reset();
    }

    pub fn digest(&self) -> Digest {
        Digest {
            bytes: self.state.digest128().to_le_bytes(),
        }
    }
}

pub type DigestMap<V> =
    std::collections::HashMap<Digest, V, nohash_hasher::BuildNoHashHasher<Digest>>;
