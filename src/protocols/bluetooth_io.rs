//! Bluetooth I/O Protocol
//!
//! Provides device information and raw or channel-oriented L2CAP communication.

pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x388278d3,
    0x7b85,
    0x42f0,
    0xab,
    0xa9,
    &[0xfb, 0x4b, 0xfd, 0x69, 0xf5, 0xab],
);
pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x467313de,
    0x4e30,
    0x43f1,
    0x94,
    0x3e,
    &[0x32, 0x3f, 0x89, 0x84, 0x5d, 0xb5],
);
pub const HCI_COMMAND_LOCAL_READABLE_NAME_MAX_SIZE: usize = 248;
pub const HCI_LINK_KEY_SIZE: usize = 16;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Address {
    pub address: [u8; 6],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct LeAddress {
    pub address: [u8; 6],
    pub r#type: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct ClassOfDevice {
    /// Low 2 bits hold FormatType; the remaining 6 bits hold MinorDeviceClass.
    pub format_type_and_minor_device_class: u8,
    /// Low 5 bits hold MajorDeviceClass; the remaining 11 bits hold MajorServiceClass.
    pub major_device_class_and_major_service_class: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeviceInfo {
    pub version: u32,
    pub bd_addr: Address,
    pub page_scan_repetition_mode: u8,
    pub class_of_device: ClassOfDevice,
    pub clock_offset: u16,
    pub rssi: u8,
    pub extended_inquiry_response: [u8; 240],
}

pub type AsyncFuncCallback = unsafe extern "efiapi" fn(
    u16,
    *mut core::ffi::c_void,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ChannelServiceCallback = unsafe extern "efiapi" fn(
    *mut core::ffi::c_void,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;

pub type ProtocolGetDeviceInfo = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolGetSdpInfo = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolL2CapRawSend = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolL2CapRawReceive = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolL2CapRawAsyncReceive = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    usize,
    usize,
    Option<AsyncFuncCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolL2CapSend = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Handle,
    *mut usize,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolL2CapReceive = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Handle,
    *mut usize,
    *mut *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolL2CapAsyncReceive = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Handle,
    ChannelServiceCallback,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolL2CapConnect = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Handle,
    u16,
    u16,
    ChannelServiceCallback,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolL2CapDisconnect =
    unsafe extern "efiapi" fn(*mut Protocol, crate::base::Handle) -> crate::base::Status;
pub type ProtocolL2CapRegisterService = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Handle,
    u16,
    u16,
    Option<ChannelServiceCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub get_device_info: ProtocolGetDeviceInfo,
    pub get_sdp_info: ProtocolGetSdpInfo,
    pub l2_cap_raw_send: ProtocolL2CapRawSend,
    pub l2_cap_raw_receive: ProtocolL2CapRawReceive,
    pub l2_cap_raw_async_receive: ProtocolL2CapRawAsyncReceive,
    pub l2_cap_send: ProtocolL2CapSend,
    pub l2_cap_receive: ProtocolL2CapReceive,
    pub l2_cap_async_receive: ProtocolL2CapAsyncReceive,
    pub l2_cap_connect: ProtocolL2CapConnect,
    pub l2_cap_disconnect: ProtocolL2CapDisconnect,
    pub l2_cap_register_service: ProtocolL2CapRegisterService,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn device_information_layout() {
        assert_eq!(size_of::<Address>(), 6);
        assert_eq!(size_of::<LeAddress>(), 7);
        assert_eq!(size_of::<ClassOfDevice>(), 3);
        assert_eq!(align_of::<ClassOfDevice>(), 1);
        assert_eq!(size_of::<DeviceInfo>(), 260);
        let info = core::mem::MaybeUninit::<DeviceInfo>::uninit();
        let base = info.as_ptr();
        let offset = unsafe { core::ptr::addr_of!((*base).clock_offset) as usize - base as usize };
        assert_eq!(offset, 14);
    }
}
