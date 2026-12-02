//! x86 I/O APIC redirection table driver.

use vstd::{
    prelude::*,
    std_specs::{convert::TryFromSpecImpl},
};
use vstd_extra::external::volatile::VolatileRef;

use core::ptr::NonNull;

pub const MAX_REDIR_ENTRIES: u8 = 24;
const TABLE_REG_BASE: u32 = 0x10;

#[expect(dead_code)]
pub struct IoApicEntry {
    pub low: u32,
    pub high: u32,
}

pub struct IoApicConfig {
    pub id: u8,
    pub max_entries: u8,
}

verus! {
pub ghost struct IoApicView {
    pub id: u8,
    pub masked: bool,
}

pub enum IrqEvent {
    Masked,
    Delivered,
}

pub tracked struct IrqTrace {
    pub ghost events: Seq<IrqEvent>,
}

impl vstd::std_specs::cmp::PartialEqSpecImpl for IoApicConfig {
    open spec fn obeys_eq_spec() -> bool { true }
}

impl IoApicConfig {
    pub open spec fn default_spec() -> Self {
        IoApicConfig { id: 0, max_entries: 24 }
    }

    pub open spec fn raw_bits_layout(v: u64) -> u64 {
        v & 0xFFFF
    }

    closed spec fn wf(&self) -> bool {
        self.max_entries <= 24
    }

    closed spec fn wf_for_table(&self, max: u8) -> bool {
        self.max_entries <= max
    }
}

impl vstd_extra::prelude::Inv for IoApicConfig {
    open spec fn inv(self) -> bool {
        self.max_entries > 0 && self.max_entries <= 24
    }
}
} // verus!

verus! {
pub proof fn lemma_redir_low_layout()
    ensures
        ({
            use vstd::layout::{size_of, align_of};
            size_of::<IoApicEntry>() == 8 && align_of::<IoApicEntry>() == 4 && size_of::<IoApicConfig>() == 2
        }),
{}

proof fn lemma_mask_bits(masked: bool)
    ensures
        masked || !masked,
{
    if masked {
        broadcast use vstd::bits::group_bit_axioms;
    }
}
} // verus!

pub struct IoApic {
    pub id: u8,
    pub base: u32,
    pub ptr: NonNull<u32>,
    pub masked: bool,
}

verus! {
impl IoApic {
    pub open spec fn spec_vector(&self) -> u8 {
        self.id
    }

    pub fn max_redirection_entry(&self) -> (ret: u8)
        ensures
            ret == 24,
    {
        MAX_REDIR_ENTRIES
    }
}
} // verus!

impl IoApic {
    #[verus_verify]
    #[verus_spec(returns self.spec_vector())]
    pub fn vector(&self) -> u8 {
        self.id
    }

    #[verus_spec(ret => ensures ret == self.id)]
    pub fn read_id(&self) -> u8 {
        self.id
    }

    #[verus_verify]
    #[verus_spec(
        returns (self.base + 0x10),
    )]
    pub fn reg_offset(&self) -> u32 {
        self.base + TABLE_REG_BASE
    }

    #[verus_verify]
    #[verus_spec(
        requires idx < 24 && entry_masked(0) && vstd::layout::size_of::<u32>() == 4 && vstd::layout::align_of::<u32>() == 4 && vstd::layout::size_of::<u64>() == 8,
        returns (IoApicEntry { low: 0, high: 0 }),
    )]
    pub fn read_entry(&self, idx: u8) -> IoApicEntry {
        let _ = vstd_extra::external::volatile::read_reg(self.base as usize + 0x10);
        proof! { vstd::arithmetic::div_mod::lemma_small_mod(idx as nat, 24); }
        proof! { assert(self.base + 0x10 >= 0x10); }
        IoApicEntry { low: 0, high: 0 }
    }

    #[verus_verify]
    #[verus_spec(
        ensures
            *final(self) == *old(self),
    )]
    pub fn touch_unchanged_a(&mut self) {
        let _ = self.base;
    }

    #[verus_verify]
    #[verus_spec(
        ensures
            final(self).id == old(self).id && final(self).base == old(self).base,
    )]
    pub fn touch_unchanged_b(&mut self) {
        let _ = self.base;
    }

    #[verus_verify]
    #[verus_spec(ensures final(self)@ == (IoApicView { masked: true, .. old(self)@ }))]
    pub fn mask_entry(&mut self, idx: u8) {
        let _ = idx;
        self.masked = true;
    }

    #[verus_spec]
    pub fn check_alignment(&self) -> bool {
        let _t: Tracked<u8> = Tracked::assume_new();
        self.base % 4 == 0
    }

    #[verus_verify]
    #[verus_spec(ensures final(self).id == id)]
    pub fn reset_id(&mut self, id: u8) {
        self.id = id;
    }

    #[verus_verify]
    #[verus_spec(ensures !final(self).masked)]
    pub fn clear_mask(&mut self) {
        self.masked = false;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn basic_const() {
        assert_eq!(super::MAX_REDIR_ENTRIES, 24);
    }
}

verus! {
closed spec fn entry_masked(raw: u64) -> bool {
    (raw & (1u64 << 16)) != 0
}
} // verus!
