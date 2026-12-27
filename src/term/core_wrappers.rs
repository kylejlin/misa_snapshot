use super::*;

#[derive(Clone)]
pub struct WithDebSetAndDigest<T> {
    pub core: T,
    pub deb_set: DebSet,
    pub digest: Digest,
}

impl<T> PartialEq for WithDebSetAndDigest<T> {
    fn eq(&self, other: &Self) -> bool {
        self.digest == other.digest
    }
}
impl<T> Eq for WithDebSetAndDigest<T> {}

macro_rules! impl_deref {
    ($T:ty) => {
        impl Deref for WithDebSetAndDigest<$T> {
            type Target = $T;

            fn deref(&self) -> &Self::Target {
                &self.core
            }
        }
    };
}

impl_deref!(Deb);
impl_deref!(IndCore);
impl_deref!(ForallCore);
impl_deref!(FuncCore);
impl_deref!(MatchCore);
impl_deref!(CallCore);
impl_deref!(VconDefsCore);
impl_deref!(MatchCasesCore);
impl_deref!(ParamsCore);
impl_deref!(ArgsCore);

#[derive(Clone)]
pub struct WithDigest<T> {
    pub core: T,
    pub digest: Digest,
}

impl<T> PartialEq for WithDigest<T> {
    fn eq(&self, other: &Self) -> bool {
        self.digest == other.digest
    }
}
impl<T> Eq for WithDigest<T> {}

macro_rules! impl_deref_without_deb_set {
    ($T:ty) => {
        impl Deref for WithDigest<$T> {
            type Target = $T;

            fn deref(&self) -> &Self::Target {
                &self.core
            }
        }
    };
}

impl_deref_without_deb_set!(Universe);
impl_deref_without_deb_set!(VconCore);
impl_deref_without_deb_set!(StubCore);
impl_deref_without_deb_set!(FieldReadsCore);
impl_deref_without_deb_set!(NameCore);
