//! REST JSON Structure Protocol
//!
//! Registers converters between JSON resources and native structures.
//!
//! Note: Supported resources embed EDK II's circular doubly linked list node
//! for binary compatibility with the EDK II implementation.

pub const PROTOCOL_GUID: crate::base::Guid = crate::base::Guid::from_fields(
    0xa9a048f6,
    0x48a0,
    0x4714,
    0xb7,
    0xda,
    &[0xa9, 0xad, 0x87, 0xd4, 0xda, 0xc9],
);

pub type ResourceTypeDatatype = *mut crate::base::Char8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceTypeNamespace {
    pub resource_type_name: *mut crate::base::Char8,
    pub major_version: *mut crate::base::Char8,
    pub minor_version: *mut crate::base::Char8,
    pub errata_version: *mut crate::base::Char8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceTypeIdentifier {
    pub namespace: ResourceTypeNamespace,
    pub datatype: ResourceTypeDatatype,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListEntry {
    pub forward_link: *mut ListEntry,
    pub back_link: *mut ListEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Supported {
    pub next_supported_rsrc_interp: ListEntry,
    pub rest_resource_interp: ResourceTypeIdentifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Header {
    pub json_rsrc_identifier: ResourceTypeIdentifier,
    pub json_structure_pointer: *mut core::ffi::c_void,
}

pub type ProtocolToStructure = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut ResourceTypeIdentifier,
    *mut crate::base::Char8,
    *mut *mut Header,
) -> crate::base::Status;
pub type ProtocolToJson = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Header,
    *mut *mut crate::base::Char8,
) -> crate::base::Status;
pub type ProtocolDestoryStructure =
    unsafe extern "efiapi" fn(*mut Protocol, *mut Header) -> crate::base::Status;
pub type ProtocolRegister = unsafe extern "efiapi" fn(
    *mut Protocol,
    *mut Supported,
    Option<ProtocolToStructure>,
    Option<ProtocolToJson>,
    Option<ProtocolDestoryStructure>,
) -> crate::base::Status;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Protocol {
    pub register: ProtocolRegister,
    pub to_structure: ProtocolToStructure,
    pub to_json: ProtocolToJson,
    pub destory_structure: ProtocolDestoryStructure,
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{size_of, MaybeUninit};

    #[test]
    fn supported_resources_embed_edkii_doubly_linked_node() {
        let supported = MaybeUninit::<Supported>::uninit();
        let ptr = supported.as_ptr();
        let offset =
            unsafe { core::ptr::addr_of!((*ptr).rest_resource_interp) as usize - ptr as usize };
        assert_eq!(offset, 2 * size_of::<usize>());
        assert_eq!(size_of::<Supported>(), 7 * size_of::<usize>());
        assert_eq!(size_of::<Header>(), 6 * size_of::<usize>());
    }
}
