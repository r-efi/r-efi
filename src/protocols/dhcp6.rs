//! Dynamic Host Configuration Protocol V6
//!
//! Obtains IPv6 addresses and configuration parameters from DHCP servers.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x87c8bad7,
    0x0595,
    0x4053,
    0x82,
    0x97,
    &[0xde, 0xde, 0x39, 0x5f, 0x5d, 0x5b],
);
pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x9fb9a8a1,
    0x2f4a,
    0x43a6,
    0x88,
    0x9c,
    &[0xd0, 0xf7, 0xb6, 0xc4, 0x7a, 0xd5],
);

pub type State = u32;
pub const INIT: State = 0;
pub const SELECTING: State = 1;
pub const REQUESTING: State = 2;
pub const DECLINING: State = 3;
pub const CONFIRMING: State = 4;
pub const RELEASING: State = 5;
pub const BOUND: State = 6;
pub const RENEWING: State = 7;
pub const REBINDING: State = 8;

pub type Event = u32;
pub const SEND_SOLICIT: Event = 0;
pub const RCVD_ADVERTISE: Event = 1;
pub const SELECT_ADVERTISE: Event = 2;
pub const SEND_REQUEST: Event = 3;
pub const RCVD_REPLY: Event = 4;
pub const RCVD_RECONFIGURE: Event = 5;
pub const SEND_DECLINE: Event = 6;
pub const SEND_CONFIRM: Event = 7;
pub const SEND_RELEASE: Event = 8;
pub const ENTER_RENEWING: Event = 9;
pub const ENTER_REBINDING: Event = 10;

pub const IA_TYPE_NA: u16 = 3;
pub const IA_TYPE_TA: u16 = 4;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PacketOption<const N: usize = 0> {
    pub op_code: u16,
    pub op_len: u16,
    pub data: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Header {
    pub message_type: u8,
    pub transaction_id: [u8; 3],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PacketDhcp6<const N: usize = 0> {
    pub header: Header,
    pub option: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Packet<const N: usize = 0> {
    pub size: u32,
    pub length: u32,
    pub dhcp6: PacketDhcp6<N>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duid<const N: usize = 0> {
    pub length: u16,
    pub duid: [u8; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Retransmission {
    pub irt: u32,
    pub mrc: u32,
    pub mrt: u32,
    pub mrd: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IaAddress {
    pub ip_address: crate::base::Ipv6Address,
    pub preferred_lifetime: u32,
    pub valid_lifetime: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IaDescriptor {
    pub r#type: u16,
    pub ia_id: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ia<const N: usize = 0> {
    pub descriptor: IaDescriptor,
    pub state: State,
    pub reply_packet: *mut Packet,
    pub ia_address_count: u32,
    pub ia_address: [IaAddress; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModeData {
    pub client_id: *mut Duid,
    pub ia: *mut Ia,
}

pub type Callback = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    State,
    Event,
    *mut Packet,
    *mut *mut Packet,
) -> crate::base::Status;
pub type InfoCallback = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    *mut Packet,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigData {
    pub dhcp6_callback: Option<Callback>,
    pub callback_context: *mut core::ffi::c_void,
    pub option_count: u32,
    pub option_list: *mut *mut PacketOption,
    pub ia_descriptor: IaDescriptor,
    pub ia_info_event: crate::base::Event,
    pub reconfigure_accept: crate::base::Boolean,
    pub rapid_commit: crate::base::Boolean,
    pub solicit_retransmission: *mut Retransmission,
}

pub type ProtocolGetModeData =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ModeData, *mut ConfigData) -> crate::base::Status;
pub type ProtocolConfigure =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConfigData) -> crate::base::Status;
pub type ProtocolStart = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolInfoRequest = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    *mut PacketOption,
    u32,
    *mut *mut PacketOption,
    *mut Retransmission,
    crate::base::Event,
    InfoCallback,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolRenewRebind =
    unsafe extern "efiapi" fn(*mut Protocol, crate::base::Boolean) -> crate::base::Status;
pub type ProtocolDecline = unsafe extern "efiapi" fn(
    *mut Protocol,
    u32,
    *mut crate::base::Ipv6Address,
) -> crate::base::Status;
pub type ProtocolRelease = unsafe extern "efiapi" fn(
    *mut Protocol,
    u32,
    *mut crate::base::Ipv6Address,
) -> crate::base::Status;
pub type ProtocolStop = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolParse = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Packet,
    *mut u32,
    *mut *mut PacketOption,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub get_mode_data: ProtocolGetModeData,
    pub configure: ProtocolConfigure,
    pub start: ProtocolStart,
    pub info_request: ProtocolInfoRequest,
    pub renew_rebind: ProtocolRenewRebind,
    pub decline: ProtocolDecline,
    pub release: ProtocolRelease,
    pub stop: ProtocolStop,
    pub parse: ProtocolParse,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};

    #[test]
    fn packed_packet_layout() {
        assert_eq!(size_of::<Header>(), 4);
        assert_eq!(align_of::<Packet<3>>(), 1);
        assert_eq!(size_of::<Packet>(), 12);
        assert_eq!(size_of::<Packet<3>>(), 15);
        assert_eq!(size_of::<PacketOption<3>>(), 7);
        let packet = MaybeUninit::<Packet<3>>::uninit();
        let ptr = packet.as_ptr();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*ptr).dhcp6.header.transaction_id) as usize - ptr as usize,
                9
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).dhcp6.option) as usize - ptr as usize,
                12
            );
        }
    }

    #[test]
    fn variable_identity_association_layout() {
        let ia = MaybeUninit::<Ia<2>>::uninit();
        let ptr = ia.as_ptr();
        unsafe {
            let offset = core::ptr::addr_of!((*ptr).ia_address) as usize - ptr as usize;
            let expected = if size_of::<usize>() == 8 { 28 } else { 20 };
            assert_eq!(offset, expected);
            assert_eq!(
                size_of::<Ia<2>>() - size_of::<Ia>(),
                2 * size_of::<IaAddress>()
            );
        }
    }
}
