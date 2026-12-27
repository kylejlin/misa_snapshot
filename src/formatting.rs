use crate::internal_prelude::*;

pub trait FormatWithParams<F: Copy> {
    fn fmt_with_params(&self, fmt_params: F, f: &mut Formatter) -> fmt::Result;
}

#[derive(Clone, Copy)]
pub struct RefFmtParams<F>(pub F);
impl<F, T> FormatWithParams<RefFmtParams<F>> for &T
where
    F: Copy,
    T: FormatWithParams<F>,
{
    fn fmt_with_params(&self, fmt_params: RefFmtParams<F>, f: &mut Formatter) -> fmt::Result {
        (*self).fmt_with_params(fmt_params.0, f)
    }
}

#[derive(Clone, Copy)]
pub struct WithFmtParams<'a, T, F>
where
    T: ?Sized + FormatWithParams<F>,
    F: Copy,
{
    pub without_fmt_params: &'a T,
    pub fmt_params: F,
}

impl<T, F> Debug for WithFmtParams<'_, T, F>
where
    T: ?Sized + FormatWithParams<F>,
    F: Copy,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.without_fmt_params.fmt_with_params(self.fmt_params, f)
    }
}

pub trait AttachFmtParams<F>
where
    F: Copy,
    Self: FormatWithParams<F>,
{
    fn with_fmt_params(&self, fmt_params: F) -> WithFmtParams<Self, F> {
        WithFmtParams {
            without_fmt_params: self,
            fmt_params,
        }
    }
}

impl<T, F> AttachFmtParams<F> for T
where
    F: Copy,
    T: FormatWithParams<F>,
{
}

#[derive(Derivative)]
#[derivative(
    Debug(bound = ""),
    Clone(bound = ""),
    Copy(bound = ""),
    PartialEq(bound = ""),
    Eq(bound = ""),
    PartialOrd(bound = ""),
    Ord(bound = ""),
    Hash(bound = ""),
    Default(bound = "")
)]
pub struct PresetFmtParams<Preset> {
    phantom: PhantomData<Preset>,
}
impl<Preset> PresetFmtParams<Preset> {
    pub const fn new() -> Self {
        Self {
            phantom: PhantomData,
        }
    }
}

pub trait SimpleFormattingPreset {
    type NodeFmtParams: Copy;
    type PathFmtParams: Copy;

    fn node_fmt_params() -> Self::NodeFmtParams;

    fn path_fmt_params() -> Self::PathFmtParams;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DefaultFmtPreset;

pub type DefaultFmtParams = PresetFmtParams<DefaultFmtPreset>;

impl SimpleFormattingPreset for DefaultFmtPreset {
    type NodeFmtParams = &'static AstFmtParams;
    type PathFmtParams = UseStdDebug;

    fn node_fmt_params() -> Self::NodeFmtParams {
        &DEFAULT_AST_FMT_PARAMS
    }

    fn path_fmt_params() -> Self::PathFmtParams {
        UseStdDebug
    }
}

pub trait AttachPresetFmtParams {
    fn with_preset_fmt_params<Preset>(&self) -> WithFmtParams<Self, PresetFmtParams<Preset>>
    where
        Self: FormatWithParams<PresetFmtParams<Preset>>,
    {
        WithFmtParams {
            without_fmt_params: self,
            fmt_params: PresetFmtParams::new(),
        }
    }

    fn with_default_fmt_params(&self) -> WithFmtParams<Self, DefaultFmtParams>
    where
        Self: FormatWithParams<DefaultFmtParams>,
    {
        self.with_preset_fmt_params()
    }
}
impl<T: ?Sized> AttachPresetFmtParams for T {}

pub trait UnwrapUsingPresetFmtParams {
    type Ok_;
    type Err_;

    fn unwrap_using_preset_fmt_params<Preset>(self) -> Self::Ok_
    where
        Self::Err_: FormatWithParams<PresetFmtParams<Preset>>;

    fn unwrap_using_default_fmt_params(self) -> Self::Ok_
    where
        Self: Sized,
        Self::Err_: FormatWithParams<DefaultFmtParams>,
    {
        self.unwrap_using_preset_fmt_params()
    }

    fn expect_using_preset_fmt_params<Preset>(self, message: &str) -> Self::Ok_
    where
        Self::Err_: FormatWithParams<PresetFmtParams<Preset>>;

    fn expect_using_default_fmt_params(self, message: &str) -> Self::Ok_
    where
        Self: Sized,
        Self::Err_: FormatWithParams<DefaultFmtParams>,
    {
        self.expect_using_preset_fmt_params(message)
    }
}

impl<T, E> UnwrapUsingPresetFmtParams for Result<T, E> {
    type Ok_ = T;
    type Err_ = E;

    fn unwrap_using_preset_fmt_params<Preset>(self) -> Self::Ok_
    where
        Self::Err_: FormatWithParams<PresetFmtParams<Preset>>,
    {
        self.unwrap_or_else(|e| {
            let t: Result<T, _> = Err(e.with_preset_fmt_params());
            t.unwrap()
        })
    }

    fn expect_using_preset_fmt_params<Preset>(self, message: &str) -> Self::Ok_
    where
        Self::Err_: FormatWithParams<PresetFmtParams<Preset>>,
    {
        self.unwrap_or_else(|e| {
            let t: Result<T, _> = Err(e.with_preset_fmt_params());
            t.expect(message)
        })
    }
}

pub trait UnwrapErrUsingPresetFmtParams {
    type Ok_;
    type Err_;

    fn unwrap_err_using_preset_fmt_params<Preset>(self) -> Self::Err_
    where
        Self::Ok_: FormatWithParams<PresetFmtParams<Preset>>;

    fn unwrap_err_using_default_fmt_params(self) -> Self::Err_
    where
        Self: Sized,
        Self::Ok_: FormatWithParams<DefaultFmtParams>,
    {
        self.unwrap_err_using_preset_fmt_params()
    }

    fn expect_err_using_preset_fmt_params<Preset>(self, message: &str) -> Self::Err_
    where
        Self::Ok_: FormatWithParams<PresetFmtParams<Preset>>;

    fn expect_err_using_default_fmt_params(self, message: &str) -> Self::Err_
    where
        Self: Sized,
        Self::Ok_: FormatWithParams<DefaultFmtParams>,
    {
        self.expect_err_using_preset_fmt_params(message)
    }
}

impl<T, E> UnwrapErrUsingPresetFmtParams for Result<T, E> {
    type Ok_ = T;
    type Err_ = E;

    fn unwrap_err_using_preset_fmt_params<Preset>(self) -> Self::Err_
    where
        Self::Ok_: FormatWithParams<PresetFmtParams<Preset>>,
    {
        match self {
            Err(e) => e,

            Ok(t) => {
                let e: Result<_, E> = Ok(t.with_preset_fmt_params());
                e.unwrap_err()
            }
        }
    }

    fn expect_err_using_preset_fmt_params<Preset>(self, message: &str) -> Self::Err_
    where
        Self::Ok_: FormatWithParams<PresetFmtParams<Preset>>,
    {
        match self {
            Err(e) => e,

            Ok(t) => {
                let e: Result<_, E> = Ok(t.with_preset_fmt_params());
                e.expect_err(message)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct UseStdDebug;

impl<T> FormatWithParams<UseStdDebug> for T
where
    T: Debug,
{
    fn fmt_with_params(&self, _: UseStdDebug, f: &mut Formatter) -> fmt::Result {
        self.fmt(f)
    }
}

#[derive(Derivative)]
#[derivative(
    Debug(bound = "F: Debug"),
    Clone(bound = "F: Clone"),
    Copy(bound = "F: Copy"),
    PartialEq(bound = "F: PartialEq"),
    Eq(bound = "F: Eq"),
    PartialOrd(bound = "F: PartialOrd"),
    Ord(bound = "F: Ord"),
    Hash(bound = "F: Hash"),
    Default(bound = "F: Default")
)]
pub struct FmtParamsProjection<F, Tag> {
    pub projectee: F,
    pub projectee_tag: PhantomData<Tag>,
}

impl<F, Tag> FmtParamsProjection<F, Tag> {
    pub const fn new(projectee: F) -> Self {
        Self {
            projectee,
            projectee_tag: PhantomData,
        }
    }
}

pub trait ProjectFmtParams: Sized {
    fn project<Tag>(self) -> FmtParamsProjection<Self, Tag> {
        FmtParamsProjection::new(self)
    }
}

impl<T> ProjectFmtParams for T {}
