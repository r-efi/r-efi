//! IPsec Protocol
//!
//! Applies IPsec processing to IPv4 and IPv6 packet fragments.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xdfb386f7,
    0xe100,
    0x43ad,
    0x9c,
    0x9a,
    &[0xed, 0x90, 0xd0, 0x8a, 0x5e, 0x12],
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut core::ffi::c_void,
}

pub type ProtocolProcess = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Handle,
    u8,
    *mut core::ffi::c_void,
    *mut u8,
    *mut core::ffi::c_void,
    u32,
    *mut *mut FragmentData,
    *mut u32,
    crate::protocols::ipsec_config::TrafficDir,
    *mut crate::base::Event,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub process: ProtocolProcess,
    pub disabled_event: crate::base::Event,
    pub disabled_flag: crate::base::Boolean,
}
