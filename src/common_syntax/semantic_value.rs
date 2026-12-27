use crate::common_syntax::internal_prelude::*;

pub trait GetSemanticValue {
    type Output;

    fn value(&self, env: &mut Env) -> Self::Output;
}
