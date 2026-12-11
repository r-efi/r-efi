//! Network Interface Identifier Protocol
//!
//! Describes the UNDI implementation and the network interface it controls.

/// GUID retired from UEFI Specification 2.1b. EDK2 drivers (and the current
/// UEFI specification) use [`PROTOCOL_GUID_31`] instead.
pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xe18541cd,
    0xf755,
    0x4f73,
    0x92,
    0x8d,
    &[0x64, 0x3c, 0x8a, 0x79, 0xb2, 0x29],
);
/// GUID introduced in UEFI Specification 2.1b, and the only one documented in
/// UEFI 2.11. This GUID should be used over [`PROTOCOL_GUID`] unless backward
/// compatibility with older drivers is required.
pub const PROTOCOL_GUID_31: crate::base::Guid = crate::base::Guid::from_fields(
    0x1aced566,
    0x76ed,
    0x4218,
    0xbc,
    0x81,
    &[0x76, 0x7f, 0x1f, 0x97, 0x7a, 0x89],
);
pub const REVISION: u64 = 0x00020000;
pub const INTERFACE_REVISION: u64 = REVISION;

pub type InterfaceType = u32;
pub const UNDI: InterfaceType = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub revision: u64,
    pub id: u64,
    pub image_addr: u64,
    pub image_size: u32,
    pub string_id: [crate::base::Char8; 4],
    pub r#type: u8,
    pub major_ver: u8,
    pub minor_ver: u8,
    pub ipv6_supported: crate::base::Boolean,
    pub if_num: u16,
}

pub type Interface = Protocol;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NiiEntry {
    pub nii_interface_pointer: *mut Protocol,
    pub device_path_pointer: *mut crate::protocols::device_path::Protocol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UndiConfigTable<const N: usize = 0> {
    pub number_of_interfaces: u32,
    pub reserved: u32,
    pub nextlink: *mut UndiConfigTable,
    pub nii_entry: [NiiEntry; N],
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn interface_table_tail() {
        assert_eq!(
            size_of::<UndiConfigTable<2>>() - size_of::<UndiConfigTable>(),
            2 * size_of::<NiiEntry>()
        );
        assert_eq!(size_of::<Protocol>(), 40);
        assert_eq!(align_of::<Protocol>(), align_of::<u64>());
    }
}
