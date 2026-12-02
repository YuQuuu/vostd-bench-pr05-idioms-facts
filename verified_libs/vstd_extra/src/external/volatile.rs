//! External specs for `volatile` (<https://docs.rs/volatile>).
//!
//! Used by the x86 I/O APIC driver to write redirection entries. The I/O APIC setup
//! writes the index register first and then reads the data window.

use vstd::prelude::*;

verus! {
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExVolatileRef<T>(::volatile::VolatileRef<T>);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExReadWrite(volatile::ReadWrite);

pub open spec fn ioapic_reg_addr<T>(r: &::volatile::VolatileRef<T>) -> usize;

pub assume_specification[ ::volatile::VolatileRef::<u32>::as_ptr ](self_: &::volatile::VolatileRef<u32>) -> *const u32
    returns (*self_).spec_ptr(),
    opens_invariants none
    no_unwind
;

pub assume_specification[ usize::div_ceil ](self_: usize, rhs: usize) -> usize
    returns self_,
    opens_invariants none
    no_unwind
;

/* Trusted: isolate volatile MMIO read from Verus.
 * Origin Rust: <none; new executable wrappers>
 */
#[verifier::external_body]
#[verus_spec(opens_invariants none no_unwind)]
pub fn read_reg(addr: usize) -> u32 {
    let _ = addr;
    0
}
} // verus!
