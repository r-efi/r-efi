//! EAP Configuration Protocol
//!
//! Reads and writes authentication methods, identities, and credentials.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xe5b58dbb,
    0x7688,
    0x44b4,
    0x97,
    0xbf,
    &[0x5f, 0x1d, 0x4b, 0x7c, 0xc8, 0xdb],
);

pub type Type = u8;
pub const TYPE_ATTRIBUTE: Type = 0;
pub const TYPE_IDENTITY: Type = 1;
pub const TYPE_NOTIFICATION: Type = 2;
pub const TYPE_NAK: Type = 3;
pub const TYPE_MD5CHALLENGE: Type = 4;
pub const TYPE_OTP: Type = 5;
pub const TYPE_GTC: Type = 6;
pub const TYPE_EAPTLS: Type = 13;
pub const TYPE_EAPSIM: Type = 18;
pub const TYPE_TTLS: Type = 21;
pub const TYPE_PEAP: Type = 25;
pub const TYPE_MSCHAPV2: Type = 26;
pub const TYPE_EAP_EXTENSION: Type = 33;

pub type ConfigDataType = u32;
pub const CONFIG_EAP_AUTH_METHOD: ConfigDataType = 0;
pub const CONFIG_EAP_SUPPORTED_AUTH_METHOD: ConfigDataType = 1;
pub const CONFIG_IDENTITY_STRING: ConfigDataType = 2;
pub const CONFIG_EAP_TLS_CA_CERT: ConfigDataType = 3;
pub const CONFIG_EAP_TLS_CLIENT_CERT: ConfigDataType = 4;
pub const CONFIG_EAP_TLS_CLIENT_PRIVATE_KEY_FILE: ConfigDataType = 5;
pub const CONFIG_EAP_TLS_CLIENT_PRIVATE_KEY_FILE_PASSWORD: ConfigDataType = 6;
pub const CONFIG_EAP_TLS_CIPHER_SUITE: ConfigDataType = 7;
pub const CONFIG_EAP_TLS_SUPPORTED_CIPHER_SUITE: ConfigDataType = 8;
pub const CONFIG_EAP_MS_CHAP_V2_PASSWORD: ConfigDataType = 9;
pub const CONFIG_EAP_2ND_AUTH_METHOD: ConfigDataType = 10;

pub type ProtocolSetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    Type,
    ConfigDataType,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolGetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    Type,
    ConfigDataType,
    *mut core::ffi::c_void,
    *mut usize,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub set_data: ProtocolSetData,
    pub get_data: ProtocolGetData,
}
