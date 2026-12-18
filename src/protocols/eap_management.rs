//! EAP Management Protocol
//!
//! Controls and monitors the EAPOL supplicant state machine on a port.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xbb62e663,
    0x625d,
    0x40b2,
    0xa0,
    0x88,
    &[0xbb, 0xe8, 0x36, 0x23, 0xa2, 0x45],
);

pub const PAE_SUPPORT_AUTHENTICATOR: u8 = 0x01;
pub const PAE_SUPPORT_SUPPLICANT: u8 = 0x02;
pub const AUTH_PERIOD_FIELD_VALID: u8 = 0x01;
pub const HELD_PERIOD_FIELD_VALID: u8 = 0x02;
pub const START_PERIOD_FIELD_VALID: u8 = 0x04;
pub const MAX_START_FIELD_VALID: u8 = 0x08;

pub type SupplicantPaeState = u32;
pub const SUPPLICANT_PAE_STATE_LOGOFF: SupplicantPaeState = 0;
pub const SUPPLICANT_PAE_STATE_DISCONNECTED: SupplicantPaeState = 1;
pub const SUPPLICANT_PAE_STATE_CONNECTING: SupplicantPaeState = 2;
pub const SUPPLICANT_PAE_STATE_ACQUIRED: SupplicantPaeState = 3;
pub const SUPPLICANT_PAE_STATE_AUTHENTICATING: SupplicantPaeState = 4;
pub const SUPPLICANT_PAE_STATE_HELD: SupplicantPaeState = 5;
pub const SUPPLICANT_PAE_STATE_AUTHENTICATED: SupplicantPaeState = 6;
pub const MAX_SUPPLICANT_PAE_STATE: SupplicantPaeState = 7;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PortInfo {
    pub port_number: crate::protocols::eap::PortHandle,
    pub protocol_version: u8,
    pub pae_capabilities: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SupplicantPaeConfiguration {
    pub valid_field_mask: u8,
    pub auth_period: usize,
    pub held_period: usize,
    pub start_period: usize,
    pub max_start: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SupplicantPaeStatistics {
    pub eapol_frames_received: usize,
    pub eapol_frames_transmitted: usize,
    pub eapol_start_frames_transmitted: usize,
    pub eapol_logoff_frames_transmitted: usize,
    pub eap_resp_id_frames_transmitted: usize,
    pub eap_response_frames_transmitted: usize,
    pub eap_req_id_frames_received: usize,
    pub eap_request_frames_received: usize,
    pub invalid_eapol_frames_received: usize,
    pub eap_length_error_frames_received: usize,
    pub last_eapol_frame_version: usize,
    pub last_eapol_frame_source: usize,
}

pub type ProtocolGetSystemConfiguration = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Boolean,
    *mut PortInfo,
) -> crate::base::Status;
pub type ProtocolSetSystemConfiguration =
    unsafe extern "efiapi" fn(*mut Protocol, crate::base::Boolean) -> crate::base::Status;
pub type ProtocolInitializePort = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolUserLogon = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolUserLogoff = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolGetSupplicantStatus = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut SupplicantPaeState,
    *mut SupplicantPaeConfiguration,
) -> crate::base::Status;
pub type ProtocolSetSupplicantConfiguration = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut SupplicantPaeConfiguration,
) -> crate::base::Status;
pub type ProtocolGetSupplicantStatistics =
    unsafe extern "efiapi" fn(*mut Protocol, *mut SupplicantPaeStatistics) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub get_system_configuration: ProtocolGetSystemConfiguration,
    pub set_system_configuration: ProtocolSetSystemConfiguration,
    pub initialize_port: ProtocolInitializePort,
    pub user_logon: ProtocolUserLogon,
    pub user_logoff: ProtocolUserLogoff,
    pub get_supplicant_status: ProtocolGetSupplicantStatus,
    pub set_supplicant_configuration: ProtocolSetSupplicantConfiguration,
    pub get_supplicant_statistics: ProtocolGetSupplicantStatistics,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{size_of, MaybeUninit};
    use core::ptr::addr_of;

    #[test]
    fn configuration_keeps_native_word_padding() {
        let configuration = MaybeUninit::<SupplicantPaeConfiguration>::uninit();
        let word = size_of::<usize>();
        unsafe {
            assert_eq!(
                addr_of!((*configuration.as_ptr()).auth_period) as usize
                    - configuration.as_ptr() as usize,
                word,
            );
            assert_eq!(
                addr_of!((*configuration.as_ptr()).max_start) as usize
                    - configuration.as_ptr() as usize,
                4 * word,
            );
        }
        assert_eq!(size_of::<SupplicantPaeConfiguration>(), 5 * word);
    }
}
