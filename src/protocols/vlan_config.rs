//! VLAN Configuration Protocol
//!
//! Creates, queries, and removes IEEE 802.1Q VLAN devices.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x9e23d768,
    0xd2f3,
    0x4366,
    0x9f,
    0xc3,
    &[0x3a, 0x7a, 0xba, 0x86, 0x43, 0x74],
);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FindData {
    pub vlan_id: u16,
    pub priority: u8,
}

pub type ProtocolSet = unsafe extern "efiapi" fn(*mut Protocol, u16, u8) -> crate::base::Status;
pub type ProtocolFind = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut u16,
    *mut u16,
    *mut *mut FindData,
) -> crate::base::Status;
pub type ProtocolRemove = unsafe extern "efiapi" fn(*mut Protocol, u16) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub set: ProtocolSet,
    pub find: ProtocolFind,
    pub remove: ProtocolRemove,
}
