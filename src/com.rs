#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use core::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GUID {
    pub Data1: u32,
    pub Data2: u16,
    pub Data3: u16,
    pub Data4: [u8; 8],
}

pub type HRESULT = i32;
pub type ULONG = u32;

// Standard HRESULT values
pub const S_OK: HRESULT = 0;
pub const E_NOINTERFACE: HRESULT = 0x80004002u32 as i32; // 0x80004002 (E_NOINTERFACE)

pub const IID_IUnknown: GUID = GUID {
    Data1: 0x00000000,
    Data2: 0x0000,
    Data3: 0x0000,
    Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

pub const IID_IMiniport: GUID = GUID {
    Data1: 0xB0C1508C,
    Data2: 0x5D1A,
    Data3: 0x11D0,
    Data4: [0x8F, 0x4F, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
};

pub const IID_IMiniportWaveRT: GUID = GUID {
    Data1: 0x0F9FC4D6,
    Data2: 0x6061,
    Data3: 0x4F3C,
    Data4: [0xB1, 0xFC, 0x07, 0x5E, 0x35, 0xF7, 0x96, 0x0A],
};

pub const IID_IMiniportTopology: GUID = GUID {
    Data1: 0xB0C1508D,
    Data2: 0x5D1A,
    Data3: 0x11D0,
    Data4: [0x8F, 0x4F, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
};

pub const IID_IMiniportWaveRTStream: GUID = GUID {
    Data1: 0x000AC9AB,
    Data2: 0xFAAB,
    Data3: 0x4F3D,
    Data4: [0x94, 0x55, 0x6F, 0xF8, 0x30, 0x6A, 0x74, 0xA0],
};

pub const IID_IMiniportWaveRTStreamNotification: GUID = GUID {
    Data1: 0x23759128,
    Data2: 0x96F1,
    Data3: 0x423B,
    Data4: [0xAB, 0x4D, 0x81, 0x63, 0x5B, 0xCF, 0x8C, 0xA1],
};

pub const IID_IMiniportWaveRTInputStream: GUID = GUID {
    Data1: 0xCD8E756A,
    Data2: 0x5FC7,
    Data3: 0x4624,
    Data4: [0x98, 0x4B, 0x2A, 0xF0, 0x29, 0x25, 0xB9, 0x1F],
};

pub const IID_IMiniportWaveRTOutputStream: GUID = GUID {
    Data1: 0x831FC7BC,
    Data2: 0x6347,
    Data3: 0x44BC,
    Data4: [0xB4, 0x7B, 0xC0, 0xC6, 0x57, 0xB5, 0xBF, 0x73],
};

pub const IID_IMiniportAudioSignalProcessing: GUID = GUID {
    Data1: 0x1C158861,
    Data2: 0xB533,
    Data3: 0x4B30,
    Data4: [0x84, 0x65, 0x32, 0x52, 0x43, 0xA9, 0x27, 0x27],
};


#[repr(C)]
pub struct IUnknownVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IUnknown,
        iid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
}

#[repr(C)]
pub struct IUnknown {
    pub lpVtbl: *const IUnknownVtbl,
}

unsafe impl Send for GUID {}
unsafe impl Sync for GUID {}

unsafe impl Send for IUnknownVtbl {}
unsafe impl Sync for IUnknownVtbl {}
