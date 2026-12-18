//! Extensible Authentication Protocol
//!
//! Selects and registers authentication methods for a network port.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x5d9f96db,
    0xe731,
    0x4caa,
    0xa0,
    0x0d,
    &[0x72, 0xe1, 0x87, 0xcd, 0x77, 0x62],
);

pub type PortHandle = *mut core::ffi::c_void;

pub const TYPE_TLS: u8 = 13;

pub type BuildResponsePacket = unsafe extern "efiapi" fn(
    PortHandle,
    *mut u8,
    usize,
    *mut u8,
    *mut usize,
) -> crate::base::Status;

pub type ProtocolSetDesiredAuthenticationMethod =
    unsafe extern "efiapi" fn(*mut Protocol, u8) -> crate::base::Status;
pub type ProtocolRegisterAuthenticationMethod =
    unsafe extern "efiapi" fn(*mut Protocol, u8, BuildResponsePacket) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub set_desired_auth_method: ProtocolSetDesiredAuthenticationMethod,
    pub register_auth_method: ProtocolRegisterAuthenticationMethod,
}
