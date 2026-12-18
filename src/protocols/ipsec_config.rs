//! IPsec Configuration Protocol
//!
//! Describes security policies, associations, and peer authentication data.
//!
//! SPD names and association identifiers are inline arrays, matching EDK II.
//! UEFI 2.11 defines pointer for these arrays.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xce5e5929,
    0xc7a3,
    0x4602,
    0xad,
    0x9e,
    &[0xc9, 0xda, 0xf9, 0x4e, 0xbf, 0xcf],
);

pub type DataType = u32;
pub const DATA_TYPE_SPD: DataType = 0;
pub const DATA_TYPE_SAD: DataType = 1;
pub const DATA_TYPE_PAD: DataType = 2;
pub const DATA_TYPE_MAXIMUM: DataType = 3;

pub type TrafficDir = u32;
pub const IN_BOUND: TrafficDir = 0;
pub const OUT_BOUND: TrafficDir = 1;

pub type Action = u32;
pub const ACTION_DISCARD: Action = 0;
pub const ACTION_BYPASS: Action = 1;
pub const ACTION_PROTECT: Action = 2;

pub type Mode = u32;
pub const TRANSPORT: Mode = 0;
pub const TUNNEL: Mode = 1;

pub type TunnelDfOption = u32;
pub const TUNNEL_CLEAR_DF: TunnelDfOption = 0;
pub const TUNNEL_SET_DF: TunnelDfOption = 1;
pub const TUNNEL_COPY_DF: TunnelDfOption = 2;

pub type ProtocolType = u32;
pub const AH: ProtocolType = 0;
pub const ESP: ProtocolType = 1;

pub type AuthProtocolType = u32;
pub const AUTH_PROTOCOL_IKE_V1: AuthProtocolType = 0;
pub const AUTH_PROTOCOL_IKE_V2: AuthProtocolType = 1;
pub const AUTH_PROTOCOL_MAXIMUM: AuthProtocolType = 2;

pub type AuthMethod = u32;
pub const AUTH_METHOD_PRE_SHARED_SECRET: AuthMethod = 0;
pub const AUTH_METHOD_CERTIFICATES: AuthMethod = 1;
pub const AUTH_METHOD_MAXIMUM: AuthMethod = 2;

pub const MAX_PEERID_LEN: usize = 128;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IpAddressInfo {
    pub address: crate::base::IpAddress,
    pub prefix_length: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpdSelector {
    pub local_address_count: u32,
    pub local_address: *mut IpAddressInfo,
    pub remote_address_count: u32,
    pub remote_address: *mut IpAddressInfo,
    pub next_layer_protocol: u16,
    pub local_port: u16,
    pub local_port_range: u16,
    pub remote_port: u16,
    pub remote_port_range: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaLifetime {
    pub byte_count: u64,
    pub soft_lifetime: u64,
    pub hard_lifetime: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TunnelOption {
    pub local_tunnel_address: crate::base::IpAddress,
    pub remote_tunnel_address: crate::base::IpAddress,
    pub df: TunnelDfOption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessPolicy {
    pub ext_seq_num: crate::base::Boolean,
    pub seq_overflow: crate::base::Boolean,
    pub frag_check: crate::base::Boolean,
    pub sa_lifetime: SaLifetime,
    pub mode: Mode,
    pub tunnel_option: *mut TunnelOption,
    pub proto: ProtocolType,
    pub auth_algo_id: u8,
    pub enc_algo_id: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaId {
    pub spi: u32,
    pub proto: ProtocolType,
    pub dest_address: crate::base::IpAddress,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpdData<const N: usize = 0> {
    pub name: [u8; MAX_PEERID_LEN],
    pub package_flag: u32,
    pub traffic_direction: TrafficDir,
    pub action: Action,
    pub processing_policy: *mut ProcessPolicy,
    pub sa_id_count: usize,
    pub sa_id: [SaId; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AhAlgoInfo {
    pub auth_algo_id: u8,
    pub auth_key_length: usize,
    pub auth_key: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EspAlgoInfo {
    pub enc_algo_id: u8,
    pub enc_key_length: usize,
    pub enc_key: *mut core::ffi::c_void,
    pub auth_algo_id: u8,
    pub auth_key_length: usize,
    pub auth_key: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union AlgoInfo {
    pub ah_algo_info: AhAlgoInfo,
    pub esp_algo_info: EspAlgoInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaData {
    pub mode: Mode,
    pub sn_count: u64,
    pub anti_replay_windows: u8,
    pub algo_info: AlgoInfo,
    pub sa_lifetime: SaLifetime,
    pub path_mtu: u32,
    pub spd_selector: *mut SpdSelector,
    pub manual_set: crate::base::Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SaData2 {
    pub mode: Mode,
    pub sn_count: u64,
    pub anti_replay_windows: u8,
    pub algo_info: AlgoInfo,
    pub sa_lifetime: SaLifetime,
    pub path_mtu: u32,
    pub spd_selector: *mut SpdSelector,
    pub manual_set: crate::base::Boolean,
    pub tunnel_source_address: crate::base::IpAddress,
    pub tunnel_destination_address: crate::base::IpAddress,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PadId {
    pub peer_id_valid: crate::base::Boolean,
    pub id: PadIdId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union PadIdId {
    pub ip_address: IpAddressInfo,
    pub peer_id: [u8; MAX_PEERID_LEN],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union ConfigSelector {
    pub spd_selector: SpdSelector,
    pub sa_id: SaId,
    pub pad_id: PadId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PadData {
    pub auth_protocol: AuthProtocolType,
    pub auth_method: AuthMethod,
    pub ike_id_flag: crate::base::Boolean,
    pub auth_data_size: usize,
    pub auth_data: *mut core::ffi::c_void,
    pub revocation_data_size: usize,
    pub revocation_data: *mut core::ffi::c_void,
}

pub type ProtocolSetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut ConfigSelector,
    *mut core::ffi::c_void,
    *mut ConfigSelector,
) -> crate::base::Status;
pub type ProtocolGetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut ConfigSelector,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolGetNextSelector = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut usize,
    *mut ConfigSelector,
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
    pub get_next_selector: ProtocolGetNextSelector,
    pub register_data_notify: ProtocolRegisterNotify,
    pub unregister_data_notify: ProtocolUnregisterNotify,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};

    #[test]
    fn selectors_and_inline_association_tail() {
        assert_eq!(size_of::<IpAddressInfo>(), 20);
        assert_eq!(align_of::<IpAddressInfo>(), 4);
        assert_eq!(size_of::<PadId>(), 132);
        let data = MaybeUninit::<SpdData<2>>::uninit();
        let ptr = data.as_ptr();
        let offset = unsafe { core::ptr::addr_of!((*ptr).sa_id) as usize - ptr as usize };
        assert_eq!(offset, if size_of::<usize>() == 8 { 160 } else { 148 });
        assert_eq!(size_of::<SpdData<2>>() - size_of::<SpdData>(), 48);
    }

    #[test]
    fn authentication_algorithm_key_layout_matches_edkii() {
        let data = MaybeUninit::<AhAlgoInfo>::uninit();
        let ptr = data.as_ptr();
        let word = size_of::<usize>();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*ptr).auth_key_length) as usize - ptr as usize,
                word
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).auth_key) as usize - ptr as usize,
                2 * word
            );
        }
        assert_eq!(size_of::<AhAlgoInfo>(), 3 * word);
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn association_tunnel_addresses_follow_boolean_padding() {
        let data = MaybeUninit::<SaData2>::uninit();
        let ptr = data.as_ptr();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*ptr).algo_info) as usize - ptr as usize,
                24
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).tunnel_source_address) as usize - ptr as usize,
                116
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).tunnel_destination_address) as usize - ptr as usize,
                132
            );
        }
        assert_eq!(size_of::<SaData2>(), 152);
    }
}
