//! Multicast Trivial File Transfer Protocol V6
//!
//! It transfers files and directory listings over IPv6 using MTFTP.
//!
//! UEFI 2.11 lists ACK opcode 6. This module uses opcode 4 as is defined in
//! RFC 1350 and the EDK II implementation. That section reserves Data8 and Ack8,
//! but both remain in the packed union to preserve its layout. With zero-element
//! tails `Packet` is 10 bytes. `Packet<1>` matches the C header's 11-byte union.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xbf0a78ba,
    0xec29,
    0x49cf,
    0xa1,
    0xc9,
    &[0x7a, 0xe5, 0x4e, 0xab, 0x6a, 0x51],
);
pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xd9760ff3,
    0x3cca,
    0x4267,
    0x80,
    0xf9,
    &[0x75, 0x27, 0xfa, 0xfa, 0x42, 0x23],
);

pub const OPCODE_RRQ: u16 = 1;
pub const OPCODE_WRQ: u16 = 2;
pub const OPCODE_DATA: u16 = 3;
pub const OPCODE_ACK: u16 = 4;
pub const OPCODE_ERROR: u16 = 5;
pub const OPCODE_OACK: u16 = 6;
pub const OPCODE_DIR: u16 = 7;
pub const OPCODE_DATA8: u16 = 8;
pub const OPCODE_ACK8: u16 = 9;

pub const ERRORCODE_NOT_DEFINED: u16 = 0;
pub const ERRORCODE_FILE_NOT_FOUND: u16 = 1;
pub const ERRORCODE_ACCESS_VIOLATION: u16 = 2;
pub const ERRORCODE_DISK_FULL: u16 = 3;
pub const ERRORCODE_ILLEGAL_OPERATION: u16 = 4;
pub const ERRORCODE_UNKNOWN_TRANSFER_ID: u16 = 5;
pub const ERRORCODE_FILE_ALREADY_EXISTS: u16 = 6;
pub const ERRORCODE_NO_SUCH_USER: u16 = 7;
pub const ERRORCODE_REQUEST_DENIED: u16 = 8;

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct ReqHeader<const N: usize = 0> {
    pub op_code: u16,
    pub filename: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct OackHeader<const N: usize = 0> {
    pub op_code: u16,
    pub data: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct DataHeader<const N: usize = 0> {
    pub op_code: u16,
    pub block: u16,
    pub data: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct AckHeader<const N: usize = 0> {
    pub op_code: u16,
    pub block: [u16; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Data8Header<const N: usize = 0> {
    pub op_code: u16,
    pub block: u64,
    pub data: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct Ack8Header<const N: usize = 0> {
    pub op_code: u16,
    pub block: [u64; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct ErrorHeader<const N: usize = 0> {
    pub op_code: u16,
    pub error_code: u16,
    pub error_message: [u8; N],
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub union Packet<const N: usize = 0> {
    pub op_code: u16,
    pub rrq: ReqHeader<N>,
    pub wrq: ReqHeader<N>,
    pub oack: OackHeader<N>,
    pub data: DataHeader<N>,
    pub ack: AckHeader<N>,
    /// Reserved by UEFI 2.11, but still part of the packet layout.
    pub data8: Data8Header<N>,
    /// Reserved by UEFI 2.11, but still part of the packet layout.
    pub ack8: Ack8Header<N>,
    pub error: ErrorHeader<N>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigData {
    pub station_ip: crate::base::Ipv6Address,
    pub local_port: u16,
    pub server_ip: crate::base::Ipv6Address,
    pub initial_server_port: u16,
    pub try_count: u16,
    pub timeout_value: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModeData {
    pub config_data: ConfigData,
    pub supported_option_count: u8,
    pub supported_options: *mut *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OverrideData {
    pub server_ip: crate::base::Ipv6Address,
    pub server_port: u16,
    pub try_count: u16,
    pub timeout_value: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Option {
    pub option_str: *mut u8,
    pub value_str: *mut u8,
}

pub type CheckPacket =
    unsafe extern "efiapi" fn(*mut Protocol, *mut Token, u16, *mut Packet) -> crate::base::Status;
pub type TimeoutCallback =
    unsafe extern "efiapi" fn(*mut Protocol, *mut Token) -> crate::base::Status;
pub type PacketNeeded = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Token,
    *mut u16,
    *mut *mut core::ffi::c_void,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub status: crate::base::Status,
    pub event: crate::base::Event,
    pub override_data: *mut OverrideData,
    pub filename: *mut u8,
    pub mode_str: *mut u8,
    pub option_count: u32,
    pub option_list: *mut Option,
    pub buffer_size: u64,
    pub buffer: *mut core::ffi::c_void,
    pub context: *mut core::ffi::c_void,
    pub check_packet: core::option::Option<CheckPacket>,
    pub timeout_callback: core::option::Option<TimeoutCallback>,
    pub packet_needed: core::option::Option<PacketNeeded>,
}

pub type ProtocolGetModeData =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ModeData) -> crate::base::Status;
pub type ProtocolConfigure =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConfigData) -> crate::base::Status;
pub type ProtocolGetInfo = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut OverrideData,
    *mut u8,
    *mut u8,
    u8,
    *mut Option,
    *mut u32,
    *mut *mut Packet,
) -> crate::base::Status;
pub type ProtocolParseOptions = unsafe extern "efiapi" fn(
    *mut Protocol,
    u32,
    *mut Packet,
    *mut u32,
    *mut *mut Option,
) -> crate::base::Status;
pub type ProtocolReadFile =
    unsafe extern "efiapi" fn(*mut Protocol, *mut Token) -> crate::base::Status;
pub type ProtocolWriteFile =
    unsafe extern "efiapi" fn(*mut Protocol, *mut Token) -> crate::base::Status;
pub type ProtocolReadDirectory =
    unsafe extern "efiapi" fn(*mut Protocol, *mut Token) -> crate::base::Status;
pub type ProtocolPoll = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub get_mode_data: ProtocolGetModeData,
    pub configure: ProtocolConfigure,
    pub get_info: ProtocolGetInfo,
    pub parse_options: ProtocolParseOptions,
    pub read_file: ProtocolReadFile,
    pub write_file: ProtocolWriteFile,
    pub read_directory: ProtocolReadDirectory,
    pub poll: ProtocolPoll,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of, MaybeUninit};

    #[test]
    fn packed_extended_packet_layout() {
        assert_eq!(align_of::<Packet<2>>(), 1);
        assert_eq!(size_of::<Packet>(), 10);
        assert_eq!(size_of::<Packet<1>>(), 11);
        assert_eq!(size_of::<Packet<2>>(), 18);
        assert_eq!(size_of::<DataHeader<3>>(), 7);
        assert_eq!(size_of::<AckHeader<3>>(), 8);
        let packet = MaybeUninit::<Packet<2>>::uninit();
        let ptr = packet.as_ptr();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*ptr).data8.block) as usize - ptr as usize,
                2
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).data8.data) as usize - ptr as usize,
                10
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).ack8.block) as usize - ptr as usize,
                2
            );
        }
    }
}
