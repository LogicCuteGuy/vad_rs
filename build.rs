fn main() -> Result<(), wdk_build::ConfigError> {
    // Load .env file for build-time environment variables  
    let _ = dotenvy::dotenv();
    
    let _ = wdk_build::Config::from_env_auto()?.configure_binary_build();
    
    // Disable exception handling for kernel mode - prevents _CxxFrameHandler3
    // This MUST be passed via RUSTFLAGS environment variable
    println!("cargo:rustc-env=RUSTFLAGS=-Cpanic=abort");
    println!("cargo:rustc-env=RUSTFLAGS=-Zno-unwind=tables");
    
    // Windows kernel driver specific linker flags
    println!("cargo:rustc-link-arg=/NOEXEC");
    println!("cargo:rustc-link-arg=/IGNORE:4006");
    
    // Explicitly add link search paths for WDK kernel libraries if not done by wdk-build
    if let (Ok(root), Ok(ver)) = (std::env::var("WDKContentRoot"), std::env::var("WDKVersion")) {
        println!("cargo:rustc-link-search=native={}\\Lib\\{}\\km\\x64", root, ver);
    } else {
        println!("cargo:rustc-link-search=native=D:\\Windows Kits\\10\\Lib\\10.0.28000.0\\km\\x64");
    }
    println!("cargo:rustc-link-lib=dylib=ntoskrnl");
    println!("cargo:rustc-link-lib=dylib=portcls");
    println!("cargo:rustc-link-lib=dylib=hal");

    // Add driver specific linker arguments to build a proper WDM kernel driver
    println!("cargo:rustc-link-arg=/DRIVER");
    println!("cargo:rustc-link-arg=/ENTRY:DriverEntry");
    println!("cargo:rustc-link-arg=/SUBSYSTEM:NATIVE");
    println!("cargo:rustc-link-arg=/GUARD:NO"); // Disable Control Flow Guard (CFG) / CastGuard

    Ok(())
}
