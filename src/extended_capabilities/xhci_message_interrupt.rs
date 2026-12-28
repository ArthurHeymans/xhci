//! xHCI Message Interrupt Capability (xHCI 1.2 §7.5 / PCI MSI).

use super::ExtendedCapability;
use accessor::{array, Mapper};
use bit_field::BitField;
use core::convert::TryInto;

/// The four PCI MSI / xHCI §7.5 capability layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MsiLayout {
    Addr32,
    Addr64,
    Addr32Pvm,
    Addr64Pvm,
}

impl MsiLayout {
    fn from_control(control: MessageControl) -> Self {
        match (
            control.bit64_address_capable(),
            control.per_vector_masking_capable(),
        ) {
            (false, false) => Self::Addr32,
            (true, false) => Self::Addr64,
            (false, true) => Self::Addr32Pvm,
            (true, true) => Self::Addr64Pvm,
        }
    }

    const fn dword_len(self) -> usize {
        match self {
            Self::Addr32 => 3,
            Self::Addr64 => 4,
            Self::Addr32Pvm => 5,
            Self::Addr64Pvm => 6,
        }
    }

    const fn is_64bit(self) -> bool {
        matches!(self, Self::Addr64 | Self::Addr64Pvm)
    }

    const fn data_index(self) -> usize {
        match self {
            Self::Addr32 | Self::Addr32Pvm => 2,
            Self::Addr64 | Self::Addr64Pvm => 3,
        }
    }

    const fn mask_index(self) -> Option<usize> {
        match self {
            Self::Addr32 | Self::Addr64 => None,
            Self::Addr32Pvm => Some(3),
            Self::Addr64Pvm => Some(4),
        }
    }
}

/// xHCI Message Interrupt Capability.
///
/// Registers are accessed a dword at a time because extended capabilities are
/// only 4-byte aligned. Only dwords actually implemented by the controller
/// (based on 64-bit Address Capable and Per-Vector Masking Capable) are mapped.
#[derive(Debug)]
pub struct XhciMessageInterrupt<M>
where
    M: Mapper,
{
    dwords: array::ReadWrite<u32, M>,
    layout: MsiLayout,
}
impl<M> XhciMessageInterrupt<M>
where
    M: Mapper + Clone,
{
    /// Creates an accessor to xHCI Message Interrupt Capability.
    ///
    /// # Safety
    ///
    /// `base` must be the correct address to xHCI Message Interrupt Capability.
    ///
    /// # Panics
    ///
    /// This method panics if `base` is not 4-byte aligned.
    pub unsafe fn new(base: usize, mapper: M) -> Self {
        let first: array::ReadOnly<u32, M> = array::ReadOnly::new(base, 1, mapper.clone());
        let control = MessageControl((first.read_volatile_at(0) >> 16) as u16);
        drop(first);

        let layout = MsiLayout::from_control(control);
        let dwords = array::ReadWrite::new(base, layout.dword_len(), mapper);
        Self { dwords, layout }
    }

    /// Reads the Message Control register.
    #[must_use]
    pub fn control(&self) -> MessageControl {
        MessageControl((self.dwords.read_volatile_at(0) >> 16) as u16)
    }

    /// Writes the Message Control register without altering Cap ID or Next.
    pub fn set_control(&mut self, control: MessageControl) {
        let mut word0 = self.dwords.read_volatile_at(0);
        word0.set_bits(16..=31, u32::from(control.0));
        self.dwords.write_volatile_at(0, word0);
    }

    /// Reads the Message Address (32-bit or 64-bit depending on capability flags).
    #[must_use]
    pub fn address(&self) -> u64 {
        let lo = u64::from(self.dwords.read_volatile_at(1));
        if self.layout.is_64bit() {
            lo | (u64::from(self.dwords.read_volatile_at(2)) << 32)
        } else {
            lo
        }
    }

    /// Writes the Message Address.
    ///
    /// # Panics
    ///
    /// Panics if bits `0..=1` are non-zero or if a 32-bit capability is given
    /// an address that does not fit in `u32`.
    pub fn set_address(&mut self, addr: u64) {
        assert!(
            addr.trailing_zeros() >= 2,
            "Bits 0..=1 of the Message Address must be 0."
        );
        if self.layout.is_64bit() {
            let lo = u32::try_from(addr & u64::from(u32::MAX)).unwrap();
            let hi = u32::try_from(addr >> 32).unwrap();
            self.dwords.write_volatile_at(1, lo);
            self.dwords.write_volatile_at(2, hi);
        } else {
            let lo = u32::try_from(addr).expect("The address does not fit.");
            self.dwords.write_volatile_at(1, lo);
        }
    }

    /// Reads the Message Data register.
    #[must_use]
    pub fn data(&self) -> u16 {
        u16::try_from(self.dwords.read_volatile_at(self.layout.data_index()) & u32::from(u16::MAX))
            .unwrap()
    }

    /// Writes the Message Data register.
    pub fn set_data(&mut self, data: u16) {
        let index = self.layout.data_index();
        let mut word = self.dwords.read_volatile_at(index);
        word.set_bits(0..=15, u32::from(data));
        self.dwords.write_volatile_at(index, word);
    }

    /// Reads Mask Bits when Per-Vector Masking Capable is set.
    #[must_use]
    pub fn mask_bits(&self) -> Option<u32> {
        self.layout
            .mask_index()
            .map(|index| self.dwords.read_volatile_at(index))
    }

    /// Writes Mask Bits when Per-Vector Masking Capable is set.
    pub fn set_mask_bits(&mut self, mask: u32) {
        if let Some(index) = self.layout.mask_index() {
            self.dwords.write_volatile_at(index, mask);
        }
    }

    /// Reads Pending Bits when Per-Vector Masking Capable is set.
    #[must_use]
    pub fn pending_bits(&self) -> Option<u32> {
        self.layout
            .mask_index()
            .map(|index| self.dwords.read_volatile_at(index + 1))
    }
}
impl<M> From<XhciMessageInterrupt<M>> for ExtendedCapability<M>
where
    M: Mapper + Clone,
{
    fn from(x: XhciMessageInterrupt<M>) -> Self {
        ExtendedCapability::XhciMessageInterrupt(x)
    }
}

/// Message Control.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct MessageControl(u16);
impl MessageControl {
    ro_bit!(8, per_vector_masking_capable, "Per-vector masking capable");
    ro_bit!(7, bit64_address_capable, "64 bit address capable");

    /// Returns the value of the Multiple Message Enable field.
    #[must_use]
    pub fn multiple_message_enable(self) -> u8 {
        self.0.get_bits(4..=6).try_into().unwrap()
    }

    /// Sets the value of the Multiple Message Enable field.
    pub fn set_multiple_message_enable(&mut self, m: u8) {
        self.0.set_bits(4..=6, m.into());
    }

    /// Returns the value of the Multiple Message Capable field.
    #[must_use]
    pub fn multiple_message_capable(self) -> u8 {
        self.0.get_bits(1..=3).try_into().unwrap()
    }

    rw_bit!(0, msi_enable, "MSI Enable");
}
impl_debug_from_methods! {
    MessageControl {
        per_vector_masking_capable,
        bit64_address_capable,
        multiple_message_enable,
        multiple_message_capable,
        msi_enable,
    }
}
