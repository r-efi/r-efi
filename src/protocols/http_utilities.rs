//! HTTP Utilities Protocol
//!
//! Provides construction and parsing of HTTP headers independently of network I/O.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x3e35c163,
    0x4074,
    0x45dd,
    0x43,
    0x1e,
    &[0x23, 0x98, 0x9d, 0xd8, 0x6b, 0x32],
);

pub type ProtocolBuild = unsafe extern "efiapi" fn(
    *mut Protocol,
    usize,
    *mut core::ffi::c_void,
    usize,
    *mut *mut crate::base::Char8,
    usize,
    *mut *mut crate::protocols::http::Header,
    *mut usize,
    *mut *mut core::ffi::c_void,
) -> crate::base::Status;

pub type ProtocolParse = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Char8,
    usize,
    *mut *mut crate::protocols::http::Header,
    *mut usize,
) -> crate::base::Status;

#[repr(C)]
pub struct Protocol {
    pub build: ProtocolBuild,
    pub parse: ProtocolParse,
}
