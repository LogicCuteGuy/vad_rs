# Windows Virtual Audio Driver in Rust (`vad_rs`)

A high-performance kernel-mode Windows Virtual Audio Driver written in Rust. It utilizes the official Microsoft Windows Driver Kit (WDK) bindings (`wdk`, `wdk-sys`, and `wdk-alloc` crates) to implement virtual audio playback and capture endpoints within the WDM (Windows Driver Model) framework.

---

## 🚀 Features

- **100% Rust-Based Driver Logic:** Implemented on top of Microsoft's safe and unsafe WDK Rust ecosystem.
- **Bi-Directional Endpoints:** 
  - **Virtual Speaker (Render):** Renders audio stream playback.
  - **Virtual Microphone Array (Capture):** Captures incoming audio streams.
- **Modern Streaming Features:** Supports event-driven (pull-mode) streaming for low latency.
- **Developer-Focused Toolchain:** Fully automated compilation, packaging, and test-signing with a custom Rust-based build utility (`cargo xtask`).

---

## 🛠️ Prerequisites

To build and compile this kernel driver locally, ensure the following tools are installed on your Windows machine:

1. **Rust Toolchain:** Stable Rust with the `2024` edition target.
2. **LLVM / Clang:** Used by `bindgen` to generate Rust bindings for the complex Windows WDK C headers.
   - Recommended: [LLVM Windows Installer](https://releases.llvm.org/) (ensure `libclang.dll` is in `C:\Program Files\LLVM\bin` or your configured path).
3. **Windows 10 / 11 SDK & WDK:** The official Windows Software Development Kit and Windows Driver Kit.
   - Recommended WDK versions: `10.0.26100.0` or higher.

---

## ⚙️ Local Configuration

Before building the driver, configure your local development environment paths using the `.env` file template:

1. Copy the environment configuration template:
   ```powershell
   copy .env.template .env
   ```
2. Open the newly created `.env` file and customize the paths to match your local installation:
   - **`LIBCLANG_PATH`:** Path to your LLVM bin directory containing `libclang.dll`.
   - **`WDKContentRoot`:** Root folder of your Windows Kits installation (e.g., `D:\Windows Kits\10` or `C:\Program Files (x86)\Windows Kits\10`).
   - **`WDKVersion`:** The exact version folder of your installed kernel headers (e.g., `10.0.28000.0`).
   - **`BINDGEN_EXTRA_CLANG_ARGS`:** System include arguments matching your specific SDK/WDK path structure.

---

## 📦 Building & Packaging

The repository comes with a built-in packaging workflow managed by **`cargo-xtask`**.

To compile, bundle, and automatically test-sign the driver package for both **Debug** and **Release** configurations:

```powershell
cargo xtask bundle
```

### What `cargo xtask bundle` does:
1. Loads environment configurations dynamically from [.env](.env).
2. Sets up LLVM `libclang.dll` paths on the process `PATH` so `bindgen` executes without failure.
3. Automatically triggers standard `cargo build` for both debug and release targets of `vad_rs`.
4. Creates a consolidated deployment bundle under:
   - Debug Bundle: `target/bundle/debug/`
   - Release Bundle: `target/bundle/release/`
5. Automatically copies and renames the output dynamic library into a kernel driver file (`vad_rs.sys`).
6. Copies the customized WDM installer configuration file (`vad_rs.inf`).
7. Searches your WDK directory to find `signtool.exe` and test-signs the kernel binaries (`vad_rs.sys`) with your local test certificate.

---

## ⚠️ BDOS Error Troubleshooting

**Read this FIRST if your system won't boot after installing the driver.**

If you encounter a BDOS error (blue screen with "BOOT_DEVICE" error) after installing the driver, it means Windows failed to load the driver during early boot. This is critical because audio drivers load very early in the boot sequence.

### Immediate Recovery

If your system won't boot after installing the driver:

1. **WinRE Recovery (Recommended):**
   - Power off, then hold `Shift` + press power button to turn on
   - Keep holding Shift until you see "Choose an option"
   - Go to **Troubleshoot → Advanced options → Command Prompt**
   - Run: `pnputil /delete-driver vad_rs.inf /uninstall`

2. **If pnputil fails in WinRE:**
   - Boot to recovery terminal and run: `bcdedit /set testsigning off`

3. **Safe Mode (alternative):**
   - Boot to WinRE → Troubleshoot → Advanced → Startup Settings → Restart
   - Select "Disable driver signature enforcement" or Safe Mode
   - In Windows: `pnputil /delete-driver vad_rs.inf /uninstall`

### Common Causes

1. **Driver Signature Verification Failed:**
   - Ensure test signing is enabled: `bcdedit /set testsigning on`
   - Verify cert is in Trusted Root CA and Trusted Publishers stores
   - Check: `bcdedit /enum all | findstr "testsigning"`

2. **DriverEntry or AddDevice Failed:**
   - Check Event Viewer → Windows Logs → System for error details
   - Likely failing on: PcNewPort(), PcRegisterSubdevice(), or PcRegisterPhysicalConnection()

3. **Missing PortCls Dependencies:**
   - Driver depends on wdmaud.sys (PortCls)
   - Ensure Windows audio system is functional first

4. **Miniport Initialization Failure:**
   - Check that WaveRT/Topology miniport returns valid DataRange and Pin config

### Prevention Tips

- **Always test in a virtual machine first** (Hyper-V, VirtualBox)
- **Keep a backup** of vad_rs.sys and vad_rs.inf before rebuilding
- **Backup boot entries**: `bcdedit /export backup.bcd`

---

## 🧪 Installation & Testing

To install and test the driver on your development machine:

1. **Enable Windows Test Signing Mode** (requires Administrator privileges):
   ```powershell
   bcdedit /set testsigning on
   ```
   *Restart your system after running this command to apply the test mode.*

2. **Trust the Test Certificate:**
   Install the signing certificate used during compilation (`VirtualAudioDriverRS-Test`) into the **Trusted Root Certification Authorities** and **Trusted Publishers** stores of your local machine.

3. **Install the Driver Package:**
   Navigate to the generated bundle directory (`target/bundle/release/`) and install using `pnputil`:
   ```powershell
   pnputil /add-driver vad_rs.inf /install
   ```

4. **Verify in Device Manager:**
   Open Windows Device Manager. Under **Sound, video and game controllers**, you should see the newly installed **Rust Virtual Audio Device**.

## 📄 License

If your system won't boot after installing the driver:

1. **WinRE Recovery (Recommended):**
   - Power off, then hold `Shift` + press power button to turn on
   - Keep holding Shift until you see "Choose an option"
   - Go to **Troubleshoot → Advanced options → Command Prompt**
   - Run: `pnputil /delete-driver vad_rs.inf /uninstall`

2. **If pnputil fails in WinRE:**
   - Boot to recovery terminal and run: `bcdedit /set testsigning off`

3. **Safe Mode (alternative):**
   - Boot to WinRE → Troubleshoot → Advanced → Startup Settings → Restart
   - Select "Disable driver signature enforcement" or Safe Mode
   - In Windows: `pnputil /delete-driver vad_rs.inf /uninstall`

#### Common Causes & Fixes

1. **Driver Signature Verification Failed:**
   ```
   Symptom: Driver loads but is rejected by Patch Guard or Secure Boot
   Fix: Ensure test signing is enabled and cert is in Trusted Root CA
   Check: bcdedit /enum all | findstr "testsigning"
   ```

2. **DriverEntry or AddDevice Failed:**
   ```
   Symptom: Event Viewer shows "Device could not be started"
   Fix: Check StartDevice return status - likely failing on:
        - PcNewPort() for WaveRT or Topology
        - PcRegisterSubdevice() for one of the 4 subdevices
        - PcRegisterPhysicalConnection() for pin connections
   ```

3. **Missing PortCls Dependencies:**
   ```
   Symptom: "The dependency service or group failed to start"
   Fix: The driver depends on wdmaud.sys (PortCls) - ensure Windows
        audio system is functional first. Try installing over
        an existing working audio device rather than ROOT.
   ```

4. **Miniport Initialization Failure:**
   ```
   Symptom: IRP pending timeout or init failure
   Fix: Check that WaveRT/Topology miniport:
        - Returns valid DataRange and Pin config
        - Handles IRP_MJ_CREATE / IRP_MJ_CLOSE
        - Has proper pin counts for streaming
   ```

5. **Physical Connection Pin Mismatch:**
   ```
   Symptom: Subdevices registered but no audio works
   Fix: Verify KSPIN_* constants match between WaveRT
        and Topology pins. Common issue: wrong source
        pin numbers in PcRegisterPhysicalConnection()
   ```

#### Debugging Steps

1. **Check Event Viewer after failed boot attempt:**
   ```
   Open: eventvwr.msc
   Path: Windows Logs → System
   Look for: Source = Microsoft-Windows-Kernel-PnP
             Source = EventLog
   Filter: Error level, time of last boot
   ```

2. **Use WinDbg for kernel debugging:**
   - Set up kernel debug via `bcdedit /debug on`
   - Connect with WinDbg to see driver load messages
   - Use `!analyze -v` for blue screen analysis

3. **Check with Device Manager (after recovery):**
   ```powershell
   # View driver loading status
   pnputil /enum-drivers
   # View installed devices
   pnputil /enum-devices
   ```

4. **Binary check (verify signing):**
   ```powershell
   # Check driver signature
   signtool verify /v /pa vad_rs.sys
   # Verify certificate chain
   signtool verify /v /c VirtualAudioDriverRS-Test.pfx vad_rs.sys
   ```

5. **Start Type Consideration:**
   - Current INF uses `StartType = 3` (SERVICE_DEMAND_START)
   - For debugging, consider changing to boot-start to see load order
   - Edit INF: `StartType=0` (SERVICE_BOOT_START) but this is riskier

#### Prevention Tips

- **Always test in a virtual machine first** (Hyper-V, VirtualBox)
- **Keep a backup of the working driver**: Copy `vad_rs.sys` and `vad_rs.inf` before rebuilding
- **Use a secondary test account** or boot configuration to easily roll back
- **Don't install as ROOT initially**: Create an ACPI enumerable device instance instead
- **Backup boot entries**: Run `bcdedit /export backup.bcd` before testing new drivers

---

## 📄 License

This project is licensed under the **MIT License**. See the [LICENSE](LICENSE) file for details.
