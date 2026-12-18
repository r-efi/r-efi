//! REST EX Protocol
//!
//! Configures REST services and supports asynchronous requests and events.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x55648b91,
    0x0e7d,
    0x40a3,
    0xa9,
    0xb3,
    &[0xa8, 0x15, 0xd7, 0xea, 0xdf, 0x97],
);
pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x456bbe01,
    0x99d0,
    0x45ea,
    0xbb,
    0x5f,
    &[0x16, 0xd8, 0x4b, 0xed, 0xc5, 0x59],
);

pub type ServiceType = u32;
pub const SERVICE_UNSPECIFIC: ServiceType = 1;
pub const SERVICE_REDFISH: ServiceType = 2;
pub const SERVICE_ODATA: ServiceType = 3;
pub const SERVICE_VENDOR_SPECIFIC: ServiceType = 0xff;
pub const SERVICE_TYPE_MAX: ServiceType = 0x100;

pub type ServiceAccessMode = u32;
pub const SERVICE_IN_BAND_ACCESS: ServiceAccessMode = 1;
pub const SERVICE_OUT_OF_BAND_ACCESS: ServiceAccessMode = 2;
pub const SERVICE_ACCESS_MODE_MAX: ServiceAccessMode = 3;

pub type ConfigType = u32;
pub const CONFIG_TYPE_HTTP: ConfigType = 0;
pub const CONFIG_TYPE_UNSPECIFIC: ConfigType = 1;
pub const CONFIG_TYPE_MAX: ConfigType = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServiceInfoVer {
    pub major: u8,
    pub minor: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServiceInfoHeader {
    pub length: u32,
    pub rest_service_info_ver: ServiceInfoVer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ServiceInfoV10 {
    pub efi_rest_ex_service_info_header: ServiceInfoHeader,
    pub rest_service_type: ServiceType,
    pub rest_service_access_mode: ServiceAccessMode,
    pub vendor_rest_service_name: crate::base::Guid,
    pub vendor_specific_data_length: u32,
    pub vendor_specifc_data: *mut u8,
    pub rest_ex_config_type: ConfigType,
    pub rest_ex_config_data_length: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union ServiceInfo {
    pub efi_rest_ex_service_info_header: ServiceInfoHeader,
    pub efi_rest_ex_service_info_v10: ServiceInfoV10,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HttpConfigData {
    pub http_config_data: crate::protocols::http::ConfigData,
    pub send_receive_timeout: u32,
}

pub type ConfigData = *mut u8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub response_message: *mut crate::protocols::http::Message,
}

pub type ProtocolSendReceive = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::http::Message,
    *mut crate::protocols::http::Message,
) -> crate::base::Status;
pub type ProtocolGetTime =
    unsafe extern "efiapi" fn(*mut Protocol, *mut crate::system::Time) -> crate::base::Status;
pub type ProtocolGetService =
    unsafe extern "efiapi" fn(*mut Protocol, *mut *mut ServiceInfo) -> crate::base::Status;
pub type ProtocolGetModeData =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConfigData) -> crate::base::Status;
pub type ProtocolConfigure =
    unsafe extern "efiapi" fn(*mut Protocol, ConfigData) -> crate::base::Status;
pub type ProtocolAsyncSendReceive = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::http::Message,
    *mut Token,
    *mut usize,
) -> crate::base::Status;
pub type ProtocolEventService = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::http::Message,
    *mut Token,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub send_receive: ProtocolSendReceive,
    pub get_service_time: ProtocolGetTime,
    pub get_service: ProtocolGetService,
    pub get_mode_data: ProtocolGetModeData,
    pub configure: ProtocolConfigure,
    pub async_send_receive: ProtocolAsyncSendReceive,
    pub event_service: ProtocolEventService,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};

    #[test]
    fn service_information_uses_native_padding() {
        assert_eq!(size_of::<ServiceInfoHeader>(), 8);
        assert_eq!(align_of::<ServiceInfoHeader>(), 4);
        let info = MaybeUninit::<ServiceInfoV10>::uninit();
        let ptr = info.as_ptr();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*ptr).vendor_rest_service_name) as usize - ptr as usize,
                16
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).vendor_specifc_data) as usize - ptr as usize,
                if size_of::<usize>() == 8 { 40 } else { 36 }
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).rest_ex_config_data_length) as usize - ptr as usize,
                if size_of::<usize>() == 8 { 52 } else { 44 }
            );
        }
        assert_eq!(size_of::<ServiceInfo>(), size_of::<ServiceInfoV10>());
    }
}
