#![no_std]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

extern crate alloc;

mod com;
mod portcls;
mod shared;
mod sys_defs;
mod topology;
mod wavert;

use com::{GUID, IUnknown};
use core::ffi::c_void;
use portcls::{
    CLSID_PORT_TOPOLOGY, CLSID_PORT_WAVE_RT, IMiniportTopology, IMiniportWaveRT, IPortWaveRT,
    PPORTWAVERT, PRESOURCELIST, PcAddAdapterDevice, PcInitializeAdapterDriver, PcNewMiniport,
    PcNewPort, PcRegisterSubdevice, PcRegisterPhysicalConnection,
};
use sys_defs::{DEVICE_OBJECT, DRIVER_OBJECT, IRP, NTSTATUS, PCUNICODE_STRING, STATUS_SUCCESS};
use topology::RustMiniportTopology;
use wavert::RustMiniportWaveRT;

// Pre-computed subdevice names (avoid .encode_utf16() at IRQL)
const WAVE_SPEAKER_NAME: [u16; 12] = [
    b'W' as u16, b'a' as u16, b'v' as u16, b'e' as u16, b'S' as u16, b'p' as u16,
    b'e' as u16, b'a' as u16, b'k' as u16, b'e' as u16, b'r' as u16, 0,
];
const TOPO_SPEAKER_NAME: [u16; 16] = [
    b'T' as u16, b'o' as u16, b'p' as u16, b'o' as u16, b'l' as u16, b'o' as u16,
    b'g' as u16, b'y' as u16, b'S' as u16, b'p' as u16, b'e' as u16, b'a' as u16,
    b'k' as u16, b'e' as u16, b'r' as u16, 0,
];
const WAVE_MIC_NAME: [u16; 14] = [
    b'W' as u16, b'a' as u16, b'v' as u16, b'e' as u16, b'M' as u16, b'i' as u16,
    b'c' as u16, b'A' as u16, b'r' as u16, b'r' as u16, b'a' as u16, b'y' as u16,
    b'1' as u16, 0,
];
const TOPO_MIC_NAME: [u16; 18] = [
    b'T' as u16, b'o' as u16, b'p' as u16, b'o' as u16, b'l' as u16, b'o' as u16,
    b'g' as u16, b'y' as u16, b'M' as u16, b'i' as u16, b'c' as u16, b'A' as u16,
    b'r' as u16, b'r' as u16, b'a' as u16, b'y' as u16, b'1' as u16, 0,
];

struct KernelAllocator;

unsafe impl core::alloc::GlobalAlloc for KernelAllocator {
    unsafe fn alloc(&self, layout: core::alloc::Layout) -> *mut u8 {
        use crate::sys_defs::{ExAllocatePoolWithTag, NON_PAGED_POOL_NX};
        // Use 'VADR' as tag (0x52444156 in little-endian is 'RDAV')
        unsafe {
            crate::sys_defs::ExAllocatePoolWithTag(NON_PAGED_POOL_NX, layout.size(), 0x52444156)
                as *mut u8
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, _layout: core::alloc::Layout) {
        unsafe {
            crate::sys_defs::ExFreePool(ptr as *mut core::ffi::c_void);
        }
    }
}

#[global_allocator]
static GLOBAL: KernelAllocator = KernelAllocator;

#[unsafe(no_mangle)]
pub extern "system" fn DriverEntry(
    driver_object: *mut DRIVER_OBJECT,
    registry_path: PCUNICODE_STRING,
) -> NTSTATUS {
    // NOTE: No dbg_print! here - runs at high IRQL during early boot
    // Initialize PortCls and register AddDevice callback
    unsafe { PcInitializeAdapterDriver(driver_object, registry_path, AddDevice) }
}

unsafe extern "system" fn AddDevice(
    driver_object: *mut DRIVER_OBJECT,
    physical_device_object: *mut DEVICE_OBJECT,
) -> NTSTATUS {
    // NOTE: No dbg_print! here - runs at high IRQL during early boot
    // Create the adapter device and register StartDevice callback
    unsafe {
        PcAddAdapterDevice(
            driver_object,
            physical_device_object,
            StartDevice,
            1, // Max interfaces
            0, // Device extension size
        )
    }
}

unsafe extern "system" fn StartDevice(
    device_object: *mut DEVICE_OBJECT,
    irp: *mut IRP,
    resource_list: PRESOURCELIST,
) -> NTSTATUS {
    // NOTE: No dbg_print! early - runs at IRQL that may not have paging access
    // ==========================================
    // 1. SPEAKER WAVE & TOPOLOGY PORTS/MINIPORTS
    // ==========================================

    // WaveRT Speaker Port & Miniport
    let mut wave_speaker_port_unknown: *mut IUnknown = core::ptr::null_mut();
    let status = unsafe { PcNewPort(&mut wave_speaker_port_unknown, &CLSID_PORT_WAVE_RT) };
    if status != STATUS_SUCCESS {
        return status;
    }
    let wave_speaker_port = wave_speaker_port_unknown as *mut IPortWaveRT;

    let wave_speaker_miniport_box = alloc::boxed::Box::new(RustMiniportWaveRT::new(crate::shared::DeviceType::Speaker));
    let wave_speaker_miniport_ptr = alloc::boxed::Box::into_raw(wave_speaker_miniport_box) as *mut IUnknown;

    let status = unsafe {
        (((*wave_speaker_port).lpVtbl.read()).Init)(
            wave_speaker_port,
            device_object,
            irp,
            wave_speaker_miniport_ptr,
            core::ptr::null_mut(),
            resource_list,
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    let status = unsafe {
        let wave_speaker_miniport = wave_speaker_miniport_ptr as *mut IMiniportWaveRT;
        ((*(*wave_speaker_miniport).lpVtbl).Init)(
            wave_speaker_miniport,
            core::ptr::null_mut(),
            resource_list,
            wave_speaker_port,
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    // Speaker Topology Port & Miniport
    let mut topo_speaker_port_unknown: *mut IUnknown = core::ptr::null_mut();
    let status = unsafe { PcNewPort(&mut topo_speaker_port_unknown, &CLSID_PORT_TOPOLOGY) };
    if status != STATUS_SUCCESS {
        return status;
    }
    let topo_speaker_port = topo_speaker_port_unknown as *mut c_void;

    let topo_speaker_miniport_box = alloc::boxed::Box::new(RustMiniportTopology::new(crate::shared::DeviceType::Speaker));
    let topo_speaker_miniport_ptr = alloc::boxed::Box::into_raw(topo_speaker_miniport_box) as *mut IUnknown;

    let status = unsafe {
        let topo_speaker_miniport = topo_speaker_miniport_ptr as *mut IMiniportTopology;
        ((*(*topo_speaker_miniport).lpVtbl).Init)(
            topo_speaker_miniport,
            core::ptr::null_mut(),
            resource_list,
            topo_speaker_port,
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    // ==========================================
    // 2. MICROPHONE WAVE & TOPOLOGY PORTS/MINIPORTS
    // ==========================================

    // WaveRT Microphone Port & Miniport
    let mut wave_mic_port_unknown: *mut IUnknown = core::ptr::null_mut();
    let status = unsafe { PcNewPort(&mut wave_mic_port_unknown, &CLSID_PORT_WAVE_RT) };
    if status != STATUS_SUCCESS {
        return status;
    }
    let wave_mic_port = wave_mic_port_unknown as *mut IPortWaveRT;

    let wave_mic_miniport_box = alloc::boxed::Box::new(RustMiniportWaveRT::new(crate::shared::DeviceType::Microphone));
    let wave_mic_miniport_ptr = alloc::boxed::Box::into_raw(wave_mic_miniport_box) as *mut IUnknown;

    let status = unsafe {
        (((*wave_mic_port).lpVtbl.read()).Init)(
            wave_mic_port,
            device_object,
            irp,
            wave_mic_miniport_ptr,
            core::ptr::null_mut(),
            resource_list,
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    let status = unsafe {
        let wave_mic_miniport = wave_mic_miniport_ptr as *mut IMiniportWaveRT;
        ((*(*wave_mic_miniport).lpVtbl).Init)(
            wave_mic_miniport,
            core::ptr::null_mut(),
            resource_list,
            wave_mic_port,
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    // Microphone Topology Port & Miniport
    let mut topo_mic_port_unknown: *mut IUnknown = core::ptr::null_mut();
    let status = unsafe { PcNewPort(&mut topo_mic_port_unknown, &CLSID_PORT_TOPOLOGY) };
    if status != STATUS_SUCCESS {
        return status;
    }
    let topo_mic_port = topo_mic_port_unknown as *mut c_void;

    let topo_mic_miniport_box = alloc::boxed::Box::new(RustMiniportTopology::new(crate::shared::DeviceType::Microphone));
    let topo_mic_miniport_ptr = alloc::boxed::Box::into_raw(topo_mic_miniport_box) as *mut IUnknown;

    let status = unsafe {
        let topo_mic_miniport = topo_mic_miniport_ptr as *mut IMiniportTopology;
        ((*(*topo_mic_miniport).lpVtbl).Init)(
            topo_mic_miniport,
            core::ptr::null_mut(),
            resource_list,
            topo_mic_port,
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    // ==========================================
    // 3. REGISTER SUBDEVICES
    // ==========================================

    let status = unsafe {
        PcRegisterSubdevice(device_object, WAVE_SPEAKER_NAME.as_ptr(), wave_speaker_port_unknown)
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    let status = unsafe {
        PcRegisterSubdevice(device_object, TOPO_SPEAKER_NAME.as_ptr(), topo_speaker_port_unknown)
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    let status = unsafe {
        PcRegisterSubdevice(device_object, WAVE_MIC_NAME.as_ptr(), wave_mic_port_unknown)
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    let status = unsafe {
        PcRegisterSubdevice(device_object, TOPO_MIC_NAME.as_ptr(), topo_mic_port_unknown)
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    // ==========================================
    // 4. REGISTER PHYSICAL CONNECTIONS
    // ==========================================

    // Speaker: WaveSpeaker Port Pin 1 -> TopologySpeaker Port Pin 0
    let status = unsafe {
        PcRegisterPhysicalConnection(
            device_object,
            wave_speaker_port_unknown,
            1, // KSPIN_WAVE_RENDER3_SOURCE
            topo_speaker_port_unknown,
            0, // KSPIN_TOPO_WAVEOUT_SOURCE
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    // Microphone: TopologyMicArray1 Port Pin 1 -> WaveMicArray1 Port Pin 0
    let status = unsafe {
        PcRegisterPhysicalConnection(
            device_object,
            topo_mic_port_unknown,
            1, // KSPIN_TOPO_BRIDGE
            wave_mic_port_unknown,
            0, // KSPIN_WAVE_BRIDGE
        )
    };
    if status != STATUS_SUCCESS {
        return status;
    }

    STATUS_SUCCESS
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    crate::dbg_print!("!!! RUST KERNEL PANIC !!!");
    if let Some(location) = info.location() {
        crate::dbg_print!(
            "Panic in file '{}' at line {}, column {}",
            location.file(),
            location.line(),
            location.column()
        );
    }

    // Break into active debugger if attached
    unsafe {
        #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
        core::arch::asm!("int 3");
    }

    // Call KeBugCheck to crash cleanly if no debugger is attached (avoid infinite spinlock / watchdog timeout BSOD)
    unsafe {
        crate::sys_defs::KeBugCheck(0xDEADDEAD);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn __CxxFrameHandler3() -> i32 {
    0
}

/*
#[alloc_error_handler]
fn alloc_error(_layout: core::alloc::Layout) -> ! {
    loop {}
}
*/
