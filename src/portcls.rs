use crate::com::{GUID, IUnknown, IUnknownVtbl, HRESULT, ULONG};
use core::ffi::c_void;
use crate::sys_defs::{NTSTATUS, DEVICE_OBJECT, IRP, DRIVER_OBJECT, PCUNICODE_STRING};

// KS Constants
pub const KSPIN_COMMUNICATION_NONE: u32 = 0;
pub const KSPIN_COMMUNICATION_SINK: u32 = 1;
pub const KSPIN_COMMUNICATION_SOURCE: u32 = 2;
pub const KSPIN_COMMUNICATION_BOTH: u32 = 3;
pub const KSPIN_COMMUNICATION_BRIDGE: u32 = 4;

pub const KSPIN_DATAFLOW_IN: u32 = 1;
pub const KSPIN_DATAFLOW_OUT: u32 = 2;

// Common KS GUIDs
pub const KSCATEGORY_AUDIO: GUID = GUID { Data1: 0x6994AD04, Data2: 0x93EF, Data3: 0x11D0, Data4: [0xA3, 0xCC, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };
pub const KSCATEGORY_RENDER: GUID = GUID { Data1: 0x65E8773E, Data2: 0x8F56, Data3: 0x11D0, Data4: [0xA3, 0xB9, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };
pub const KSCATEGORY_CAPTURE: GUID = GUID { Data1: 0x65E8773D, Data2: 0x8F56, Data3: 0x11D0, Data4: [0xA3, 0xB9, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };

/// KSPROPSETID_Pin - Property set for pin properties including jack description
pub const KSPROPSETID_Pin: GUID = GUID { Data1: 0x14C93A2E, Data2: 0x6F50, Data3: 0x11D0, Data4: [0xA3, 0x9A, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };

/// KSPROPSETID_Jack - Property set for jack description properties
pub const KSPROPSETID_Jack: GUID = GUID { Data1: 0x4509F758, Data2: 0xF97A, Data3: 0x11D0, Data4: [0x9A, 0x24, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };

pub const KSNODETYPE_VOLUME: GUID = GUID { Data1: 0x35074820, Data2: 0x234C, Data3: 0x11D0, Data4: [0xB1, 0x43, 0x00, 0x00, 0xC0, 0x10, 0x26, 0x16] };
pub const KSNODETYPE_MUTE: GUID = GUID { Data1: 0x02F1A960, Data2: 0x234D, Data3: 0x11D0, Data4: [0xB1, 0x43, 0x00, 0x00, 0xC0, 0x10, 0x26, 0x16] };
pub const KSNODETYPE_SPEAKER: GUID = GUID { Data1: 0xDFF219E0, Data2: 0xF70F, Data3: 0x11D0, Data4: [0xB9, 0x17, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };
pub const KSNODETYPE_MICROPHONE_ARRAY: GUID = GUID { Data1: 0xDFF219E1, Data2: 0xF70F, Data3: 0x11D0, Data4: [0xB9, 0x17, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };
pub const KSNODETYPE_PEAKMETER: GUID = GUID { Data1: 0xDFF219E2, Data2: 0xF70F, Data3: 0x11D0, Data4: [0xB9, 0x17, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };

/// Audio signal processing mode GUIDs
/// These GUIDs identify the signal processing mode for audio streams
pub const AUDIO_SIGNALPROCESSINGMODE_DEFAULT: GUID = GUID { Data1: 0xC18E2F7A, Data2: 0xEA4B, Data3: 0x4B54, Data4: [0xA8, 0x6A, 0x7E, 0xC4, 0x33, 0x6D, 0x38, 0x4A] };
pub const AUDIO_SIGNALPROCESSINGMODE_RAW: GUID = GUID { Data1: 0x1E3A0792, Data2: 0x8426, Data3: 0x4C85, Data4: [0xA4, 0xF9, 0x84, 0x6D, 0x97, 0xD5, 0x3B, 0x60] };
pub const AUDIO_SIGNALPROCESSINGMODE_VOICE: GUID = GUID { Data1: 0xD7A8A11A, Data2: 0xDA4F, Data3: 0x4C8D, Data4: [0xA1, 0xF8, 0x2C, 0x3E, 0x4D, 0xF6, 0xB8, 0xD8] };

// KSMULTIPLE_ITEM structure for attribute lists
// Used to parse attribute lists containing signal processing mode information
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSMULTIPLE_ITEM {
    pub Count: u32,
    pub Size: u32,
}

/// KSMULTIPLE_ATTRIBUTE - Attribute entry in an attribute list
/// Each attribute contains a GUID and associated data
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSMULTIPLE_ATTRIBUTE {
    pub MultipleItem: KSMULTIPLE_ITEM,
    pub Attribute: GUID,
    // Data follows here (variable size based on MultipleItem.Size)
}

/// KSATTRIBUTE - Base structure for KS attributes
/// Contains the attribute GUID and size information
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSATTRIBUTE {
    pub Size: u32,
    pub Flags: u32,
    pub Attribute: GUID,
}

/// KSATTRIBUTE_AUDIOSIGNALPROCESSING_MODE - Attribute for audio signal processing mode
/// Contains the signal processing mode GUID
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSATTRIBUTE_AUDIOSIGNALPROCESSING_MODE {
    pub Size: u32,
    pub Flags: u32,
    pub Attribute: GUID,
    pub SignalProcessingMode: GUID,
}

/// KSATTRIBUTEID_AUDIOSIGNALPROCESSING_MODE - GUID identifying the signal processing mode attribute
/// This is the attribute ID used to identify audio signal processing mode attributes
pub const KSATTRIBUTEID_AUDIOSIGNALPROCESSING_MODE: GUID = GUID {
    Data1: 0x1DA5A803,
    Data2: 0xD54F,
    Data3: 0x4994,
    Data4: [0xA6, 0x47, 0x37, 0x67, 0x78, 0xE0, 0xB4, 0xC6],
};

pub const CLSID_PORT_WAVE_RT: GUID = GUID { Data1: 0xCC9BE57A, Data2: 0xEB9E, Data3: 0x42B4, Data4: [0x94, 0xFC, 0x0C, 0xAD, 0x3D, 0xBC, 0xE7, 0xFA] };
pub const CLSID_PORT_TOPOLOGY: GUID = GUID { Data1: 0xB4C90A32, Data2: 0x5791, Data3: 0x11D0, Data4: [0x86, 0xF9, 0x00, 0xA0, 0xC9, 0x11, 0xB5, 0x44] };

pub const KSDATAFORMAT_TYPE_AUDIO: GUID = GUID { Data1: 0x73647561, Data2: 0x0000, Data3: 0x0010, Data4: [0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71] };
pub const KSDATAFORMAT_SUBTYPE_PCM: GUID = GUID { Data1: 0x00000001, Data2: 0x0000, Data3: 0x0010, Data4: [0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71] };
pub const KSDATAFORMAT_SPECIFIER_WAVEFORMATEX: GUID = GUID { Data1: 0x05589F81, Data2: 0xC356, Data3: 0x11CE, Data4: [0xBF, 0x01, 0x00, 0xAA, 0x00, 0x55, 0x59, 0x5A] };

#[repr(C)]
pub struct KSDATAFORMAT {
    pub format_size: u32,
    pub flags: u32,
    pub sample_size: u32,
    pub reserved: u32,
    pub major_format: GUID,
    pub sub_format: GUID,
    pub specifier: GUID,
}

#[repr(C)]
pub struct KSDATARANGE_AUDIO {
    pub data_range: KSDATAFORMAT,
    pub maximum_channels: u32,
    pub minimum_bits_per_sample: u32,
    pub maximum_bits_per_sample: u32,
    pub minimum_sample_frequency: u32,
    pub maximum_sample_frequency: u32,
}

// Dummy types for PortCls interfaces we need to define manually
pub type PPORTWAVERT = *mut IPortWaveRT;
pub type PMINIPORTWAVERT = *mut IMiniportWaveRT;
pub type PPORTWAVERTSTREAM = *mut IMiniportWaveRTStream;
pub type PRESOURCELIST = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DEVICE_DESCRIPTION {
    pub Version: u32,
    pub Master: u8,
    pub ScatterGather: u8,
    pub DemandMode: u8,
    pub AutoInitialize: u8,
    pub Dma32BitAddresses: u8,
    pub IgnoreCount: u8,
    pub Reserved1: u8,
    pub Dma64BitAddresses: u8,
    pub BusNumber: u32,
    pub DmaChannel: u32,
    pub InterfaceType: i32, // INTERFACE_TYPE (PCIBus = 5)
    pub DmaWidth: i32,
    pub DmaSpeed: i32,
    pub MaximumLength: u32,
    pub DmaPort: u32,
    pub DmaAddressWidth: u32,
    pub DmaControllerInstance: u32,
    pub DmaRequestLine: u32,
    pub DeviceAddress: i64,
}

pub type PDEVICE_DESCRIPTION = *mut DEVICE_DESCRIPTION; 

#[derive(PartialEq, Clone, Copy, Debug)]
#[repr(C)]
pub enum KsState {
    Stop = 0,
    Acquire = 1,
    Pause = 2,
    Run = 3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub enum MEMORY_CACHING_TYPE {
    MmNonCached = 0,
    MmCached = 1,
    MmWriteCombined = 2,
    MmHardwareCoherentCached = 3,
    MmNonCachedUnorderedWriteCompilerReplace = 4,
    MmNotMapped = 5,
}

pub use crate::sys_defs::PMDL;

#[repr(C)]
pub struct IPortWaveRTVtbl {
    // --- IUnknown (slots 0-2) ---
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IPortWaveRT,
        iid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IPortWaveRT) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IPortWaveRT) -> ULONG,
    // --- IPort (slots 3-6): THESE MUST BE PRESENT for correct vtable alignment! ---
    pub GetDeviceObject: unsafe extern "system" fn(
        This: *mut IPortWaveRT,
    ) -> *mut DEVICE_OBJECT,
    pub GetDevicePowerState: unsafe extern "system" fn(
        This: *mut IPortWaveRT,
        PowerState: *mut u32, // DEVICE_POWER_STATE
    ) -> (),
    pub SetDevicePowerState: unsafe extern "system" fn(
        This: *mut IPortWaveRT,
        PowerState: u32, // DEVICE_POWER_STATE
    ) -> (),
    pub PowerChangeNotify: unsafe extern "system" fn(
        This: *mut IPortWaveRT,
        PowerState: u32, // DEVICE_POWER_STATE
    ) -> (),
    // --- IPortWaveRT (slot 7) ---
    pub Init: unsafe extern "system" fn(
        This: *mut IPortWaveRT,
        DeviceObject: *mut DEVICE_OBJECT,
        Irp: *mut IRP,
        Miniport: *mut IUnknown,
        UnknownAdapter: *mut IUnknown,
        ResourceList: PRESOURCELIST,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IPortWaveRT {
    pub lpVtbl: *const IPortWaveRTVtbl,
}

#[repr(C)]
pub struct IMiniportVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IUnknown,
        iid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub GetDescription: unsafe extern "system" fn(
        This: *mut IMiniport,
        Description: *mut *const PCFILTER_DESCRIPTOR,
    ) -> NTSTATUS,
    pub DataRangeIntersection: unsafe extern "system" fn(
        This: *mut IMiniport,
        PinId: u32,
        DataRange: *mut c_void,
        MatchingDataRange: *mut c_void,
        OutputBufferLength: u32,
        ResultData: *mut c_void,
        ResultDataLength: *mut u32,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IMiniport {
    pub lpVtbl: *const IMiniportVtbl,
}

#[repr(C)]
pub struct IMiniportTopologyVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IUnknown,
        iid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub GetDescription: unsafe extern "system" fn(
        This: *mut IMiniport,
        Description: *mut *const PCFILTER_DESCRIPTOR,
    ) -> NTSTATUS,
    pub DataRangeIntersection: unsafe extern "system" fn(
        This: *mut IMiniport,
        PinId: u32,
        DataRange: *mut c_void,
        MatchingDataRange: *mut c_void,
        OutputBufferLength: u32,
        ResultData: *mut c_void,
        ResultDataLength: *mut u32,
    ) -> NTSTATUS,
    pub Init: unsafe extern "system" fn(
        This: *mut IMiniportTopology,
        UnknownAdapter: *mut IUnknown,
        ResourceList: PRESOURCELIST,
        Port: *mut c_void,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IMiniportTopology {
    pub lpVtbl: *const IMiniportTopologyVtbl,
}

#[repr(C)]
pub struct IMiniportWaveRTVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IUnknown,
        iid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub GetDescription: unsafe extern "system" fn(
        This: *mut IMiniport,
        Description: *mut *const PCFILTER_DESCRIPTOR,
    ) -> NTSTATUS,
    pub DataRangeIntersection: unsafe extern "system" fn(
        This: *mut IMiniport,
        PinId: u32,
        DataRange: *mut c_void,
        MatchingDataRange: *mut c_void,
        OutputBufferLength: u32,
        ResultData: *mut c_void,
        ResultDataLength: *mut u32,
    ) -> NTSTATUS,
    pub Init: unsafe extern "system" fn(
        This: *mut IMiniportWaveRT,
        UnknownAdapter: *mut IUnknown,
        ResourceList: PRESOURCELIST,
        Port: *mut IPortWaveRT,
    ) -> NTSTATUS,
    pub NewStream: unsafe extern "system" fn(
        This: *mut IMiniportWaveRT,
        Stream: *mut PPORTWAVERTSTREAM,
        PortStream: *mut c_void, // PPORTWAVERTSTREAM
        Pin: u32,
        Capture: u8,
        DataFormat: *mut c_void, // PKSDATAFORMAT
    ) -> NTSTATUS,
    pub GetDeviceDescription: unsafe extern "system" fn(
        This: *mut IMiniportWaveRT,
        DeviceDescription: PDEVICE_DESCRIPTION,
    ) -> NTSTATUS,
    pub IsFormatSupported: unsafe extern "system" fn(
        This: *mut IMiniportWaveRT,
        PinId: u32,
        Capture: u8,
        DataFormat: *mut c_void,
    ) -> NTSTATUS,
    pub GetModes: unsafe extern "system" fn(
        This: *mut IMiniportWaveRT,
        PinId: u32,
        NumModes: *mut u32,
        Modes: *mut *mut GUID,
        CurrentMode: *mut GUID,
    ) -> NTSTATUS,
    pub StreamClosed: unsafe extern "system" fn(
        This: *mut IMiniportWaveRT,
        PinId: u32,
        Stream: *mut IMiniportWaveRTStream,
    ) -> NTSTATUS,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KSAUDIO_POSITION {
    pub PlayOffset: u64,
    pub WriteOffset: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KSRTAUDIO_HWLATENCY {
    pub FifoSize: u32,
    pub ChipsetDelay: u32,
    pub CodecDelay: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KSRTAUDIO_HWREGISTER {
    pub Register: *mut c_void,
    pub Width: u32,
    pub Numerator: u32,
    pub Denominator: u32,
    pub Accuracy: u32,
}

#[repr(C)]
pub struct IMiniportWaveRTStreamVtbl {
    pub base: IUnknownVtbl,
    pub SetFormat: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        DataFormat: *mut c_void, // PKSDATAFORMAT
    ) -> NTSTATUS,
    pub SetState: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        State: KsState,
    ) -> NTSTATUS,
    pub GetPosition: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        Position: *mut KSAUDIO_POSITION,
    ) -> NTSTATUS,
    pub AllocateAudioBuffer: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        RequestedSize: u32,
        AudioBufferMdl: *mut PMDL,
        ActualSize: *mut u32,
        OffsetFromFirstPage: *mut u32,
        CacheType: *mut MEMORY_CACHING_TYPE,
    ) -> NTSTATUS,
    pub FreeAudioBuffer: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        AudioBufferMdl: PMDL,
        BufferSize: u32,
    ) -> (),
    pub GetHWLatency: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        hwLatency: *mut KSRTAUDIO_HWLATENCY,
    ) -> (),
    pub GetPositionRegister: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        Register: *mut KSRTAUDIO_HWREGISTER,
    ) -> NTSTATUS,
    pub GetClockRegister: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        Register: *mut KSRTAUDIO_HWREGISTER,
    ) -> NTSTATUS,
    pub GetPresentationPosition: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStream,
        PresentationPosition: *mut KSAUDIO_PRESENTATION_POSITION,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IMiniportWaveRTStream {
    pub lpVtbl: *const IMiniportWaveRTStreamVtbl,
}

#[repr(C)]
pub struct IMiniportWaveRTStreamNotificationVtbl {
    pub base: IMiniportWaveRTStreamVtbl,
    pub AllocateBufferWithNotification: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStreamNotification,
        NotificationCount: u32,
        RequestedSize: u32,
        AudioBufferMdl: *mut PMDL,
        ActualSize: *mut u32,
        OffsetFromFirstPage: *mut u32,
        CacheType: *mut MEMORY_CACHING_TYPE,
    ) -> NTSTATUS,
    pub FreeBufferWithNotification: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStreamNotification,
        AudioBufferMdl: PMDL,
        BufferSize: u32,
    ),
    pub RegisterNotificationEvent: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStreamNotification,
        NotificationEvent: *mut c_void,
    ) -> NTSTATUS,
    pub UnregisterNotificationEvent: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTStreamNotification,
        NotificationEvent: *mut c_void,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IMiniportWaveRTStreamNotification {
    pub lpVtbl: *const IMiniportWaveRTStreamNotificationVtbl,
}

#[repr(C)]
pub struct IMiniportWaveRTInputStreamVtbl {
    pub base: IUnknownVtbl,
    pub GetReadPacket: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTInputStream,
        PacketNumber: *mut u32,
        Flags: *mut u32,
        PerformanceCounterValue: *mut u64,
        MoreData: *mut i32,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IMiniportWaveRTInputStream {
    pub lpVtbl: *const IMiniportWaveRTInputStreamVtbl,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSAUDIO_PRESENTATION_POSITION {
    pub u64PositionInBlocks: u64,
    pub u64QPCPosition: u64,
}

#[repr(C)]
pub struct IMiniportWaveRTOutputStreamVtbl {
    pub base: IUnknownVtbl,
    pub SetWritePacket: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTOutputStream,
        PacketNumber: u32,
        Flags: u32,
        EosPacketLength: u32,
    ) -> NTSTATUS,
    pub GetOutputStreamPresentationPosition: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTOutputStream,
        pPresentationPosition: *mut KSAUDIO_PRESENTATION_POSITION,
    ) -> NTSTATUS,
    pub GetPacketCount: unsafe extern "system" fn(
        This: *mut IMiniportWaveRTOutputStream,
        pPacketCount: *mut u32,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IMiniportWaveRTOutputStream {
    pub lpVtbl: *const IMiniportWaveRTOutputStreamVtbl,
}


#[repr(C)]
pub struct IMiniportWaveRT {
    pub lpVtbl: *const IMiniportWaveRTVtbl,
}

// ---------------------------------------------------------
// Topology Structures
// ---------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCPIN_DESCRIPTOR {
    pub max_global_instance_count: u32,
    pub max_filter_instance_count: u32,
    pub min_filter_instance_count: u32,
    pub automation_table: *const c_void,
    pub ks_pin_descriptor: KSPIN_DESCRIPTOR,
}

unsafe impl Sync for PCPIN_DESCRIPTOR {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KSPIN_DESCRIPTOR {
    pub interfaces_count: u32,
    pub interfaces: *const c_void,
    pub mediums_count: u32,
    pub mediums: *const c_void,
    pub data_ranges_count: u32,
    pub data_ranges: *const *const c_void,
    pub data_flow: u32,
    pub communication: u32,
    pub category: *const GUID,
    pub name: *const GUID,
    pub reserved: u64,
}

unsafe impl Sync for KSPIN_DESCRIPTOR {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCNODE_DESCRIPTOR {
    pub flags: u32,
    pub automation_table: *const c_void,
    pub node_type: *const GUID,
    pub name: *const GUID,
}

unsafe impl Sync for PCNODE_DESCRIPTOR {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCCONNECTION_DESCRIPTOR {
    pub from_node: u32,
    pub from_pin: u32,
    pub to_node: u32,
    pub to_pin: u32,
}

unsafe impl Sync for PCCONNECTION_DESCRIPTOR {}

pub const PCFILTER_NODE: u32 = 0xFFFFFFFF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PCFILTER_DESCRIPTOR {
    pub version: u32,
    pub automation_table: *const c_void,
    pub pin_size: u32,
    pub pin_count: u32,
    pub pins: *const PCPIN_DESCRIPTOR,
    pub node_size: u32,
    pub node_count: u32,
    pub nodes: *const PCNODE_DESCRIPTOR,
    pub connection_count: u32,
    pub connections: *const PCCONNECTION_DESCRIPTOR,
    pub category_count: u32,
    pub categories: *const GUID,
}

unsafe impl Sync for PCFILTER_DESCRIPTOR {}

// ---------------------------------------------------------
// Property Structures
// ---------------------------------------------------------

/// KSPROPERTY - Kernel Streaming property structure
/// Reference: https://docs.microsoft.com/en-us/windows-hardware/drivers/stream/ksproperties
#[repr(C)]
pub struct KSPROPERTY {
    pub set: GUID,
    pub id: u32,
    pub flags: u32,
    pub NodeId: u32,      // Node identifier for topology properties
    pub Channel: u32,     // Channel number for multi-channel properties
}

pub type PFNKSHANDLER = unsafe extern "system" fn(
    DeviceObject: *mut DEVICE_OBJECT,
    Irp: *mut IRP,
    Property: *const KSPROPERTY,
    Data: *mut c_void,
) -> NTSTATUS;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KSPROPERTY_ITEM {
    pub property_id: u32,
    pub get_property_handler: Option<PFNKSHANDLER>,
    pub min_property: u32,
    pub min_parameters: u32,
    pub set_property_handler: Option<PFNKSHANDLER>,
    pub values: *const c_void,
    pub relations_count: u32,
    pub relations: *const c_void,
    pub support_handler: Option<PFNKSHANDLER>,
    pub serialized_size: u32,
}

unsafe impl Sync for KSPROPERTY_ITEM {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KSPROPERTY_SET {
    pub set: *const GUID,
    pub properties_count: u32,
    pub property_item: *const KSPROPERTY_ITEM,
    pub fast_io_count: u32,
    pub fast_io_dispatch: *const c_void,
}

unsafe impl Sync for KSPROPERTY_SET {}

pub const KSPROPERTY_TYPE_GET: u32 = 0x00000001;
pub const KSPROPERTY_TYPE_SET: u32 = 0x00000002;
pub const KSPROPERTY_TYPE_BASICSUPPORT: u32 = 0x00000200;
pub const KSPROPERTY_TYPE_TOPOLOGY: u32 = 0x10000000;

pub const KSPROPERTY_AUDIO_VOLUMELEVEL: u32 = 1;
pub const KSPROPERTY_AUDIO_MUTE: u32 = 2;
pub const KSPROPERTY_AUDIO_MUX_SOURCE: u32 = 5;
pub const KSPROPERTY_AUDIO_PEAKMETER: u32 = 6;

// Jack description property
pub const KSPROPERTY_JACK_DESCRIPTION: u32 = 0x12;
// Jack description2 property - use 0x13 for KSPROPERTY_JACK_DESCRIPTION2
pub const KSPROPERTY_JACK_DESCRIPTION2: u32 = 0x13;

// Connection types
pub const JACKDESC_UNDEFINED: u32 = 0;
pub const JACKDESC_3_5MM: u32 = 1;
pub const JACKDESC_6_35MM: u32 = 2;
pub const JACKDESC_XLR: u32 = 3;
pub const JACKDESC_RJ11: u32 = 4;
pub const JACKDESC_1394: u32 = 5;
pub const JACKDESC_XBOX: u32 = 6;
pub const JACKDESC_3_5MM_DIFFERENTIAL: u32 = 7;
pub const JACKDESC_2_5MM: u32 = 8;
pub const JACKDESC_OPTICAL: u32 = 9;
pub const JACKDESC_HDMI: u32 = 10;
pub const JACKDESC_DISPLAYPORT: u32 = 11;
pub const JACKDESC_USB: u32 = 12;

// Generic locations
pub const JACKDESC_GEN_LOCATION_HIDDEN: u32 = 0;
pub const JACKDESC_GEN_LOCATION_INSIDE_CHASSIS: u32 = 1;
pub const JACKDESC_GEN_LOCATION_EXTERNAL: u32 = 2;

// Geometric locations
pub const JACKDESC_GEO_TOP: u32 = 0;
pub const JACKDESC_GEO_BOTTOM: u32 = 1;
pub const JACKDESC_GEO_FRONT: u32 = 2;
pub const JACKDESC_GEO_BACK: u32 = 3;
pub const JACKDESC_GEO_LEFT: u32 = 4;
pub const JACKDESC_GEO_RIGHT: u32 = 5;
pub const JACKDESC_GEO_TOP_LEFT: u32 = 6;
pub const JACKDESC_GEO_TOP_RIGHT: u32 = 7;
pub const JACKDESC_GEO_BOTTOM_LEFT: u32 = 8;
pub const JACKDESC_GEO_BOTTOM_RIGHT: u32 = 9;

// Port IDs
pub const JACKDESC_PORT_KEYBOARD: u32 = 0;
pub const JACKDESC_PORT_MOUSE: u32 = 1;
pub const JACKDESC_PORT_SPEAKER: u32 = 2;
pub const JACKDESC_PORT_LINE_IN: u32 = 3;
pub const JACKDESC_PORT_CD: u32 = 4;
pub const JACKDESC_PORT_MODEM: u32 = 5;
pub const JACKDESC_PORT_WAVE: u32 = 6;
pub const JACKDESC_PORT_AUX: u32 = 7;
pub const JACKDESC_PORT_NARRATOR: u32 = 8;
pub const JACKDESC_PORT_HEADSET: u32 = 9;

// Channel mappings for speakers
pub const SPEAKER_FRONT_LEFT: u32 = 0x1;
pub const SPEAKER_FRONT_RIGHT: u32 = 0x2;
pub const SPEAKER_FRONT_CENTER: u32 = 0x4;
pub const SPEAKER_LOW_FREQUENCY: u32 = 0x8;
pub const SPEAKER_BACK_LEFT: u32 = 0x10;
pub const SPEAKER_BACK_RIGHT: u32 = 0x20;
pub const SPEAKER_FRONT_LEFT_OF_CENTER: u32 = 0x40;
pub const SPEAKER_FRONT_RIGHT_OF_CENTER: u32 = 0x80;
pub const SPEAKER_BACK_CENTER: u32 = 0x100;
pub const SPEAKER_SIDE_LEFT: u32 = 0x200;
pub const SPEAKER_SIDE_RIGHT: u32 = 0x400;
pub const SPEAKER_TOP_CENTER: u32 = 0x800;
pub const SPEAKER_TOP_FRONT_LEFT: u32 = 0x1000;
pub const SPEAKER_TOP_FRONT_CENTER: u32 = 0x2000;
pub const SPEAKER_TOP_FRONT_RIGHT: u32 = 0x4000;
pub const SPEAKER_TOP_BACK_LEFT: u32 = 0x8000;
pub const SPEAKER_TOP_BACK_CENTER: u32 = 0x10000;
pub const SPEAKER_TOP_BACK_RIGHT: u32 = 0x20000;

// Jack capabilities
pub const JACKDESC2_CAP_DYNAMIC: u32 = 0x00000001;
pub const JACKDESC2_CAP_GROUND: u32 = 0x00000002;
pub const JACKDESC2_CAP_RING: u32 = 0x00000004;
pub const JACKDESC2_CAP_SLEEVE: u32 = 0x00000008;
pub const JACKDESC2_CAP_NUMSPEAKERS: u32 = 0x00000010;
pub const JACKDESC2_CAP_SUBwoofer: u32 = 0x00000020;
pub const JACKDESC2_CAP_HANDSET: u32 = 0x00000040;
pub const JACKDESC2_CAP_HEADSET: u32 = 0x00000080;
pub const JACKDESC2_CAP_HEADPHONE: u32 = 0x00000100;
pub const JACKDESC2_CAP_SPDIF: u32 = 0x00000200;
pub const JACKDESC2_CAP_XBOX: u32 = 0x00000400;
pub const JACKDESC2_CAP_STEREO_MIC: u32 = 0x00000800;
pub const JACKDESC2_CAP_MEMORY: u32 = 0x00001000;
pub const JACKDESC2_CAP_EMBEDDED_UNDEFINED: u32 = 0x00002000;
pub const JACKDESC2_CAP_EMBEDDED_HDMI: u32 = 0x00004000;
pub const JACKDESC2_CAP_EMBEDDED_DISPLAYPORT: u32 = 0x00008000;
pub const JACKDESC2_CAP_RESERVED1: u32 = 0x00010000;
pub const JACKDESC2_CAP_RESERVED2: u32 = 0x00020000;
pub const JACKDESC2_CAP_ALL: u32 = 0x0003FFFF;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KSAUTOMATION_TABLE {
    pub property_sets_count: u32,
    pub property_item_size: u32,
    pub property_sets: *const KSPROPERTY_SET,
    pub method_sets_count: u32,
    pub method_item_size: u32,
    pub method_sets: *const c_void,
    pub event_sets_count: u32,
    pub event_item_size: u32,
    pub event_sets: *const c_void,
    pub fast_io_table: *const c_void,
}

unsafe impl Sync for KSAUTOMATION_TABLE {}

// ---------------------------------------------------------
// Jack Description Structures
// ---------------------------------------------------------

/// KSJACK_DESCRIPTION - Describes the capabilities and state of an audio jack
/// Used by KSPROPERTY_JACK_DESCRIPTION property handler
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSJACK_DESCRIPTION {
    /// Channel mapping for the jack (SPEAKER_* constants)
    pub ChannelMapping: u32,
    /// RGB color value for the jack
    pub Color: u32,
    /// Physical connection type (JACKDESC_* constants)
    pub ConnectionType: u32,
    /// Geometric location on the device (JACKDESC_GEO_* constants)
    pub GeoLocation: u32,
    /// General location (JACKDESC_GEN_* constants)
    pub GenLocation: u32,
    /// Port identification
    pub PortId: u32,
    /// Whether the jack is currently connected
    pub IsConnected: u32,
    /// Reserved for future use
    pub Reserved: [u32; 6],
}

/// KSJACK_DESCRIPTION2 - Extended jack description with capabilities
/// Used by KSPROPERTY_JACK_DESCRIPTION2 property handler
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSJACK_DESCRIPTION2 {
    /// Jack capabilities (JACKDESC2_CAP_* constants)
    pub JackCapabilities: u32,
}
unsafe extern "system" {
    pub fn PcInitializeAdapterDriver(
        DriverObject: *mut DRIVER_OBJECT,
        RegistryPath: PCUNICODE_STRING,
        AddDevice: PDRIVER_ADD_DEVICE,
    ) -> NTSTATUS;
    pub fn PcAddAdapterDevice(
        DriverObject: *mut DRIVER_OBJECT,
        PhysicalDeviceObject: *mut DEVICE_OBJECT,
        StartDevice: PFNSTARTDEVICE,
        MaxInterfaces: u32,
        DeviceExtensionSize: u32,
    ) -> NTSTATUS;

    pub fn PcNewPort(
        OutPort: *mut *mut IUnknown,
        ClassId: *const GUID,
    ) -> NTSTATUS;

    pub fn PcNewMiniport(
        OutMiniport: *mut *mut IUnknown,
        ClassId: *const GUID,
    ) -> NTSTATUS;

    pub fn PcRegisterSubdevice(
        DeviceObject: *mut DEVICE_OBJECT,
        Name: *const u16,
        UnknownPort: *mut IUnknown,
    ) -> NTSTATUS;

    pub fn PcRegisterPhysicalConnection(
        DeviceObject: *mut DEVICE_OBJECT,
        FromUnknown: *mut IUnknown,
        FromPin: u32,
        ToUnknown: *mut IUnknown,
        ToPin: u32,
    ) -> NTSTATUS;
}

pub type PDRIVER_ADD_DEVICE = unsafe extern "system" fn(
    DriverObject: *mut DRIVER_OBJECT,
    PhysicalDeviceObject: *mut DEVICE_OBJECT,
) -> NTSTATUS;

pub type PFNSTARTDEVICE = unsafe extern "system" fn(
    DeviceObject: *mut DEVICE_OBJECT,
    Irp: *mut IRP,
    ResourceList: PRESOURCELIST,
) -> NTSTATUS;

// ---------------------------------------------------------
// IMiniportAudioSignalProcessing Interface
// ---------------------------------------------------------

pub type PVOID = *mut c_void;
pub type PULONG = *mut u32;
pub type PKSMULTIPLE_ITEM = *mut KSMULTIPLE_ITEM;

/// IMiniportAudioSignalProcessing vtable
/// This interface allows the audio engine to query supported signal processing modes
#[repr(C)]
pub struct IMiniportAudioSignalProcessingVtbl {
    pub QueryInterface: unsafe extern "system" fn(
        This: *mut IUnknown,
        iid: *const GUID,
        ppvObject: *mut *mut c_void,
    ) -> HRESULT,
    pub AddRef: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub Release: unsafe extern "system" fn(This: *mut IUnknown) -> ULONG,
    pub GetDescription: unsafe extern "system" fn(
        This: *mut IMiniport,
        Description: *mut *const PCFILTER_DESCRIPTOR,
    ) -> NTSTATUS,
    pub DataRangeIntersection: unsafe extern "system" fn(
        This: *mut IMiniport,
        PinId: u32,
        DataRange: *mut c_void,
        MatchingDataRange: *mut c_void,
        OutputBufferLength: u32,
        ResultData: *mut c_void,
        ResultDataLength: *mut u32,
    ) -> NTSTATUS,
    pub Init: unsafe extern "system" fn(
        This: *mut IMiniport,
        UnknownAdapter: *mut IUnknown,
        ResourceList: PRESOURCELIST,
        Port: *mut c_void,
    ) -> NTSTATUS,
    pub GetModes: unsafe extern "system" fn(
        This: *mut IMiniportAudioSignalProcessing,
        OutputBuffer: PVOID,
        OutputBufferLength: ULONG,
        ReturnBufferLength: PULONG,
    ) -> NTSTATUS,
}

#[repr(C)]
pub struct IMiniportAudioSignalProcessing {
    pub lpVtbl: *const IMiniportAudioSignalProcessingVtbl,
}
