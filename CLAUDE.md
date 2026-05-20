# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is `vad_rs` - a Windows kernel-mode virtual audio driver written in Rust. It creates virtual audio playback (speaker) and capture (microphone) endpoints using the WDM (Windows Driver Model) and PortCls (Port Class) audio system.

The driver exposes:
- **Virtual Speaker (Render)**: Audio playback endpoint
- **Virtual Microphone Array (Capture)**: Audio capture endpoint

## Build Commands

**Primary build command:**
```powershell
cargo xtask bundle
```

This command:
1. Loads environment from `.env` file
2. Sets up LLVM paths for bindgen
3. Builds both debug and release targets
4. Creates deployment bundle in `target/bundle/{debug,release}/`
5. Copies and renames the DLL to `vad_rs.sys`
6. Test-signs with the local test certificate

**Individual build targets:**
```powershell
cargo build                    # Debug build
cargo build --release          # Release build
```

## Code Architecture

### Entry Points ([lib.rs](src/lib.rs))

- `DriverEntry`: Kernel driver entry, initializes PortCls
- `AddDevice`: Creates adapter device object
- `StartDevice`: Initializes WaveRT and Topology ports/miniports, registers subdevices and physical connections

### Core Modules

- **[wavert.rs](src/wavert.rs)**: WaveRT miniport implementation
  - `RustMiniportWaveRT`: Main audio streaming miniport
  - Handles pin creation, streaming I/O, notification events
  - Data range: 16-24 bit, 44.1-96kHz stereo

- **[topology.rs](src/topology.rs)**: Topology miniport implementation
  - `RustMiniportTopology`: Control interface (volume, mute, jack detection)
  - Pins for bridge connections between WaveRT and system

- **[portcls.rs](src/portcls.rs)**: PortCls function bindings
  - `PcInitializeAdapterDriver`, `PcAddAdapterDevice`
  - `PcNewPort`, `PcNewMiniport`
  - `PcRegisterSubdevice`, `PcRegisterPhysicalConnection`

- **[com.rs](src/com.rs)**: COM interface vtable definitions
  - `IUnknown`, `IMiniport`, `IMiniportWaveRT`, `IMiniportTopology`
  - Uses `#[repr(C)]` with raw pointer vtable access

- **[sys_defs.rs](src/sys_defs.rs)**: Windows kernel API bindings
  - `ExAllocatePoolWithTag`, `ExFreePool`
  - `KeBugCheck`, `KeInitializeSpinLock`
  - `MmAllocatePagesForMdlEx`, `MmFreePagesFromMdl`

- **[shared.rs](src/shared.rs)**: Shared device type enumeration (Speaker, Microphone)

## Driver Model

The driver uses a bi-directional audio graph:

```
Speaker:
  WaveRT Port Pin 0 (Streaming In) → WaveRT Port Pin 1 (Bridge Out)
    ↓
  Physical Connection
    ↓
  Topology Port Pin 0 (Bridge In) → Topology Port Pin 1 (Speaker Out)

Microphone:
  Topology Port Pin 0 (Mic Array In) → Topology Port Pin 1 (Bridge Out)
    ↓
  Physical Connection
    ↓
  WaveRT Port Pin 0 (Bridge In) → WaveRT Port Pin 1 (Capture Out)
```

Subdevice names registered: `WaveSpeaker`, `TopologySpeaker`, `WaveMicArray1`, `TopologyMicArray1`

## Code Patterns

- **no_std kernel environment**: Uses `#[global_allocator]` with custom pool allocator
- **COM implementation**: Manual vtable manipulation via `lpVtbl` field reads
- **Debug output**: `crate::dbg_print!` macro for kernel debugging
- **Panic handler**: Calls `KeBugCheck(0xDEADDEAD)` on panic
- **Unsafe FFI**: Extensive use of unsafe blocks for Windows API calls
- **Spinlocks**: Used for thread synchronization in notification handling

## Environment Configuration

Configure in `.env` file (copy from `.env.template`):
- `LIBCLANG_PATH`: Path to LLVM bin directory
- `WDKContentRoot`: Windows Kits root folder
- `WDKVersion`: Specific WDK version (e.g., `10.0.28000.0`)

## Testing Installation

1. Enable test signing: `bcdedit /set testsigning on` (requires restart)
2. Install test cert into Trusted Root and Trusted Publishers stores
3. Install driver: `pnputil /add-driver vad_rs.inf /install`
4. Verify in Device Manager under "Sound, video and game controllers"