use super::*;

macro_rules! impl_simple_downcast {
    ($as_:ident, $is_:ident, $Downcast:ty, $Variant:ident) => {
        impl Term {
            pub const fn $as_(&self) -> Option<&$Downcast> {
                match self {
                    Self::$Variant(t) => Some(t),
                    _ => None,
                }
            }

            pub const fn $is_(&self) -> bool {
                matches!(self, Self::$Variant(_))
            }
        }
    };
}

impl_simple_downcast!(as_deb, is_deb, SharedDeb, Deb);
impl_simple_downcast!(as_universe, is_universe, SharedUniverse, Universe);
impl_simple_downcast!(as_ind, is_ind, SharedInd, Ind);
impl_simple_downcast!(as_vcon, is_vcon, SharedVcon, Vcon);
impl_simple_downcast!(as_forall, is_forall, SharedForall, Forall);
impl_simple_downcast!(as_func, is_func, SharedFunc, Func);
impl_simple_downcast!(as_match, is_match, SharedMatch, Match);
impl_simple_downcast!(as_call, is_call, SharedCall, Call);
impl_simple_downcast!(as_stub, is_stub, SharedStub, Stub);

impl Term {
    pub fn as_vcon_or_vcon_call(&self) -> Option<(&SharedVcon, Option<&SharedArgs>)> {
        match self {
            Self::Vcon(vcon) => Some((vcon, None)),
            Self::Call(call) => {
                if let Some(vcon) = call.callee.as_vcon() {
                    Some((vcon, Some(&call.args)))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn is_vcon_or_vcon_call(&self) -> bool {
        self.as_vcon_or_vcon_call().is_some()
    }
}
