//! Bluetooth Configuration Protocol
//!
//! Discovers remote devices, establishes connections, and manages pairing callbacks.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x62960cf3,
    0x40ff,
    0x4263,
    0xa7,
    0x7c,
    &[0xdf, 0xde, 0xbd, 0x19, 0x1b, 0x4b],
);

pub type RemoteDeviceStateType = u32;
pub const REMOTE_DEVICE_STATE_CONNECTED: RemoteDeviceStateType = 1;
pub const REMOTE_DEVICE_STATE_PAIRED: RemoteDeviceStateType = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScanCallbackInformation {
    pub bd_addr: crate::protocols::bluetooth_io::Address,
    pub remote_device_state: u8,
    pub class_of_device: crate::protocols::bluetooth_io::ClassOfDevice,
    pub remote_device_name:
        [u8; crate::protocols::bluetooth_io::HCI_COMMAND_LOCAL_READABLE_NAME_MAX_SIZE],
}

pub type DataType = u32;
pub const DATA_TYPE_DEVICE_NAME: DataType = 0;
pub const DATA_TYPE_CLASS_OF_DEVICE: DataType = 1;
pub const DATA_TYPE_REMOTE_DEVICE_STATE: DataType = 2;
pub const DATA_TYPE_SDP_INFO: DataType = 3;
pub const DATA_TYPE_BDADDR: DataType = 4;
pub const DATA_TYPE_DISCOVERABLE: DataType = 5;
pub const DATA_TYPE_CONTROLLER_STORED_PAIRED_DEVICE_LIST: DataType = 6;
pub const DATA_TYPE_AVAILABLE_DEVICE_LIST: DataType = 7;
pub const DATA_TYPE_RANDOM_ADDRESS: DataType = 8;
pub const DATA_TYPE_RSSI: DataType = 9;
pub const DATA_TYPE_ADVERTISEMENT_DATA: DataType = 10;
pub const DATA_TYPE_IO_CAPABILITY: DataType = 11;
pub const DATA_TYPE_OOB_DATA_FLAG: DataType = 12;
pub const DATA_TYPE_KEY_TYPE: DataType = 13;
pub const DATA_TYPE_ENC_KEY_SIZE: DataType = 14;
pub const DATA_TYPE_MAX: DataType = 15;

pub type PinCallbackType = u32;
pub const CALLBACK_TYPE_USER_PASSKEY_NOTIFICATION: PinCallbackType = 0;
pub const CALLBACK_TYPE_USER_CONFIRMATION_REQUEST: PinCallbackType = 1;
pub const CALLBACK_TYPE_OOB_DATA_REQUEST: PinCallbackType = 2;
pub const CALLBACK_TYPE_PIN_CODE_REQUEST: PinCallbackType = 3;
pub const CALLBACK_TYPE_MAX: PinCallbackType = 4;

pub type ConnectCompleteCallbackType = u32;
pub const CONN_CALLBACK_TYPE_DISCONNECTED: ConnectCompleteCallbackType = 0;
pub const CONN_CALLBACK_TYPE_CONNECTED: ConnectCompleteCallbackType = 1;
pub const CONN_CALLBACK_TYPE_AUTHENTICATED: ConnectCompleteCallbackType = 2;
pub const CONN_CALLBACK_TYPE_ENCRYPTED: ConnectCompleteCallbackType = 3;

pub type ScanCallbackFunction = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut ScanCallbackInformation,
) -> crate::base::Status;
pub type RegisterPinCallbackFunction = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    PinCallbackType,
    *mut core::ffi::c_void,
    usize,
    *mut *mut core::ffi::c_void,
    *mut usize,
) -> crate::base::Status;
pub type RegisterGetLinkKeyCallbackFunction = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut crate::protocols::bluetooth_io::Address,
    *mut u8,
) -> crate::base::Status;
pub type RegisterSetLinkKeyCallbackFunction = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut crate::protocols::bluetooth_io::Address,
    *mut u8,
) -> crate::base::Status;
pub type RegisterConnectCompleteCallbackFunction = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    ConnectCompleteCallbackType,
    *mut crate::protocols::bluetooth_io::Address,
    *mut core::ffi::c_void,
    usize,
)
    -> crate::base::Status;

pub type ProtocolInit = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolScan = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    u8,
    ScanCallbackFunction,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolConnect = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::bluetooth_io::Address,
) -> crate::base::Status;
pub type ProtocolDisconnect = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::protocols::bluetooth_io::Address,
    u8,
) -> crate::base::Status;
pub type ProtocolGetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolSetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolGetRemoteData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut crate::protocols::bluetooth_io::Address,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterPinCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<RegisterPinCallbackFunction>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterGetLinkKeyCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<RegisterGetLinkKeyCallbackFunction>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterSetLinkKeyCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<RegisterSetLinkKeyCallbackFunction>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterConnectCompleteCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    Option<RegisterConnectCompleteCallbackFunction>,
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
    pub register_pin_callback: ProtocolRegisterPinCallback,
    pub register_get_link_key_callback: ProtocolRegisterGetLinkKeyCallback,
    pub register_set_link_key_callback: ProtocolRegisterSetLinkKeyCallback,
    pub register_link_connect_complete_callback: ProtocolRegisterConnectCompleteCallback,
}
