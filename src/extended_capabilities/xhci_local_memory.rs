//! xHCI Local Memory Capability.

use super::ExtendedCapability;
use accessor::{array, Mapper};
use bit_field::BitField;
use core::convert::TryFrom;

/// xHCI Local Memory Capability.
#[derive(Debug)]
pub struct XhciLocalMemory<M>
where
    M: Mapper + Clone,
{
    header: array::ReadWrite<u32, M>,
    /// The Local Memory.
    pub memory: array::ReadWrite<u8, M>,
}
impl<M> XhciLocalMemory<M>
where
    M: Mapper + Clone,
{
    /// Creates an accessor to xHCI Local Memory Capability.
    ///
    /// This function returns `None` if the size of the Local Memory space is 0
    /// or overflows `usize`.
    ///
    /// # Safety
    ///
    /// `base` must be the correct address to xHCI Local Memory Capability.
    ///
    /// The caller must ensure that xHCI Local Memory Capability is accessed only by the created
    /// accessor.
    ///
    /// # Panics
    ///
    /// This method panics if `base` is not aligned correctly.
    pub unsafe fn new(base: usize, mapper: M) -> Option<Self> {
        let header = array::ReadWrite::new(base, 2, mapper.clone());
        let size = read_header(&header).size();

        if size > 0 {
            let bytes = usize::try_from(size)
                .ok()
                .and_then(|kib| kib.checked_mul(1024))?;
            let memory = array::ReadWrite::new(base + 8, bytes, mapper);

            Some(Self { header, memory })
        } else {
            None
        }
    }

    /// Reads the 8-byte header a dword at a time.
    #[must_use]
    pub fn header(&self) -> Header {
        read_header(&self.header)
    }

    /// Updates only the Local Memory Enable bit in dword 0, zeroing `RsvdZ` bits 31:17.
    ///
    /// Dword 1 (Local Memory Size) is read-only per xHCI 1.2 §7.8, and bits
    /// 31:17 are `RsvdZ` per xHCI 1.2 §5.1.1 and Table 7-45.
    pub fn set_local_memory_enable(&mut self, enable: bool) {
        let word0 = (self.header.read_volatile_at(0) & 0x0000_ffff) | (u32::from(enable) << 16);
        self.header.write_volatile_at(0, word0);
    }
}

/// Reads the header a dword at a time. Capabilities are only 4-byte aligned, and a wider load of
/// one faults on architectures whose device memory takes no unaligned accesses, such as AArch64.
fn read_header<M: Mapper>(header: &array::ReadWrite<u32, M>) -> Header {
    Header([header.read_volatile_at(0), header.read_volatile_at(1)])
}
impl<M> From<XhciLocalMemory<M>> for ExtendedCapability<M>
where
    M: Mapper + Clone,
{
    fn from(x: XhciLocalMemory<M>) -> Self {
        ExtendedCapability::XhciLocalMemory(x)
    }
}

/// The first 8 bytes of the Capability.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct Header([u32; 2]);
impl Header {
    /// Returns the Local Memory Enable bit.
    #[must_use]
    pub fn local_memory_enable(self) -> bool {
        self.0[0].get_bit(16)
    }

    /// Sets the Local Memory Enable bit.
    pub fn set_local_memory_enable(&mut self) {
        self.0[0].set_bit(16, true);
    }

    /// Clears the Local Memory Enable bit.
    pub fn clear_local_memory_enable(&mut self) {
        self.0[0].set_bit(16, false);
    }

    fn size(self) -> u32 {
        self.0[1]
    }
}
impl_debug_from_methods! {
    Header {
        local_memory_enable,
    }
}
