//! Domain Name System Protocol V4
//!
//! Resolves host names and IPv4 addresses and queries DNS resource records.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xae3d28cc,
    0xe05b,
    0x4fa1,
    0xa0,
    0x11,
    &[0x7e, 0xb5, 0x5a, 0x3f, 0x14, 0x01],
);
pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xb625b186,
    0xe063,
    0x44f7,
    0x89,
    0x05,
    &[0x6a, 0x74, 0xdc, 0x6f, 0x52, 0xb4],
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigData {
    pub dns_server_list_count: usize,
    pub dns_server_list: *mut crate::base::Ipv4Address,
    pub use_default_setting: crate::base::Boolean,
    pub enable_dns_cache: crate::base::Boolean,
    pub protocol: u8,
    pub station_ip: crate::base::Ipv4Address,
    pub subnet_mask: crate::base::Ipv4Address,
    pub local_port: u16,
    pub retry_count: u32,
    pub retry_interval: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CacheEntry {
    pub host_name: *mut crate::base::Char16,
    pub ip_address: *mut crate::base::Ipv4Address,
    pub timeout: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModeData {
    pub dns_config_data: ConfigData,
    pub dns_server_count: u32,
    pub dns_server_list: *mut crate::base::Ipv4Address,
    pub dns_cache_count: u32,
    pub dns_cache_list: *mut CacheEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostToAddrData {
    pub ip_count: u32,
    pub ip_list: *mut crate::base::Ipv4Address,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddrToHostData {
    pub host_name: *mut crate::base::Char16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceRecord {
    pub q_name: *mut crate::base::Char8,
    pub q_type: u16,
    pub q_class: u16,
    pub ttl: u32,
    pub data_length: u16,
    pub r_data: *mut crate::base::Char8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneralLookupData {
    pub rr_count: usize,
    pub rr_list: *mut ResourceRecord,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union CompletionTokenRspData {
    pub h2a_data: *mut HostToAddrData,
    pub a2h_data: *mut AddrToHostData,
    pub g_lookup_data: *mut GeneralLookupData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompletionToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub retry_count: u32,
    pub retry_interval: u32,
    pub rsp_data: CompletionTokenRspData,
}

pub type ProtocolGetModeData =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ModeData) -> crate::base::Status;
pub type ProtocolConfigure =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConfigData) -> crate::base::Status;
pub type ProtocolHostNameToIp = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Char16,
    *mut CompletionToken,
) -> crate::base::Status;
pub type ProtocolIpToHostName = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Ipv4Address,
    *mut CompletionToken,
) -> crate::base::Status;
pub type ProtocolGeneralLookup = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Char8,
    u16,
    u16,
    *mut CompletionToken,
) -> crate::base::Status;
pub type ProtocolUpdateDnsCache = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    crate::base::Boolean,
    CacheEntry,
) -> crate::base::Status;
pub type ProtocolPoll = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolCancel =
    unsafe extern "efiapi" fn(*mut Protocol, *mut CompletionToken) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub get_mode_data: ProtocolGetModeData,
    pub configure: ProtocolConfigure,
    pub host_name_to_ip: ProtocolHostNameToIp,
    pub ip_to_host_name: ProtocolIpToHostName,
    pub general_look_up: ProtocolGeneralLookup,
    pub update_dns_cache: ProtocolUpdateDnsCache,
    pub poll: ProtocolPoll,
    pub cancel: ProtocolCancel,
}
