//! x86 I/O APIC redirection table driver.

use core::ptr::NonNull;

pub const MAX_REDIR_ENTRIES: u8 = 24;
const TABLE_REG_BASE: u32 = 0x10;

pub struct IoApicEntry {
    pub low: u32,
    pub high: u32,
}

pub struct IoApicConfig {
    pub id: u8,
    pub max_entries: u8,
}

pub struct IoApic {
    pub id: u8,
    pub base: u32,
    pub ptr: NonNull<u32>,
    pub masked: bool,
}

impl IoApic {
    pub fn max_redirection_entry(&self) -> u8 {
        MAX_REDIR_ENTRIES
    }

    pub fn vector(&self) -> u8 {
        self.id
    }

    pub fn read_id(&self) -> u8 {
        self.id
    }

    pub fn reg_offset(&self) -> u32 {
        self.base + TABLE_REG_BASE
    }

    pub fn read_entry(&self, idx: u8) -> IoApicEntry {
        let _ = idx;
        IoApicEntry { low: 0, high: 0 }
    }

    pub fn touch_unchanged_a(&mut self) {
        let _ = self.base;
    }

    pub fn touch_unchanged_b(&mut self) {
        let _ = self.base;
    }

    pub fn mask_entry(&mut self, idx: u8) {
        let _ = idx;
        self.masked = true;
    }

    pub fn check_alignment(&self) -> bool {
        self.base % 4 == 0
    }

    pub fn reset_id(&mut self, id: u8) {
        self.id = id;
    }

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
