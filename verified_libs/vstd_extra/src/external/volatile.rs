//! External specifications for `volatile` (<https://docs.rs/volatile>).

use vstd::prelude::*;

verus! {
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExVolatileRef<T>(::volatile::VolatileRef<T>);

pub trait VolatileRefAdditionalSpecFns<T> {
    spec fn spec_addr(&self) -> usize;
}

impl<T> VolatileRefAdditionalSpecFns<T> for ::volatile::VolatileRef<T> {
    uninterp spec fn spec_addr(&self) -> usize;
}
} // verus!
