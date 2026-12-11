//! PXE Base Code Protocol
//!
//! Provides DHCP discovery, boot-server discovery, TFTP transfers, and UDP access.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x03c4e603,
    0xac28,
    0x11d3,
    0x9a,
    0x2d,
    &[0x00, 0x90, 0x27, 0x3f, 0xc1, 0x4d],
);
pub const REVISION: u64 = 0x00010000;
pub const INTERFACE_REVISION: u64 = REVISION;
pub const DEFAULT_TTL: u8 = 64;
pub const DEFAULT_TOS: u8 = 0;
pub const MAX_IPCNT: usize = 8;
pub const MAX_ARP_ENTRIES: usize = 8;
pub const MAX_ROUTE_ENTRIES: usize = 8;
pub const IP_FILTER_STATION_IP: u8 = 0x01;
pub const IP_FILTER_BROADCAST: u8 = 0x02;
pub const IP_FILTER_PROMISCUOUS: u8 = 0x04;
pub const IP_FILTER_PROMISCUOUS_MULTICAST: u8 = 0x08;
pub const UDP_OPFLAGS_ANY_SRC_IP: u16 = 0x0001;
pub const UDP_OPFLAGS_ANY_SRC_PORT: u16 = 0x0002;
pub const UDP_OPFLAGS_ANY_DEST_IP: u16 = 0x0004;
pub const UDP_OPFLAGS_ANY_DEST_PORT: u16 = 0x0008;
pub const UDP_OPFLAGS_USE_FILTER: u16 = 0x0010;
pub const UDP_OPFLAGS_MAY_FRAGMENT: u16 = 0x0020;
pub const BOOT_TYPE_BOOTSTRAP: u16 = 0;
pub const BOOT_TYPE_MS_WINNT_RIS: u16 = 1;
pub const BOOT_TYPE_INTEL_LCM: u16 = 2;
pub const BOOT_TYPE_DOSUNDI: u16 = 3;
pub const BOOT_TYPE_NEC_ESMPRO: u16 = 4;
pub const BOOT_TYPE_IBM_WSOD: u16 = 5;
pub const BOOT_TYPE_IBM_LCCM: u16 = 6;
pub const BOOT_TYPE_CA_UNICENTER_TNG: u16 = 7;
pub const BOOT_TYPE_HP_OPENVIEW: u16 = 8;
pub const BOOT_TYPE_ALTIRIS_9: u16 = 9;
pub const BOOT_TYPE_ALTIRIS_10: u16 = 10;
pub const BOOT_TYPE_ALTIRIS_11: u16 = 11;
pub const BOOT_TYPE_NOT_USED_12: u16 = 12;
pub const BOOT_TYPE_REDHAT_INSTALL: u16 = 13;
pub const BOOT_TYPE_REDHAT_BOOT: u16 = 14;
pub const BOOT_TYPE_REMBO: u16 = 15;
pub const BOOT_TYPE_BEOBOOT: u16 = 16;
pub const BOOT_TYPE_PXETEST: u16 = 65535;
pub const BOOT_LAYER_MASK: u16 = 0x7fff;
pub const BOOT_LAYER_INITIAL: u16 = 0;
#[cfg(target_arch = "x86")]
pub const CLIENT_SYSTEM_ARCHITECTURE: u16 = 0x0006;
#[cfg(target_arch = "x86_64")]
pub const CLIENT_SYSTEM_ARCHITECTURE: u16 = 0x0007;
#[cfg(target_arch = "aarch64")]
pub const CLIENT_SYSTEM_ARCHITECTURE: u16 = 0x000b;
#[cfg(target_arch = "riscv64")]
pub const CLIENT_SYSTEM_ARCHITECTURE: u16 = 0x001b;
#[cfg(target_arch = "loongarch64")]
pub const CLIENT_SYSTEM_ARCHITECTURE: u16 = 0x0027;

pub type UdpPort = u16;
pub type TftpOpcode = u32;
pub const TFTP_FIRST: TftpOpcode = 0;
pub const TFTP_GET_FILE_SIZE: TftpOpcode = 1;
pub const TFTP_READ_FILE: TftpOpcode = 2;
pub const TFTP_WRITE_FILE: TftpOpcode = 3;
pub const TFTP_READ_DIRECTORY: TftpOpcode = 4;
pub const MTFTP_GET_FILE_SIZE: TftpOpcode = 5;
pub const MTFTP_READ_FILE: TftpOpcode = 6;
pub const MTFTP_READ_DIRECTORY: TftpOpcode = 7;
pub const MTFTP_LAST: TftpOpcode = 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IcmpErrorEcho {
    pub identifier: u16,
    pub sequence: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union IcmpErrorData {
    pub reserved: u32,
    pub mtu: u32,
    pub pointer: u32,
    pub echo: IcmpErrorEcho,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IcmpError {
    pub r#type: u8,
    pub code: u8,
    pub checksum: u16,
    pub u: IcmpErrorData,
    pub data: [u8; 494],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TftpError {
    pub error_code: u8,
    pub error_string: [crate::base::Char8; 127],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IpFilter {
    pub filters: u8,
    pub ip_cnt: u8,
    pub reserved: u16,
    pub ip_list: [crate::base::IpAddress; MAX_IPCNT],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArpEntry {
    pub ip_addr: crate::base::IpAddress,
    pub mac_addr: crate::base::MacAddress,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RouteEntry {
    pub ip_addr: crate::base::IpAddress,
    pub subnet_mask: crate::base::IpAddress,
    pub gw_addr: crate::base::IpAddress,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Srvlist {
    pub r#type: u16,
    pub accept_any_response: crate::base::Boolean,
    pub reserved: u8,
    pub ip_addr: crate::base::IpAddress,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscoverInfo<const N: usize = 0> {
    pub use_mcast: crate::base::Boolean,
    pub use_bcast: crate::base::Boolean,
    pub use_ucast: crate::base::Boolean,
    pub must_use_list: crate::base::Boolean,
    pub server_mcast_ip: crate::base::IpAddress,
    pub ip_cnt: u16,
    pub srv_list: [Srvlist; N],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MtftpInfo {
    pub mcast_ip: crate::base::IpAddress,
    pub c_port: UdpPort,
    pub s_port: UdpPort,
    pub listen_timeout: u16,
    pub transmit_timeout: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dhcpv4Packet {
    pub bootp_opcode: u8,
    pub bootp_hw_type: u8,
    pub bootp_hw_addr_len: u8,
    pub bootp_gate_hops: u8,
    pub bootp_ident: u32,
    pub bootp_seconds: u16,
    pub bootp_flags: u16,
    pub bootp_ci_addr: [u8; 4],
    pub bootp_yi_addr: [u8; 4],
    pub bootp_si_addr: [u8; 4],
    pub bootp_gi_addr: [u8; 4],
    pub bootp_hw_addr: [u8; 16],
    pub bootp_srv_name: [u8; 64],
    pub bootp_boot_file: [u8; 128],
    pub dhcp_magik: u32,
    pub dhcp_options: [u8; 56],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dhcpv6Packet {
    /// Low 8 bits hold MessageType; the remaining 24 bits hold TransactionId.
    pub message_type_and_transaction_id: u32,
    pub dhcp_options: [u8; 1024],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union Packet {
    pub raw: [u8; 1472],
    pub dhcpv4: Dhcpv4Packet,
    pub dhcpv6: Dhcpv6Packet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mode {
    pub started: crate::base::Boolean,
    pub ipv6_available: crate::base::Boolean,
    pub ipv6_supported: crate::base::Boolean,
    pub using_ipv6: crate::base::Boolean,
    pub bis_supported: crate::base::Boolean,
    pub bis_detected: crate::base::Boolean,
    pub auto_arp: crate::base::Boolean,
    pub send_guid: crate::base::Boolean,
    pub dhcp_discover_valid: crate::base::Boolean,
    pub dhcp_ack_received: crate::base::Boolean,
    pub proxy_offer_received: crate::base::Boolean,
    pub pxe_discover_valid: crate::base::Boolean,
    pub pxe_reply_received: crate::base::Boolean,
    pub pxe_bis_reply_received: crate::base::Boolean,
    pub icmp_error_received: crate::base::Boolean,
    pub tftp_error_received: crate::base::Boolean,
    pub make_callbacks: crate::base::Boolean,
    pub ttl: u8,
    pub tos: u8,
    pub station_ip: crate::base::IpAddress,
    pub subnet_mask: crate::base::IpAddress,
    pub dhcp_discover: Packet,
    pub dhcp_ack: Packet,
    pub proxy_offer: Packet,
    pub pxe_discover: Packet,
    pub pxe_reply: Packet,
    pub pxe_bis_reply: Packet,
    pub ip_filter: IpFilter,
    pub arp_cache_entries: u32,
    pub arp_cache: [ArpEntry; MAX_ARP_ENTRIES],
    pub route_table_entries: u32,
    pub route_table: [RouteEntry; MAX_ROUTE_ENTRIES],
    pub icmp_error: IcmpError,
    pub tftp_error: TftpError,
}

pub type ProtocolStart =
    unsafe extern "efiapi" fn(*mut Protocol, crate::base::Boolean) -> crate::base::Status;
pub type ProtocolStop = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;
pub type ProtocolDhcp =
    unsafe extern "efiapi" fn(*mut Protocol, crate::base::Boolean) -> crate::base::Status;
pub type ProtocolDiscover = unsafe extern "efiapi" fn(
    *mut Protocol,
    u16,
    *mut u16,
    crate::base::Boolean,
    *mut DiscoverInfo,
) -> crate::base::Status;
pub type ProtocolMtftp = unsafe extern "efiapi" fn(
    *mut Protocol,
    TftpOpcode,
    *mut core::ffi::c_void,
    crate::base::Boolean,
    *mut u64,
    *mut usize,
    *mut crate::base::IpAddress,
    *mut u8,
    *mut MtftpInfo,
    crate::base::Boolean,
) -> crate::base::Status;
pub type ProtocolUdpWrite = unsafe extern "efiapi" fn(
    *mut Protocol,
    u16,
    *mut crate::base::IpAddress,
    *mut UdpPort,
    *mut crate::base::IpAddress,
    *mut crate::base::IpAddress,
    *mut UdpPort,
    *mut usize,
    *mut core::ffi::c_void,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolUdpRead = unsafe extern "efiapi" fn(
    *mut Protocol,
    u16,
    *mut crate::base::IpAddress,
    *mut UdpPort,
    *mut crate::base::IpAddress,
    *mut UdpPort,
    *mut usize,
    *mut core::ffi::c_void,
    *mut usize,
    *mut core::ffi::c_void,
) -> crate::base::Status;
pub type ProtocolSetIpFilter =
    unsafe extern "efiapi" fn(*mut Protocol, *mut IpFilter) -> crate::base::Status;
pub type ProtocolArp = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::IpAddress,
    *mut crate::base::MacAddress,
) -> crate::base::Status;
pub type ProtocolSetParameters = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Boolean,
    *mut crate::base::Boolean,
    *mut u8,
    *mut u8,
    *mut crate::base::Boolean,
) -> crate::base::Status;
pub type ProtocolSetStationIp = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::IpAddress,
    *mut crate::base::IpAddress,
) -> crate::base::Status;
pub type ProtocolSetPackets = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut crate::base::Boolean,
    *mut crate::base::Boolean,
    *mut crate::base::Boolean,
    *mut crate::base::Boolean,
    *mut crate::base::Boolean,
    *mut crate::base::Boolean,
    *mut Packet,
    *mut Packet,
    *mut Packet,
    *mut Packet,
    *mut Packet,
    *mut Packet,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub revision: u64,
    pub start: ProtocolStart,
    pub stop: ProtocolStop,
    pub dhcp: ProtocolDhcp,
    pub discover: ProtocolDiscover,
    pub mtftp: ProtocolMtftp,
    pub udp_write: ProtocolUdpWrite,
    pub udp_read: ProtocolUdpRead,
    pub set_ip_filter: ProtocolSetIpFilter,
    pub arp: ProtocolArp,
    pub set_parameters: ProtocolSetParameters,
    pub set_station_ip: ProtocolSetStationIp,
    pub set_packets: ProtocolSetPackets,
    pub mode: *mut Mode,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn packet_and_discovery_layouts() {
        assert_eq!(size_of::<Dhcpv4Packet>(), 296);
        assert_eq!(size_of::<Dhcpv6Packet>(), 1028);
        assert_eq!(size_of::<Packet>(), 1472);
        assert_eq!(align_of::<Packet>(), 4);
        assert_eq!(size_of::<IcmpError>(), 504);
        assert_eq!(size_of::<Mode>(), 10424);
        let mode = core::mem::MaybeUninit::<Mode>::uninit();
        let base = mode.as_ptr();
        let offset = unsafe { core::ptr::addr_of!((*base).dhcp_discover) as usize - base as usize };
        assert_eq!(offset, 52);
        assert_eq!(
            size_of::<DiscoverInfo<2>>() - size_of::<DiscoverInfo>(),
            2 * size_of::<Srvlist>()
        );
        let packet = Dhcpv6Packet {
            message_type_and_transaction_id: 0x03020107,
            dhcp_options: [0; 1024],
        };
        let raw = unsafe { core::slice::from_raw_parts(&packet as *const _ as *const u8, 4) };
        assert_eq!(raw, &[7, 1, 2, 3]);
    }
}
