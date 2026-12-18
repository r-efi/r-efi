//! Bluetooth Low Energy Configuration Protocol
//!
//! Controls LE scanning, connections, bonding, and security-manager data exchange.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x8f76da58,
    0x1f99,
    0x4275,
    0xa4,
    0xec,
    &[0x47, 0x56, 0x51, 0x5b, 0x1c, 0xe8],
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanParameter {
    pub version: u32,
    pub scan_type: u8,
    pub scan_interval: u16,
    pub scan_window: u16,
    pub scanning_filter_policy: u8,
    pub advertisement_flag_filter: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanCallbackInformation {
    pub bd_addr: crate::protocols::bluetooth_io::LeAddress,
    pub direct_address: crate::protocols::bluetooth_io::LeAddress,
    pub remote_device_state: u8,
    pub rssi: i8,
    pub advertisement_data_size: usize,
    pub advertisement_data: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConnectParameter {
    pub version: u32,
    pub scan_interval: u16,
    pub scan_window: u16,
    pub conn_interval_min: u16,
    pub conn_interval_max: u16,
    pub conn_latency: u16,
    pub supervision_timeout: u16,
}

pub type SmpEventDataType = u32;
pub const SMP_AUTHORIZATION_REQUEST_EVENT: SmpEventDataType = 0;
pub const SMP_PASSKEY_READY_EVENT: SmpEventDataType = 1;
pub const SMP_PASSKEY_REQUEST_EVENT: SmpEventDataType = 2;
pub const SMP_OOB_DATA_REQUEST_EVENT: SmpEventDataType = 3;
pub const SMP_NUMERIC_COMPARISON_EVENT: SmpEventDataType = 4;

pub type SmpDataType = u32;
pub const SMP_LOCAL_IR: SmpDataType = 0;
pub const SMP_LOCAL_ER: SmpDataType = 1;
pub const SMP_LOCAL_DHK: SmpDataType = 2;
pub const SMP_KEYS_DISTRIBUTED: SmpDataType = 0x1000;
pub const SMP_KEY_SIZE: SmpDataType = 0x1001;
pub const SMP_KEY_TYPE: SmpDataType = 0x1002;
pub const SMP_PEER_LTK: SmpDataType = 0x1003;
pub const SMP_PEER_IRK: SmpDataType = 0x1004;
pub const SMP_PEER_CSRK: SmpDataType = 0x1005;
pub const SMP_PEER_RAND: SmpDataType = 0x1006;
pub const SMP_PEER_EDIV: SmpDataType = 0x1007;
pub const SMP_PEER_SIGN_COUNTER: SmpDataType = 0x1008;
pub const SMP_LOCAL_LTK: SmpDataType = 0x1009;
pub const SMP_LOCAL_IRK: SmpDataType = 0x100a;
pub const SMP_LOCAL_CSRK: SmpDataType = 0x100b;
pub const SMP_LOCAL_SIGN_COUNTER: SmpDataType = 0x100c;
pub const SMP_LOCAL_DIV: SmpDataType = 0x100d;
pub const SMP_PEER_ADDRESS_LIST: SmpDataType = 0x100e;
pub const SMP_MAX: SmpDataType = 0x100f;

pub type ScanCallbackFunction = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut ScanCallbackInformation,
) -> crate::base::Status;
pub type SmpCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut crate::protocols::bluetooth_io::LeAddress,
    SmpEventDataType,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type SmpGetDataCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut crate::protocols::bluetooth_io::LeAddress,
    SmpDataType,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type SmpSetDataCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut crate::protocols::bluetooth_io::LeAddress,
    SmpDataType,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ConnectCompleteCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    crate::protocols::bluetooth_config::ConnectCompleteCallbackType,
    *mut crate::protocols::bluetooth_io::LeAddress,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;

pub type ProtocolInit = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolScan = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    u32,
    *mut ScanParameter,
    ScanCallbackFunction,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolConnect = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    crate::base::Boolean,
    *mut ConnectParameter,
    *mut crate::protocols::bluetooth_io::LeAddress,
) -> crate::base::Status;
pub type ProtocolDisconnect = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::bluetooth_io::LeAddress,
    u8,
) -> crate::base::Status;
pub type ProtocolGetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::protocols::bluetooth_config::DataType,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolSetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::protocols::bluetooth_config::DataType,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolGetRemoteData = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::protocols::bluetooth_config::DataType,
    *mut crate::protocols::bluetooth_io::LeAddress,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterSmpAuthCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<SmpCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolSendSmpAuthData = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::bluetooth_io::LeAddress,
    SmpEventDataType,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterSmpGetDataCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<SmpGetDataCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterSmpSetDataCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<SmpSetDataCallback>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterConnectCompleteCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<ConnectCompleteCallback>,
    *mut core::ffi::c_void,
)
    -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub init: ProtocolInit,
    pub scan: ProtocolScan,
    pub connect: ProtocolConnect,
    pub disconnect: ProtocolDisconnect,
    pub get_data: ProtocolGetData,
    pub set_data: ProtocolSetData,
    pub get_remote_data: ProtocolGetRemoteData,
    pub register_smp_auth_callback: ProtocolRegisterSmpAuthCallback,
    pub send_smp_auth_data: ProtocolSendSmpAuthData,
    pub register_smp_get_data_callback: ProtocolRegisterSmpGetDataCallback,
    pub register_smp_set_data_callback: ProtocolRegisterSmpSetDataCallback,
    pub register_link_connect_complete_callback: ProtocolRegisterConnectCompleteCallback,
}
