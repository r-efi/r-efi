//! Address Resolution Protocol
//!
//! Provides address resolution and management of the local ARP cache.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xf4b427bb,
    0xba21,
    0x4f16,
    0xbc,
    0x4e,
    &[0x43, 0xe4, 0x16, 0xab, 0x61, 0x9c],
);

pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xf44c00ee,
    0x1f2c,
    0x4a00,
    0xaa,
    0x09,
    &[0x1c, 0x9f, 0x3e, 0x08, 0x00, 0xa3],
);

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FindData {
    pub size: u32,
    pub deny_flag: crate::base::Boolean,
    pub static_flag: crate::base::Boolean,
    pub hw_address_type: u16,
    pub sw_address_type: u16,
    pub hw_address_length: u8,
    pub sw_address_length: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ConfigData {
    pub sw_address_type: u16,
    pub sw_address_length: u8,
    pub station_address: *mut core::ffi::c_void,
    pub entry_time_out: u32,
    pub retry_count: u32,
    pub retry_time_out: u32,
}

pub type ProtocolConfigure = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut ConfigData,
) -> crate::base::Status;

pub type ProtocolAdd = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    *mut core::ffi::c_void,
    *mut core::ffi::c_void,
    u32,
    crate::base::Boolean,
) -> crate::base::Status;

pub type ProtocolFind = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    *mut core::ffi::c_void,
    *mut u32,
    *mut u32,
    *mut *mut FindData,
    crate::base::Boolean,
) -> crate::base::Status;

pub type ProtocolDelete = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    *mut core::ffi::c_void,
) -> crate::base::Status;

pub type ProtocolFlush = unsafe extern "efiapi" fn(
    *mut Protocol,
) -> crate::base::Status;

pub type ProtocolRequest = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    crate::base::Event,
    *mut core::ffi::c_void,
) -> crate::base::Status;

pub type ProtocolCancel = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    crate::base::Event,
) -> crate::base::Status;

#[repr(C)]
pub struct Protocol {
    pub configure: ProtocolConfigure,
    pub add: ProtocolAdd,
    pub find: ProtocolFind,
    pub delete: ProtocolDelete,
    pub flush: ProtocolFlush,
    pub request: ProtocolRequest,
    pub cancel: ProtocolCancel,
}
