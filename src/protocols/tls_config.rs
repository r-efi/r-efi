//! TLS Configuration Protocol
//!
//! Provides access to TLS certificates, private keys, and certificate revocation lists.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x1682fe44,
    0xbd7a,
    0x4407,
    0xb7,
    0xc7,
    &[0xdc, 0xa3, 0x7c, 0xa3, 0x92, 0x2d],
);

pub type DataType = u32;

pub const DATA_TYPE_HOST_PUBLIC_CERT: DataType = 0;
pub const DATA_TYPE_HOST_PRIVATE_KEY: DataType = 1;
pub const DATA_TYPE_CA_CERTIFICATE: DataType = 2;
pub const DATA_TYPE_CERT_REVOCATION_LIST: DataType = 3;
pub const DATA_TYPE_MAXIMUM: DataType = 4;

pub type ProtocolSetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;

pub type ProtocolGetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut core::ffi::c_void,
    *mut usize,
) -> crate::base::Status;

#[repr(C)]
pub struct Protocol {
    pub set_data: ProtocolSetData,
    pub get_data: ProtocolGetData,
}
