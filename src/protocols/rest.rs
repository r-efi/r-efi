//! REST Protocol
//!
//! Exchanges REST messages and retrieves service time.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x0db48a36,
    0x4e54,
    0xea9c,
    0x9b,
    0x09,
    &[0x1e, 0xa5, 0xbe, 0x3a, 0x66, 0x0b],
);

pub type ProtocolSendReceive = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::http::Message,
    *mut crate::protocols::http::Message,
) -> crate::base::Status;
pub type ProtocolGetTime =
    unsafe extern "efiapi" fn(*mut Protocol, *mut crate::system::Time) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub send_receive: ProtocolSendReceive,
    pub get_service_time: ProtocolGetTime,
}
