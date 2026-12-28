//! HCI Extended Power Management Capability.

use super::ExtendedCapability;
use accessor::{array, Mapper};

/// HCI Extended Power Management Capability.
///
/// Accessed a dword at a time because extended capabilities are only 4-byte aligned.
#[derive(Debug)]
pub struct HciExtendedPowerManagement<M>
where
    M: Mapper,
{
    dwords: array::ReadWrite<u32, M>,
}
impl<M> HciExtendedPowerManagement<M>
where
    M: Mapper + Clone,
{
    /// Creates an accessor to HCI Extended Power Management Capability.
    ///
    /// # Safety
    ///
    /// `base` must be the correct address to HCI Extended Power Management Capability.
    ///
    /// # Panics
    ///
    /// This method panics if `base` is not 4-byte aligned.
    pub unsafe fn new(base: usize, mapper: M) -> Self {
        Self {
            dwords: array::ReadWrite::new(base, 2, mapper),
        }
    }

    /// Reads Power Management Capabilities.
    #[must_use]
    pub fn pmc(&self) -> PowerManagementCapabilities {
        PowerManagementCapabilities((self.dwords.read_volatile_at(0) >> 16) as u16)
    }

    /// Reads Power Management Control/Status Register.
    #[must_use]
    pub fn pmcsr(&self) -> PowerManagementControlStatusRegister {
        PowerManagementControlStatusRegister(self.dwords.read_volatile_at(1) as u16)
    }

    /// Writes Power Management Control/Status Register (dword 1, bits 15:0).
    ///
    /// Forces bit 15 (`PME_Status`, RW1C) to 0 so read-modify-write sequences
    /// cannot accidentally clear a pending event. Call [`Self::clear_pme_status`]
    /// to clear it explicitly.
    pub fn set_pmcsr(&mut self, pmcsr: PowerManagementControlStatusRegister) {
        let word1 =
            (self.dwords.read_volatile_at(1) & 0xffff_0000) | u32::from(pmcsr.0 & !(1 << 15));
        self.dwords.write_volatile_at(1, word1);
    }

    /// Clears `PME_Status` (bit 15, RW1C) in PMCSR without altering other fields.
    pub fn clear_pme_status(&mut self) {
        let word1 = self.dwords.read_volatile_at(1) | (1 << 15);
        self.dwords.write_volatile_at(1, word1);
    }

    /// Reads `PMESR_BSE`.
    #[must_use]
    pub fn pmcsr_bse(&self) -> PmesrBse {
        PmesrBse((self.dwords.read_volatile_at(1) >> 16) as u8)
    }

    /// Reads Data.
    #[must_use]
    pub fn data(&self) -> Data {
        Data((self.dwords.read_volatile_at(1) >> 24) as u8)
    }
}
impl<M> From<HciExtendedPowerManagement<M>> for ExtendedCapability<M>
where
    M: Mapper + Clone,
{
    fn from(h: HciExtendedPowerManagement<M>) -> Self {
        ExtendedCapability::HciExtendedPowerManagementCapability(h)
    }
}

/// Power Management Capabilities.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct PowerManagementCapabilities(u16);
impl PowerManagementCapabilities {
    ro_field!(11..=15, pme_support, "PME_Support", u8);
    ro_bit!(10, d2_support, "D2_Support");
    ro_bit!(9, d1_support, "D1_Support");
    ro_field!(6..=8, aux_current, "Aux_Current", u8);
    ro_bit!(5, dsi, "DSI");
    ro_bit!(3, pme_clock, "PME Clock");
    ro_field!(0..=2, version, "Version", u8);
}
impl_debug_from_methods! {
    PowerManagementCapabilities {
        pme_support,
        d2_support,
        d1_support,
        aux_current,
        dsi,
        pme_clock,
        version,
    }
}

/// Power Management Control/Status Register.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct PowerManagementControlStatusRegister(u16);
impl PowerManagementControlStatusRegister {
    rw1c_bit!(15, pme_status, "PME_Status");
    ro_field!(13..=14, data_scale, "Data_Scale", u8);
    rw_field!(9..=12, data_select, "Data_Select", u8);
    rw_bit!(8, pme_en, "PME_En");
    rw_field!(0..=1, power_state, "PowerState", u8);
}
impl_debug_from_methods! {
    PowerManagementControlStatusRegister {
        pme_status,
        data_scale,
        data_select,
        pme_en,
        power_state,
    }
}

/// `PMESR_BSE` Register.
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct PmesrBse(u8);
impl PmesrBse {
    ro_bit!(7, bpcc_en, "BPCC_En");
    ro_bit!(6, b2_b3, "B2_B3");
}
impl_debug_from_methods! {
    PmesrBse {
        bpcc_en,
        b2_b3,
    }
}

/// Data.
#[repr(transparent)]
#[derive(Copy, Clone, Debug)]
pub struct Data(u8);
impl Data {
    /// Returns the wrapped data.
    #[must_use]
    pub fn get(self) -> u8 {
        self.0
    }
}
