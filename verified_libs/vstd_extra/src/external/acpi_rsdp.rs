//! External specifications for `acpi_rsdp` (<https://docs.rs/acpi>).

use vstd::prelude::*;

verus! {
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExRsdpTable(::acpi_rsdp::Rsdp);
} // verus!
