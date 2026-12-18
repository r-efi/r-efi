//! EAP Management2 Protocol
//!
//! Extends EAP management with access to generated session keys.
//!
//! The inherited callbacks retain the original management protocol's `This`
//! pointer type, as in EDK II. Both sources specify an 8-bit EMSK size.

pub use crate::protocols::eap_management::{
    PortInfo, ProtocolGetSupplicantStatistics, ProtocolGetSupplicantStatus,
    ProtocolGetSystemConfiguration, ProtocolInitializePort, ProtocolSetSupplicantConfiguration,
    ProtocolSetSystemConfiguration, ProtocolUserLogoff, ProtocolUserLogon,
    SupplicantPaeConfiguration, SupplicantPaeState, SupplicantPaeStatistics,
    AUTH_PERIOD_FIELD_VALID, HELD_PERIOD_FIELD_VALID, MAX_START_FIELD_VALID,
    MAX_SUPPLICANT_PAE_STATE, PAE_SUPPORT_AUTHENTICATOR, PAE_SUPPORT_SUPPLICANT,
    START_PERIOD_FIELD_VALID, SUPPLICANT_PAE_STATE_ACQUIRED, SUPPLICANT_PAE_STATE_AUTHENTICATED,
    SUPPLICANT_PAE_STATE_AUTHENTICATING, SUPPLICANT_PAE_STATE_CONNECTING,
    SUPPLICANT_PAE_STATE_DISCONNECTED, SUPPLICANT_PAE_STATE_HELD, SUPPLICANT_PAE_STATE_LOGOFF,
};

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x5e93c847,
    0x456d,
    0x40b3,
    0xa6,
    0xb4,
    &[0x78, 0xb0, 0xc9, 0xcf, 0x7f, 0x20],
);

pub type ProtocolGetKey = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut u8,
    *mut usize,
    *mut u8,
    *mut u8,
) -> crate::base::Status;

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
    pub get_key: ProtocolGetKey,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{size_of, MaybeUninit};
    use core::ptr::addr_of;

    #[test]
    fn key_callback_follows_original_management_prefix() {
        let protocol = MaybeUninit::<Protocol>::uninit();
        unsafe {
            assert_eq!(
                addr_of!((*protocol.as_ptr()).get_key) as usize - protocol.as_ptr() as usize,
                size_of::<crate::protocols::eap_management::Protocol>(),
            );
        }
        assert_eq!(
            size_of::<Protocol>(),
            size_of::<crate::protocols::eap_management::Protocol>() + size_of::<ProtocolGetKey>(),
        );
    }
}
