use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const INF_CONTENT: &str = r#"[Version]
Signature   = "$Windows NT$"
Class       = MEDIA
Provider    = %ProviderName%
ClassGUID   = {4d36e96c-e325-11ce-bfc1-08002be10318}
DriverVer   = 05/17/2026, 1.0.0.0
CatalogFile = vad_rs.cat
PnpLockDown = 1

[SourceDisksNames]
222="Rust Virtual Audio Driver Disk","",222

[SourceDisksFiles]
vad_rs.sys=222

[SignatureAttributes]
vad_rs.sys=SignatureAttributes.DRM

[SignatureAttributes.DRM]
DRMLevel=1300

[SignatureAttributes.PETrust]
PETrust=true

[Manufacturer]
%MfgName%=VAD_RS,NTamd64,NTamd64.10.0

[VAD_RS.NTamd64]
%VAD_RS_SA.DeviceDesc%=VAD_RS_SA, ROOT\VirtualAudioDriverRS

[VAD_RS.NTamd64.10.0]
%VAD_RS_SA.DeviceDesc%=VAD_RS_SA, ROOT\VirtualAudioDriverRS

[DestinationDirs]
DefaultDestDir=12
VAD_RS_SA.CopyList=12

;======================================================
; VAD_RS_SA
;======================================================
[VAD_RS_SA.CopyList]
vad_rs.sys

[VAD_RS_SA.AddReg]
HKR,,AssociatedFilters,,"wdmaud,swmidi,redbook"
HKR,,Driver,,vad_rs.sys

HKR,PowerSettings,SingleComponentMultiFxStates,3,1,0,0,0  ; Turn on multi Fx support.
HKR,PowerSettings,ConservationIdleTime,3,3,0,0,0          ; 3 seconds for idle power management when on battery
HKR,PowerSettings,PerformanceIdleTime,3,3,0,0,0           ; 3 seconds for idle power management when on AC power
HKR,PowerSettings,IdlePowerState,3,3,0,0,0                ; go to D3 for idle power management

HKR,Drivers,SubClasses,,"wave,midi,mixer"

HKR,Drivers\wave\wdmaud.drv,Driver,,wdmaud.drv
HKR,Drivers\midi\wdmaud.drv,Driver,,wdmaud.drv
HKR,Drivers\mixer\wdmaud.drv,Driver,,wdmaud.drv

HKR,Drivers\wave\wdmaud.drv,Description,,%VAD_RS_SA.DeviceDesc%
HKR,Drivers\mixer\wdmaud.drv,Description,,%VAD_RS_SA.DeviceDesc%

;======================================================
; capture interfaces: mic array (internal: front)
;======================================================
[VAD_RS.I.WaveMicArray1]
AddReg=VAD_RS.I.WaveMicArray1.AddReg
[VAD_RS.I.WaveMicArray1.AddReg]
HKR,,CLSID,,%Proxy.CLSID%
HKR,,FriendlyName,,%VAD_RS.WaveMicArray1.szPname%

[VAD_RS.I.TopologyMicArray1]
AddReg=VAD_RS.I.TopologyMicArray1.AddReg

[VAD_RS.I.TopologyMicArray1.AddReg]
HKR,,CLSID,,%Proxy.CLSID%
HKR,,FriendlyName,,%VAD_RS.TopologyMicArray1.szPname%

HKR,EP\0,%PKEY_AudioEndpoint_Association%,,%KSNODETYPE_ANY%

; The following lines opt-in to pull mode.
HKR,EP\0,%PKEY_AudioEndpoint_Supports_EventDriven_Mode%,0x00010001,0x1

;======================================================
; render interfaces: speaker (internal)
;======================================================
[VAD_RS.I.WaveSpeaker]
AddReg=VAD_RS.I.WaveSpeaker.AddReg

[VAD_RS.I.WaveSpeaker.AddReg]
HKR,,CLSID,,%Proxy.CLSID%
HKR,,FriendlyName,,%VAD_RS.WaveSpeaker.szPname%

[VAD_RS.I.TopologySpeaker]
AddReg=VAD_RS.I.TopologySpeaker.AddReg

[VAD_RS.I.TopologySpeaker.AddReg]
HKR,,CLSID,,%Proxy.CLSID%
HKR,,FriendlyName,,%VAD_RS.TopologySpeaker.szPname%

HKR,EP\0,%PKEY_AudioEndpoint_Association%,,%KSNODETYPE_ANY%

;======================================================
; VAD_RS_SA Services
;======================================================
[VAD_RS_SA.NTamd64]
Include=ks.inf,wdmaudio.inf
Needs=KS.Registration, WDMAUDIO.Registration
CopyFiles=VAD_RS_SA.CopyList
AddReg=VAD_RS_SA.AddReg

[VAD_RS_SA.NTamd64.Interfaces]
AddInterface=%KSCATEGORY_AUDIO%, %KSNAME_WaveSpeaker%, VAD_RS.I.WaveSpeaker
AddInterface=%KSCATEGORY_RENDER%, %KSNAME_WaveSpeaker%, VAD_RS.I.WaveSpeaker
AddInterface=%KSCATEGORY_REALTIME%, %KSNAME_WaveSpeaker%, VAD_RS.I.WaveSpeaker
AddInterface=%KSCATEGORY_AUDIO%, %KSNAME_TopologySpeaker%, VAD_RS.I.TopologySpeaker
AddInterface=%KSCATEGORY_TOPOLOGY%, %KSNAME_TopologySpeaker%, VAD_RS.I.TopologySpeaker

AddInterface=%KSCATEGORY_AUDIO%,    %KSNAME_WaveMicArray1%, VAD_RS.I.WaveMicArray1
AddInterface=%KSCATEGORY_REALTIME%, %KSNAME_WaveMicArray1%, VAD_RS.I.WaveMicArray1
AddInterface=%KSCATEGORY_CAPTURE%,  %KSNAME_WaveMicArray1%, VAD_RS.I.WaveMicArray1
AddInterface=%KSCATEGORY_AUDIO%,    %KSNAME_TopologyMicArray1%, VAD_RS.I.TopologyMicArray1
AddInterface=%KSCATEGORY_TOPOLOGY%, %KSNAME_TopologyMicArray1%, VAD_RS.I.TopologyMicArray1

[VAD_RS_SA.NTamd64.Services]
AddService=vad_rs,0x00000002,VAD_RS_Service_Inst

[VAD_RS_Service_Inst]
DisplayName=%VAD_RS.SvcDesc%
ServiceType=1
StartType=3
ErrorControl=1
ServiceBinary=%12%\vad_rs.sys

[VAD_RS_SA.NTamd64.HW]
AddReg = AUDIOHW.AddReg


[AUDIOHW.AddReg]
HKR,,DeviceType,0x10001,0x0000001D
HKR,,Security,,"D:P(A;;GA;;;SY)(A;;GRGWGX;;;BA)(A;;GRGWGX;;;WD)(A;;GRGWGX;;;RC)"

;======================================================
; COMMON
;======================================================
[Strings]
KSNAME_WaveSpeaker="WaveSpeaker"
KSNAME_TopologySpeaker="TopologySpeaker"

KSNAME_WaveMicArray1="WaveMicArray1"
KSNAME_TopologyMicArray1="TopologyMicArray1"

Proxy.CLSID="{17CCA71B-ECD7-11D0-B908-00A0C9223196}"
KSCATEGORY_AUDIO="{6994AD04-93EF-11D0-A3CC-00A0C9223196}"
KSCATEGORY_RENDER="{65E8773E-8F56-11D0-A3B9-00A0C9223196}"
KSCATEGORY_CAPTURE="{65E8773D-8F56-11D0-A3B9-00A0C9223196}"
KSCATEGORY_REALTIME ="{EB115FFC-10C8-4964-831D-6DCB02E6F23F}"
KSCATEGORY_TOPOLOGY = "{DDA54A40-1E4C-11D1-A050-405705C10000}"

KSNODETYPE_ANY   = "{00000000-0000-0000-0000-000000000000}"

PKEY_AudioEndpoint_Association               = "{1DA5D803-D492-4EDD-8C23-E0C0FFEE7F0E},2"
PKEY_AudioEndpoint_Supports_EventDriven_Mode = "{1DA5D803-D492-4EDD-8C23-E0C0FFEE7F0E},7"

ProviderName = "LogicCuteGuy"
MfgName      = "LogicCuteGuy"
MsCopyRight  = "LogicCuteGuy"

VAD_RS_SA.DeviceDesc="Rust Virtual Audio Device"
VAD_RS.SvcDesc="Rust Virtual Audio Driver Service"

VAD_RS.WaveSpeaker.szPname="Rust Virtual Audio Speaker"
VAD_RS.TopologySpeaker.szPname="Rust Virtual Audio Topology"

VAD_RS.WaveMicArray1.szPname="Rust Virtual Audio Microphone"
VAD_RS.TopologyMicArray1.szPname="Rust Virtual Audio Topology Mic"
"#;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args[1] != "bundle" {
        print_usage();
        std::process::exit(1);
    }

    if let Err(e) = run_bundle() {
        eprintln!("Error running bundle command: {}", e);
        std::process::exit(1);
    }
}

fn print_usage() {
    println!("Usage:");
    println!("  cargo xtask bundle     Compiles, copies, generates INFs, and test-signs the driver package");
}

fn load_env_file(crate_root: &Path) {
    let env_path = crate_root.join(".env");
    if env_path.exists() {
        println!("Loading local environment configuration from {:?}", env_path);
        if let Ok(content) = fs::read_to_string(&env_path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                if let Some(pos) = trimmed.find('=') {
                    let key = trimmed[..pos].trim();
                    let val = trimmed[pos + 1..].trim();
                    // Strip enclosing quotes if any
                    let parsed_val = if (val.starts_with('"') && val.ends_with('"')) || (val.starts_with('\'') && val.ends_with('\'')) {
                        &val[1..val.len() - 1]
                    } else {
                        val
                    };
                    unsafe {
                        env::set_var(key, parsed_val);
                    }
                    println!("  Env set: {} = {}", key, parsed_val);
                }
            }
        }
    } else {
        println!("No local .env file found. Using defaults or pre-configured host environment variables.");
    }
}

fn run_bundle() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Starting cargo-xtask Driver Bundle Utility ===");

    // Retrieve directory paths first to locate .env
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let crate_root = manifest_dir.parent().ok_or("Cannot resolve parent directory of manifest")?;

    // Load .env first if it exists
    load_env_file(crate_root);

    // Set fallback defaults if not set in .env or existing host environment
    let defaults = [
        ("LIBCLANG_PATH", r"C:\Program Files\LLVM\bin"),
        ("WDKContentRoot", r"D:\Windows Kits\10"),
        ("WDKVersion", "10.0.28000.0"),
        ("BINDGEN_EXTRA_CLANG_ARGS", "-I\"D:/Windows Kits/10/Include/10.0.26100.0/shared\" -I\"D:/Windows Kits/10/Include/10.0.26100.0/um\""),
    ];

    for (key, default_val) in defaults {
        if env::var(key).is_err() {
            unsafe {
                env::set_var(key, default_val);
            }
            println!("  Env set fallback: {} = {}", key, default_val);
        }
    }

    // Dynamic prepending of LIBCLANG_PATH to PATH for bindgen toolchain detection
    if let Ok(libclang_path) = env::var("LIBCLANG_PATH") {
        if let Ok(path) = env::var("PATH") {
            let new_path = format!("{};{}", libclang_path, path);
            unsafe {
                env::set_var("PATH", new_path);
            }
        }
    }
    let target_dir = crate_root.join("target");
    let bundle_dir = target_dir.join("bundle");
    let debug_bundle = bundle_dir.join("debug");
    let release_bundle = bundle_dir.join("release");

    // Clear bundle directory before starting builds
    if bundle_dir.exists() {
        println!("Cleaning existing bundle directory at {:?}", bundle_dir);
        fs::remove_dir_all(&bundle_dir)?;
    }

    // 1. Run Cargo Builds
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    
    println!("Building Debug driver binary (vad_rs)...");
    let status = Command::new(&cargo)
        .args(&["build", "--package", "vad_rs"])
        .current_dir(crate_root)
        .status()?;
    if !status.success() {
        return Err("Cargo debug build failed".into());
    }

    println!("Building Release driver binary (vad_rs)...");
    let status = Command::new(&cargo)
        .args(&["build", "--package", "vad_rs", "--release"])
        .current_dir(crate_root)
        .status()?;
    if !status.success() {
        return Err("Cargo release build failed".into());
    }

    // 2. Setup Bundle Directories
    println!("Creating bundle directories under target/bundle...");
    fs::create_dir_all(&debug_bundle)?;
    fs::create_dir_all(&release_bundle)?;

    // 3. Copy and Rename Driver Files
    let debug_dll = target_dir.join("debug").join("vad_rs.dll");
    let release_dll = target_dir.join("release").join("vad_rs.dll");

    let debug_sys = debug_bundle.join("vad_rs.sys");
    let release_sys = release_bundle.join("vad_rs.sys");

    let debug_pdb = target_dir.join("debug").join("vad_rs.pdb");
    let release_pdb = target_dir.join("release").join("vad_rs.pdb");

    if debug_dll.exists() {
        fs::copy(&debug_dll, &debug_sys)?;
        println!("Copied Debug driver to {:?}", debug_sys);
        if debug_pdb.exists() {
            let dest_pdb = debug_bundle.join("vad_rs.pdb");
            fs::copy(&debug_pdb, &dest_pdb)?;
            println!("Copied Debug PDB symbols to {:?}", dest_pdb);
        }
    } else {
        println!("Warning: Debug DLL not found at {:?}", debug_dll);
    }

    if release_dll.exists() {
        fs::copy(&release_dll, &release_sys)?;
        println!("Copied Release driver to {:?}", release_sys);
        if release_pdb.exists() {
            let dest_pdb = release_bundle.join("vad_rs.pdb");
            fs::copy(&release_pdb, &dest_pdb)?;
            println!("Copied Release PDB symbols to {:?}", dest_pdb);
        }
    } else {
        println!("Warning: Release DLL not found at {:?}", release_dll);
    }

    // 4. Generate WDM INF Installer Files
    let debug_inf = debug_bundle.join("vad_rs.inf");
    let release_inf = release_bundle.join("vad_rs.inf");

    let write_inf_utf16 = |path: &std::path::Path| -> Result<(), Box<dyn std::error::Error>> {
        let mut bytes = vec![0xFF, 0xFE]; // UTF-16 LE BOM
        for wchar in INF_CONTENT.encode_utf16() {
            bytes.extend_from_slice(&wchar.to_le_bytes());
        }
        fs::write(path, bytes)?;
        Ok(())
    };
    write_inf_utf16(&debug_inf)?;
    write_inf_utf16(&release_inf)?;
    println!("Wrote INF configuration files to both bundle profiles.");

    // 5. Test-Sign Driver Binaries
    let wdk_root_str = env::var("WDKContentRoot").unwrap_or_else(|_| r"D:\Windows Kits\10".to_string());
    let wdk_root = Path::new(&wdk_root_str);
    let mut signtool_path = wdk_root.join(r"bin\10.0.26100.0\x64\signtool.exe");
    if !signtool_path.exists() {
        // Search bin directory for any version subdirectory with x64/signtool.exe
        let bin_dir = wdk_root.join("bin");
        if bin_dir.exists() {
            if let Ok(entries) = fs::read_dir(&bin_dir) {
                for entry in entries.flatten() {
                    let path = entry.path().join(r"x64\signtool.exe");
                    if path.exists() {
                        signtool_path = path;
                        break;
                    }
                }
            }
        }
    }

    let mut inf2cat_path = wdk_root.join(r"bin\10.0.28000.0\x86\inf2cat.exe");
    if !inf2cat_path.exists() {
        let bin_dir = wdk_root.join("bin");
        if bin_dir.exists() {
            if let Ok(entries) = fs::read_dir(&bin_dir) {
                for entry in entries.flatten() {
                    let path_x86 = entry.path().join(r"x86\inf2cat.exe");
                    if path_x86.exists() {
                        inf2cat_path = path_x86;
                        break;
                    }
                    let path_x64 = entry.path().join(r"x64\inf2cat.exe");
                    if path_x64.exists() {
                        inf2cat_path = path_x64;
                        break;
                    }
                }
            }
        }
    }

    // Generate security catalogs (.cat) via inf2cat
    let run_inf2cat = |dir: &PathBuf| -> Result<(), Box<dyn std::error::Error>> {
        if inf2cat_path.exists() {
            println!("WDK Inf2Cat found at {:?}. Generating driver package catalog...", inf2cat_path);
            let status = Command::new(&inf2cat_path)
                .args(&[
                    &format!("/driver:{}", dir.to_str().ok_or("Invalid path string")?),
                    "/os:10_X64"
                ])
                .status()?;
            if status.success() {
                println!("Successfully generated catalog file for {:?}", dir);
            } else {
                println!("Warning: Inf2Cat failed for {:?}", dir);
            }
        } else {
            println!("Warning: Inf2Cat not found at {:?}. Skipping catalog generation.", inf2cat_path);
        }
        Ok(())
    };

    run_inf2cat(&debug_bundle)?;
    run_inf2cat(&release_bundle)?;

    if signtool_path.exists() {
        println!("WDK signtool found! Signing the kernel binaries and catalogs using certificate...");
        
        let sign_file = |path: &PathBuf| -> Result<(), Box<dyn std::error::Error>> {
            if path.exists() {
                let status = Command::new(&signtool_path)
                    .args(&[
                        "sign",
                        "/v",
                        "/s", "My",
                        "/n", "VirtualAudioDriverRS-Test",
                        "/fd", "sha256",
                        "/t", "http://timestamp.digicert.com",
                        path.to_str().ok_or("Invalid path string")?
                    ])
                    .status()?;
                if status.success() {
                    println!("Successfully test-signed {:?}", path);
                } else {
                    println!("Warning: Failed to sign {:?}", path);
                }
            }
            Ok(())
        };

        sign_file(&debug_sys)?;
        sign_file(&debug_bundle.join("vad_rs.cat"))?;
        sign_file(&release_sys)?;
        sign_file(&release_bundle.join("vad_rs.cat"))?;
    } else {
        println!("Warning: Signtool not found at {:?}. Skipping automatic code signing.", signtool_path);
    }

    println!("================================================");
    println!("Bundle creation successfully completed!");
    println!("Locations:");
    println!("  Debug Bundle: {:?}", debug_bundle);
    println!("  Release Bundle: {:?}", release_bundle);
    println!("================================================");

    Ok(())
}
