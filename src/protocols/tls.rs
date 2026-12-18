//! Transport Layer Security Protocol
//!
//! Provides TLS session configuration, handshakes, and packet encryption or decryption.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x00ca959f,
    0x6cfa,
    0x4db1,
    0x95,
    0xbc,
    &[0xe4, 0x6c, 0x47, 0x51, 0x43, 0x90],
);

pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x952cb795,
    0xff36,
    0x48cf,
    0xa2,
    0x49,
    &[0x4d, 0xf4, 0x86, 0xd6, 0xab, 0x8d],
);

pub type SessionDataType = u32;

pub const SESSION_DATA_TYPE_VERSION: SessionDataType = 0;
pub const SESSION_DATA_TYPE_CONNECTION_END: SessionDataType = 1;
pub const SESSION_DATA_TYPE_CIPHER_LIST: SessionDataType = 2;
pub const SESSION_DATA_TYPE_COMPRESSION_METHOD: SessionDataType = 3;
pub const SESSION_DATA_TYPE_EXTENSION_DATA: SessionDataType = 4;
pub const SESSION_DATA_TYPE_VERIFY_METHOD: SessionDataType = 5;
pub const SESSION_DATA_TYPE_SESSION_ID: SessionDataType = 6;
pub const SESSION_DATA_TYPE_SESSION_STATE: SessionDataType = 7;
pub const SESSION_DATA_TYPE_CLIENT_RANDOM: SessionDataType = 8;
pub const SESSION_DATA_TYPE_SERVER_RANDOM: SessionDataType = 9;
pub const SESSION_DATA_TYPE_KEY_MATERIAL: SessionDataType = 10;
pub const SESSION_DATA_TYPE_VERIFY_HOST: SessionDataType = 11;
pub const SESSION_DATA_TYPE_MAXIMUM: SessionDataType = 12;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Version {
    pub major: u8,
    pub minor: u8,
}

pub type ConnectionEnd = u32;

pub const CONNECTION_END_CLIENT: ConnectionEnd = 0;
pub const CONNECTION_END_SERVER: ConnectionEnd = 1;

#[repr(C, packed(1))]
#[derive(Clone, Copy, Debug)]
pub struct Cipher {
    pub data1: u8,
    pub data2: u8,
}

pub type Compression = u8;

#[repr(C, packed(1))]
#[derive(Clone, Copy, Debug)]
pub struct Extension<const N: usize = 0> {
    pub extension_type: u16,
    pub length: u16,
    pub data: [u8; N],
}

pub type Verify = u32;

pub const VERIFY_NONE: Verify = 0x0;
pub const VERIFY_PEER: Verify = 0x1;
pub const VERIFY_FAIL_IF_NO_PEER_CERT: Verify = 0x2;
pub const VERIFY_CLIENT_ONCE: Verify = 0x4;

pub type VerifyHostFlag = u32;

pub const VERIFY_FLAG_NONE: VerifyHostFlag = 0x00;
pub const VERIFY_FLAG_ALWAYS_CHECK_SUBJECT: VerifyHostFlag = 0x01;
pub const VERIFY_FLAG_NO_WILDCARDS: VerifyHostFlag = 0x02;
pub const VERIFY_FLAG_NO_PARTIAL_WILDCARDS: VerifyHostFlag = 0x04;
pub const VERIFY_FLAG_MULTI_LABEL_WILDCARDS: VerifyHostFlag = 0x08;
pub const VERIFY_FLAG_SINGLE_LABEL_SUBDOMAINS: VerifyHostFlag = 0x10;
pub const VERIFY_FLAG_NEVER_CHECK_SUBJECT: VerifyHostFlag = 0x20;

#[repr(C, packed(1))]
#[derive(Clone, Copy, Debug)]
pub struct VerifyHost {
    pub flags: VerifyHostFlag,
    pub host_name: *mut crate::base::Char8,
}

#[repr(C, packed(1))]
#[derive(Clone, Copy, Debug)]
pub struct Random {
    pub gmt_unix_time: u32,
    pub random_bytes: [u8; 28],
}

#[repr(C, packed(1))]
#[derive(Clone, Copy, Debug)]
pub struct MasterSecret {
    pub data: [u8; 48],
}

pub const MAX_SESSION_ID_LENGTH: usize = 32;

#[repr(C, packed(1))]
#[derive(Clone, Copy, Debug)]
pub struct SessionId {
    pub length: u16,
    pub data: [u8; MAX_SESSION_ID_LENGTH],
}

pub type SessionState = u32;

pub const SESSION_STATE_NOT_STARTED: SessionState = 0;
pub const SESSION_STATE_HAND_SHAKING: SessionState = 1;
pub const SESSION_STATE_DATA_TRANSFERRING: SessionState = 2;
pub const SESSION_STATE_CLOSING: SessionState = 3;
pub const SESSION_STATE_ERROR: SessionState = 4;
pub const SESSION_STATE_MAXIMUM: SessionState = 5;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut core::ffi::c_void,
}

pub type CryptMode = u32;

pub const CRYPT_MODE_ENCRYPT: CryptMode = 0;
pub const CRYPT_MODE_DECRYPT: CryptMode = 1;

pub type ProtocolSetSessionData = unsafe extern "efiapi" fn(
    *mut Protocol,
    SessionDataType,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;

pub type ProtocolGetSessionData = unsafe extern "efiapi" fn(
    *mut Protocol,
    SessionDataType,
    *mut core::ffi::c_void,
    *mut usize,
) -> crate::base::Status;

pub type ProtocolBuildResponsePacket = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut u8,
    usize,
    *mut u8,
    *mut usize,
) -> crate::base::Status;

pub type ProtocolProcessPacket = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut *mut FragmentData,
    *mut u32,
    CryptMode,
) -> crate::base::Status;

#[repr(C)]
pub struct Protocol {
    pub set_session_data: ProtocolSetSessionData,
    pub get_session_data: ProtocolGetSessionData,
    pub build_response_packet: ProtocolBuildResponsePacket,
    pub process_packet: ProtocolProcessPacket,
}

#[cfg(test)]
mod test {
    use super::*;
    use core::mem;

    #[test]
    fn packed_session_data_layout() {
        assert_eq!(mem::size_of::<Extension>(), 4);
        assert_eq!(mem::size_of::<Extension<3>>(), 7);
        assert_eq!(mem::align_of::<Extension<3>>(), 1);
        assert_eq!(mem::size_of::<MasterSecret>(), 48);
        assert_eq!(mem::size_of::<Random>(), 32);
        assert_eq!(mem::size_of::<SessionId>(), 34);
        assert_eq!(mem::align_of::<SessionId>(), 1);
        assert_eq!(mem::size_of::<VerifyHost>(), 4 + mem::size_of::<usize>());
        assert_eq!(mem::align_of::<VerifyHost>(), 1);
    }
}
