//! xHCI Extended Message Interrupt Capability (xHCI 1.2 §7.4 / PCI MSI-X).

use super::ExtendedCapability;
use accessor::{array, Mapper};
use bit_field::BitField;
use core::convert::TryInto;

/// xHCI Extended Message Interrupt Capability.
///
/// Accessed a dword at a time because extended capabilities are only 4-byte aligned.
#[derive(Debug)]
pub struct XhciExtendedMessageInterrupt<M>
where
    M: Mapper,
{
    dwords: array::ReadWrite<u32, M>,
}
impl<M> XhciExtendedMessageInterrupt<M>
where
    M: Mapper + Clone,
{
    /// Creates an accessor to xHCI Extended Message Interrupt Capability.
    ///
    /// # Safety
    ///
    /// `base` must be the correct address to xHCI Extended Message Interrupt Capability.
    ///
    /// # Panics
    ///
    /// This method panics if `base` is not 4-byte aligned.
    pub unsafe fn new(base: usize, mapper: M) -> Self {
        Self {
            dwords: array::ReadWrite::new(base, 3, mapper),
        }
    }

    /// Reads Message Control (dword 0, bits 31:16).
    #[must_use]
    pub fn control(&self) -> MessageControl {
        MessageControl((self.dwords.read_volatile_at(0) >> 16) as u16)
    }

    /// Writes Message Control (dword 0, bits 31:16) without altering Cap ID or Next.
    pub fn set_control(&mut self, control: MessageControl) {
        let mut word0 = self.dwords.read_volatile_at(0);
        word0.set_bits(16..=31, u32::from(control.0));
        self.dwords.write_volatile_at(0, word0);
    }

    /// Reads Table Offset and BIR (dword 1, `+0x04`).
    #[must_use]
    pub fn table_offset(&self) -> TableOffset {
        TableOffset(self.dwords.read_volatile_at(1))
    }

    /// Reads Pending Bit Array Offset and BIR (dword 2, `+0x08`).
    #[must_use]
    pub fn pba_offset(&self) -> TableOffset {
        TableOffset(self.dwords.read_volatile_at(2))
    }
}
impl<M> From<XhciExtendedMessageInterrupt<M>> for ExtendedCapability<M>
where
    M: Mapper + Clone,
{
    fn from(x: XhciExtendedMessageInterrupt<M>) -> Self {
        ExtendedCapability::XhciExtendedMessageInterrupt(x)
    }
}

/// Message Control.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct MessageControl(u16);
impl MessageControl {
    rw_bit!(15, msi_x_enable, "MSI-X Enable");

    /// Returns the value of the Table Size field.
    #[must_use]
    pub fn table_size(self) -> u16 {
        self.0.get_bits(0..=10)
    }
}
impl_debug_from_methods! {
    MessageControl {
        msi_x_enable,
        table_size,
    }
}

/// Table or Pending Bit Array Offset and BIR.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct TableOffset(u32);
impl TableOffset {
    /// Returns the 8-byte aligned offset.
    #[must_use]
    pub fn offset(self) -> u32 {
        self.0 & !0b111
    }

    /// Returns the BIR value.
    #[must_use]
    pub fn bir(self) -> u8 {
        self.0.get_bits(0..=2).try_into().unwrap()
    }
}
impl_debug_from_methods! {
    TableOffset {
        offset,
        bir,
    }
}
