//! Hypertext Transfer Protocol
//!
//! Provides asynchronous HTTP requests and responses over IPv4 or IPv6.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0x7a59b29b,
    0x910b,
    0x4171,
    0x82,
    0x42,
    &[0xa8, 0x5a, 0x0d, 0xf2, 0x5b, 0x5b],
);

pub const SERVICE_BINDING_PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xbdc8e6af,
    0xd9bc,
    0x4379,
    0xa7,
    0x2a,
    &[0xe0, 0xc4, 0xe7, 0x5d, 0xae, 0x1c],
);

pub type Version = u32;

pub const VERSION_10: Version = 0;
pub const VERSION_11: Version = 1;
pub const VERSION_UNSUPPORTED: Version = 2;

pub type Method = u32;

pub const METHOD_GET: Method = 0;
pub const METHOD_POST: Method = 1;
pub const METHOD_PATCH: Method = 2;
pub const METHOD_OPTIONS: Method = 3;
pub const METHOD_CONNECT: Method = 4;
pub const METHOD_HEAD: Method = 5;
pub const METHOD_PUT: Method = 6;
pub const METHOD_DELETE: Method = 7;
pub const METHOD_TRACE: Method = 8;
pub const METHOD_MAX: Method = 9;

pub type StatusCode = u32;

// These are UEFI enumeration values, not HTTP wire status numbers.
pub const STATUS_UNSUPPORTED_STATUS: StatusCode = 0;
pub const STATUS_100_CONTINUE: StatusCode = 1;
pub const STATUS_101_SWITCHING_PROTOCOLS: StatusCode = 2;
pub const STATUS_200_OK: StatusCode = 3;
pub const STATUS_201_CREATED: StatusCode = 4;
pub const STATUS_202_ACCEPTED: StatusCode = 5;
pub const STATUS_203_NON_AUTHORITATIVE_INFORMATION: StatusCode = 6;
pub const STATUS_204_NO_CONTENT: StatusCode = 7;
pub const STATUS_205_RESET_CONTENT: StatusCode = 8;
pub const STATUS_206_PARTIAL_CONTENT: StatusCode = 9;
pub const STATUS_300_MULTIPLE_CHOICES: StatusCode = 10;
pub const STATUS_301_MOVED_PERMANENTLY: StatusCode = 11;
pub const STATUS_302_FOUND: StatusCode = 12;
pub const STATUS_303_SEE_OTHER: StatusCode = 13;
pub const STATUS_304_NOT_MODIFIED: StatusCode = 14;
pub const STATUS_305_USE_PROXY: StatusCode = 15;
pub const STATUS_307_TEMPORARY_REDIRECT: StatusCode = 16;
pub const STATUS_400_BAD_REQUEST: StatusCode = 17;
pub const STATUS_401_UNAUTHORIZED: StatusCode = 18;
pub const STATUS_402_PAYMENT_REQUIRED: StatusCode = 19;
pub const STATUS_403_FORBIDDEN: StatusCode = 20;
pub const STATUS_404_NOT_FOUND: StatusCode = 21;
pub const STATUS_405_METHOD_NOT_ALLOWED: StatusCode = 22;
pub const STATUS_406_NOT_ACCEPTABLE: StatusCode = 23;
pub const STATUS_407_PROXY_AUTHENTICATION_REQUIRED: StatusCode = 24;
pub const STATUS_408_REQUEST_TIME_OUT: StatusCode = 25;
pub const STATUS_409_CONFLICT: StatusCode = 26;
pub const STATUS_410_GONE: StatusCode = 27;
pub const STATUS_411_LENGTH_REQUIRED: StatusCode = 28;
pub const STATUS_412_PRECONDITION_FAILED: StatusCode = 29;
pub const STATUS_413_REQUEST_ENTITY_TOO_LARGE: StatusCode = 30;
pub const STATUS_414_REQUEST_URI_TOO_LARGE: StatusCode = 31;
pub const STATUS_415_UNSUPPORTED_MEDIA_TYPE: StatusCode = 32;
pub const STATUS_416_REQUESTED_RANGE_NOT_SATISFIED: StatusCode = 33;
pub const STATUS_417_EXPECTATION_FAILED: StatusCode = 34;
pub const STATUS_500_INTERNAL_SERVER_ERROR: StatusCode = 35;
pub const STATUS_501_NOT_IMPLEMENTED: StatusCode = 36;
pub const STATUS_502_BAD_GATEWAY: StatusCode = 37;
pub const STATUS_503_SERVICE_UNAVAILABLE: StatusCode = 38;
pub const STATUS_504_GATEWAY_TIME_OUT: StatusCode = 39;
pub const STATUS_505_HTTP_VERSION_NOT_SUPPORTED: StatusCode = 40;
pub const STATUS_308_PERMANENT_REDIRECT: StatusCode = 41;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Ipv4AccessPoint {
    pub use_default_address: crate::base::Boolean,
    pub local_address: crate::base::Ipv4Address,
    pub local_subnet: crate::base::Ipv4Address,
    pub local_port: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Ipv6AccessPoint {
    pub local_address: crate::base::Ipv6Address,
    pub local_port: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union AccessPoint {
    pub ipv4_node: *mut Ipv4AccessPoint,
    pub ipv6_node: *mut Ipv6AccessPoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigData {
    pub http_version: Version,
    pub time_out_millisec: u32,
    pub local_address_is_ipv6: crate::base::Boolean,
    pub access_point: AccessPoint,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RequestData {
    pub method: Method,
    pub url: *mut crate::base::Char16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ConnectRequestData {
    pub base: RequestData,
    pub proxy_url: *mut crate::base::Char16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ResponseData {
    pub status_code: StatusCode,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub field_name: *mut crate::base::Char8,
    pub field_value: *mut crate::base::Char8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union MessageData {
    pub request: *mut RequestData,
    pub response: *mut ResponseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub data: MessageData,
    pub header_count: usize,
    pub headers: *mut Header,
    pub body_length: usize,
    pub body: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub event: crate::base::Event,
    pub status: crate::base::Status,
    pub message: *mut Message,
}

pub type ProtocolGetModeData = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut ConfigData,
) -> crate::base::Status;

pub type ProtocolConfigure = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut ConfigData,
) -> crate::base::Status;

pub type ProtocolRequest = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Token,
) -> crate::base::Status;

pub type ProtocolCancel = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Token,
) -> crate::base::Status;

pub type ProtocolResponse = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Token,
) -> crate::base::Status;

pub type ProtocolPoll = unsafe extern "efiapi" fn(
    *mut Protocol,
) -> crate::base::Status;

#[repr(C)]
pub struct Protocol {
    pub get_mode_data: ProtocolGetModeData,
    pub configure: ProtocolConfigure,
    pub request: ProtocolRequest,
    pub cancel: ProtocolCancel,
    pub response: ProtocolResponse,
    pub poll: ProtocolPoll,
}

#[cfg(test)]
mod test {
    use super::*;
    use core::mem;

    #[test]
    fn proxy_request_and_address_union_layout() {
        let request = mem::MaybeUninit::<ConnectRequestData>::uninit();
        let config = mem::MaybeUninit::<ConfigData>::uninit();
        unsafe {
            assert_eq!(
                core::ptr::addr_of!((*request.as_ptr()).base) as usize,
                request.as_ptr() as usize,
            );
            assert_eq!(
                core::ptr::addr_of!((*request.as_ptr()).proxy_url) as usize
                    - request.as_ptr() as usize,
                mem::size_of::<RequestData>(),
            );
            assert_eq!(
                core::ptr::addr_of!((*config.as_ptr()).access_point) as usize
                    - config.as_ptr() as usize,
                if mem::size_of::<usize>() == 8 { 16 } else { 12 },
            );
        }
    }
}
