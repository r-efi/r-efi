//! HTTP Boot Callback Protocol
//!
//! Allows an application to observe HTTP boot traffic and supply authentication data.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xba23b311,
    0x343d,
    0x11e6,
    0x91,
    0x85,
    &[0x58, 0x20, 0xb1, 0xd6, 0x52, 0x99],
);

pub type DataType = u32;
pub const DHCP4: DataType = 0;
pub const DHCP6: DataType = 1;
pub const HTTP_REQUEST: DataType = 2;
pub const HTTP_RESPONSE: DataType = 3;
pub const HTTP_ENTITY_BODY: DataType = 4;
pub const HTTP_AUTH_INFO: DataType = 5;
pub const TYPE_MAX: DataType = 6;

pub type ProtocolCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    crate::base::Boolean,
    u32,
    *mut core::ffi::c_void,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub callback: ProtocolCallback,
}
