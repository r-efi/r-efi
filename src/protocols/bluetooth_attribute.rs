//! Bluetooth Attribute Protocol
//!
//! Exchanges ATT requests and notifications and exposes packed GATT service records.

pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x5639867a,
    0x8c8e,
    0x408d,
    0xac,
    0x2f,
    &[0x4b, 0x61, 0xbd, 0xc0, 0xbb, 0xbb],
);
pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x898890e9,
    0x84b2,
    0x4f3a,
    0x8c,
    0x58,
    &[0xd8, 0x57, 0x78, 0x13, 0xe0, 0xac],
);
pub const UUID_16BIT_TYPE_LEN: u8 = 2;
pub const UUID_32BIT_TYPE_LEN: u8 = 4;
pub const UUID_128BIT_TYPE_LEN: u8 = 16;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub union UuidData {
    pub uuid16: u16,
    pub uuid32: u32,
    pub uuid128: [u8; 16],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Uuid {
    pub length: u8,
    pub data: UuidData,
}

/// The two 16-bit permission words occupy the low and high halves of Data32.
#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Permission {
    pub read: u16,
    pub write: u16,
}

pub const PERMISSION_READABLE: u16 = 1 << 0;
pub const PERMISSION_READ_ENCRYPTION: u16 = 1 << 1;
pub const PERMISSION_READ_AUTHENTICATION: u16 = 1 << 2;
pub const PERMISSION_READ_AUTHORIZATION: u16 = 1 << 3;
pub const PERMISSION_READ_KEY_SIZE_MASK: u16 = 0x01f0;
pub const PERMISSION_READ_KEY_SIZE_SHIFT: u32 = 4;
pub const PERMISSION_WRITEABLE: u16 = 1 << 0;
pub const PERMISSION_WRITE_ENCRYPTION: u16 = 1 << 1;
pub const PERMISSION_WRITE_AUTHENTICATION: u16 = 1 << 2;
pub const PERMISSION_WRITE_AUTHORIZATION: u16 = 1 << 3;
pub const PERMISSION_WRITE_KEY_SIZE_MASK: u16 = 0x01f0;
pub const PERMISSION_WRITE_KEY_SIZE_SHIFT: u32 = 4;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub union AttributePermission {
    pub permission: Permission,
    pub data32: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct AttributeHeader {
    pub r#type: Uuid,
    pub length: u16,
    pub attribute_handle: u16,
    pub attribute_permission: AttributePermission,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct GattPrimaryServiceInfo {
    pub header: AttributeHeader,
    pub end_group_handle: u16,
    pub service_uuid: Uuid,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct GattIncludeServiceInfo {
    pub header: AttributeHeader,
    pub start_group_handle: u16,
    pub end_group_handle: u16,
    pub service_uuid: Uuid,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct GattCharacteristicInfo {
    pub header: AttributeHeader,
    pub characteristic_properties: u8,
    pub characteristic_value_handle: u16,
    pub characteristic_uuid: Uuid,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct GattCharacteristicDescriptorInfo {
    pub header: AttributeHeader,
    pub characteristic_descriptor_uuid: Uuid,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackParameterNotification {
    pub attribute_handle: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackParameterIndication {
    pub attribute_handle: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union CallbackParameterData {
    pub notification: CallbackParameterNotification,
    pub indication: CallbackParameterIndication,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallbackParameter {
    pub version: u32,
    pub attribute_op_code: u8,
    pub parameter: CallbackParameterData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LeDeviceInfo {
    pub version: u32,
    pub bd_addr: crate::protocols::bluetooth_io::LeAddress,
    pub direct_address: crate::protocols::bluetooth_io::LeAddress,
    pub rssi: u8,
    pub advertisement_data_size: usize,
    pub advertisement_data: *mut core::ffi::c_void,
}

pub type CallbackFunction = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolSendRequest = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    usize,
    Option<CallbackFunction>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRegisterForServerNotification = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut CallbackParameter,
    Option<CallbackFunction>,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolGetServiceInfo = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolGetDeviceInfo = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut usize,
    *mut *mut core::ffi::c_void,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub send_request: ProtocolSendRequest,
    pub register_for_server_notification: ProtocolRegisterForServerNotification,
    pub get_service_info: ProtocolGetServiceInfo,
    pub get_device_info: ProtocolGetDeviceInfo,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn packed_gatt_layouts() {
        assert_eq!(size_of::<Uuid>(), 17);
        assert_eq!(align_of::<Uuid>(), 1);
        assert_eq!(size_of::<AttributePermission>(), 4);
        assert_eq!(size_of::<AttributeHeader>(), 25);
        assert_eq!(size_of::<GattPrimaryServiceInfo>(), 44);
        assert_eq!(size_of::<GattIncludeServiceInfo>(), 46);
        assert_eq!(size_of::<GattCharacteristicInfo>(), 45);
        assert_eq!(size_of::<GattCharacteristicDescriptorInfo>(), 42);
        assert_eq!(align_of::<GattCharacteristicInfo>(), 1);
        assert_eq!(size_of::<CallbackParameter>(), 8);
        let record = core::mem::MaybeUninit::<GattCharacteristicInfo>::uninit();
        let base = record.as_ptr();
        let offset = unsafe {
            core::ptr::addr_of!((*base).characteristic_value_handle) as usize - base as usize
        };
        assert_eq!(offset, 26);
        let permissions = AttributePermission {
            permission: Permission {
                read: PERMISSION_READABLE | (16 << PERMISSION_READ_KEY_SIZE_SHIFT),
                write: PERMISSION_WRITE_ENCRYPTION,
            },
        };
        let data32 = unsafe { permissions.data32 };
        assert_eq!(data32, 0x0002_0101);
    }
}
