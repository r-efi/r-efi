//! Dynamic Host Configuration Protocol V4
//!
//! Obtains IPv4 addresses and configuration parameters from DHCP servers.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x8a219718,
    0x4ef5,
    0x4761,
    0x91,
    0xc8,
    &[0xc0, 0xf0, 0x4b, 0xda, 0x9e, 0x56],
);
pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x9d9a39d8,
    0xbd42,
    0x4a73,
    0xa4,
    0xd5,
    &[0x8e, 0xe9, 0x4b, 0xe1, 0x13, 0x80],
);

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PacketOption<const N: usize = 0> {
    pub op_code: u8,
    pub length: u8,
    pub data: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Header {
    pub op_code: u8,
    pub hw_type: u8,
    pub hw_addr_len: u8,
    pub hops: u8,
    pub xid: u32,
    pub seconds: u16,
    pub reserved: u16,
    pub client_addr: crate::base::Ipv4Address,
    pub your_addr: crate::base::Ipv4Address,
    pub server_addr: crate::base::Ipv4Address,
    pub gateway_addr: crate::base::Ipv4Address,
    pub client_hw_addr: [u8; 16],
    pub server_name: [crate::base::Char8; 64],
    pub boot_file_name: [crate::base::Char8; 128],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct PacketDhcp4<const N: usize = 0> {
    pub header: Header,
    pub magik: u32,
    pub option: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Packet<const N: usize = 0> {
    pub size: u32,
    pub length: u32,
    pub dhcp4: PacketDhcp4<N>,
}

pub type State = u32;
pub const STOPPED: State = 0;
pub const INIT: State = 1;
pub const SELECTING: State = 2;
pub const REQUESTING: State = 3;
pub const BOUND: State = 4;
pub const RENEWING: State = 5;
pub const REBINDING: State = 6;
pub const INIT_REBOOT: State = 7;
pub const REBOOTING: State = 8;

pub type Event = u32;
pub const SEND_DISCOVER: Event = 1;
pub const RCVD_OFFER: Event = 2;
pub const SELECT_OFFER: Event = 3;
pub const SEND_REQUEST: Event = 4;
pub const RCVD_ACK: Event = 5;
pub const RCVD_NAK: Event = 6;
pub const SEND_DECLINE: Event = 7;
pub const BOUND_COMPLETED: Event = 8;
pub const ENTER_RENEWING: Event = 9;
pub const ENTER_REBINDING: Event = 10;
pub const ADDRESS_LOST: Event = 11;
pub const FAIL: Event = 12;

pub type Callback = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut core::ffi::c_void,
    State,
    Event,
    *mut Packet,
    *mut *mut Packet,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigData {
    pub discover_try_count: u32,
    pub discover_timeout: *mut u32,
    pub request_try_count: u32,
    pub request_timeout: *mut u32,
    pub client_address: crate::base::Ipv4Address,
    pub dhcp4_callback: Option<Callback>,
    pub callback_context: *mut core::ffi::c_void,
    pub option_count: u32,
    pub option_list: *mut *mut PacketOption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModeData {
    pub state: State,
    pub config_data: ConfigData,
    pub client_address: crate::base::Ipv4Address,
    pub client_mac_address: crate::base::MacAddress,
    pub server_address: crate::base::Ipv4Address,
    pub router_address: crate::base::Ipv4Address,
    pub subnet_mask: crate::base::Ipv4Address,
    pub lease_time: u32,
    pub reply_packet: *mut Packet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListenPoint {
    pub listen_address: crate::base::Ipv4Address,
    pub subnet_mask: crate::base::Ipv4Address,
    pub listen_port: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransmitReceiveToken {
    pub status: crate::base::Status,
    pub completion_event: crate::base::Event,
    pub remote_address: crate::base::Ipv4Address,
    pub remote_port: u16,
    pub gateway_address: crate::base::Ipv4Address,
    pub listen_point_count: u32,
    pub listen_points: *mut ListenPoint,
    pub timeout_value: u32,
    pub packet: *mut Packet,
    pub response_count: u32,
    pub response_list: *mut Packet,
}

pub type ProtocolGetModeData =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ModeData) -> crate::base::Status;
pub type ProtocolConfigure =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConfigData) -> crate::base::Status;
pub type ProtocolStart =
    unsafe extern "efiapi" fn(*mut Protocol, crate::base::Event) -> crate::base::Status;
pub type ProtocolRenewRebind = unsafe extern "efiapi" fn(
    *mut Protocol,
    crate::base::Boolean,
    crate::base::Event,
) -> crate::base::Status;
pub type ProtocolRelease = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolStop = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolBuild = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Packet,
    u32,
    *mut u8,
    u32,
    *mut *mut PacketOption,
    *mut *mut Packet,
) -> crate::base::Status;
pub type ProtocolTransmitReceive =
    unsafe extern "efiapi" fn(*mut Protocol, *mut TransmitReceiveToken) -> crate::base::Status;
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
    pub renew_rebind: ProtocolRenewRebind,
    pub release: ProtocolRelease,
    pub stop: ProtocolStop,
    pub build: ProtocolBuild,
    pub transmit_receive: ProtocolTransmitReceive,
    pub parse: ProtocolParse,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};

    #[test]
    fn packed_packet_layout() {
        assert_eq!(size_of::<Header>(), 236);
        assert_eq!(align_of::<Header>(), 1);
        assert_eq!(align_of::<Packet<3>>(), 1);
        assert_eq!(size_of::<Packet>(), 248);
        assert_eq!(size_of::<Packet<3>>(), 251);
        assert_eq!(size_of::<PacketOption<3>>(), 5);
        let packet = MaybeUninit::<Packet<3>>::uninit();
        let ptr = packet.as_ptr();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*ptr).dhcp4.header.client_addr) as usize - ptr as usize,
                20
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).dhcp4.option) as usize - ptr as usize,
                248
            );
        }
    }
}
