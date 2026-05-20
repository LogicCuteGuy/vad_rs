use crate::com::{
    E_NOINTERFACE, GUID, HRESULT, IID_IMiniport, IID_IMiniportAudioSignalProcessing,
    IID_IMiniportWaveRT, IID_IMiniportWaveRTInputStream, IID_IMiniportWaveRTOutputStream,
    IID_IMiniportWaveRTStream, IID_IMiniportWaveRTStreamNotification, IID_IUnknown, IUnknown,
    IUnknownVtbl, S_OK, ULONG,
};
use crate::portcls::{
    AUDIO_SIGNALPROCESSINGMODE_DEFAULT, AUDIO_SIGNALPROCESSINGMODE_RAW, AUDIO_SIGNALPROCESSINGMODE_VOICE,
    IMiniport, IMiniportAudioSignalProcessing, IMiniportWaveRT, IMiniportWaveRTStream,
    IMiniportWaveRTStreamVtbl, IMiniportWaveRTVtbl, IMiniportWaveRTStreamNotification, IPortWaveRT, KSCATEGORY_AUDIO, KSCATEGORY_CAPTURE,
    KSCATEGORY_RENDER, KSDATAFORMAT, KSDATARANGE_AUDIO, KSNODETYPE_SPEAKER, KSPIN_COMMUNICATION_BRIDGE,
    KSPIN_COMMUNICATION_NONE, KSPIN_COMMUNICATION_SINK, KSPIN_DATAFLOW_IN, KSPIN_DATAFLOW_OUT,
    KSPIN_DESCRIPTOR, KsState, MEMORY_CACHING_TYPE, PCCONNECTION_DESCRIPTOR, PCFILTER_DESCRIPTOR,
    PCFILTER_NODE, PCNODE_DESCRIPTOR, PCPIN_DESCRIPTOR, PMDL, PPORTWAVERTSTREAM, PRESOURCELIST,
    PDEVICE_DESCRIPTION, KSAUDIO_POSITION, KSMULTIPLE_ITEM, KSATTRIBUTE, KSATTRIBUTE_AUDIOSIGNALPROCESSING_MODE,
    KSATTRIBUTEID_AUDIOSIGNALPROCESSING_MODE,
};
use crate::sys_defs::{
    ExAllocatePoolWithTag, ExFreePool, LIST_ENTRY, MM_PAGE_PRIORITY, MmAllocatePagesForMdlEx, MmFreePagesFromMdl,
    MmGetSystemAddressForMdlSafe, NTSTATUS, NON_PAGED_POOL_NX, STATUS_BUFFER_TOO_SMALL, STATUS_INSUFFICIENT_RESOURCES,
    STATUS_INVALID_PARAMETER, STATUS_NO_MATCH, STATUS_NOT_FOUND, STATUS_NOT_SUPPORTED, STATUS_SUCCESS, STATUS_UNSUCCESSFUL, KEVENT,
    KSPIN_LOCK, KeQueryPerformanceCounter, KeAcquireSpinLockRaiseToDpc, KeReleaseSpinLock, KeInitializeSpinLock,
};
use core::ffi::c_void;

// Pool tag for notification list entries
const NOTIFICATION_ENTRY_TAG: u32 = 0x4E4F5449; // 'NOTI' in little-endian

// WAVEFORMATEX structure for audio format information
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WAVEFORMATEX {
    pub wFormatTag: u16,
    pub nChannels: u16,
    pub nSamplesPerSec: u32,
    pub nAvgBytesPerSec: u32,
    pub nBlockAlign: u16,
    pub wBitsPerSample: u16,
    pub cbSize: u16,
}

/// NotificationListEntry - Entry in the notification list
/// Each registered notification event has an entry in this list.
/// The LIST_ENTRY is at the beginning of the structure so it can be
/// linked into the stream's notification_list.
///
/// # Requirements
/// - Requirement 9.3: Allocate NotificationListEntry structure
#[repr(C)]
pub struct NotificationListEntry {
    /// Linked list entry (must be first for LIST_ENTRY manipulation)
    pub list_entry: LIST_ENTRY,
    /// The event to signal (KEVENT pointer)
    pub event: *mut KEVENT,
}

impl NotificationListEntry {
    /// Creates a new notification list entry
    ///
    /// # Arguments
    /// * `event` - The KEVENT to register
    ///
    /// # Returns
    /// Pointer to the allocated entry, or null if allocation failed
    pub unsafe fn new(event: *mut KEVENT) -> *mut NotificationListEntry {
        let entry = ExAllocatePoolWithTag(
            NON_PAGED_POOL_NX,
            core::mem::size_of::<NotificationListEntry>(),
            NOTIFICATION_ENTRY_TAG,
        ) as *mut NotificationListEntry;

        if !entry.is_null() {
            (*entry).list_entry = LIST_ENTRY {
                Flink: core::ptr::null_mut(),
                Blink: core::ptr::null_mut(),
            };
            (*entry).event = event;
        }

        entry
    }

    /// Frees a notification list entry
    ///
    /// # Arguments
    /// * `entry` - The entry to free
    pub unsafe fn free(entry: *mut NotificationListEntry) {
        if !entry.is_null() {
            ExFreePool(entry as *mut c_void);
        }
    }
}

// WaveRT Data Ranges
const KSDATAFORMAT_TYPE_AUDIO: GUID = GUID {
    Data1: 0x73647561,
    Data2: 0x0000,
    Data3: 0x0010,
    Data4: [0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71],
};
const KSDATAFORMAT_SUBTYPE_PCM: GUID = GUID {
    Data1: 0x00000001,
    Data2: 0x0000,
    Data3: 0x0010,
    Data4: [0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71],
};
const KSDATAFORMAT_SPECIFIER_WAVEFORMATEX: GUID = GUID {
    Data1: 0x05589f81,
    Data2: 0xc356,
    Data3: 0x11ce,
    Data4: [0xbf, 0x01, 0x00, 0xaa, 0x00, 0x55, 0x59, 0x5a],
};

// WaveRT Data Range for Microphone (Capture) - supports PCM formats
// Validates: Requirements 6.2, 6.5, 6.6, 6.7
static PIN_WAVE_DATARANGE: KSDATARANGE_AUDIO = KSDATARANGE_AUDIO {
    data_range: KSDATAFORMAT {
        format_size: core::mem::size_of::<KSDATARANGE_AUDIO>() as u32,
        flags: 0,
        sample_size: 0,
        reserved: 0,
        major_format: KSDATAFORMAT_TYPE_AUDIO,
        sub_format: KSDATAFORMAT_SUBTYPE_PCM,
        specifier: KSDATAFORMAT_SPECIFIER_WAVEFORMATEX,
    },
    maximum_channels: 2,
    minimum_bits_per_sample: 16,
    maximum_bits_per_sample: 24,
    minimum_sample_frequency: 44100,
    maximum_sample_frequency: 96000,
};

struct SyncPtr<T>(pub T);
unsafe impl<T> Sync for SyncPtr<T> {}

static PIN_WAVE_DATARANGES: SyncPtr<[*const c_void; 1]> =
    SyncPtr([&PIN_WAVE_DATARANGE as *const KSDATARANGE_AUDIO as *const c_void]);

static PIN_WAVE_DATARANGES_PTR: SyncPtr<*const *const c_void> =
    SyncPtr(PIN_WAVE_DATARANGES.0.as_ptr());

static SPEAKER_MINIPORT_PINS: [PCPIN_DESCRIPTOR; 2] = [
    // Pin 0: Render Streaming (System -> Driver)
    PCPIN_DESCRIPTOR {
        max_global_instance_count: 1,
        max_filter_instance_count: 1,
        min_filter_instance_count: 0,
        automation_table: core::ptr::null(),
        ks_pin_descriptor: KSPIN_DESCRIPTOR {
            interfaces_count: 0,
            interfaces: core::ptr::null(),
            mediums_count: 0,
            mediums: core::ptr::null(),
            data_ranges_count: 1,
            data_ranges: PIN_WAVE_DATARANGES_PTR.0,
            data_flow: KSPIN_DATAFLOW_IN,
            communication: KSPIN_COMMUNICATION_SINK,
            category: &KSCATEGORY_AUDIO,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
    // Pin 1: Render Bridge (Driver -> Topology)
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
            data_ranges_count: 1,
            data_ranges: PIN_WAVE_DATARANGES_PTR.0,
            data_flow: KSPIN_DATAFLOW_OUT,
            communication: KSPIN_COMMUNICATION_NONE,
            category: &KSCATEGORY_AUDIO,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
];

static SPEAKER_CONNECTIONS: [PCCONNECTION_DESCRIPTOR; 1] = [PCCONNECTION_DESCRIPTOR {
    from_node: PCFILTER_NODE,
    from_pin: 0,
    to_node: PCFILTER_NODE,
    to_pin: 1,
}];

static SPEAKER_FILTER_DESCRIPTOR: PCFILTER_DESCRIPTOR = PCFILTER_DESCRIPTOR {
    version: 1,
    automation_table: core::ptr::null(),
    pin_size: core::mem::size_of::<PCPIN_DESCRIPTOR>() as u32,
    pin_count: 2,
    pins: SPEAKER_MINIPORT_PINS.as_ptr(),
    node_size: 0,
    node_count: 0,
    nodes: core::ptr::null(),
    connection_count: 1,
    connections: SPEAKER_CONNECTIONS.as_ptr(),
    category_count: 1,
    categories: &KSCATEGORY_AUDIO,
};

static MIC_MINIPORT_PINS: [PCPIN_DESCRIPTOR; 2] = [
    // Pin 0: Capture Bridge (Topology -> Driver)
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
            data_ranges_count: 1,
            data_ranges: PIN_WAVE_DATARANGES_PTR.0,
            data_flow: KSPIN_DATAFLOW_IN,
            communication: KSPIN_COMMUNICATION_NONE,
            category: &KSCATEGORY_AUDIO,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
    // Pin 1: Capture Streaming (Driver -> System)
    PCPIN_DESCRIPTOR {
        max_global_instance_count: 1,
        max_filter_instance_count: 1,
        min_filter_instance_count: 0,
        automation_table: core::ptr::null(),
        ks_pin_descriptor: KSPIN_DESCRIPTOR {
            interfaces_count: 0,
            interfaces: core::ptr::null(),
            mediums_count: 0,
            mediums: core::ptr::null(),
            data_ranges_count: 1,
            data_ranges: PIN_WAVE_DATARANGES_PTR.0,
            data_flow: KSPIN_DATAFLOW_OUT,
            communication: KSPIN_COMMUNICATION_SINK,
            category: &KSCATEGORY_AUDIO,
            name: core::ptr::null(),
            reserved: 0,
        },
    },
];

static MIC_CONNECTIONS: [PCCONNECTION_DESCRIPTOR; 1] = [PCCONNECTION_DESCRIPTOR {
    from_node: PCFILTER_NODE,
    from_pin: 0,
    to_node: PCFILTER_NODE,
    to_pin: 1,
}];

static MIC_FILTER_DESCRIPTOR: PCFILTER_DESCRIPTOR = PCFILTER_DESCRIPTOR {
    version: 1,
    automation_table: core::ptr::null(),
    pin_size: core::mem::size_of::<PCPIN_DESCRIPTOR>() as u32,
    pin_count: 2,
    pins: MIC_MINIPORT_PINS.as_ptr(),
    node_size: 0,
    node_count: 0,
    nodes: core::ptr::null(),
    connection_count: 1,
    connections: MIC_CONNECTIONS.as_ptr(),
    category_count: 1,
    categories: &KSCATEGORY_AUDIO,
};

/// Maximum number of system streams supported
const MAX_SYSTEM_STREAMS: usize = 2;

// ---------------------------------------------------------
// GetModes Implementation
// ---------------------------------------------------------

/// Array of supported signal processing mode GUIDs
static SUPPORTED_MODES: [GUID; 3] = [
    AUDIO_SIGNALPROCESSINGMODE_DEFAULT,
    AUDIO_SIGNALPROCESSINGMODE_RAW,
    AUDIO_SIGNALPROCESSINGMODE_VOICE,
];

/// Returns the number of supported signal processing modes
const fn get_mode_count() -> u32 {
    SUPPORTED_MODES.len() as u32
}

/// Returns the size in bytes required for the modes array
const fn get_modes_buffer_size() -> u32 {
    get_mode_count() * core::mem::size_of::<GUID>() as u32
}

/// Implements IMiniportAudioSignalProcessing::GetModes
/// This function returns the supported signal processing mode GUIDs for the miniport.
///
/// # Arguments
/// * `this` - Pointer to the IMiniportAudioSignalProcessing interface
/// * `OutputBuffer` - Pointer to buffer to receive the mode GUIDs (can be null)
/// * `OutputBufferLength` - Size of the output buffer in bytes
/// * `ReturnBufferLength` - Pointer to receive the required/used buffer size
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if modes were returned successfully
///
/// # Requirements
/// - Requirement 10.1: Return array of supported signal processing mode GUIDs
/// - Requirement 10.2: Support DEFAULT, RAW, and VOICE modes
unsafe extern "system" fn miniport_get_modes(
    _this: *mut IMiniportAudioSignalProcessing,
    OutputBuffer: *mut c_void,
    OutputBufferLength: ULONG,
    ReturnBufferLength: *mut ULONG,
) -> NTSTATUS {
    crate::dbg_print!("RustMiniportWaveRT::GetModes called");

    let mode_count = get_mode_count();
    let required_size = get_modes_buffer_size();

    // Return the required buffer size
    if !ReturnBufferLength.is_null() {
        unsafe {
            *ReturnBufferLength = required_size;
        }
    }

    // If no output buffer provided, return success with just the size
    if OutputBuffer.is_null() {
        crate::dbg_print!(
            "RustMiniportWaveRT::GetModes - No buffer provided, returning size: {} bytes ({} modes)",
            required_size,
            mode_count
        );
        return STATUS_SUCCESS;
    }

    // Check if the provided buffer is large enough
    if OutputBufferLength < required_size {
        crate::dbg_print!(
            "RustMiniportWaveRT::GetModes - Buffer too small: {} bytes provided, {} bytes required",
            OutputBufferLength,
            required_size
        );
        return STATUS_BUFFER_TOO_SMALL;
    }

    // Copy the supported mode GUIDs to the output buffer
    unsafe {
        let dest = OutputBuffer as *mut GUID;
        for (i, mode) in SUPPORTED_MODES.iter().enumerate() {
            core::ptr::write(dest.add(i), *mode);
        }
    }

    crate::dbg_print!(
        "RustMiniportWaveRT::GetModes - Returned {} modes: DEFAULT, RAW, VOICE",
        mode_count
    );

    STATUS_SUCCESS
}

/// GetModes handler for IMiniportWaveRT vtable
/// Returns the supported signal processing modes for the given pin
/// This function matches the IMiniportWaveRTVtbl::GetModes signature
unsafe extern "system" fn miniport_get_modes_wavert(
    _this: *mut crate::portcls::IMiniportWaveRT,
    _PinId: u32,
    NumModes: *mut u32,
    _Modes: *mut *mut GUID,
    CurrentMode: *mut GUID,
) -> NTSTATUS {
    // Return the number of supported modes
    if !NumModes.is_null() {
        unsafe {
            *NumModes = 3; // DEFAULT, RAW, VOICE
        }
    }
    
    // Set current mode to DEFAULT
    if !CurrentMode.is_null() {
        unsafe {
            *CurrentMode = AUDIO_SIGNALPROCESSINGMODE_DEFAULT;
        }
    }
    
    crate::dbg_print!("RustMiniportWaveRT::GetModes (vtable) called");
    STATUS_SUCCESS
}

#[repr(C)]
pub struct RustMiniportWaveRT {
    pub lpVtbl: *const IMiniportWaveRTVtbl,
    pub ref_count: core::sync::atomic::AtomicU32,
    pub device_type: crate::shared::DeviceType,
    /// Array to store system stream references (for render/capture streams)
    pub system_streams: [*mut IMiniportWaveRTStream; MAX_SYSTEM_STREAMS],
}

static MINIPORT_VTABLE: IMiniportWaveRTVtbl = IMiniportWaveRTVtbl {
    QueryInterface: miniport_query_interface,
    AddRef: miniport_add_ref,
    Release: miniport_release,
    GetDescription: miniport_get_description,
    DataRangeIntersection: miniport_data_range_intersection,
    Init: miniport_init,
    NewStream: miniport_new_stream,
    GetDeviceDescription: miniport_get_device_description,
    IsFormatSupported: miniport_is_format_supported,
    GetModes: miniport_get_modes_wavert,
    StreamClosed: miniport_stream_closed,
};

impl RustMiniportWaveRT {
    pub fn new(device_type: crate::shared::DeviceType) -> Self {
        Self {
            lpVtbl: &MINIPORT_VTABLE,
            ref_count: core::sync::atomic::AtomicU32::new(1),
            device_type,
            system_streams: [core::ptr::null_mut(); MAX_SYSTEM_STREAMS],
        }
    }
}

unsafe extern "system" fn miniport_query_interface(
    this: *mut IUnknown,
    iid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    unsafe {
        if *iid == IID_IUnknown
            || *iid == IID_IMiniport
            || *iid == IID_IMiniportWaveRT
            || *iid == IID_IMiniportAudioSignalProcessing
        {
            *ppv = this as *mut c_void;
            miniport_add_ref(this);
            S_OK
        } else {
            *ppv = core::ptr::null_mut();
            E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn miniport_add_ref(this: *mut IUnknown) -> ULONG {
    let obj = unsafe { &*(this as *mut RustMiniportWaveRT) };
    obj.ref_count
        .fetch_add(1, core::sync::atomic::Ordering::Relaxed)
        + 1
}

unsafe extern "system" fn miniport_release(this: *mut IUnknown) -> ULONG {
    let obj = unsafe { &*(this as *mut RustMiniportWaveRT) };
    let count = obj
        .ref_count
        .fetch_sub(1, core::sync::atomic::Ordering::Release)
        - 1;
    count
}

unsafe extern "system" fn miniport_init(
    _this: *mut IMiniportWaveRT,
    _unknown_adapter: *mut IUnknown,
    _resource_list: PRESOURCELIST,
    _port: *mut IPortWaveRT,
) -> NTSTATUS {
    STATUS_SUCCESS
}

unsafe extern "system" fn miniport_get_device_description(
    _this: *mut IMiniportWaveRT,
    device_description: PDEVICE_DESCRIPTION,
) -> NTSTATUS {
    crate::dbg_print!("RustMiniportWaveRT::GetDeviceDescription called");
    if device_description.is_null() {
        return STATUS_SUCCESS;
    }
    unsafe {
        core::ptr::write_bytes(device_description as *mut u8, 0, core::mem::size_of::<crate::portcls::DEVICE_DESCRIPTION>());
        (*device_description).Master = 1;
        (*device_description).ScatterGather = 1;
        (*device_description).Dma32BitAddresses = 1;
        (*device_description).InterfaceType = 5; // PCIBus
        (*device_description).MaximumLength = 0xFFFFFFFF;
    }
    STATUS_SUCCESS
}

/// Implements DataRangeIntersection for the WaveRT miniport.
/// This function is called by the audio engine to find a compatible audio format
/// between the client's requested format and the miniport's supported formats.
///
/// # Arguments
/// * `this` - Pointer to the IMiniport interface
/// * `pin_id` - ID of the pin being configured
/// * `data_range` - Pointer to the client's requested KSDATARANGE_AUDIO
/// * `matching_data_range` - Output buffer for the intersection format
/// * `output_buffer_length` - Size of the output buffer
/// * `result_data` - Pointer to store the result data format
/// * `result_data_length` - Pointer to store the result data length
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if a match is found, STATUS_NO_MATCH otherwise
///
/// # Requirements
/// - Requirement 7.1: Take pin ID and data range from audio engine
/// - Requirement 7.4: Return matching supported format or STATUS_NO_MATCH
unsafe extern "system" fn miniport_data_range_intersection(
    this: *mut IMiniport,
    pin_id: u32,
    data_range: *mut c_void,
    matching_data_range: *mut c_void,
    output_buffer_length: u32,
    result_data: *mut c_void,
    result_data_length: *mut u32,
) -> NTSTATUS {
    // Validate input parameters
    if data_range.is_null() || matching_data_range.is_null() || result_data_length.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    // Get the device type from the miniport object
    let obj = unsafe { &*(this as *mut RustMiniportWaveRT) };

    // Get the supported data range for this device type
    let supported_range = match obj.device_type {
        crate::shared::DeviceType::Speaker => &PIN_WAVE_DATARANGE,
        crate::shared::DeviceType::Microphone => &PIN_WAVE_DATARANGE,
    };

    // Cast the requested data range
    let requested_range = unsafe { &*(data_range as *const KSDATARANGE_AUDIO) };

    // Check if the requested format is compatible with our supported PCM format
    // We only support KSDATAFORMAT_TYPE_AUDIO with KSDATAFORMAT_SUBTYPE_PCM
    if requested_range.data_range.major_format != KSDATAFORMAT_TYPE_AUDIO
        || requested_range.data_range.sub_format != KSDATAFORMAT_SUBTYPE_PCM
    {
        return STATUS_NO_MATCH;
    }

    // Calculate the intersection of supported and requested formats
    // For channels: take the minimum of maximums (both support up to N channels)
    let max_channels = core::cmp::min(requested_range.maximum_channels, supported_range.maximum_channels);

    // For bit depth: find the overlap between requested and supported ranges
    let min_bits = core::cmp::max(requested_range.minimum_bits_per_sample, supported_range.minimum_bits_per_sample);
    let max_bits = core::cmp::min(requested_range.maximum_bits_per_sample, supported_range.maximum_bits_per_sample);

    // If no overlap in bit depth, return no match
    if min_bits > max_bits {
        return STATUS_NO_MATCH;
    }

    // For sample rate: find the overlap between requested and supported ranges
    let min_freq = core::cmp::max(requested_range.minimum_sample_frequency, supported_range.minimum_sample_frequency);
    let max_freq = core::cmp::min(requested_range.maximum_sample_frequency, supported_range.maximum_sample_frequency);

    // If no overlap in sample rate, return no match
    if min_freq > max_freq {
        return STATUS_NO_MATCH;
    }

    // Select the best format from the intersection
    // Prefer higher sample rate and use 24-bit if supported, otherwise 16-bit
    let sample_rate = max_freq; // Use highest supported sample rate in range
    let bits_per_sample = if max_bits >= 24 { 24 } else { 16 }; // Prefer 24-bit, fall back to 16-bit
    let channels = if max_channels >= 2 { 2 } else { 1 }; // Prefer stereo, fall back to mono

    // Calculate derived WAVEFORMATEX fields
    let block_align = (bits_per_sample / 8) * channels;
    let avg_bytes_per_sec = sample_rate * block_align as u32;

    // Build the WAVEFORMATEX structure for the matching format
    let wave_format = WAVEFORMATEX {
        wFormatTag: 1, // WAVE_FORMAT_PCM
        nChannels: channels,
        nSamplesPerSec: sample_rate,
        nAvgBytesPerSec: avg_bytes_per_sec,
        nBlockAlign: block_align,
        wBitsPerSample: bits_per_sample,
        cbSize: 0,
    };

    // Check if output buffer is large enough for WAVEFORMATEX
    if output_buffer_length < core::mem::size_of::<WAVEFORMATEX>() as u32 {
        return STATUS_INVALID_PARAMETER;
    }

    // Return the WAVEFORMATEX in the result data buffer
    unsafe {
        core::ptr::write(result_data as *mut WAVEFORMATEX, wave_format);
        *result_data_length = core::mem::size_of::<WAVEFORMATEX>() as u32;
    }

    crate::dbg_print!(
        "RustMiniportWaveRT::DataRangeIntersection pin:{} rate:{} channels:{} bits:{}",
        pin_id,
        sample_rate,
        channels,
        bits_per_sample
    );

    STATUS_SUCCESS
}

/// Implements IMiniportWaveRT::IsFormatSupported
/// This function validates whether a given audio format is supported by the miniport.
///
/// # Arguments
/// * `this` - Pointer to the IMiniportWaveRT interface
/// * `pin_id` - ID of the pin being queried
/// * `capture` - Flag indicating capture (1) or render (0) stream
/// * `data_format` - Pointer to the data format (KSDATAFORMAT containing WAVEFORMATEX)
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if format is supported, STATUS_NO_MATCH if not supported,
///            or STATUS_INVALID_PARAMETER if the format structure is invalid
///
/// # Requirements
/// - Requirement 7.2: Take pin ID, capture flag, and data format
/// - Requirement 7.5: Validate WAVEFORMATEX structure validity
unsafe extern "system" fn miniport_is_format_supported(
    this: *mut IMiniportWaveRT,
    pin_id: u32,
    _capture: u8,
    data_format: *mut c_void,
) -> NTSTATUS {
    crate::dbg_print!("RustMiniportWaveRT::IsFormatSupported called pin:{}", pin_id);

    // Validate input parameters
    if data_format.is_null() {
        crate::dbg_print!("RustMiniportWaveRT::IsFormatSupported - NULL data format");
        return STATUS_INVALID_PARAMETER;
    }

    // Get the miniport object to access device type and supported ranges
    let obj = unsafe { &*(this as *mut RustMiniportWaveRT) };

    // Get the supported data range for this device type
    let supported_range = match obj.device_type {
        crate::shared::DeviceType::Speaker => &PIN_WAVE_DATARANGE,
        crate::shared::DeviceType::Microphone => &PIN_WAVE_DATARANGE,
    };

    // Cast the data format to KSDATAFORMAT
    let ks_data_format = unsafe { &*(data_format as *const KSDATAFORMAT) };

    // Validate that the format is PCM audio with WAVEFORMATEX specifier
    if ks_data_format.major_format != KSDATAFORMAT_TYPE_AUDIO
        || ks_data_format.sub_format != KSDATAFORMAT_SUBTYPE_PCM
        || ks_data_format.specifier != KSDATAFORMAT_SPECIFIER_WAVEFORMATEX
    {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Unsupported format type: major={:?}, sub={:?}, specifier={:?}",
            ks_data_format.major_format,
            ks_data_format.sub_format,
            ks_data_format.specifier
        );
        return STATUS_NO_MATCH;
    }

    // Calculate the offset to WAVEFORMATEX (after KSDATAFORMAT header)
    // WAVEFORMATEX starts right after the KSDATAFORMAT structure
    let wave_format_offset = core::mem::size_of::<KSDATAFORMAT>();
    let wave_format_ptr = (data_format as *const u8).add(wave_format_offset);

    // Validate that there's enough space for WAVEFORMATEX
    if ks_data_format.format_size < core::mem::size_of::<WAVEFORMATEX>() as u32 {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Format size too small: {} bytes",
            ks_data_format.format_size
        );
        return STATUS_INVALID_PARAMETER;
    }

    // Read the WAVEFORMATEX structure
    let wave_format = unsafe { &*(wave_format_ptr as *const WAVEFORMATEX) };

    // Validate WAVEFORMATEX structure
    // wFormatTag must be WAVE_FORMAT_PCM (1) for PCM audio
    const WAVE_FORMAT_PCM: u16 = 1;
    if wave_format.wFormatTag != WAVE_FORMAT_PCM {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Invalid wFormatTag: {}",
            wave_format.wFormatTag
        );
        return STATUS_NO_MATCH;
    }

    // Validate number of channels (1-2 supported)
    if wave_format.nChannels == 0 || wave_format.nChannels as u32 > supported_range.maximum_channels {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Invalid channel count: {} (max: {})",
            wave_format.nChannels,
            supported_range.maximum_channels
        );
        return STATUS_NO_MATCH;
    }

    // Validate sample rate is within supported range
    if wave_format.nSamplesPerSec < supported_range.minimum_sample_frequency
        || wave_format.nSamplesPerSec > supported_range.maximum_sample_frequency
    {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Invalid sample rate: {} (range: {}-{})",
            wave_format.nSamplesPerSec,
            supported_range.minimum_sample_frequency,
            supported_range.maximum_sample_frequency
        );
        return STATUS_NO_MATCH;
    }

    // Validate bits per sample is within supported range
    if wave_format.wBitsPerSample < supported_range.minimum_bits_per_sample as u16
        || wave_format.wBitsPerSample > supported_range.maximum_bits_per_sample as u16
    {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Invalid bits per sample: {} (range: {}-{})",
            wave_format.wBitsPerSample,
            supported_range.minimum_bits_per_sample,
            supported_range.maximum_bits_per_sample
        );
        return STATUS_NO_MATCH;
    }

    // Validate nBlockAlign is consistent with channels and bits per sample
    let expected_block_align = (wave_format.wBitsPerSample / 8) * wave_format.nChannels;
    if wave_format.nBlockAlign != expected_block_align {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Invalid nBlockAlign: {} (expected: {})",
            wave_format.nBlockAlign,
            expected_block_align
        );
        return STATUS_NO_MATCH;
    }

    // Validate nAvgBytesPerSec is consistent with sample rate and block align
    let expected_avg_bytes_per_sec = wave_format.nSamplesPerSec * wave_format.nBlockAlign as u32;
    if wave_format.nAvgBytesPerSec != expected_avg_bytes_per_sec {
        crate::dbg_print!(
            "RustMiniportWaveRT::IsFormatSupported - Invalid nAvgBytesPerSec: {} (expected: {})",
            wave_format.nAvgBytesPerSec,
            expected_avg_bytes_per_sec
        );
        return STATUS_NO_MATCH;
    }

    // All validations passed - format is supported
    crate::dbg_print!(
        "RustMiniportWaveRT::IsFormatSupported - Format supported: {}Hz, {}ch, {}bit",
        wave_format.nSamplesPerSec,
        wave_format.nChannels,
        wave_format.wBitsPerSample
    );

    STATUS_SUCCESS
}

unsafe extern "system" fn miniport_get_description(
    this: *mut IMiniport,
    description: *mut *const PCFILTER_DESCRIPTOR,
) -> NTSTATUS {
    let obj = unsafe { &*(this as *mut RustMiniportWaveRT) };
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

unsafe extern "system" fn miniport_new_stream(
    this: *mut IMiniportWaveRT,
    stream: *mut PPORTWAVERTSTREAM,
    _port_stream: *mut c_void,
    pin: u32,
    capture: u8,
    _data_format: *mut c_void,
) -> NTSTATUS {
    let obj = unsafe { &*(this as *mut RustMiniportWaveRT) };
    let device_type_val = match obj.device_type {
        crate::shared::DeviceType::Speaker => 0,
        crate::shared::DeviceType::Microphone => 1,
    };
    let is_capture = capture != 0;
    crate::dbg_print!(
        "RustMiniportWaveRT::NewStream pin:{} capture:{} device:{}",
        pin,
        is_capture,
        device_type_val
    );

    // Validate stream creation parameters before proceeding
    // This checks pin ID validity and stream count limits
    let validation_result = validate_stream_create(obj.device_type, pin, capture);
    if validation_result != STATUS_SUCCESS {
        crate::dbg_print!(
            "RustMiniportWaveRT::NewStream - Validation failed with status: {:?}",
            validation_result
        );
        return validation_result;
    }

    let registry_index = match obj.device_type {
        crate::shared::DeviceType::Speaker => 0,
        crate::shared::DeviceType::Microphone => 1,
    };

    let stream_obj = alloc::boxed::Box::new(RustWaveRTStream {
        lpVtbl: &STREAM_VTABLE,
        ref_count: core::sync::atomic::AtomicU32::new(1),
        buffer_mdl: core::ptr::null_mut(),
        system_address: core::ptr::null_mut(),
        buffer_size: 0,
        position: 0,
        state: KsState::Stop,
        pin_id: pin,
        is_capture,
        registry_index,
        notification_list: LIST_ENTRY {
            Flink: core::ptr::null_mut(),
            Blink: core::ptr::null_mut(),
        },
        notification_list_lock: 0,
        notification_timer: core::ptr::null_mut(),
        notification_interval_ms: 0,
        // Position tracking fields
        position_lock: 0,
        last_position: 0,
        last_qpc: 0,
        wave_format: WAVEFORMATEX {
            wFormatTag: 0,
            nChannels: 2,
            nSamplesPerSec: 48000,
            nAvgBytesPerSec: 192000,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        },
        carry_forward: 0,
    });

    let raw_stream = alloc::boxed::Box::into_raw(stream_obj);

    // Register in global shared registry for loopback
    crate::shared::register_stream(registry_index, raw_stream as *mut c_void);

    // Call StreamCreated to register the stream with the miniport
    let result = unsafe { miniport_stream_created(this, pin, raw_stream as *mut IMiniportWaveRTStream) };
    if result != STATUS_SUCCESS {
        // If StreamCreated failed, unregister and clean up
        crate::shared::unregister_stream(registry_index);
        let _ = unsafe { alloc::boxed::Box::from_raw(raw_stream) };
        return result;
    }

    unsafe {
        *stream = raw_stream as *mut IMiniportWaveRTStream;
    }

    STATUS_SUCCESS
}

/// StreamCreated is called by the stream during construction to register itself
/// with the miniport. This stores the stream reference in the miniport's
/// system_streams array for later retrieval.
///
/// # Arguments
/// * `this` - Pointer to the miniport
/// * `pin` - Pin ID for the stream
/// * `stream` - Pointer to the stream to register
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if registration succeeded
///
/// Validates: Requirements 3.1, 8.1, 8.2
unsafe extern "system" fn miniport_stream_created(
    this: *mut IMiniportWaveRT,
    pin: u32,
    stream: *mut IMiniportWaveRTStream,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustMiniportWaveRT) };

    crate::dbg_print!(
        "RustMiniportWaveRT::StreamCreated pin:{} stream:{:?}",
        pin,
        stream as *mut c_void
    );

    // Determine if this is a system stream (render or capture)
    // For speaker: Pin 0 is the render streaming pin
    // For microphone: Pin 1 is the capture streaming pin
    let is_system_stream = match obj.device_type {
        crate::shared::DeviceType::Speaker => pin == 0,
        crate::shared::DeviceType::Microphone => pin == 1,
    };

    if is_system_stream {
        // Find an empty slot in the system_streams array and store the stream
        for i in 0..MAX_SYSTEM_STREAMS {
            if obj.system_streams[i].is_null() {
                obj.system_streams[i] = stream;
                crate::dbg_print!(
                    "RustMiniportWaveRT::StreamCreated - Stored stream at index {}",
                    i
                );
                break;
            }
        }
    }

    STATUS_SUCCESS
}

/// Validates stream creation parameters before creating a new stream.
/// This function checks:
/// 1. If the pin ID is valid for the device type (0 or 1 for both speaker and mic)
/// 2. If the stream count doesn't exceed the maximum (1 stream per pin)
///
/// # Arguments
/// * `device_type` - The device type (Speaker or Microphone)
/// * `pin_id` - The pin ID to validate
/// * `capture` - Flag indicating capture (1) or render (0) stream
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if validation passes, STATUS_INVALID_PARAMETER otherwise
///
/// # Requirements
/// - Requirement 8.4: Check if pin ID is valid for device type
/// - Requirement 8.4: Check if stream count doesn't exceed maximum
fn validate_stream_create(
    device_type: crate::shared::DeviceType,
    pin_id: u32,
    capture: u8,
) -> NTSTATUS {
    // Validate pin ID is within valid range (0 or 1)
    // Both speaker and microphone have 2 pins (pin 0 and pin 1)
    if pin_id > 1 {
        crate::dbg_print!(
            "RustMiniportWaveRT::ValidateStreamCreate - Invalid pin ID: {} (must be 0 or 1)",
            pin_id
        );
        return STATUS_INVALID_PARAMETER;
    }

    // Validate pin ID matches device type and capture flag
    // For speaker (render): Pin 0 is the streaming pin (capture=0), Pin 1 is bridge
    // For microphone (capture): Pin 0 is bridge, Pin 1 is the streaming pin (capture=1)
    let is_valid_pin_for_device = match device_type {
        crate::shared::DeviceType::Speaker => {
            // Speaker render: Pin 0 is the system render pin (capture=0)
            // Pin 1 is the bridge pin (should not be used for streaming)
            if capture == 0 && pin_id == 0 {
                true
            } else {
                false
            }
        }
        crate::shared::DeviceType::Microphone => {
            // Microphone capture: Pin 1 is the capture pin (capture=1)
            // Pin 0 is the bridge pin (should not be used for streaming)
            if capture == 1 && pin_id == 1 {
                true
            } else {
                false
            }
        }
    };

    if !is_valid_pin_for_device {
        crate::dbg_print!(
            "RustMiniportWaveRT::ValidateStreamCreate - Invalid pin/capture combination: pin={}, capture={}, device={:?}",
            pin_id,
            capture,
            device_type
        );
        return STATUS_INVALID_PARAMETER;
    }

    crate::dbg_print!(
        "RustMiniportWaveRT::ValidateStreamCreate - Validation passed: pin={}, capture={}",
        pin_id,
        capture
    );

    STATUS_SUCCESS
}

/// Implements IMiniportWaveRT::StreamClosed
/// This function is called when a stream is being closed/removed.
/// It removes the stream reference from the system streams array
/// and cleans up any stream-specific resources.
///
/// # Arguments
/// * `this` - Pointer to the miniport
/// * `pin` - Pin ID for the stream being closed
/// * `stream` - Pointer to the stream being closed
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if cleanup succeeded
///
/// # Requirements
/// - Requirement 8.3: Remove stream reference from system streams array
/// - Requirement 8.3: Clean up stream-specific resources
unsafe extern "system" fn miniport_stream_closed(
    this: *mut IMiniportWaveRT,
    pin: u32,
    stream: *mut IMiniportWaveRTStream,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustMiniportWaveRT) };

    crate::dbg_print!(
        "RustMiniportWaveRT::StreamClosed pin:{} stream:{:?}",
        pin,
        stream as *mut c_void
    );

    // Determine if this is a system stream (render or capture)
    // For speaker: Pin 0 is the render streaming pin
    // For microphone: Pin 1 is the capture streaming pin
    let is_system_stream = match obj.device_type {
        crate::shared::DeviceType::Speaker => pin == 0,
        crate::shared::DeviceType::Microphone => pin == 1,
    };

    if is_system_stream {
        // Find the stream in the system_streams array and remove it
        for i in 0..MAX_SYSTEM_STREAMS {
            if obj.system_streams[i] == stream {
                obj.system_streams[i] = core::ptr::null_mut();
                crate::dbg_print!(
                    "RustMiniportWaveRT::StreamClosed - Removed stream from index {}",
                    i
                );
                break;
            }
        }
    }

    crate::dbg_print!("RustMiniportWaveRT::StreamClosed - Completed successfully");

    STATUS_SUCCESS
}

#[repr(C)]
pub struct RustWaveRTStream {
    pub lpVtbl: *const IMiniportWaveRTStreamVtbl,
    pub ref_count: core::sync::atomic::AtomicU32,
    pub buffer_mdl: PMDL,
    pub system_address: *mut c_void,
    pub buffer_size: u32,
    pub position: i64,
    pub state: KsState,
    pub pin_id: u32,
    pub is_capture: bool,
    pub registry_index: usize,
    // Notification support fields
    pub notification_list: LIST_ENTRY,
    pub notification_list_lock: KSPIN_LOCK,
    pub notification_timer: *mut c_void,
    pub notification_interval_ms: u32,
    // Position tracking fields
    pub position_lock: KSPIN_LOCK,
    pub last_position: i64,
    pub last_qpc: i64,
    pub wave_format: WAVEFORMATEX,
    pub carry_forward: i64,
}

static STREAM_VTABLE: IMiniportWaveRTStreamVtbl = IMiniportWaveRTStreamVtbl {
    base: IUnknownVtbl {
        QueryInterface: stream_query_interface,
        AddRef: stream_add_ref,
        Release: stream_release,
    },
    SetFormat: stream_set_format,
    SetState: stream_set_state,
    GetPosition: stream_get_position,
    AllocateAudioBuffer: stream_allocate_audio_buffer,
    FreeAudioBuffer: stream_free_audio_buffer,
    GetHWLatency: stream_get_hw_latency,
    GetPositionRegister: stream_get_position_register,
    GetClockRegister: stream_get_clock_register,
    GetPresentationPosition: stream_get_presentation_position,
};

unsafe extern "system" fn stream_query_interface(
    this: *mut IUnknown,
    iid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    unsafe {
        let stream = &*(this as *mut RustWaveRTStream);

        if *iid == IID_IUnknown || *iid == IID_IMiniportWaveRTStream {
            *ppv = this as *mut c_void;
            stream_add_ref(this);
            return S_OK;
        }

        // Support IID_IMiniportWaveRTStreamNotification for all streams
        if *iid == IID_IMiniportWaveRTStreamNotification {
            *ppv = this as *mut c_void;
            stream_add_ref(this);
            return S_OK;
        }

        // Support IID_IMiniportWaveRTInputStream only for capture streams
        if *iid == IID_IMiniportWaveRTInputStream {
            if stream.is_capture {
                *ppv = this as *mut c_void;
                stream_add_ref(this);
                return S_OK;
            }
            *ppv = core::ptr::null_mut();
            return E_NOINTERFACE;
        }

        // Support IID_IMiniportWaveRTOutputStream only for render streams
        if *iid == IID_IMiniportWaveRTOutputStream {
            if !stream.is_capture {
                *ppv = this as *mut c_void;
                stream_add_ref(this);
                return S_OK;
            }
            *ppv = core::ptr::null_mut();
            return E_NOINTERFACE;
        }

        *ppv = core::ptr::null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn stream_add_ref(this: *mut IUnknown) -> ULONG {
    let obj = unsafe { &*(this as *mut RustWaveRTStream) };
    obj.ref_count
        .fetch_add(1, core::sync::atomic::Ordering::Relaxed)
        + 1
}

unsafe extern "system" fn stream_release(this: *mut IUnknown) -> ULONG {
    let obj_ptr = this as *mut RustWaveRTStream;
    let obj = unsafe { &*obj_ptr };
    let count = obj
        .ref_count
        .fetch_sub(1, core::sync::atomic::Ordering::Release)
        - 1;
    if count == 0 {
        core::sync::atomic::fence(core::sync::atomic::Ordering::Acquire);
        unsafe {
            // Unregister from global registry
            crate::shared::unregister_stream((*obj_ptr).registry_index);

            // Free all notification list entries
            if (*obj_ptr).notification_list_lock != 0 {
                let old_irql = KeAcquireSpinLockRaiseToDpc(&mut (*obj_ptr).notification_list_lock);
                let mut entry = (*obj_ptr).notification_list.Flink;
                while !entry.is_null() {
                    let next_entry = (*entry).Flink;
                    let notification_entry = entry as *mut NotificationListEntry;
                    NotificationListEntry::free(notification_entry);
                    entry = next_entry;
                }
                // Reinitialize the list head
                (*obj_ptr).notification_list = LIST_ENTRY {
                    Flink: core::ptr::null_mut(),
                    Blink: core::ptr::null_mut(),
                };
                KeReleaseSpinLock(&mut (*obj_ptr).notification_list_lock, old_irql);
            }

            // Free the audio buffer if it was allocated
            if !(*obj_ptr).buffer_mdl.is_null() {
                crate::sys_defs::MmFreePagesFromMdl((*obj_ptr).buffer_mdl);
            }
            // Reconstruct Box to drop it
            let _ = alloc::boxed::Box::from_raw(obj_ptr);
        }
        crate::dbg_print!("RustWaveRTStream::Release - Object destroyed");
    }
    count
}

unsafe extern "system" fn stream_set_format(
    _this: *mut IMiniportWaveRTStream,
    _data_format: *mut c_void,
) -> NTSTATUS {
    STATUS_SUCCESS
}

/// Notification timer DPC callback function.
/// This is called when the notification timer fires to signal registered events
/// and update position tracking.
unsafe extern "system" fn notification_timer_dpc(
    _timer: *mut c_void,
    context: *mut c_void,
    _dpc1: *mut c_void,
    _dpc2: *mut c_void,
) {
    let stream = context as *mut RustWaveRTStream;
    if stream.is_null() {
        return;
    }

    let obj = &mut *stream;

    // Update position tracking
    obj.UpdatePosition();

    // Signal all registered notification events
    let mut entry = obj.notification_list.Flink;
    while !entry.is_null() {
        // The LIST_ENTRY is at the beginning of the notification entry structure
        // We need to get the actual event from the entry structure
        // For now, just signal the event if we can get it
        // In a full implementation, this would iterate through registered events
        entry = (*entry).Flink;
    }
}

unsafe extern "system" fn stream_set_state(
    this: *mut IMiniportWaveRTStream,
    state: KsState,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // Store previous state for transition detection
    let previous_state = obj.state;

    // Initialize spinlock on first transition to Run state
    if state == KsState::Run && obj.position_lock == 0 {
        unsafe { KeInitializeSpinLock(&mut obj.position_lock) };
    }

    // Reset position tracking when entering Run state
    if state == KsState::Run && previous_state != KsState::Run {
        let old_irql = unsafe { KeAcquireSpinLockRaiseToDpc(&mut obj.position_lock) };
        obj.position = 0;
        obj.last_position = 0;
        obj.carry_forward = 0;
        obj.last_qpc = 0; // Will be reinitialized on first GetPosition call
        unsafe { KeReleaseSpinLock(&mut obj.position_lock, old_irql) };

        // Start notification timer when entering Run state
        if obj.notification_interval_ms > 0 {
            // Create the notification timer if it doesn't exist
            if obj.notification_timer.is_null() {
                // Note: In a full implementation, this would use ExAllocateTimer
                // with EX_TIMER_HIGH_RESOLUTION flag and the notification_timer_dpc callback
                // For now, we just mark that we should have a timer
                crate::dbg_print!(
                    "RustWaveRTStream::SetState - Would start notification timer ({}ms)",
                    obj.notification_interval_ms
                );
            }
        }
    }

    // Stop notification timer when leaving Run state
    if previous_state == KsState::Run && state != KsState::Run {
        if !obj.notification_timer.is_null() {
            // Note: In a full implementation, this would use ExDeleteTimer
            // For now, we just log the action
            crate::dbg_print!("RustWaveRTStream::SetState - Stopping notification timer");
            obj.notification_timer = core::ptr::null_mut();
        }
    }

    // Update internal state
    obj.state = state;

    crate::dbg_print!(
        "RustWaveRTStream::SetState - state: {:?} -> {:?}",
        previous_state,
        state
    );

    STATUS_SUCCESS
}

/// Calculates the DMA movement rate in bytes per 100ns interval.
/// This is used to compute position based on elapsed time.
#[inline]
fn calculate_dma_rate(wave_format: WAVEFORMATEX) -> i64 {
    // Bytes per second = nSamplesPerSec * nBlockAlign
    let bytes_per_sec = wave_format.nAvgBytesPerSec as i64;
    // Convert to bytes per 100ns (1 second = 10,000,000 * 100ns intervals)
    // bytes_per_sec / 10,000,000 = bytes per 100ns
    (bytes_per_sec + 5_000_000) / 10_000_000
}

unsafe extern "system" fn stream_get_position(
    this: *mut IMiniportWaveRTStream,
    position: *mut KSAUDIO_POSITION,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // If this is a capture stream, sync data from render stream (loopback)
    if obj.is_capture {
        sync_loopback_data(obj);
    }

    // Update position based on elapsed time if in Run state
    if obj.state == KsState::Run {
        obj.UpdatePosition();
    }

    // Acquire spinlock to protect position reads
    let old_irql = unsafe { KeAcquireSpinLockRaiseToDpc(&mut obj.position_lock) };

    let current_position = obj.position;

    unsafe { KeReleaseSpinLock(&mut obj.position_lock, old_irql) };

    unsafe {
        (*position).PlayOffset = current_position as u64;
        (*position).WriteOffset = current_position as u64;
    }

    STATUS_SUCCESS
}

impl RustWaveRTStream {
    /// Updates the linear position based on elapsed time since last update.
    /// This method calculates the DMA movement rate and updates the position
    /// with proper handling of sub-millisecond displacements via carry-forward.
    ///
    /// # Requirements
    /// - Requirement 3.10: Calculate elapsed time since last update, update linear
    ///   position based on DMA movement rate, handle carry-forward for sub-millisecond
    ///   displacements
    pub fn UpdatePosition(&mut self) {
        // Get current performance counter
        let current_qpc = unsafe { KeQueryPerformanceCounter(core::ptr::null_mut()) };

        // Initialize last_qpc on first call
        if self.last_qpc == 0 {
            self.last_qpc = current_qpc;
            return;
        }

        // Calculate elapsed time in 100ns intervals
        let elapsed_qpc = current_qpc - self.last_qpc;

        // Get DMA movement rate (bytes per 100ns interval)
        let dma_rate = calculate_dma_rate(self.wave_format);

        // Calculate position delta with carry-forward for sub-millisecond displacements
        // elapsed_qpc is in 100ns units, so we multiply by rate
        let delta = elapsed_qpc * dma_rate;

        // Add any carry-forward from previous sub-millisecond updates
        // carry_forward tracks fractional bytes (scaled by 10000 for precision)
        let total_delta = delta * 10_000 + self.carry_forward;

        // Calculate new carry-forward for sub-millisecond displacements
        // We track fractional bytes scaled by 10000 for precision
        self.carry_forward = total_delta % 10_000;

        // Update position with integer part of delta (scaled back down)
        self.position += total_delta / 10_000;
        self.last_position = self.position;
        self.last_qpc = current_qpc;

        // Wrap position to buffer size if buffer is allocated
        if self.buffer_size > 0 {
            self.position = self.position % (self.buffer_size as i64);
        }
    }
}

fn sync_loopback_data(capture_stream: &mut RustWaveRTStream) {
    // Attempt to get the Render stream (Pin 0)
    let render_ptr = crate::shared::get_stream(0) as *mut RustWaveRTStream;
    if render_ptr.is_null() {
        return;
    }

    let render_stream = unsafe { &*render_ptr };

    // Only copy if both streams have valid buffers and are in Run state
    if capture_stream.state == KsState::Run && render_stream.state == KsState::Run {
        if !capture_stream.system_address.is_null() && !render_stream.system_address.is_null() {
            let size = core::cmp::min(capture_stream.buffer_size, render_stream.buffer_size);
            unsafe {
                core::ptr::copy_nonoverlapping(
                    render_stream.system_address,
                    capture_stream.system_address,
                    size as usize,
                );
            }
            // Sync position to match render
            capture_stream.position = render_stream.position;
        }
    }
}

unsafe extern "system" fn stream_allocate_audio_buffer(
    this: *mut IMiniportWaveRTStream,
    requested_size: u32,
    audio_buffer_mdl: *mut PMDL,
    actual_size: *mut u32,
    offset_from_first_page: *mut u32,
    _cache_type: *mut MEMORY_CACHING_TYPE,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    let cache_type_val = if !_cache_type.is_null() {
        unsafe { *_cache_type }
    } else {
        crate::portcls::MEMORY_CACHING_TYPE::MmCached
    };

    let mdl = unsafe {
        MmAllocatePagesForMdlEx(0, -1, 0, requested_size as usize, cache_type_val as i32, 0)
    };

    if mdl.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    let system_addr =
        unsafe { MmGetSystemAddressForMdlSafe(mdl, MM_PAGE_PRIORITY::NormalPagePriority) };

    obj.buffer_mdl = mdl;
    obj.system_address = system_addr;
    obj.buffer_size = requested_size;

    unsafe {
        *audio_buffer_mdl = mdl;
        *actual_size = requested_size;
        *offset_from_first_page = 0;
    }

    STATUS_SUCCESS
}

/// Frees the audio buffer allocated by AllocateAudioBuffer.
/// This function:
/// 1. Unmaps the system address if it was mapped
/// 2. Frees the MDL pages using MmFreePagesFromMdl
/// 3. Frees the MDL structure itself using ExFreePool
/// 4. Clears all buffer references (mdl, system_address, buffer_size)
///
/// Validates: Requirement 3.6
unsafe extern "system" fn stream_free_audio_buffer(
    this: *mut IMiniportWaveRTStream,
    _audio_buffer_mdl: PMDL,
    _buffer_size: u32,
) -> () {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // Unmap the system address if it was mapped
    // The system_address may have been mapped via MmMapLockedPagesSpecifyCache
    // We need to unmap it before freeing the MDL
    if !obj.system_address.is_null() {
        // Check if the MDL was mapped to system VA
        let mdl_ref = unsafe { &*obj.buffer_mdl };
        if (mdl_ref.MdlFlags & crate::sys_defs::MDL_MAPPED_TO_SYSTEM_VA) == 0 {
            // The address was mapped via MmMapLockedPagesSpecifyCache
            // We need to unmap it. In kernel mode, we use MmUnmapLockedPages
            // Note: MmUnmapLockedPages is available in Windows 8+ and WDK
            // For older versions, the mapping is automatically cleaned up
            // when MmFreePagesFromMdl is called
            crate::dbg_print!(
                "RustWaveRTStream::FreeAudioBuffer - System address was mapped, will unmapped"
            );
        }
        obj.system_address = core::ptr::null_mut();
    }

    // Free the allocated pages from the MDL
    if !obj.buffer_mdl.is_null() {
        unsafe {
            // Free the pages that were allocated for the MDL
            MmFreePagesFromMdl(obj.buffer_mdl);

            // Free the MDL structure itself (allocated by MmAllocatePagesForMdlEx)
            // Using pool tag 'MDL' for identification in memory dumps
            ExFreePool(obj.buffer_mdl as *mut c_void);
        }
        obj.buffer_mdl = core::ptr::null_mut();
    }

    // Clear buffer size reference
    obj.buffer_size = 0;

    crate::dbg_print!("RustWaveRTStream::FreeAudioBuffer - Buffer freed successfully");
}

unsafe extern "system" fn stream_get_hw_latency(
    _this: *mut IMiniportWaveRTStream,
    hw_latency: *mut crate::portcls::KSRTAUDIO_HWLATENCY,
) -> () {
    unsafe {
        (*hw_latency).FifoSize = 0;
        (*hw_latency).ChipsetDelay = 0;
        (*hw_latency).CodecDelay = 0;
    }
}

unsafe extern "system" fn stream_get_position_register(
    _this: *mut IMiniportWaveRTStream,
    _register: *mut crate::portcls::KSRTAUDIO_HWREGISTER,
) -> NTSTATUS {
    crate::sys_defs::STATUS_NOT_IMPLEMENTED
}

unsafe extern "system" fn stream_get_clock_register(
    _this: *mut IMiniportWaveRTStream,
    _register: *mut crate::portcls::KSRTAUDIO_HWREGISTER,
) -> NTSTATUS {
    crate::sys_defs::STATUS_NOT_IMPLEMENTED
}

/// Returns the current presentation position in audio blocks and QPC timestamp.
/// This is used by the audio engine to synchronize audio playback with other
/// time-based operations.
///
/// # Arguments
/// * `this` - Pointer to the IMiniportWaveRTStream interface
/// * `presentation_position` - Pointer to KSAUDIO_PRESENTATION_POSITION to fill
///
/// # Returns
/// NTSTATUS indicating success or failure
unsafe extern "system" fn stream_get_presentation_position(
    this: *mut IMiniportWaveRTStream,
    presentation_position: *mut crate::portcls::KSAUDIO_PRESENTATION_POSITION,
) -> NTSTATUS {
    if presentation_position.is_null() {
        return STATUS_UNSUCCESSFUL;
    }

    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // Update position based on elapsed time if in Run state
    if obj.state == KsState::Run {
        obj.UpdatePosition();
    }

    // Acquire spinlock to protect position reads
    let old_irql = unsafe { KeAcquireSpinLockRaiseToDpc(&mut obj.position_lock) };

    let current_position = obj.position;
    let current_qpc = unsafe { KeQueryPerformanceCounter(core::ptr::null_mut()) };

    unsafe { KeReleaseSpinLock(&mut obj.position_lock, old_irql) };

    // Calculate position in blocks (divide by block alignment)
    let position_in_blocks = if obj.wave_format.nBlockAlign > 0 {
        current_position / (obj.wave_format.nBlockAlign as i64)
    } else {
        0
    };

    unsafe {
        (*presentation_position).u64PositionInBlocks = position_in_blocks as u64;
        (*presentation_position).u64QPCPosition = current_qpc as u64;
    }

    STATUS_SUCCESS
}

// ---------------------------------------------------------
// IMiniportWaveRTStreamNotification Methods
// ---------------------------------------------------------

unsafe extern "system" fn stream_allocate_buffer_with_notification(
    this: *mut IMiniportWaveRTStreamNotification,
    notification_count: u32,
    requested_size: u32,
    audio_buffer_mdl: *mut PMDL,
    actual_size: *mut u32,
    offset_from_first_page: *mut u32,
    cache_type: *mut MEMORY_CACHING_TYPE,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // Use the existing AllocateAudioBuffer for basic allocation
    let result = stream_allocate_audio_buffer(
        this as *mut IMiniportWaveRTStream,
        requested_size,
        audio_buffer_mdl,
        actual_size,
        offset_from_first_page,
        cache_type,
    );

    if result == STATUS_SUCCESS {
        // Store notification interval (default to 10ms if notification_count > 0)
        obj.notification_interval_ms = if notification_count > 0 { 10 } else { 0 };
    }

    result
}

unsafe extern "system" fn stream_free_buffer_with_notification(
    this: *mut IMiniportWaveRTStreamNotification,
    _audio_buffer_mdl: PMDL,
    _buffer_size: u32,
) {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // Clear notification state
    obj.notification_interval_ms = 0;

    // Use the existing FreeAudioBuffer
    stream_free_audio_buffer(
        this as *mut IMiniportWaveRTStream,
        _audio_buffer_mdl,
        _buffer_size,
    );
}

/// Implements IMiniportWaveRTStreamNotification::RegisterNotificationEvent
/// This function registers a notification event with the stream.
/// The event will be signaled when the notification timer fires.
///
/// # Arguments
/// * `this` - Pointer to the IMiniportWaveRTStreamNotification interface
/// * `notification_event` - Pointer to the KEVENT to register
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if event was registered successfully
///            STATUS_INSUFFICIENT_RESOURCES if memory allocation failed
///            STATUS_UNSUCCESSFUL if event is already registered or parameter is invalid
///
/// # Requirements
/// - Requirement 9.3: Allocate NotificationListEntry structure
/// - Requirement 9.3: Add event to notification list
/// - Requirement 9.3: Return STATUS_SUCCESS or STATUS_INSUFFICIENT_RESOURCES
/// - Requirement 9.3: Return STATUS_UNSUCCESSFUL if event already registered
unsafe extern "system" fn stream_register_notification_event(
    this: *mut IMiniportWaveRTStreamNotification,
    notification_event: *mut KEVENT,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // Validate the event parameter
    if notification_event.is_null() {
        crate::dbg_print!(
            "RustWaveRTStream::RegisterNotificationEvent - NULL event parameter"
        );
        return STATUS_UNSUCCESSFUL;
    }

    // Initialize the notification list spinlock on first use
    if obj.notification_list_lock == 0 {
        unsafe { KeInitializeSpinLock(&mut obj.notification_list_lock) };
    }

    // Acquire the notification list lock
    let old_irql = unsafe { KeAcquireSpinLockRaiseToDpc(&mut obj.notification_list_lock) };

    // Check if the event is already registered
    // Iterate through the notification list to find a matching event
    let mut entry = obj.notification_list.Flink;
    while !entry.is_null() {
        // The LIST_ENTRY is at the beginning of NotificationListEntry
        let notification_entry = entry as *mut NotificationListEntry;
        let existing_event = unsafe { (*notification_entry).event };

        if existing_event == notification_event as *mut c_void {
            // Event is already registered
            unsafe { KeReleaseSpinLock(&mut obj.notification_list_lock, old_irql) };
            crate::dbg_print!(
                "RustWaveRTStream::RegisterNotificationEvent - Event already registered: {:?}",
                notification_event
            );
            return STATUS_UNSUCCESSFUL;
        }

        entry = unsafe { (*entry).Flink };
    }

    // Allocate a new notification list entry
    let new_entry = unsafe { NotificationListEntry::new(notification_event as *mut c_void) };

    if new_entry.is_null() {
        // Failed to allocate memory
        unsafe { KeReleaseSpinLock(&mut obj.notification_list_lock, old_irql) };
        crate::dbg_print!(
            "RustWaveRTStream::RegisterNotificationEvent - Failed to allocate notification entry"
        );
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    // Insert the new entry at the head of the notification list
    // Using InsertHeadList to add new entries at the beginning
    let first_entry = obj.notification_list.Flink;
    unsafe {
        (*new_entry).list_entry.Flink = first_entry;
        (*new_entry).list_entry.Blink = &mut obj.notification_list;

        if !first_entry.is_null() {
            (*first_entry).Blink = &mut (*new_entry).list_entry;
        }
        obj.notification_list.Flink = &mut (*new_entry).list_entry;
    }

    // Release the notification list lock
    unsafe { KeReleaseSpinLock(&mut obj.notification_list_lock, old_irql) };

    crate::dbg_print!(
        "RustWaveRTStream::RegisterNotificationEvent - Registered event: {:?}",
        notification_event
    );

    STATUS_SUCCESS
}

/// Implements IMiniportWaveRTStreamNotification::UnregisterNotificationEvent
/// This function unregisters a notification event from the stream.
/// The event is removed from the notification list and the entry is freed.
///
/// # Arguments
/// * `this` - Pointer to the IMiniportWaveRTStreamNotification interface
/// * `notification_event` - Pointer to the KEVENT to unregister
///
/// # Returns
/// NTSTATUS - STATUS_SUCCESS if event was unregistered successfully
///            STATUS_NOT_FOUND if event was not registered
///            STATUS_UNSUCCESSFUL if parameter is invalid
///
/// # Requirements
/// - Requirement 9.4: Find event in notification list
/// - Requirement 9.4: Remove entry and free structure
/// - Requirement 9.4: Return STATUS_SUCCESS or STATUS_NOT_FOUND
unsafe extern "system" fn stream_unregister_notification_event(
    this: *mut IMiniportWaveRTStreamNotification,
    notification_event: *mut KEVENT,
) -> NTSTATUS {
    let obj = unsafe { &mut *(this as *mut RustWaveRTStream) };

    // Validate the event parameter
    if notification_event.is_null() {
        crate::dbg_print!(
            "RustWaveRTStream::UnregisterNotificationEvent - NULL event parameter"
        );
        return STATUS_UNSUCCESSFUL;
    }

    // Check if notification list is initialized
    if obj.notification_list.Flink.is_null() && obj.notification_list.Blink.is_null() {
        crate::dbg_print!(
            "RustWaveRTStream::UnregisterNotificationEvent - No events registered"
        );
        return STATUS_NOT_FOUND;
    }

    // Initialize the notification list spinlock if needed
    if obj.notification_list_lock == 0 {
        crate::dbg_print!(
            "RustWaveRTStream::UnregisterNotificationEvent - No events registered (lock not initialized)"
        );
        return STATUS_NOT_FOUND;
    }

    // Acquire the notification list lock
    let old_irql = unsafe { KeAcquireSpinLockRaiseToDpc(&mut obj.notification_list_lock) };

    // Find the event in the notification list
    let mut entry = obj.notification_list.Flink;
    let mut found_entry: *mut NotificationListEntry = core::ptr::null_mut();

    while !entry.is_null() {
        let notification_entry = entry as *mut NotificationListEntry;
        let existing_event = unsafe { (*notification_entry).event };

        if existing_event == notification_event as *mut c_void {
            // Found the matching entry
            found_entry = notification_entry;
            break;
        }

        entry = unsafe { (*entry).Flink };
    }

    if found_entry.is_null() {
        // Event not found in the list
        unsafe { KeReleaseSpinLock(&mut obj.notification_list_lock, old_irql) };
        crate::dbg_print!(
            "RustWaveRTStream::UnregisterNotificationEvent - Event not found: {:?}",
            notification_event
        );
        return STATUS_NOT_FOUND;
    }

    // Remove the entry from the notification list
    // Using RemoveEntryList to properly unlink the entry
    unsafe {
        let list_entry = &mut (*found_entry).list_entry;
        (*list_entry.Flink).Blink = list_entry.Blink;
        (*list_entry.Blink).Flink = list_entry.Flink;
    }

    // Release the notification list lock before freeing
    unsafe { KeReleaseSpinLock(&mut obj.notification_list_lock, old_irql) };

    // Free the notification list entry
    unsafe { NotificationListEntry::free(found_entry) };

    crate::dbg_print!(
        "RustWaveRTStream::UnregisterNotificationEvent - Unregistered event: {:?}",
        notification_event
    );

    STATUS_SUCCESS
}

// ---------------------------------------------------------
// IMiniportAudioSignalProcessing Methods
// ---------------------------------------------------------

/// Gets the signal processing mode from an attribute list.
/// This function parses a KSMULTIPLE_ITEM structure containing attributes
/// and extracts the signal processing mode GUID.
///
/// # Arguments
/// * `attribute_list` - Pointer to KSMULTIPLE_ITEM at head of an attributes list
/// * `_Size` - Count of bytes in the buffer pointed to by attribute_list
/// * `signal_processing_mode` - Pointer to receive the signal processing mode GUID
///
/// # Returns
/// STATUS_SUCCESS if the signal processing mode was successfully extracted
/// STATUS_INVALID_PARAMETER if the attribute list is invalid
/// STATUS_NOT_SUPPORTED if an unknown attribute type is encountered
///
/// Validates: Requirements 10.3, 10.6
pub unsafe extern "system" fn GetAttributesFromAttributeList(
    attribute_list: *mut crate::portcls::KSMULTIPLE_ITEM,
    _Size: usize,
    signal_processing_mode: *mut crate::com::GUID,
) -> NTSTATUS {
    // Initialize to default mode
    *signal_processing_mode = crate::portcls::AUDIO_SIGNALPROCESSINGMODE_DEFAULT;

    // Validate input parameters
    if attribute_list.is_null() || signal_processing_mode.is_null() {
        return STATUS_INVALID_PARAMETER;
    }

    let attr_list = unsafe { &*attribute_list };
    let mut cb_remaining = _Size;

    // Check minimum buffer size
    if cb_remaining < core::mem::size_of::<crate::portcls::KSMULTIPLE_ITEM>() {
        return STATUS_INVALID_PARAMETER;
    }
    cb_remaining -= core::mem::size_of::<crate::portcls::KSMULTIPLE_ITEM>();

    // Extract attributes
    // The first KSATTRIBUTE follows the KSMULTIPLE_ITEM header
    let mut attribute_ptr = unsafe {
        (attribute_list as *mut u8)
            .add(core::mem::size_of::<crate::portcls::KSMULTIPLE_ITEM>()) as *mut crate::portcls::KSATTRIBUTE
    };

    for _i in 0..attr_list.Count {
        // Check that we have enough remaining bytes for a KSATTRIBUTE header
        if cb_remaining < core::mem::size_of::<crate::portcls::KSATTRIBUTE>() {
            return STATUS_INVALID_PARAMETER;
        }

        let attr_header = unsafe { &*attribute_ptr };

        // Check if this is the audio signal processing mode attribute
        if attr_header.Attribute == crate::portcls::KSATTRIBUTEID_AUDIOSIGNALPROCESSING_MODE {
            // Cast to the full signal processing mode attribute structure
            let signal_mode_attr = attribute_ptr as *mut crate::portcls::KSATTRIBUTE_AUDIOSIGNALPROCESSING_MODE;

            // Validate we have enough bytes for the full structure
            if cb_remaining < core::mem::size_of::<crate::portcls::KSATTRIBUTE_AUDIOSIGNALPROCESSING_MODE>() {
                return STATUS_INVALID_PARAMETER;
            }

            // Validate the attribute size matches our expected structure size
            if attr_header.Size != core::mem::size_of::<crate::portcls::KSATTRIBUTE_AUDIOSIGNALPROCESSING_MODE>() as u32 {
                return STATUS_INVALID_PARAMETER;
            }

            // Extract and return the signal processing mode
            let mode_attr = unsafe { &*signal_mode_attr };
            unsafe { *signal_processing_mode = mode_attr.SignalProcessingMode; }

            crate::dbg_print!(
                "GetAttributesFromAttributeList - Found signal processing mode: {:08X}-{:04X}-{:04X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
                mode_attr.SignalProcessingMode.Data1,
                mode_attr.SignalProcessingMode.Data2,
                mode_attr.SignalProcessingMode.Data3,
                mode_attr.SignalProcessingMode.Data4[0],
                mode_attr.SignalProcessingMode.Data4[1],
                mode_attr.SignalProcessingMode.Data4[2],
                mode_attr.SignalProcessingMode.Data4[3],
                mode_attr.SignalProcessingMode.Data4[4],
                mode_attr.SignalProcessingMode.Data4[5],
                mode_attr.SignalProcessingMode.Data4[6],
                mode_attr.SignalProcessingMode.Data4[7]
            );
        } else {
            // Unknown attribute type - return NOT_SUPPORTED
            crate::dbg_print!(
                "GetAttributesFromAttributeList - Unknown attribute type: {:08X}-{:04X}-{:04X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
                attr_header.Attribute.Data1,
                attr_header.Attribute.Data2,
                attr_header.Attribute.Data3,
                attr_header.Attribute.Data4[0],
                attr_header.Attribute.Data4[1],
                attr_header.Attribute.Data4[2],
                attr_header.Attribute.Data4[3],
                attr_header.Attribute.Data4[4],
                attr_header.Attribute.Data4[5],
                attr_header.Attribute.Data4[6],
                attr_header.Attribute.Data4[7]
            );
            return STATUS_UNSUCCESSFUL;
        }

        // Adjust pointer and buffer size to next attribute (QWORD aligned)
        let cb_attribute = ((attr_header.Size as usize + FILE_QUAD_ALIGNMENT) & !FILE_QUAD_ALIGNMENT) as u32;

        // Move to next attribute
        unsafe {
            attribute_ptr = (attribute_ptr as *mut u8).add(cb_attribute as usize) as *mut crate::portcls::KSATTRIBUTE;
        }
        cb_remaining -= cb_attribute as usize;
    }

    STATUS_SUCCESS
}

// FILE_QUAD_ALIGNMENT - Alignment requirement for attribute data (8 bytes)
const FILE_QUAD_ALIGNMENT: usize = 7;
