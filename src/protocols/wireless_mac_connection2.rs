//! Wireless MAC Connection II Protocol
//!
//! Discovers wireless networks and asynchronously connects or disconnects.

pub use crate::protocols::wireless_mac_connection::{
    AkmSuiteSelector, BssType, CipherSuiteSelector, MacAddress, Network, NetworkDescription, Ssid,
    SuiteSelector, IEEE_ANY_BSS, IEEE_INDEPENDENT_BSS, IEEE_INFRASTRUCTURE_BSS, IEEE_MESH_BSS,
    MAX_SSID_LEN,
};

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x1b0fb9bf,
    0x699d,
    0x4fdd,
    0xa7,
    0xc3,
    &[0x25, 0x46, 0x68, 0x1b, 0xf6, 0x3b],
);

pub type ConnectNetworkResultCode = u32;
pub const CONNECT_SUCCESS: ConnectNetworkResultCode = 0;
pub const CONNECT_REFUSED: ConnectNetworkResultCode = 1;
pub const CONNECT_FAILED: ConnectNetworkResultCode = 2;
pub const CONNECT_FAILURE_TIMEOUT: ConnectNetworkResultCode = 3;
pub const CONNECT_FAILED_REASON_UNSPECIFIED: ConnectNetworkResultCode = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GetNetworksData<const N: usize = 0> {
    pub num_of_ssid: u32,
    pub ssid_list: [Ssid; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GetNetworksResult<const N: usize = 0> {
    pub num_of_network_desc: u8,
    pub network_desc: [NetworkDescription; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GetNetworksToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub data: *mut GetNetworksData,
    pub result: *mut GetNetworksResult,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ConnectNetworkData {
    pub network: *mut Network,
    pub failure_timeout: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ConnectNetworkToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub data: *mut ConnectNetworkData,
    pub result_code: ConnectNetworkResultCode,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DisconnectNetworkToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
}

pub type ProtocolGetNetworks =
    unsafe extern "efiapi" fn(*mut Protocol, *mut GetNetworksToken) -> crate::base::Status;
pub type ProtocolConnectNetwork =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConnectNetworkToken) -> crate::base::Status;
pub type ProtocolDisconnectNetwork =
    unsafe extern "efiapi" fn(*mut Protocol, *mut DisconnectNetworkToken) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub get_networks: ProtocolGetNetworks,
    pub connect_network: ProtocolConnectNetwork,
    pub disconnect_network: ProtocolDisconnectNetwork,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};
    use core::ptr::addr_of;

    #[test]
    fn network_array_tails_preserve_element_alignment() {
        let data = MaybeUninit::<GetNetworksData<2>>::uninit();
        let result = MaybeUninit::<GetNetworksResult<2>>::uninit();
        let network = MaybeUninit::<Network>::uninit();
        let alignment = align_of::<NetworkDescription>();
        unsafe {
            assert_eq!(
                addr_of!((*data.as_ptr()).ssid_list) as usize - data.as_ptr() as usize,
                4,
            );
            assert_eq!(
                addr_of!((*result.as_ptr()).network_desc) as usize - result.as_ptr() as usize,
                alignment,
            );
            assert_eq!(
                addr_of!((*network.as_ptr()).akm_suite) as usize - network.as_ptr() as usize,
                40,
            );
        }
        assert_eq!(size_of::<GetNetworksData<2>>(), 72);
        assert_eq!(size_of::<GetNetworksResult>(), alignment);
        assert_eq!(
            size_of::<GetNetworksResult<2>>(),
            alignment + 2 * size_of::<NetworkDescription>(),
        );
    }
}
