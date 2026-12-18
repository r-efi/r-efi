//! PXE Base Code Callback Protocol
//!
//! Reports PXE network operations and lets the caller interrupt them.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x245dca21,
    0xfb7b,
    0x11d3,
    0x8f,
    0x01,
    &[0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
);
pub const REVISION: u64 = 0x00010000;
pub const INTERFACE_REVISION: u64 = REVISION;

pub type Function = u32;
pub const FUNCTION_FIRST: Function = 0;
pub const FUNCTION_DHCP: Function = 1;
pub const FUNCTION_DISCOVER: Function = 2;
pub const FUNCTION_MTFTP: Function = 3;
pub const FUNCTION_UDP_WRITE: Function = 4;
pub const FUNCTION_UDP_READ: Function = 5;
pub const FUNCTION_ARP: Function = 6;
pub const FUNCTION_IGMP: Function = 7;
pub const FUNCTION_LAST: Function = 8;

pub type CallbackStatus = u32;
pub const STATUS_FIRST: CallbackStatus = 0;
pub const STATUS_CONTINUE: CallbackStatus = 1;
pub const STATUS_ABORT: CallbackStatus = 2;
pub const STATUS_LAST: CallbackStatus = 3;

pub type ProtocolCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Function,
    crate::base::Boolean,
    u32,
    *mut crate::protocols::pxe_base_code::Packet,
) -> CallbackStatus;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub revision: u64,
    pub callback: ProtocolCallback,
}
