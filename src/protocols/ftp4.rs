//! FTPv4 Protocol
//!
//! Transfers files and directory listings over IPv4 FTP connections.
//!
//! Note: The data callback takes `(This, Token)`, matching EDK II rather than the
//! reversed parameters in the UEFI 2.11.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xeb338826,
    0x681b,
    0x4295,
    0xb3,
    0x56,
    &[0x2b, 0x36, 0x4c, 0x75, 0x7b, 0x09],
);
pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x0faaecb1,
    0x226e,
    0x4782,
    0xaa,
    0xce,
    &[0x7d, 0xb9, 0xbc, 0xbf, 0x4d, 0xaf],
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConnectionToken {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigData {
    pub username: *mut u8,
    pub password: *mut u8,
    pub active: crate::base::Boolean,
    pub use_default_setting: crate::base::Boolean,
    pub station_ip: crate::base::Ipv4Address,
    pub subnet_mask: crate::base::Ipv4Address,
    pub gateway_ip: crate::base::Ipv4Address,
    pub server_ip: crate::base::Ipv4Address,
    pub server_port: u16,
    pub alt_data_port: u16,
    pub rep_type: u8,
    pub file_struct: u8,
    pub trans_mode: u8,
}

pub type DataCallback =
    unsafe extern "efiapi" fn(*mut Protocol, *mut CommandToken) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandToken {
    pub event: crate::base::Event,
    pub pathname: *mut u8,
    pub data_buffer_size: u64,
    pub data_buffer: *mut core::ffi::c_void,
    pub data_callback: Option<DataCallback>,
    pub context: *mut core::ffi::c_void,
    pub status: crate::base::Status,
}

pub type ProtocolGetModeData =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConfigData) -> crate::base::Status;
pub type ProtocolConnect =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConnectionToken) -> crate::base::Status;
pub type ProtocolClose =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConnectionToken) -> crate::base::Status;
pub type ProtocolConfigure =
    unsafe extern "efiapi" fn(*mut Protocol, *mut ConfigData) -> crate::base::Status;
pub type ProtocolReadFile =
    unsafe extern "efiapi" fn(*mut Protocol, *mut CommandToken) -> crate::base::Status;
pub type ProtocolWriteFile =
    unsafe extern "efiapi" fn(*mut Protocol, *mut CommandToken) -> crate::base::Status;
pub type ProtocolReadDirectory =
    unsafe extern "efiapi" fn(*mut Protocol, *mut CommandToken) -> crate::base::Status;
pub type ProtocolPoll = unsafe extern "efiapi" fn(*mut Protocol) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub get_mode_data: ProtocolGetModeData,
    pub connect: ProtocolConnect,
    pub close: ProtocolClose,
    pub configure: ProtocolConfigure,
    pub read_file: ProtocolReadFile,
    pub write_file: ProtocolWriteFile,
    pub read_directory: ProtocolReadDirectory,
    pub poll: ProtocolPoll,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{size_of, MaybeUninit};

    #[test]
    fn data_callback_receives_protocol_before_command_token() {
        unsafe extern "efiapi" fn callback(
            this: *mut Protocol,
            token: *mut CommandToken,
        ) -> crate::base::Status {
            assert!(this.is_null());
            assert!(!token.is_null());
            crate::base::Status::SUCCESS
        }
        let callback: DataCallback = callback;
        let mut token = MaybeUninit::<CommandToken>::uninit();
        let status = unsafe { callback(core::ptr::null_mut(), token.as_mut_ptr()) };
        assert_eq!(status, crate::base::Status::SUCCESS);
    }

    #[test]
    fn command_token_keeps_wide_size_and_nullable_callback() {
        let token = MaybeUninit::<CommandToken>::uninit();
        let ptr = token.as_ptr();
        let word = size_of::<usize>();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*ptr).data_buffer_size) as usize - ptr as usize,
                2 * word
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).data_callback) as usize - ptr as usize,
                3 * word + 8
            );
            assert_eq!(
                core::ptr::addr_of!((*ptr).status) as usize - ptr as usize,
                5 * word + 8
            );
        }
        assert_eq!(size_of::<Option<DataCallback>>(), word);
    }
}
