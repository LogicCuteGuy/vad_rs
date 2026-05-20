use crate::com::{GUID, IUnknown, IUnknownVtbl, S_OK, E_NOINTERFACE, ULONG, HRESULT, IID_IUnknown, IID_IMiniport, IID_IMiniportTopology};
use crate::portcls::{
    IMiniport, IMiniportVtbl, IMiniportTopology, IMiniportTopologyVtbl,
    PCFILTER_DESCRIPTOR, PRESOURCELIST, PCPIN_DESCRIPTOR, PCNODE_DESCRIPTOR,
    PCCONNECTION_DESCRIPTOR, KSPIN_DESCRIPTOR, PCFILTER_NODE,
    KSCATEGORY_AUDIO, KSCATEGORY_CAPTURE, KSNODETYPE_VOLUME, KSNODETYPE_MUTE,
    KSNODETYPE_PEAKMETER, KSNODETYPE_SPEAKER, KSNODETYPE_MICROPHONE_ARRAY,
    KSPIN_DATAFLOW_IN, KSPIN_DATAFLOW_OUT,
    KSPIN_COMMUNICATION_BRIDGE, KSPIN_COMMUNICATION_SINK,
    KSPROPERTY, KSPROPERTY_ITEM, KSPROPERTY_SET, KSAUTOMATION_TABLE,
    KSPROPERTY_TYPE_GET, KSPROPERTY_TYPE_SET,
    KSPROPERTY_AUDIO_VOLUMELEVEL, KSPROPERTY_AUDIO_MUTE, KSPROPERTY_AUDIO_PEAKMETER,
    KSPROPERTY_AUDIO_MUX_SOURCE, KSPROPERTY_JACK_DESCRIPTION, KSPROPERTY_JACK_DESCRIPTION2,
};
use crate::sys_defs::{NTSTATUS, STATUS_SUCCESS, STATUS_NO_MATCH, DEVICE_OBJECT, IRP};
use core::ffi::c_void;

// KSJACK_DESCRIPTION2 structure - describes jack capabilities and presence detection
// Reference: https://docs.microsoft.com/en-us/windows-hardware/drivers/audio/ksjack-description2
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSJACK_DESCRIPTION2 {
    pub ChannelMapping: u32,      // Speaker channel mapping
    pub Color: u32,               // Jack color
    pub ConnectionType: u32,      // Type of connection
    pub GeoLocation: u32,         // Geographic location
    pub GenLocation: u32,         // General location
    pub PortConnection: u32,      // Port connection type
    pub IsConnected: u32,         // Whether jack is connected
    pub PresenceSupport: u32,     // Presence detect capability flags
    pub InvertedStateMask: u32,   // Inverted state mask
}

// Jack presence detect capability flags
pub const JACKDESC2_PRESENCE_DETECT_CAPABLE: u32 = 0x00000001;
pub const JACKDESC2_DYNAMIC_FORMAT_CHANGE_CAPABLE: u32 = 0x00000002;

// Connection types for virtual audio device
pub const JACKDESC2_CONNTYPE_3_5MM: u32 = 0x00000001;
pub const JACKDESC2_CONNTYPE_OTHER: u32 = 0x0000000A;

// Geographic locations
pub const JACKDESC2_LOC_REAR: u32 = 0x00000001;  // Rear panel
pub const JACKDESC2_LOC_TOP: u32 = 0x00000002;   // Top panel
pub const JACKDESC2_LOC_FRONT: u32 = 0x00000003; // Front panel
pub const JACKDESC2_LOC_LEFT: u32 = 0x00000004;
pub const JACKDESC2_LOC_RIGHT: u32 = 0x00000005;
pub const JACKDESC2_LOC_VIRTUAL: u32 = 0x0000000A; // Virtual device

// General locations
pub const JACKDESC2_GEN_LOCATION_PC: u32 = 0x00000001; // PC chassis
pub const JACKDESC2_GEN_LOCATION_EXTERNAL: u32 = 0x00000002; // External

// Port connections
pub const JACKDESC2_PORT_CONNECTION_NONE: u32 = 0x00000000;
pub const JACKDESC2_PORT_CONNECTION_MINI: u32 = 0x00000001; // Mini-phone
pub const JACKDESC2_PORT_CONNECTION_OTHER: u32 = 0x0000000A;

// Channel mappings for stereo
pub const JACKDESC2_CHANNEL_LEFT: u32 = 0x00000001;
pub const JACKDESC2_CHANNEL_RIGHT: u32 = 0x00000002;
pub const JACKDESC2_CHANNEL_STEREO: u32 = 0x00000003;

// Jack colors
pub const JACKDESC2_COLOR_BLACK: u32 = 0x00000000;
pub const JACKDESC2_COLOR_GREEN: u32 = 0x00000001;
pub const JACKDESC2_COLOR_ORANGE: u32 = 0x00000002;
pub const JACKDESC2_COLOR_BLUE: u32 = 0x00000004;

// KSJACK_DESCRIPTION structure - Original jack description structure
// Used by KSPROPERTY_JACK_DESCRIPTION property handler
// Reference: https://docs.microsoft.com/en-us/windows-hardware/drivers/audio/ksjack-description
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct KSJACK_DESCRIPTION {
    pub ChannelMapping: u32,      // Speaker channel mapping
    pub Color: u32,               // Jack color (RGB)
    pub ConnectionType: u32,      // Type of connection (3.5mm, etc.)
    pub GeoLocation: u32,         // Geographic location on device
    pub GenLocation: u32,         // General location (internal/external)
    pub PortId: u32,              // Port identification
    pub IsConnected: u32,         // Whether jack is connected
    pub Reserved: [u32; 6],       // Reserved for future use
}

// Static KSJACK_DESCRIPTION structures for speaker and microphone
static mut SPEAKER_JACK_DESC: KSJACK_DESCRIPTION = KSJACK_DESCRIPTION {
    ChannelMapping: JACKDESC_CHANNEL_STEREO,  // Front left + front right
    Color: JACKDESC_COLOR_GREEN,              // Green for speakers
    ConnectionType: JACKDESC_CONNTYPE_OTHER,  // Virtual device
    GeoLocation: JACKDESC_LOC_VIRTUAL,        // Virtual location
    GenLocation: JACKDESC_GEN_LOCATION_PC,    // PC internal
    PortId: JACKDESC_PORT_SPEAKER,            // Speaker port
    IsConnected: 1,                           // Virtual device always "connected"
    Reserved: [0; 6],
};

static mut MIC_JACK_DESC: KSJACK_DESCRIPTION = KSJACK_DESCRIPTION {
    ChannelMapping: JACKDESC_CHANNEL_STEREO,  // Stereo microphone array
    Color: JACKDESC_COLOR_PINK,               // Pink for microphone
    ConnectionType: JACKDESC_CONNTYPE_OTHER,  // Virtual device
    GeoLocation: JACKDESC_LOC_VIRTUAL,        // Virtual location
    GenLocation: JACKDESC_GEN_LOCATION_PC,    // PC internal
    PortId: JACKDESC_PORT_MICROPHONE,         // Microphone port
    IsConnected: 1,                           // Virtual device always "connected"
    Reserved: [0; 6],
};

// KSPROPSETID_Pin GUID for jack description properties
pub const KSPROPSETID_Pin: GUID = GUID { Data1: 0xA14F835E, Data2: 0xF8CA, Data3: 0x11DD, Data4: [0xA8, 0x18, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };

// KSPROPSETID_Jack GUID for jack description properties
pub const KSPROPSETID_Jack: GUID = GUID { Data1: 0x4509F758, Data2: 0xF97A, Data3: 0x11D0, Data4: [0x9A, 0x24, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };

// Connection types for virtual audio device
pub const JACKDESC_CONNTYPE_3_5MM: u32 = 0x00000001;
pub const JACKDESC_CONNTYPE_OTHER: u32 = 0x0000000A;

// Geographic locations
pub const JACKDESC_LOC_REAR: u32 = 0x00000001;
pub const JACKDESC_LOC_FRONT: u32 = 0x00000003;
pub const JACKDESC_LOC_VIRTUAL: u32 = 0x0000000A;

// General locations
pub const JACKDESC_GEN_LOCATION_PC: u32 = 0x00000001;
pub const JACKDESC_GEN_LOCATION_EXTERNAL: u32 = 0x00000002;

// Port IDs
pub const JACKDESC_PORT_SPEAKER: u32 = 0x00000002;
pub const JACKDESC_PORT_MICROPHONE: u32 = 0x00000006;

// Channel mappings for stereo speakers
pub const JACKDESC_CHANNEL_STEREO: u32 = 0x00000003;

// Jack colors
pub const JACKDESC_COLOR_GREEN: u32 = 0x00000000;  // Speaker green
pub const JACKDESC_COLOR_PINK: u32 = 0x00000001;   // Microphone pink

#[repr(C)]
pub struct RustMiniportTopology {
    pub lpVtbl: *const IMiniportTopologyVtbl,
    pub ref_count: core::sync::atomic::AtomicU32,
    pub device_type: crate::shared::DeviceType,
}

static SPEAKER_MINIPORT_PINS: [PCPIN_DESCRIPTOR; 2] = [
    // Pin 0: KSPIN_TOPO_WAVEOUT_SOURCE (System WaveRT Render Bridge Input)
    PCPIN_DESCRIPTOR {
        max_global_instance_count: 0,
        max_filter_instance_count: 0,
        min_filter_instance_count: 0,
        automation_table: core::ptr::null(),
        ks_pin_descriptor: KSPIN_DESCRIPTOR {
            interfaces_count: 0,
            interfaces: core::ptr::null(),
            mediums_count: 0,
            mediums: core::ptr::null(),
            data_ranges_count: 0,
            data_ranges: core::ptr::null(),
            data_flow: KSPIN_DATAFLOW_IN,
            communication: KSPIN_COMMUNICATION_BRIDGE,
            category: &KSCATEGORY_AUDIO,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
    // Pin 1: KSPIN_TOPO_LINEOUT_DEST (Physical Out - Speaker)
    PCPIN_DESCRIPTOR {
        max_global_instance_count: 0,
        max_filter_instance_count: 0,
        min_filter_instance_count: 0,
        automation_table: core::ptr::null(),
        ks_pin_descriptor: KSPIN_DESCRIPTOR {
            interfaces_count: 0,
            interfaces: core::ptr::null(),
            mediums_count: 0,
            mediums: core::ptr::null(),
            data_ranges_count: 0,
            data_ranges: core::ptr::null(),
            data_flow: KSPIN_DATAFLOW_OUT,
            communication: KSPIN_COMMUNICATION_BRIDGE,
            category: &KSNODETYPE_SPEAKER,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
];

static MIC_MINIPORT_PINS: [PCPIN_DESCRIPTOR; 2] = [
    // Pin 0: KSPIN_TOPO_MIC_ELEMENTS (Physical In - Mic Array)
    PCPIN_DESCRIPTOR {
        max_global_instance_count: 0,
        max_filter_instance_count: 0,
        min_filter_instance_count: 0,
        automation_table: core::ptr::null(),
        ks_pin_descriptor: KSPIN_DESCRIPTOR {
            interfaces_count: 0,
            interfaces: core::ptr::null(),
            mediums_count: 0,
            mediums: core::ptr::null(),
            data_ranges_count: 0,
            data_ranges: core::ptr::null(),
            data_flow: KSPIN_DATAFLOW_IN,
            communication: KSPIN_COMMUNICATION_BRIDGE,
            category: &KSNODETYPE_MICROPHONE_ARRAY,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
    // Pin 1: KSPIN_TOPO_BRIDGE (System WaveRT Capture Bridge Output)
    PCPIN_DESCRIPTOR {
        max_global_instance_count: 0,
        max_filter_instance_count: 0,
        min_filter_instance_count: 0,
        automation_table: core::ptr::null(),
        ks_pin_descriptor: KSPIN_DESCRIPTOR {
            interfaces_count: 0,
            interfaces: core::ptr::null(),
            mediums_count: 0,
            mediums: core::ptr::null(),
            data_ranges_count: 0,
            data_ranges: core::ptr::null(),
            data_flow: KSPIN_DATAFLOW_OUT,
            communication: KSPIN_COMMUNICATION_BRIDGE,
            category: &KSCATEGORY_AUDIO,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
];

static mut VOLUME_LEVEL: i32 = 0;
static mut MUTE_ARRAY: [i32; 2] = [0, 0]; // Per-channel mute state (stereo: left, right)
static mut PEAK_METER_ARRAY: [i32; 2] = [0x8000, 0x8000]; // Per-channel peak meter (0x0000 to 0xFFFF)
static mut MUX_SOURCE: i32 = 0; // Current MUX source selection (0 = first source)

// Static jack description2 structures for speaker and microphone
static mut SPEAKER_JACK_DESC2: KSJACK_DESCRIPTION2 = KSJACK_DESCRIPTION2 {
    ChannelMapping: JACKDESC2_CHANNEL_STEREO,
    Color: JACKDESC2_COLOR_GREEN,
    ConnectionType: JACKDESC2_CONNTYPE_OTHER,
    GeoLocation: JACKDESC2_LOC_VIRTUAL,
    GenLocation: JACKDESC2_GEN_LOCATION_PC,
    PortConnection: JACKDESC2_PORT_CONNECTION_OTHER,
    IsConnected: 1, // Virtual device is always "connected"
    PresenceSupport: JACKDESC2_PRESENCE_DETECT_CAPABLE,
    InvertedStateMask: 0,
};

static mut MIC_JACK_DESC2: KSJACK_DESCRIPTION2 = KSJACK_DESCRIPTION2 {
    ChannelMapping: JACKDESC2_CHANNEL_STEREO,
    Color: JACKDESC2_COLOR_BLUE,
    ConnectionType: JACKDESC2_CONNTYPE_OTHER,
    GeoLocation: JACKDESC2_LOC_VIRTUAL,
    GenLocation: JACKDESC2_GEN_LOCATION_PC,
    PortConnection: JACKDESC2_PORT_CONNECTION_OTHER,
    IsConnected: 1, // Virtual device is always "connected"
    PresenceSupport: JACKDESC2_PRESENCE_DETECT_CAPABLE,
    InvertedStateMask: 0,
};

/// Handler for KSPROPERTY_JACK_DESCRIPTION property requests
/// Returns KSJACK_DESCRIPTION structure describing jack capabilities
/// For virtual audio devices, returns virtual speaker or microphone jack info
unsafe extern "system" fn jack_description_handler(
    _device_object: *mut DEVICE_OBJECT,
    _irp: *mut IRP,
    property: *const KSPROPERTY,
    data: *mut c_void,
) -> NTSTATUS {
    let prop = unsafe { &*property };

    // Only support GET requests
    if prop.flags & KSPROPERTY_TYPE_GET == 0 {
        return STATUS_SUCCESS;
    }

    // Get the pin ID from the property (low 16 bits of the node/instance ID)
    let pin_id = (prop.NodeId as usize) & 0xFFFF;

    // For virtual devices, we have one jack per device (pin 0 for output, pin 0 for input)
    // Return the appropriate jack description based on pin ID
    let jack_desc: *mut KSJACK_DESCRIPTION = data as *mut KSJACK_DESCRIPTION;

    if pin_id == 0 {
        // Pin 0 - return speaker jack description
        unsafe { *jack_desc = SPEAKER_JACK_DESC; }
        crate::dbg_print!("Topology::JackDescription GET for pin 0 (Speaker)");
    } else {
        // For other pins, return the microphone jack description
        unsafe { *jack_desc = MIC_JACK_DESC; }
        crate::dbg_print!("Topology::JackDescription GET for pin {} (Microphone)", pin_id);
    }

    STATUS_SUCCESS
}

/// Handler for KSPROPERTY_JACK_DESCRIPTION2 property requests
/// Returns KSJACK_DESCRIPTION2 structure describing jack capabilities
/// For virtual audio devices, indicates software handling and presence detect capability
unsafe extern "system" fn jack_description2_handler(
    _device_object: *mut DEVICE_OBJECT,
    _irp: *mut IRP,
    property: *const KSPROPERTY,
    data: *mut c_void,
) -> NTSTATUS {
    let prop = unsafe { &*property };

    // Only support GET requests
    if prop.flags & KSPROPERTY_TYPE_GET == 0 {
        return STATUS_SUCCESS;
    }

    // Get the pin ID from the property (low 16 bits of the node/instance ID)
    let pin_id = (prop.NodeId as usize) & 0xFFFF;

    // For virtual devices, we have one jack per device (pin 0 for output, pin 0 for input)
    // Return the appropriate jack description based on pin ID
    let jack_desc: *mut KSJACK_DESCRIPTION2 = data as *mut KSJACK_DESCRIPTION2;

    if pin_id == 0 {
        // Pin 0 - return speaker or mic jack description based on device type
        // The device type is stored in the object context, but for simplicity
        // we return a default virtual jack description
        // In a full implementation, this would be stored in the miniport object
        unsafe { *jack_desc = SPEAKER_JACK_DESC2; }
        crate::dbg_print!("Topology::JackDescription2 GET for pin 0 (Speaker)");
    } else {
        // For other pins, return the microphone jack description
        unsafe { *jack_desc = MIC_JACK_DESC2; }
        crate::dbg_print!("Topology::JackDescription2 GET for pin {} (Microphone)", pin_id);
    }

    STATUS_SUCCESS
}

unsafe extern "system" fn volume_handler(
    _device_object: *mut DEVICE_OBJECT,
    _irp: *mut IRP,
    property: *const KSPROPERTY,
    data: *mut c_void,
) -> NTSTATUS {
    let prop = unsafe { &*property };
    if prop.flags & KSPROPERTY_TYPE_GET != 0 {
        unsafe { *(data as *mut i32) = VOLUME_LEVEL; }
    } else if prop.flags & KSPROPERTY_TYPE_SET != 0 {
        unsafe { VOLUME_LEVEL = *(data as *const i32); }
        crate::dbg_print!("Topology::Volume changed to: {}", unsafe { VOLUME_LEVEL });
    }
    STATUS_SUCCESS
}

unsafe extern "system" fn mute_handler(
    _device_object: *mut DEVICE_OBJECT,
    _irp: *mut IRP,
    property: *const KSPROPERTY,
    data: *mut c_void,
) -> NTSTATUS {
    let prop = unsafe { &*property };
    let channel = prop.Channel as usize;

    // Support up to 2 channels (stereo). Default to channel 0 for invalid channel.
    let channel_idx = if channel < 2 { channel } else { 0 };

    if prop.flags & KSPROPERTY_TYPE_GET != 0 {
        unsafe { *(data as *mut i32) = MUTE_ARRAY[channel_idx]; }
    } else if prop.flags & KSPROPERTY_TYPE_SET != 0 {
        unsafe { MUTE_ARRAY[channel_idx] = *(data as *const i32); }
        crate::dbg_print!("Topology::Mute channel {} changed to: {}", channel_idx, unsafe { MUTE_ARRAY[channel_idx] });
    }
    STATUS_SUCCESS
}

unsafe extern "system" fn peak_meter_handler(
    _device_object: *mut DEVICE_OBJECT,
    _irp: *mut IRP,
    property: *const KSPROPERTY,
    data: *mut c_void,
) -> NTSTATUS {
    let prop = unsafe { &*property };
    let channel = prop.Channel as usize;

    // Support up to 2 channels (stereo). Default to channel 0 for invalid channel.
    let channel_idx = if channel < 2 { channel } else { 0 };

    // Peak meter is read-only (GET only)
    if prop.flags & KSPROPERTY_TYPE_GET != 0 {
        // Return peak meter value in range 0x0000 to 0xFFFF
        unsafe { *(data as *mut i32) = PEAK_METER_ARRAY[channel_idx]; }
        crate::dbg_print!("Topology::PeakMeter channel {} value: 0x{:04X}", channel_idx, unsafe { PEAK_METER_ARRAY[channel_idx] });
    }
    STATUS_SUCCESS
}

unsafe extern "system" fn mux_source_handler(
    _device_object: *mut DEVICE_OBJECT,
    _irp: *mut IRP,
    property: *const KSPROPERTY,
    data: *mut c_void,
) -> NTSTATUS {
    let prop = unsafe { &*property };

    if prop.flags & KSPROPERTY_TYPE_GET != 0 {
        // Return current MUX source selection
        unsafe { *(data as *mut i32) = MUX_SOURCE; }
        crate::dbg_print!("Topology::MuxSource GET returning: {}", unsafe { MUX_SOURCE });
    } else if prop.flags & KSPROPERTY_TYPE_SET != 0 {
        // Store new MUX source selection
        unsafe { MUX_SOURCE = *(data as *const i32); }
        crate::dbg_print!("Topology::MuxSource SET to: {}", unsafe { MUX_SOURCE });
    }
    STATUS_SUCCESS
}

static VOLUME_PROPERTY: KSPROPERTY_ITEM = KSPROPERTY_ITEM {
    property_id: KSPROPERTY_AUDIO_VOLUMELEVEL,
    get_property_handler: Some(volume_handler),
    min_property: 0,
    min_parameters: 0,
    set_property_handler: Some(volume_handler),
    values: core::ptr::null(),
    relations_count: 0,
    relations: core::ptr::null(),
    support_handler: None,
    serialized_size: 0,
};

static MUTE_PROPERTY: KSPROPERTY_ITEM = KSPROPERTY_ITEM {
    property_id: KSPROPERTY_AUDIO_MUTE,
    get_property_handler: Some(mute_handler),
    min_property: 0,
    min_parameters: 0,
    set_property_handler: Some(mute_handler),
    values: core::ptr::null(),
    relations_count: 0,
    relations: core::ptr::null(),
    support_handler: None,
    serialized_size: 0,
};

static VOLUME_PROPERTIES: [KSPROPERTY_ITEM; 1] = [VOLUME_PROPERTY];
static MUTE_PROPERTIES: [KSPROPERTY_ITEM; 1] = [MUTE_PROPERTY];

pub const KSPROPSETID_AUDIO: GUID = GUID { Data1: 0x697E0600, Data2: 0xF97A, Data3: 0x11D0, Data4: [0x9A, 0x24, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96] };

static VOLUME_PROPERTY_SET: KSPROPERTY_SET = KSPROPERTY_SET {
    set: &KSPROPSETID_AUDIO,
    properties_count: 1,
    property_item: VOLUME_PROPERTIES.as_ptr(),
    fast_io_count: 0,
    fast_io_dispatch: core::ptr::null(),
};

static MUTE_PROPERTY_SET: KSPROPERTY_SET = KSPROPERTY_SET {
    set: &KSPROPSETID_AUDIO,
    properties_count: 1,
    property_item: MUTE_PROPERTIES.as_ptr(),
    fast_io_count: 0,
    fast_io_dispatch: core::ptr::null(),
};

static VOLUME_AUTOMATION: KSAUTOMATION_TABLE = KSAUTOMATION_TABLE {
    property_sets_count: 1,
    property_item_size: core::mem::size_of::<KSPROPERTY_ITEM>() as u32,
    property_sets: &VOLUME_PROPERTY_SET,
    method_sets_count: 0,
    method_item_size: 0,
    method_sets: core::ptr::null(),
    event_sets_count: 0,
    event_item_size: 0,
    event_sets: core::ptr::null(),
    fast_io_table: core::ptr::null(),
};

static MUTE_AUTOMATION: KSAUTOMATION_TABLE = KSAUTOMATION_TABLE {
    property_sets_count: 1,
    property_item_size: core::mem::size_of::<KSPROPERTY_ITEM>() as u32,
    property_sets: &MUTE_PROPERTY_SET,
    method_sets_count: 0,
    method_item_size: 0,
    method_sets: core::ptr::null(),
    event_sets_count: 0,
    event_item_size: 0,
    event_sets: core::ptr::null(),
    fast_io_table: core::ptr::null(),
};

static PEAK_METER_PROPERTY: KSPROPERTY_ITEM = KSPROPERTY_ITEM {
    property_id: KSPROPERTY_AUDIO_PEAKMETER,
    get_property_handler: Some(peak_meter_handler),
    min_property: 0,
    min_parameters: 0,
    set_property_handler: None, // Peak meter is read-only
    values: core::ptr::null(),
    relations_count: 0,
    relations: core::ptr::null(),
    support_handler: None,
    serialized_size: 0,
};

static PEAK_METER_PROPERTIES: [KSPROPERTY_ITEM; 1] = [PEAK_METER_PROPERTY];

static PEAK_METER_PROPERTY_SET: KSPROPERTY_SET = KSPROPERTY_SET {
    set: &KSPROPSETID_AUDIO,
    properties_count: 1,
    property_item: PEAK_METER_PROPERTIES.as_ptr(),
    fast_io_count: 0,
    fast_io_dispatch: core::ptr::null(),
};

static PEAK_METER_AUTOMATION: KSAUTOMATION_TABLE = KSAUTOMATION_TABLE {
    property_sets_count: 1,
    property_item_size: core::mem::size_of::<KSPROPERTY_ITEM>() as u32,
    property_sets: &PEAK_METER_PROPERTY_SET,
    method_sets_count: 0,
    method_item_size: 0,
    method_sets: core::ptr::null(),
    event_sets_count: 0,
    event_item_size: 0,
    event_sets: core::ptr::null(),
    fast_io_table: core::ptr::null(),
};

static MUX_SOURCE_PROPERTY: KSPROPERTY_ITEM = KSPROPERTY_ITEM {
    property_id: KSPROPERTY_AUDIO_MUX_SOURCE,
    get_property_handler: Some(mux_source_handler),
    min_property: 0,
    min_parameters: 0,
    set_property_handler: Some(mux_source_handler),
    values: core::ptr::null(),
    relations_count: 0,
    relations: core::ptr::null(),
    support_handler: None,
    serialized_size: 0,
};

static MUX_SOURCE_PROPERTIES: [KSPROPERTY_ITEM; 1] = [MUX_SOURCE_PROPERTY];

static MUX_SOURCE_PROPERTY_SET: KSPROPERTY_SET = KSPROPERTY_SET {
    set: &KSPROPSETID_AUDIO,
    properties_count: 1,
    property_item: MUX_SOURCE_PROPERTIES.as_ptr(),
    fast_io_count: 0,
    fast_io_dispatch: core::ptr::null(),
};

static MUX_SOURCE_AUTOMATION: KSAUTOMATION_TABLE = KSAUTOMATION_TABLE {
    property_sets_count: 1,
    property_item_size: core::mem::size_of::<KSPROPERTY_ITEM>() as u32,
    property_sets: &MUX_SOURCE_PROPERTY_SET,
    method_sets_count: 0,
    method_item_size: 0,
    method_sets: core::ptr::null(),
    event_sets_count: 0,
    event_item_size: 0,
    event_sets: core::ptr::null(),
    fast_io_table: core::ptr::null(),
};

// KSPROPERTY_JACK_DESCRIPTION2 property item
static JACK_DESCRIPTION2_PROPERTY: KSPROPERTY_ITEM = KSPROPERTY_ITEM {
    property_id: KSPROPERTY_JACK_DESCRIPTION2,
    get_property_handler: Some(jack_description2_handler),
    min_property: 0,
    min_parameters: 0,
    set_property_handler: None, // Jack description is read-only
    values: core::ptr::null(),
    relations_count: 0,
    relations: core::ptr::null(),
    support_handler: None,
    serialized_size: 0,
};

static JACK_DESCRIPTION2_PROPERTIES: [KSPROPERTY_ITEM; 1] = [JACK_DESCRIPTION2_PROPERTY];

// KSPROPSETID_Pin property set for jack description
static JACK_DESCRIPTION2_PROPERTY_SET: KSPROPERTY_SET = KSPROPERTY_SET {
    set: &KSPROPSETID_Pin,
    properties_count: 1,
    property_item: JACK_DESCRIPTION2_PROPERTIES.as_ptr(),
    fast_io_count: 0,
    fast_io_dispatch: core::ptr::null(),
};

// Automation table for jack description2 property
static JACK_DESCRIPTION2_AUTOMATION: KSAUTOMATION_TABLE = KSAUTOMATION_TABLE {
    property_sets_count: 1,
    property_item_size: core::mem::size_of::<KSPROPERTY_ITEM>() as u32,
    property_sets: &JACK_DESCRIPTION2_PROPERTY_SET,
    method_sets_count: 0,
    method_item_size: 0,
    method_sets: core::ptr::null(),
    event_sets_count: 0,
    event_item_size: 0,
    event_sets: core::ptr::null(),
    fast_io_table: core::ptr::null(),
};

// KSPROPERTY_JACK_DESCRIPTION property item
static JACK_DESCRIPTION_PROPERTY: KSPROPERTY_ITEM = KSPROPERTY_ITEM {
    property_id: KSPROPERTY_JACK_DESCRIPTION,
    get_property_handler: Some(jack_description_handler),
    min_property: 0,
    min_parameters: 0,
    set_property_handler: None, // Jack description is read-only
    values: core::ptr::null(),
    relations_count: 0,
    relations: core::ptr::null(),
    support_handler: None,
    serialized_size: 0,
};

static JACK_DESCRIPTION_PROPERTIES: [KSPROPERTY_ITEM; 1] = [JACK_DESCRIPTION_PROPERTY];

// KSPROPSETID_Jack property set for jack description
static JACK_DESCRIPTION_PROPERTY_SET: KSPROPERTY_SET = KSPROPERTY_SET {
    set: &KSPROPSETID_Jack,
    properties_count: 1,
    property_item: JACK_DESCRIPTION_PROPERTIES.as_ptr(),
    fast_io_count: 0,
    fast_io_dispatch: core::ptr::null(),
};

// Automation table for jack description property
static JACK_DESCRIPTION_AUTOMATION: KSAUTOMATION_TABLE = KSAUTOMATION_TABLE {
    property_sets_count: 1,
    property_item_size: core::mem::size_of::<KSPROPERTY_ITEM>() as u32,
    property_sets: &JACK_DESCRIPTION_PROPERTY_SET,
    method_sets_count: 0,
    method_item_size: 0,
    method_sets: core::ptr::null(),
    event_sets_count: 0,
    event_item_size: 0,
    event_sets: core::ptr::null(),
    fast_io_table: core::ptr::null(),
};

/// Speaker Topology Nodes: Volume and Mute
/// Node 0: Volume node (KSNODETYPE_VOLUME) with automation table
/// Node 1: Mute node (KSNODETYPE_MUTE) with automation table
static MINIPORT_NODES: [PCNODE_DESCRIPTOR; 2] = [
    // Node 0: Volume Node
    PCNODE_DESCRIPTOR {
        flags: 0,
        automation_table: &VOLUME_AUTOMATION as *const KSAUTOMATION_TABLE as *const c_void,
        node_type: &KSNODETYPE_VOLUME,
        name: core::ptr::null(),
    },
    // Node 1: Mute Node
    PCNODE_DESCRIPTOR {
        flags: 0,
        automation_table: &MUTE_AUTOMATION as *const KSAUTOMATION_TABLE as *const c_void,
        node_type: &KSNODETYPE_MUTE,
        name: core::ptr::null(),
    },
];

/// Speaker Topology Connections: Filter Pin 0 -> Volume -> Mute -> Filter Pin 1
static MINIPORT_CONNECTIONS: [PCCONNECTION_DESCRIPTOR; 3] = [
    // Connection 0: Filter Pin 0 (Wave Out source) -> Volume Node (input)
    PCCONNECTION_DESCRIPTOR {
        from_node: PCFILTER_NODE,
        from_pin: 0,
        to_node: 0, // Volume Node
        to_pin: 1,  // Volume input pin
    },
    // Connection 1: Volume Node (output) -> Mute Node (input)
    PCCONNECTION_DESCRIPTOR {
        from_node: 0, // Volume Node
        from_pin: 0,  // Volume output pin
        to_node: 1,   // Mute Node
        to_pin: 1,    // Mute input pin
    },
    // Connection 2: Mute Node (output) -> Filter Pin 1 (Line Out dest)
    PCCONNECTION_DESCRIPTOR {
        from_node: 1, // Mute Node
        from_pin: 0,  // Mute output pin
        to_node: PCFILTER_NODE,
        to_pin: 1,
    },
];

/// Speaker Topology Filter Descriptor
/// Defines the complete topology filter for the speaker/line-out device:
/// - Pin 0: Wave Output pin (KSPIN_TOPO_WAVEOUT_SOURCE) - input from wave
/// - Pin 1: Line Output pin (KSPIN_TOPO_LINEOUT_DEST) - output to physical jack
/// - Node 0: Volume node (KSNODETYPE_VOLUME) with automation table
/// - Node 1: Mute node (KSNODETYPE_MUTE) with automation table
/// - Connections: Filter Pin 0 -> Volume -> Mute -> Filter Pin 1
static SPEAKER_FILTER_DESCRIPTOR: PCFILTER_DESCRIPTOR = PCFILTER_DESCRIPTOR {
    version: 1,
    automation_table: core::ptr::null(),
    pin_size: core::mem::size_of::<PCPIN_DESCRIPTOR>() as u32,
    pin_count: 2,
    pins: SPEAKER_MINIPORT_PINS.as_ptr(),
    node_size: core::mem::size_of::<PCNODE_DESCRIPTOR>() as u32,
    node_count: 2,
    nodes: MINIPORT_NODES.as_ptr(),
    connection_count: 3,
    connections: MINIPORT_CONNECTIONS.as_ptr(),
    category_count: 1,
    categories: &KSCATEGORY_AUDIO,
};

static MIC_FILTER_DESCRIPTOR: PCFILTER_DESCRIPTOR = PCFILTER_DESCRIPTOR {
    version: 1,
    automation_table: core::ptr::null(),
    pin_size: core::mem::size_of::<PCPIN_DESCRIPTOR>() as u32,
    pin_count: 2,
    pins: MIC_MINIPORT_PINS.as_ptr(),
    node_size: core::mem::size_of::<PCNODE_DESCRIPTOR>() as u32,
    node_count: 2,
    nodes: MINIPORT_NODES.as_ptr(),
    connection_count: 3,
    connections: MINIPORT_CONNECTIONS.as_ptr(),
    category_count: 1,
    categories: &KSCATEGORY_AUDIO,
};

static TOPOLOGY_VTABLE: IMiniportTopologyVtbl = IMiniportTopologyVtbl {
    QueryInterface: topology_query_interface,
    AddRef: topology_add_ref,
    Release: topology_release,
    GetDescription: topology_get_description,
    DataRangeIntersection: topology_data_range_intersection,
    Init: topology_init,
};

impl RustMiniportTopology {
    pub fn new(device_type: crate::shared::DeviceType) -> Self {
        Self {
            lpVtbl: &TOPOLOGY_VTABLE,
            ref_count: core::sync::atomic::AtomicU32::new(1),
            device_type,
        }
    }
}

unsafe extern "system" fn topology_query_interface(
    this: *mut IUnknown,
    iid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    unsafe {
        if *iid == IID_IUnknown || *iid == IID_IMiniport || *iid == IID_IMiniportTopology {
            *ppv = this as *mut c_void;
            topology_add_ref(this);
            S_OK
        } else {
            *ppv = core::ptr::null_mut();
            E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn topology_add_ref(this: *mut IUnknown) -> ULONG {
    let obj = unsafe { &*(this as *mut RustMiniportTopology) };
    obj.ref_count.fetch_add(1, core::sync::atomic::Ordering::Relaxed) + 1
}

unsafe extern "system" fn topology_release(this: *mut IUnknown) -> ULONG {
    let obj = unsafe { &*(this as *mut RustMiniportTopology) };
    let count = obj.ref_count.fetch_sub(1, core::sync::atomic::Ordering::Release) - 1;
    if count == 0 {
        // No-op for static or managed objects
    }
    count
}

unsafe extern "system" fn topology_init(
    _this: *mut IMiniportTopology,
    _unknown_adapter: *mut IUnknown,
    _resource_list: PRESOURCELIST,
    _port: *mut c_void,
) -> NTSTATUS {
    crate::dbg_print!("RustMiniportTopology::Init");
    STATUS_SUCCESS
}

unsafe extern "system" fn topology_data_range_intersection(
    _this: *mut IMiniport,
    _pin_id: u32,
    _data_range: *mut c_void,
    _matching_data_range: *mut c_void,
    _output_buffer_length: u32,
    _result_data: *mut c_void,
    _result_data_length: *mut u32,
) -> NTSTATUS {
    STATUS_NO_MATCH
}

unsafe extern "system" fn topology_get_description(
    this: *mut IMiniport,
    description: *mut *const PCFILTER_DESCRIPTOR,
) -> NTSTATUS {
    let obj = unsafe { &*(this as *mut RustMiniportTopology) };
    unsafe {
        match obj.device_type {
            crate::shared::DeviceType::Speaker => {
                *description = &SPEAKER_FILTER_DESCRIPTOR;
            }
            crate::shared::DeviceType::Microphone => {
                *description = &MIC_FILTER_DESCRIPTOR;
            }
        }
    }
    STATUS_SUCCESS
}
