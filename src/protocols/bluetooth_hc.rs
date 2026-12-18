//! Bluetooth Host Controller Protocol
//!
//! Transfers HCI commands, events, and asynchronous or synchronous connection data.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xb3930571,
    0xbeba,
    0x4fc5,
    0x92,
    0x03,
    &[0x94, 0x27, 0x24, 0x2e, 0x6a, 0x43],
);

pub type AsyncFuncCallback = unsafe extern "efiapi" fn(
    *mut core::ffi::c_void,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;

pub type ProtocolSendCommand = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolReceiveEvent = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolAsyncReceiveEvent = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    usize,
    usize,
    Option<AsyncFuncCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolSendAclData = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolReceiveAclData = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolAsyncReceiveAclData = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    usize,
    usize,
    Option<AsyncFuncCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolSendScoData = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolReceiveScoData = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolAsyncReceiveScoData = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    usize,
    usize,
    Option<AsyncFuncCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub send_command: ProtocolSendCommand,
    pub receive_event: ProtocolReceiveEvent,
    pub async_receive_event: ProtocolAsyncReceiveEvent,
    pub send_acl_data: ProtocolSendAclData,
    pub receive_acl_data: ProtocolReceiveAclData,
    pub async_receive_acl_data: ProtocolAsyncReceiveAclData,
    pub send_sco_data: ProtocolSendScoData,
    pub receive_sco_data: ProtocolReceiveScoData,
    pub async_receive_sco_data: ProtocolAsyncReceiveScoData,
}
