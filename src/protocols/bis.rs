//! Boot Integrity Services Protocol
//!
//! Verifies boot objects and manages boot-object authorization credentials.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x0b64aab0,
    0x5429,
    0x11d4,
    0x98,
    0x16,
    &[0x00, 0xa0, 0xc9, 0x1f, 0xad, 0xcf],
);
pub const BOOT_OBJECT_AUTHORIZATION_PARMSET_GUID: crate::base::Guid =
    crate::base::Guid::from_fields(
        0xedd35e31,
        0x07b9,
        0x11d2,
        0x83,
        0xa3,
        &[0x00, 0xa0, 0xc9, 0x1f, 0xad, 0xcf],
    );
pub const BOOT_OBJECT_AUTHORIZATION_PARMSET_GUIDVALUE: crate::base::Guid =
    BOOT_OBJECT_AUTHORIZATION_PARMSET_GUID;
pub type ApplicationHandle = *mut core::ffi::c_void;
pub type AlgId = u16;
pub type CertId = u32;
pub const VERSION_1: u32 = 1;
pub const CURRENT_VERSION_MAJOR: u32 = VERSION_1;
pub const ALG_DSA: AlgId = 41;
pub const ALG_RSA_MD5: AlgId = 42;
pub const CERT_ID_DSA: CertId = ALG_DSA as CertId;
pub const CERT_ID_RSA_MD5: CertId = ALG_RSA_MD5 as CertId;
pub const CERT_ID_MASK: CertId = 0xff7f7fff;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Data {
    pub length: u32,
    pub data: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignatureInfo {
    pub certificate_id: CertId,
    pub algorithm_id: AlgId,
    pub key_length: u16,
}

pub type ProtocolInitialize = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut ApplicationHandle,
    *mut Version,
    *mut Data,
) -> crate::base::Status;
pub type ProtocolShutdown = unsafe extern "efiapi" fn(ApplicationHandle) -> crate::base::Status;
pub type ProtocolFree =
    unsafe extern "efiapi" fn(ApplicationHandle, *mut Data) -> crate::base::Status;
pub type ProtocolGetBootObjectAuthorizationCertificate =
    unsafe extern "efiapi" fn(ApplicationHandle, *mut *mut Data) -> crate::base::Status;
pub type ProtocolGetBootObjectAuthorizationCheckFlag =
    unsafe extern "efiapi" fn(ApplicationHandle, *mut crate::base::Boolean) -> crate::base::Status;
pub type ProtocolGetBootObjectAuthorizationUpdateToken =
    unsafe extern "efiapi" fn(ApplicationHandle, *mut *mut Data) -> crate::base::Status;
pub type ProtocolGetSignatureInfo =
    unsafe extern "efiapi" fn(ApplicationHandle, *mut *mut Data) -> crate::base::Status;
pub type ProtocolUpdateBootObjectAuthorization =
    unsafe extern "efiapi" fn(ApplicationHandle, *mut Data, *mut *mut Data) -> crate::base::Status;
pub type ProtocolVerifyBootObject = unsafe extern "efiapi" fn(
    ApplicationHandle,
    *mut Data,
    *mut Data,
    *mut crate::base::Boolean,
) -> crate::base::Status;
pub type ProtocolVerifyObjectWithCredential = unsafe extern "efiapi" fn(
    ApplicationHandle,
    *mut Data,
    *mut Data,
    *mut Data,
    *mut Data,
    *mut crate::base::Boolean,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub initialize: ProtocolInitialize,
    pub shutdown: ProtocolShutdown,
    pub free: ProtocolFree,
    pub get_boot_object_authorization_certificate: ProtocolGetBootObjectAuthorizationCertificate,
    pub get_boot_object_authorization_check_flag: ProtocolGetBootObjectAuthorizationCheckFlag,
    pub get_boot_object_authorization_update_token: ProtocolGetBootObjectAuthorizationUpdateToken,
    pub get_signature_info: ProtocolGetSignatureInfo,
    pub update_boot_object_authorization: ProtocolUpdateBootObjectAuthorization,
    pub verify_boot_object: ProtocolVerifyBootObject,
    pub verify_object_with_credential: ProtocolVerifyObjectWithCredential,
}
