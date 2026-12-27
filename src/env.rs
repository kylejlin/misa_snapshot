use crate::internal_prelude::*;

#[derive(Clone, Default)]
pub struct Env {
    pub term_cache: DigestMap<WeakTerm>,
    pub vcon_defs_cache: DigestMap<WeakVconDefs>,
    pub match_cases_cache: DigestMap<WeakMatchCases>,
    pub params_cache: DigestMap<WeakParams>,
    pub args_cache: DigestMap<WeakArgs>,
    pub field_reads_cache: DigestMap<WeakFieldReads>,
    pub name_cache: DigestMap<WeakName>,

    pub normalized_term_cache: DigestMap<NormalizedTerm>,
    pub normalized_vcon_defs_cache: DigestMap<NormalizedVconDefs>,
    pub normalized_match_cases_cache: DigestMap<NormalizedMatchCases>,
    pub normalized_params_cache: DigestMap<NormalizedParams>,
    pub normalized_args_cache: DigestMap<NormalizedArgs>,

    pub type_cache: DigestMap<NormalizedType>,

    pub hasher: StandardHasher,
}

pub use wrap_core::*;
mod wrap_core {
    use super::*;

    pub trait WrapCore {
        type Output;

        fn wrap_core(self, env: &mut Env) -> Self::Output;
    }

    macro_rules! impl_single {
        ($T:ty, $Variant:ident) => {
            impl WrapCore for $T {
                type Output = Shared<WithDebSetAndDigest<Self>>;

                fn wrap_core(self, env: &mut Env) -> Self::Output {
                    let digest = self.compute_digest(env);

                    let existing = env.term_cache.get(&digest).and_then(WeakTerm::upgrade);
                    if let Some(Term::$Variant(t)) = existing {
                        return t;
                    }

                    let deb_set = self.compute_deb_set();

                    let with_computed_fields = WithDebSetAndDigest {
                        core: self,
                        deb_set,
                        digest,
                    };
                    let shared = Shared::new(with_computed_fields);
                    let weak = Shared::downgrade(&shared);

                    env.term_cache.insert(digest, weak.upcast());

                    shared
                }
            }
        };
    }
    impl_single!(Deb, Deb);
    impl_single!(IndCore, Ind);
    impl_single!(FuncCore, Func);
    impl_single!(MatchCore, Match);

    pub struct WithoutNiladicCheck<T>(pub T);

    macro_rules! impl_preserving_niladics {
        (
            $T:ty,
            $Variant:ident,
            is_niladic($x:ident) = $is_niladic:expr,
            simplify_assuming_niladic($y:ident) = $simplify:expr,
        ) => {
            impl $T {
                pub fn simplify_if_niladic(self, env: &mut Env) -> Term {
                    let $x = &self;
                    if $is_niladic {
                        let $y = &self;
                        return $simplify;
                    }

                    self.without_niladic_check().wrap_core(env).upcast()
                }

                pub fn without_niladic_check(self) -> WithoutNiladicCheck<$T> {
                    WithoutNiladicCheck(self)
                }
            }

            impl WrapCore for WithoutNiladicCheck<$T> {
                type Output = Shared<WithDebSetAndDigest<$T>>;

                fn wrap_core(self, env: &mut Env) -> Self::Output {
                    let digest = self.0.compute_digest(env);

                    let existing = env.term_cache.get(&digest).and_then(WeakTerm::upgrade);
                    if let Some(Term::$Variant(t)) = existing {
                        return t;
                    }

                    let deb_set = self.0.compute_deb_set();

                    let with_computed_fields = WithDebSetAndDigest {
                        core: self.0,
                        deb_set,
                        digest,
                    };
                    let shared = Shared::new(with_computed_fields);
                    let weak = Shared::downgrade(&shared);

                    env.term_cache.insert(digest, weak.upcast());

                    shared
                }
            }
        };
    }
    impl_preserving_niladics!(
        ForallCore,
        Forall,
        is_niladic(s) = s.params.is_empty(),
        simplify_assuming_niladic(s) = s.output_type.clone(),
    );
    impl_preserving_niladics!(
        CallCore,
        Call,
        is_niladic(s) = s.args.is_empty(),
        simplify_assuming_niladic(s) = s.callee.clone(),
    );

    macro_rules! impl_single_without_deb_set {
        ($T:ty, $Variant:ident) => {
            impl WrapCore for $T {
                type Output = Shared<WithDigest<Self>>;

                fn wrap_core(self, env: &mut Env) -> Self::Output {
                    let digest = self.compute_digest(env);

                    let existing = env.term_cache.get(&digest).and_then(WeakTerm::upgrade);
                    if let Some(Term::$Variant(t)) = existing {
                        return t;
                    }

                    let with_computed_fields = WithDigest { core: self, digest };
                    let shared = Shared::new(with_computed_fields);
                    let weak = Shared::downgrade(&shared);

                    env.term_cache.insert(digest, weak.upcast());

                    shared
                }
            }
        };
    }
    impl_single_without_deb_set!(Universe, Universe);
    impl_single_without_deb_set!(VconCore, Vcon);
    impl_single_without_deb_set!(StubCore, Stub);

    macro_rules! impl_sequence {
        ($T:ty, $cache:ident) => {
            impl WrapCore for $T {
                type Output = Shared<WithDebSetAndDigest<Self>>;

                fn wrap_core(self, env: &mut Env) -> Self::Output {
                    let digest = self.compute_digest(env);

                    let existing = env.$cache.get(&digest).and_then(WeakShared::upgrade);
                    if let Some(t) = existing {
                        return t;
                    }

                    let deb_set = self.compute_deb_set();
                    let with_computed_fields = WithDebSetAndDigest {
                        core: self,
                        deb_set,
                        digest,
                    };
                    let shared = Shared::new(with_computed_fields);
                    let weak = Shared::downgrade(&shared);

                    env.$cache.insert(digest, weak);

                    shared
                }
            }
        };
    }
    impl_sequence!(VconDefsCore, vcon_defs_cache);
    impl_sequence!(MatchCasesCore, match_cases_cache);
    impl_sequence!(ParamsCore, params_cache);
    impl_sequence!(ArgsCore, args_cache);

    macro_rules! impl_sequence_without_deb_set {
        ($T:ty, $cache:ident) => {
            impl WrapCore for $T {
                type Output = Shared<WithDigest<Self>>;

                fn wrap_core(self, env: &mut Env) -> Self::Output {
                    let digest = self.compute_digest(env);

                    let existing = env.$cache.get(&digest).and_then(WeakShared::upgrade);
                    if let Some(t) = existing {
                        return t;
                    }

                    let with_computed_fields = WithDigest { core: self, digest };
                    let shared = Shared::new(with_computed_fields);
                    let weak = Shared::downgrade(&shared);

                    env.$cache.insert(digest, weak);

                    shared
                }
            }
        };
    }
    impl_sequence_without_deb_set!(FieldReadsCore, field_reads_cache);

    impl WrapCore for NameCore {
        type Output = SharedName;

        fn wrap_core(self, env: &mut Env) -> Self::Output {
            let digest = self.compute_digest(env);

            let existing = env.name_cache.get(&digest).and_then(WeakShared::upgrade);
            if let Some(t) = existing {
                return t;
            }

            let with_digest = WithDigest { core: self, digest };
            let shared = Shared::new(with_digest);
            let weak = Shared::downgrade(&shared);

            env.name_cache.insert(digest, weak);

            shared
        }
    }
}

impl Env {
    pub fn empty_name(&mut self) -> SharedName {
        NameCore::empty().wrap_core(self)
    }

    pub fn empty_hard_name(&mut self) -> HardName {
        HardName {
            raw: self.empty_name(),
        }
    }

    pub fn empty_soft_name(&mut self) -> SoftName {
        SoftName {
            raw: self.empty_name(),
        }
    }

    pub fn empty_vcon_def_sequence(&mut self) -> SharedVconDefs {
        Vec::<VconDef>::new().wrap_core(self)
    }

    pub fn empty_match_case_sequence(&mut self) -> SharedMatchCases {
        Vec::<MatchCase>::new().wrap_core(self)
    }

    pub fn empty_param_sequence(&mut self) -> SharedParams {
        Vec::<Param>::new().wrap_core(self)
    }

    pub fn empty_arg_sequence(&mut self) -> SharedArgs {
        Vec::<Arg>::new().wrap_core(self)
    }

    pub fn empty_field_read_sequence(&mut self) -> SharedFieldReads {
        Vec::<FieldRead>::new().wrap_core(self)
    }
}
