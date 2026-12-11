//! Supplicant Protocol
//!
//! Manages authentication, session keys, and packet encryption or decryption.

pub use crate::protocols::eap_management::SupplicantPaeState;
pub use crate::protocols::wireless_mac_connection::{
    AkmSuiteSelector, CipherSuiteSelector, MacAddress, Ssid, SuiteSelector,
};

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x54fcc43e,
    0xaa89,
    0x4333,
    0x9a,
    0x85,
    &[0xcd, 0xea, 0x24, 0x05, 0x1e, 0x9e],
);
pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x45bcd98e,
    0x59ad,
    0x4174,
    0x95,
    0x46,
    &[0x34, 0x4a, 0x07, 0x48, 0x58, 0x98],
);

pub type CryptMode = u32;
pub const ENCRYPT: CryptMode = 0;
pub const DECRYPT: CryptMode = 1;

pub type DataType = u32;
pub const DATA_80211_AKM_SUITE: DataType = 0;
pub const DATA_80211_GROUP_DATA_CIPHER_SUITE: DataType = 1;
pub const DATA_80211_PAIRWISE_CIPHER_SUITE: DataType = 2;
pub const DATA_80211_PSK_PASSWORD: DataType = 3;
pub const DATA_80211_TARGET_SSID_NAME: DataType = 4;
pub const DATA_80211_STATION_MAC: DataType = 5;
pub const DATA_80211_TARGET_SSID_MAC: DataType = 6;
pub const DATA_80211_PTK: DataType = 7;
pub const DATA_80211_GTK: DataType = 8;
pub const DATA_STATE: DataType = 9;
pub const DATA_80211_LINK_STATE: DataType = 10;
pub const DATA_KEY_REFRESH: DataType = 11;
pub const DATA_80211_SUPPORTED_AKM_SUITES: DataType = 12;
pub const DATA_80211_SUPPORTED_SOFTWARE_CIPHER_SUITES: DataType = 13;
pub const DATA_80211_SUPPORTED_HARDWARE_CIPHER_SUITES: DataType = 14;
pub const DATA_80211_IGTK: DataType = 15;
pub const DATA_80211_PMK: DataType = 16;
pub const DATA_TYPE_MAXIMUM: DataType = 17;

pub type LinkState = u32;
pub const IEEE80211_UNAUTHENTICATED_UNASSOCIATED: LinkState = 0;
pub const IEEE80211_AUTHENTICATED_UNASSOCIATED: LinkState = 1;
pub const IEEE80211_PENDING_RSN_AUTHENTICATION: LinkState = 2;
pub const IEEE80211_AUTHENTICATED_ASSOCIATED: LinkState = 3;

pub type KeyType = u32;
pub const GROUP: KeyType = 0;
pub const PAIRWISE: KeyType = 1;
pub const PEER_KEY: KeyType = 2;
pub const IGTK: KeyType = 3;

pub type KeyDirection = u32;
pub const RECEIVE: KeyDirection = 0;
pub const TRANSMIT: KeyDirection = 1;
pub const BOTH: KeyDirection = 2;

pub const MAX_KEY_LEN: usize = 64;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KeyRefresh {
    pub gtk_refresh: crate::base::Boolean,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub key: [u8; MAX_KEY_LEN],
    pub key_len: u8,
    pub key_id: u8,
    pub key_type: KeyType,
    pub addr: MacAddress,
    pub rsc: [u8; 8],
    pub rsc_len: u8,
    pub is_authenticator: crate::base::Boolean,
    pub cipher_suite: SuiteSelector,
    pub direction: KeyDirection,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GtkList<const N: usize = 0> {
    pub gtk_count: u8,
    pub gtk_list: [Key; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut core::ffi::c_void,
}

pub type ProtocolBuildResponsePacket = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut u8,
    usize,
    *mut u8,
    *mut usize,
) -> crate::base::Status;
pub type ProtocolProcessPacket = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut *mut FragmentData,
    *mut u32,
    CryptMode,
) -> crate::base::Status;
pub type ProtocolSetData = unsafe extern "efiapi" fn(
    *mut Protocol,
    DataType,
    *mut core::ffi::c_void,
    usize,
) -> crate::base::Status;
pub type ProtocolGetData =
    unsafe extern "efiapi" fn(*mut Protocol, DataType, *mut u8, *mut usize) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub build_response_packet: ProtocolBuildResponsePacket,
    pub process_packet: ProtocolProcessPacket,
    pub set_data: ProtocolSetData,
    pub get_data: ProtocolGetData,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};
    use core::ptr::addr_of;

    #[test]
    fn key_and_gtk_tail_keep_c_padding() {
        let key = MaybeUninit::<Key>::uninit();
        let list = MaybeUninit::<GtkList<2>>::uninit();
        unsafe {
            assert_eq!(
                addr_of!((*key.as_ptr()).key_type) as usize - key.as_ptr() as usize,
                68,
            );
            assert_eq!(
                addr_of!((*key.as_ptr()).cipher_suite) as usize - key.as_ptr() as usize,
                88,
            );
            assert_eq!(
                addr_of!((*key.as_ptr()).direction) as usize - key.as_ptr() as usize,
                92,
            );
            assert_eq!(
                addr_of!((*list.as_ptr()).gtk_list) as usize - list.as_ptr() as usize,
                4,
            );
        }
        assert_eq!(align_of::<Key>(), 4);
        assert_eq!(size_of::<Key>(), 96);
        assert_eq!(size_of::<GtkList>(), 4);
        assert_eq!(size_of::<GtkList<2>>(), 196);
    }
}
