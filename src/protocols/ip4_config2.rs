//! IPv4 Configuration II Protocol
//!
//! Provides configuration and change notifications for the IPv4 network stack.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x5b446ed1,
    0xe30b,
    0x4faa,
    0x87,
    0x1a,
    &[0x36, 0x54, 0xec, 0xa3, 0x60, 0x80],
);

pub type DataType = u32;

pub const DATA_TYPE_INTERFACE_INFO: DataType = 0;
pub const DATA_TYPE_POLICY: DataType = 1;
pub const DATA_TYPE_MANUAL_ADDRESS: DataType = 2;
pub const DATA_TYPE_GATEWAY: DataType = 3;
pub const DATA_TYPE_DNS_SERVER: DataType = 4;
pub const DATA_TYPE_MAXIMUM: DataType = 5;

pub const INTERFACE_INFO_NAME_SIZE: usize = 32;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct InterfaceInfo {
    pub name: [crate::base::Char16; INTERFACE_INFO_NAME_SIZE],
    pub if_type: u8,
    pub hw_address_size: u32,
    pub hw_address: crate::base::MacAddress,
    pub station_address: crate::base::Ipv4Address,
    pub subnet_mask: crate::base::Ipv4Address,
    pub route_table_size: u32,
    pub route_table: *mut crate::protocols::ip4::RouteTable,
}

pub type Policy = u32;

pub const POLICY_STATIC: Policy = 0;
pub const POLICY_DHCP: Policy = 1;
pub const POLICY_MAX: Policy = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ManualAddress {
    pub address: crate::base::Ipv4Address,
    pub subnet_mask: crate::base::Ipv4Address,
}

pub type ProtocolSetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;

pub type ProtocolGetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;

pub type ProtocolRegisterNotify = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    crate::base::Event,
) -> crate::base::Status;

pub type ProtocolUnregisterNotify = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    crate::base::Event,
) -> crate::base::Status;

#[repr(C)]
pub struct Protocol {
    pub set_data: ProtocolSetData,
    pub get_data: ProtocolGetData,
    pub register_data_notify: ProtocolRegisterNotify,
    pub unregister_data_notify: ProtocolUnregisterNotify,
}
