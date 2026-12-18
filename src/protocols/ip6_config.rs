//! IPv6 Configuration Protocol
//!
//! Manages interface information and IPv6 address configuration.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x937fe521,
    0x95ae,
    0x4d1a,
    0x89,
    0x29,
    &[0x48, 0xbc, 0xd9, 0x0a, 0xd3, 0x1a],
);

pub type DataType = u32;
pub const DATA_TYPE_INTERFACE_INFO: DataType = 0;
pub const DATA_TYPE_ALT_INTERFACE_ID: DataType = 1;
pub const DATA_TYPE_POLICY: DataType = 2;
pub const DATA_TYPE_DUP_ADDR_DETECT_TRANSMITS: DataType = 3;
pub const DATA_TYPE_MANUAL_ADDRESS: DataType = 4;
pub const DATA_TYPE_GATEWAY: DataType = 5;
pub const DATA_TYPE_DNS_SERVER: DataType = 6;
pub const DATA_TYPE_MAXIMUM: DataType = 7;

pub type Policy = u32;
pub const POLICY_MANUAL: Policy = 0;
pub const POLICY_AUTOMATIC: Policy = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterfaceInfo {
    pub name: [crate::base::Char16; 32],
    pub if_type: u8,
    pub hw_address_size: u32,
    pub hw_address: crate::base::MacAddress,
    pub address_info_count: u32,
    pub address_info: *mut crate::protocols::ip6::AddressInfo,
    pub route_count: u32,
    pub route_table: *mut crate::protocols::ip6::RouteTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterfaceId {
    pub id: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DupAddrDetectTransmits {
    pub dup_addr_detect_transmits: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualAddress {
    pub address: crate::base::Ipv6Address,
    pub is_anycast: crate::base::Boolean,
    pub prefix_length: u8,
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
pub type ProtocolRegisterNotify =
    unsafe extern "efiapi" fn(*mut Protocol, DataType, crate::base::Event) -> crate::base::Status;
pub type ProtocolUnregisterNotify =
    unsafe extern "efiapi" fn(*mut Protocol, DataType, crate::base::Event) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub set_data: ProtocolSetData,
    pub get_data: ProtocolGetData,
    pub register_data_notify: ProtocolRegisterNotify,
    pub unregister_data_notify: ProtocolUnregisterNotify,
}
