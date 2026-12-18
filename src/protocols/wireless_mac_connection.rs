//! Wireless MAC Connection Protocol
//!
//! Scans, authenticates, and associates with IEEE 802.11 access points.
//! Shared wireless types are also used by the Connection II and Supplicant protocols.
//!
//! ABI discrepancies follow EDK II's `MdePkg/Include/Protocol/WiFi.h` at
//! commit `2ca674cacbaf45e651c6b5f6c0f18070261fec0f` since that is most
//! likely to be used in practice.
//!
//! * `BssDescription.bss_id` is inline, unlike the pointer in UEFI 2.11.
//! * `AssociateDataToken.data` and `.result` are pointers unlike the inline
//!   fields in UEFI 2.11
//! * `AssociateData.ext_cap_element` is a pointer, unlike the inline field
//!   in UEFI 2.11, whose prose permits NULL.
//! * `AuthenticateDataToken.result` is a pointer, unlike the inline field
//!   in UEFI 2.11 section 27.3.5.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x0da55bc9,
    0x45f8,
    0x4bb4,
    0x87,
    0x19,
    &[0x52, 0x24, 0xf1, 0x8a, 0x4d, 0x45],
);

pub type BssType = u32;
pub const IEEE_INFRASTRUCTURE_BSS: BssType = 0;
pub const IEEE_INDEPENDENT_BSS: BssType = 1;
pub const IEEE_MESH_BSS: BssType = 2;
pub const IEEE_ANY_BSS: BssType = 3;

pub type AccNetType = u32;
pub const IEEE_PRIVATE: AccNetType = 0;
pub const IEEE_PRIVATE_WITH_GUEST: AccNetType = 1;
pub const IEEE_CHARGEABLE_PUBLIC: AccNetType = 2;
pub const IEEE_FREE_PUBLIC: AccNetType = 3;
pub const IEEE_PERSONAL: AccNetType = 4;
pub const IEEE_EMERGENCY_SERV_ONLY: AccNetType = 5;
pub const IEEE_TEST_OR_EXP: AccNetType = 14;
pub const IEEE_WILDCARD: AccNetType = 15;

pub type AssociateResultCode = u32;
pub const ASSOCIATE_SUCCESS: AssociateResultCode = 0;
pub const ASSOCIATE_REFUSED_REASON_UNSPECIFIED: AssociateResultCode = 1;
pub const ASSOCIATE_REFUSED_CAPS_MISMATCH: AssociateResultCode = 2;
pub const ASSOCIATE_REFUSED_EXT_REASON: AssociateResultCode = 3;
pub const ASSOCIATE_REFUSED_AP_OUT_OF_MEMORY: AssociateResultCode = 4;
pub const ASSOCIATE_REFUSED_BASIC_RATES_MISMATCH: AssociateResultCode = 5;
pub const ASSOCIATE_REJECTED_EMERGENCY_SERVICES_NOT_SUPPORTED: AssociateResultCode = 6;
pub const ASSOCIATE_REFUSED_TEMPORARILY: AssociateResultCode = 7;

pub type ScanResultCode = u32;
pub const SCAN_SUCCESS: ScanResultCode = 0;
pub const SCAN_NOT_SUPPORTED: ScanResultCode = 1;

pub type ReasonCode = u32;
pub const IEEE80211_UNSPECIFIED_REASON: ReasonCode = 1;
pub const IEEE80211_PREVIOUS_AUTHENTICATE_INVALID: ReasonCode = 2;
pub const IEEE80211_DEAUTHENTICATED_SINCE_LEAVING: ReasonCode = 3;
pub const IEEE80211_DISASSOCIATED_DUE_TO_INACTIVE: ReasonCode = 4;
pub const IEEE80211_DISASSOCIATED_SINCE_AP_UNABLE: ReasonCode = 5;
pub const IEEE80211_CLASS2_FRAME_NONAUTHENTICATED: ReasonCode = 6;
pub const IEEE80211_CLASS3_FRAME_NONASSOCIATED: ReasonCode = 7;
pub const IEEE80211_DISASSOCIATED_SINCE_LEAVING: ReasonCode = 8;

pub type DisassociateResultCode = u32;
pub const DISASSOCIATE_SUCCESS: DisassociateResultCode = 0;
pub const DISASSOCIATE_INVALID_PARAMETERS: DisassociateResultCode = 1;

pub type AuthenticationType = u32;
pub const OPEN_SYSTEM: AuthenticationType = 0;
pub const SHARED_KEY: AuthenticationType = 1;
pub const FAST_BSS_TRANSITION: AuthenticationType = 2;
pub const SAE: AuthenticationType = 3;

pub type AuthenticateResultCode = u32;
pub const AUTHENTICATE_SUCCESS: AuthenticateResultCode = 0;
pub const AUTHENTICATE_REFUSED: AuthenticateResultCode = 1;
pub const AUTHENTICATE_ANTIC_LOGGING_TOKEN_REQUIRED: AuthenticateResultCode = 2;
pub const AUTHENTICATE_FINITE_CYCLIC_GROUP_NOT_SUPPORTED: AuthenticateResultCode = 3;
pub const AUTHENTICATION_REJECTED: AuthenticateResultCode = 4;
pub const AUTHENTICATE_INVALID_PARAMETER: AuthenticateResultCode = 5;

pub const MAX_SSID_LEN: usize = 32;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MacAddress {
    pub addr: [u8; 6],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Ssid {
    pub ssid_len: u8,
    pub ssid: [u8; MAX_SSID_LEN],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SuiteSelector {
    pub oui: [u8; 3],
    pub suite_type: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AkmSuiteSelector<const N: usize = 0> {
    pub akm_suite_count: u16,
    pub akm_suite_list: [SuiteSelector; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CipherSuiteSelector<const N: usize = 0> {
    pub cipher_suite_count: u16,
    pub cipher_suite_list: [SuiteSelector; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Network {
    pub bss_type: BssType,
    pub ssid: Ssid,
    pub akm_suite: *mut AkmSuiteSelector,
    pub cipher_suite: *mut CipherSuiteSelector,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct NetworkDescription {
    pub network: Network,
    pub network_quality: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementHeader {
    pub element_id: u8,
    pub length: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementReq<const N: usize = 0> {
    pub hdr: ElementHeader,
    pub request_ids: [u8; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementSsid {
    pub hdr: ElementHeader,
    pub ssid: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ScanData {
    pub bss_type: BssType,
    pub bss_id: MacAddress,
    pub ssid_len: u8,
    pub ssid: *mut u8,
    pub passive_mode: crate::base::Boolean,
    pub probe_delay: u32,
    pub channel_list: *mut u32,
    pub min_channel_time: u32,
    pub max_channel_time: u32,
    pub request_information: *mut ElementReq,
    pub ssid_list: *mut ElementSsid,
    pub access_network_type: AccNetType,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CountryTripletSubband {
    pub first_channel_num: u8,
    pub num_of_channels: u8,
    pub max_tx_power_level: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct CountryTripletOperate {
    pub operating_ext_id: u8,
    pub operating_class: u8,
    pub coverage_class: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union CountryTriplet {
    pub subband: CountryTripletSubband,
    pub operating: CountryTripletOperate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementCountry<const N: usize = 0> {
    pub hdr: ElementHeader,
    pub country_str: [u8; 3],
    pub country_triplet: [CountryTriplet; N],
}

/// The fixed RSN prefix. Subsequent count-dependent fields have no fixed offsets.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementDataRsn {
    pub version: u16,
    pub group_data_cipher_suite: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementRsn {
    pub hdr: ElementHeader,
    pub data: *mut ElementDataRsn,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementExtCap<const N: usize = 0> {
    pub hdr: ElementHeader,
    pub capabilities: [u8; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BssDescription {
    pub bss_id: MacAddress,
    pub ssid: *mut u8,
    pub ssid_len: u8,
    pub bss_type: BssType,
    pub beacon_period: u16,
    pub timestamp: u64,
    pub capability_info: u16,
    pub bss_basic_rate_set: *mut u8,
    pub operational_rate_set: *mut u8,
    pub country: *mut ElementCountry,
    pub rsn: ElementRsn,
    pub rssi: u8,
    pub rcpi_measurement: u8,
    pub rsni_measurement: u8,
    pub requested_elements: *mut u8,
    pub bss_membership_selector_set: *mut u8,
    pub ext_cap_element: *mut ElementExtCap,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SubelementInfo<const N: usize = 0> {
    pub sub_element_id: u8,
    pub length: u8,
    pub data: [u8; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MultipleBssid<const N: usize = 0, const M: usize = 0> {
    pub hdr: ElementHeader,
    pub indicator: u8,
    pub sub_element: [SubelementInfo<M>; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BssDespPilot {
    pub bss_id: MacAddress,
    pub bss_type: BssType,
    pub con_cap_info: u8,
    pub con_country_str: [u8; 2],
    pub operating_class: u8,
    pub channel: u8,
    pub interval: u8,
    pub multiple_bssid: *mut MultipleBssid,
    pub rcpi_measurement: u8,
    pub rsni_measurement: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ScanResult {
    pub num_of_bss_desp: usize,
    pub bss_desp_set: *mut *mut BssDescription,
    pub num_of_bss_desp_from_pilot: usize,
    pub bss_desp_from_pilot_set: *mut *mut BssDespPilot,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ScanDataToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub data: *mut ScanData,
    pub result_code: ScanResultCode,
    pub result: *mut ScanResult,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementSuppChannelTuple {
    pub first_channel_number: u8,
    pub number_of_channels: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementSuppChannel<const N: usize = 0> {
    pub hdr: ElementHeader,
    pub subband: [ElementSuppChannelTuple; N],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AssociateData {
    pub bss_id: MacAddress,
    pub capability_info: u16,
    pub failure_timeout: u32,
    pub listen_interval: u32,
    pub channels: *mut ElementSuppChannel,
    pub rsn: ElementRsn,
    pub ext_cap_element: *mut ElementExtCap,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ElementTimeoutVal {
    pub hdr: ElementHeader,
    pub r#type: u8,
    pub value: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AssociateResult {
    pub bss_id: MacAddress,
    pub capability_info: u16,
    pub association_id: u16,
    pub rcpi_value: u8,
    pub rsni_value: u8,
    pub ext_cap_element: *mut ElementExtCap,
    pub timeout_interval: ElementTimeoutVal,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AssociateDataToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub data: *mut AssociateData,
    pub result_code: AssociateResultCode,
    pub result: *mut AssociateResult,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DisassociateData {
    pub bss_id: MacAddress,
    pub reason_code: ReasonCode,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DisassociateDataToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub data: *mut DisassociateData,
    pub result_code: DisassociateResultCode,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AuthenticateData {
    pub bss_id: MacAddress,
    pub auth_type: AuthenticationType,
    pub failure_timeout: u32,
    pub ft_content: *mut u8,
    pub sae_content: *mut u8,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AuthenticateResult {
    pub bss_id: MacAddress,
    pub ft_content: *mut u8,
    pub sae_content: *mut u8,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AuthenticateDataToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub data: *mut AuthenticateData,
    pub result_code: AuthenticateResultCode,
    pub result: *mut AuthenticateResult,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DeauthenticateData {
    pub bss_id: MacAddress,
    pub reason_code: ReasonCode,
    pub vendor_specific_info: *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DeauthenticateDataToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub data: *mut DeauthenticateData,
}

pub type ProtocolScan =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ScanDataToken) -> crate::base::Status;
pub type ProtocolAssociate =
    unsafe extern "efiapi" fn(*mut Protocol, *mut AssociateDataToken) -> crate::base::Status;
pub type ProtocolDisassociate =
    unsafe extern "efiapi" fn(*mut Protocol, *mut DisassociateDataToken) -> crate::base::Status;
pub type ProtocolAuthenticate =
    unsafe extern "efiapi" fn(*mut Protocol, *mut AuthenticateDataToken) -> crate::base::Status;
pub type ProtocolDeauthenticate =
    unsafe extern "efiapi" fn(*mut Protocol, *mut DeauthenticateDataToken) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub scan: ProtocolScan,
    pub associate: ProtocolAssociate,
    pub disassociate: ProtocolDisassociate,
    pub authenticate: ProtocolAuthenticate,
    pub deauthenticate: ProtocolDeauthenticate,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};
    use core::ptr::addr_of;

    #[test]
    fn element_padding_and_nested_tails() {
        let rsn = MaybeUninit::<ElementDataRsn>::uninit();
        let timeout = MaybeUninit::<ElementTimeoutVal>::uninit();
        let country = MaybeUninit::<ElementCountry<2>>::uninit();
        let multiple = MaybeUninit::<MultipleBssid<1, 1>>::uninit();
        unsafe {
            assert_eq!(
                addr_of!((*rsn.as_ptr()).group_data_cipher_suite) as usize - rsn.as_ptr() as usize,
                4,
            );
            assert_eq!(
                addr_of!((*timeout.as_ptr()).value) as usize - timeout.as_ptr() as usize,
                4,
            );
            assert_eq!(
                addr_of!((*country.as_ptr()).country_triplet) as usize - country.as_ptr() as usize,
                5,
            );
            assert_eq!(
                addr_of!((*multiple.as_ptr()).sub_element) as usize - multiple.as_ptr() as usize,
                3,
            );
        }
        assert_eq!(size_of::<ElementDataRsn>(), 8);
        assert_eq!(size_of::<ElementTimeoutVal>(), 8);
        assert_eq!(size_of::<ElementCountry<2>>(), 11);
        assert_eq!(size_of::<MultipleBssid<1, 1>>(), 6);
        assert_eq!(align_of::<CountryTriplet>(), 1);
    }

    #[test]
    fn asynchronous_tokens_use_pointer_payloads() {
        let token = MaybeUninit::<AssociateDataToken>::uninit();
        let authenticate = MaybeUninit::<AuthenticateDataToken>::uninit();
        let association = MaybeUninit::<AssociateData>::uninit();
        let description = MaybeUninit::<BssDescription>::uninit();
        let word = size_of::<usize>();
        unsafe {
            assert_eq!(
                addr_of!((*token.as_ptr()).data) as usize - token.as_ptr() as usize,
                2 * word,
            );
            assert_eq!(
                addr_of!((*token.as_ptr()).result_code) as usize - token.as_ptr() as usize,
                3 * word,
            );
            assert_eq!(
                addr_of!((*token.as_ptr()).result) as usize - token.as_ptr() as usize,
                4 * word,
            );
            assert_eq!(
                addr_of!((*authenticate.as_ptr()).result) as usize - authenticate.as_ptr() as usize,
                4 * word,
            );
            assert_eq!(
                addr_of!((*association.as_ptr()).ext_cap_element) as usize
                    - association.as_ptr() as usize,
                16 + 3 * word,
            );
            assert_eq!(
                addr_of!((*description.as_ptr()).timestamp) as usize
                    - description.as_ptr() as usize,
                16 + 2 * word,
            );
            assert_eq!(
                addr_of!((*description.as_ptr()).rsn) as usize - description.as_ptr() as usize,
                24 + 6 * word,
            );
        }
        assert_eq!(size_of::<AssociateDataToken>(), 5 * word);
        assert_eq!(size_of::<AuthenticateDataToken>(), 5 * word);
        assert_eq!(size_of::<AssociateData>(), 16 + 5 * word);
        assert_eq!(size_of::<BssDescription>(), 24 + 12 * word);
    }
}
