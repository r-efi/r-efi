//! IPsec2 Protocol
//!
//! Extends IPsec processing with replaceable IP options buffers.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xa3979e64,
    0xace8,
    0x4ddc,
    0xbc,
    0x07,
    &[0x4d, 0x66, 0xb8, 0xfd, 0x09, 0x77],
);

pub type ProtocolProcessExt = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Handle,
    u8,
    *mut core::ffi::c_void,
    *mut u8,
    *mut *mut core::ffi::c_void,
    *mut u32,
    *mut *mut crate::protocols::ipsec::FragmentData,
    *mut u32,
    crate::protocols::ipsec_config::TrafficDir,
    *mut crate::base::Event,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub process_ext: ProtocolProcessExt,
    pub disabled_event: crate::base::Event,
    pub disabled_flag: crate::base::Boolean,
}
