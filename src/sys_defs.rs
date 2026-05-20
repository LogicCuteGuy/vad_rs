#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(unused_imports)]

use core::ffi::c_void;

pub type NTSTATUS = i32;
pub const STATUS_SUCCESS: NTSTATUS = 0;
pub const STATUS_NOT_IMPLEMENTED: NTSTATUS = -1073741822; // 0xC0000002
pub const STATUS_INSUFFICIENT_RESOURCES: NTSTATUS = -1073741670; // 0xC000009A
pub const STATUS_NO_MATCH: NTSTATUS = -1073741200; // 0xC0000272
pub const STATUS_UNSUCCESSFUL: NTSTATUS = -1073741701; // 0xC0000001
pub const STATUS_INVALID_PARAMETER: NTSTATUS = -1073741811; // 0xC000000D
pub const STATUS_BUFFER_TOO_SMALL: NTSTATUS = -1073741725; // 0xC0000023
pub const STATUS_NOT_SUPPORTED: NTSTATUS = -1073741653; // 0xC00000AB
pub const STATUS_NOT_FOUND: NTSTATUS = -1073741702; // 0xC0000225
pub const NON_PAGED_POOL: u32 = 0;
pub const NON_PAGED_POOL_NX: u32 = 512; // 0x200

// MDL Flags
pub const MDL_MAPPED_TO_SYSTEM_VA: i16 = 0x0001;
pub const MDL_PAGES_LOCKED: i16 = 0x0002;
pub const MDL_SOURCE_IS_NONPAGED_POOL: i16 = 0x0004;
pub const MDL_ALLOCATED_FIXED_SIZE: i16 = 0x0008;
pub const MDL_PARTIAL: i16 = 0x0010;
pub const MDL_MAPPING_CAN_FAIL: i16 = 0x0040;
pub const MDL_ALLOCATED_MUST_SUCCEED: i16 = 0x0080;

#[repr(C)]
pub struct DRIVER_OBJECT {
    _unused: [u8; 0],
}

#[repr(C)]
pub struct DEVICE_OBJECT {
    _unused: [u8; 0],
}

#[repr(C)]
pub struct IRP {
    _unused: [u8; 0],
}

#[repr(C)]
pub struct UNICODE_STRING {
    pub Length: u16,
    pub MaximumLength: u16,
    pub Buffer: *mut u16,
}

pub type PCUNICODE_STRING = *const UNICODE_STRING;
pub type PHYSICAL_ADDRESS = i64;

#[repr(C)]
pub struct MDL {
    pub Next: *mut MDL,
    pub Size: i16,
    pub MdlFlags: i16,
    pub Process: *mut c_void,
    pub MappedSystemVa: *mut c_void,
    pub StartVa: *mut c_void,
    pub ByteCount: u32,
    pub ByteOffset: u32,
}

pub type PMDL = *mut MDL;

#[repr(C)]
pub struct LIST_ENTRY {
    pub Flink: *mut LIST_ENTRY,
    pub Blink: *mut LIST_ENTRY,
}

pub type KEVENT = c_void;

#[repr(C)]
pub enum MM_PAGE_PRIORITY {
    LowPagePriority = 0,
    NormalPagePriority = 16,
    HighPagePriority = 32,
}

#[repr(C)]
pub struct OBJECT_ATTRIBUTES {
    pub Length: u32,
    pub RootDirectory: *mut c_void,
    pub ObjectName: *mut UNICODE_STRING,
    pub Attributes: u32,
    pub SecurityDescriptor: *mut c_void,
    pub SecurityQualityOfService: *mut c_void,
}

#[repr(C)]
pub struct IO_STATUS_BLOCK {
    pub Status: NTSTATUS,
    pub Information: usize,
}

#[repr(C)]
pub struct TIME_FIELDS {
    pub Year: i16,
    pub Month: i16,
    pub Day: i16,
    pub Hour: i16,
    pub Minute: i16,
    pub Second: i16,
    pub Milliseconds: i16,
    pub Weekday: i16,
}

pub type KSPIN_LOCK = usize;

#[repr(C, align(8))]
pub struct KDPC {
    pub _opaque: [u8; 80],
}

#[repr(C, align(8))]
pub struct KTIMER {
    pub _opaque: [u8; 64],
}

pub type PKDEFERRED_ROUTINE = Option<
    unsafe extern "system" fn(
        Dpc: *mut KDPC,
        DeferredContext: *mut c_void,
        SystemArgument1: *mut c_void,
        SystemArgument2: *mut c_void,
    ),
>;

unsafe extern "system" {
    pub fn KeInitializeTimer(Timer: *mut KTIMER);
    pub fn KeInitializeDpc(Dpc: *mut KDPC, DeferredRoutine: PKDEFERRED_ROUTINE, DeferredContext: *mut c_void);
    pub fn KeSetTimerEx(Timer: *mut KTIMER, DueTime: i64, Period: u32, Dpc: *mut KDPC) -> u8;
    pub fn KeCancelTimer(Timer: *mut KTIMER) -> u8;
    pub fn KeInitializeSpinLock(SpinLock: *mut KSPIN_LOCK);
    pub fn KeAcquireSpinLockRaiseToDpc(SpinLock: *mut KSPIN_LOCK) -> u8;
    pub fn KeReleaseSpinLock(SpinLock: *mut KSPIN_LOCK, NewIrql: u8);
    pub fn KeQueryPerformanceCounter(PerformanceFrequency: *mut i64) -> i64;
    pub fn KeSetEvent(Event: *mut c_void, Increment: i32, Wait: u8) -> i32;
    pub fn MmAllocatePagesForMdlEx(
        LowAddress: PHYSICAL_ADDRESS,
        HighAddress: PHYSICAL_ADDRESS,
        SkipBytes: PHYSICAL_ADDRESS,
        TotalBytes: usize,
        CacheType: i32, // MEMORY_CACHING_TYPE
        Flags: u32,
    ) -> PMDL;

    pub fn MmMapLockedPagesSpecifyCache(
        MemoryDescriptorList: PMDL,
        AccessMode: i8,
        CacheType: i32,
        RequestedAddress: *mut c_void,
        BugCheckOnFailure: u8,
        Priority: u32,
    ) -> *mut c_void;

    pub fn MmFreePagesFromMdl(Mdl: PMDL);

    pub fn ExAllocatePoolWithTag(PoolType: u32, NumberOfBytes: usize, Tag: u32) -> *mut c_void;

    pub fn ExFreePool(P: *mut c_void);

    pub fn DbgPrint(Format: *const u8, ...) -> i32;

    pub fn KeBugCheck(BugCheckCode: u32) -> !;

    pub fn KeGetCurrentIrql() -> u8;

    pub fn ZwCreateFile(
        FileHandle: *mut *mut c_void,
        DesiredAccess: u32,
        ObjectAttributes: *mut OBJECT_ATTRIBUTES,
        IoStatusBlock: *mut IO_STATUS_BLOCK,
        AllocationSize: *mut i64,
        FileAttributes: u32,
        ShareAccess: u32,
        CreateDisposition: u32,
        CreateOptions: u32,
        EaBuffer: *mut c_void,
        EaLength: u32,
    ) -> NTSTATUS;

    pub fn ZwWriteFile(
        FileHandle: *mut c_void,
        Event: *mut c_void,
        ApcRoutine: *mut c_void,
        ApcContext: *mut c_void,
        IoStatusBlock: *mut IO_STATUS_BLOCK,
        Buffer: *const u8,
        Length: u32,
        ByteOffset: *mut i64,
        Key: *mut u32,
    ) -> NTSTATUS;

    pub fn ZwClose(Handle: *mut c_void) -> NTSTATUS;

    pub fn KeQuerySystemTimePrecise(CurrentTime: *mut i64);

    pub fn RtlSystemTimeToLocalTime(SystemTime: *mut i64, LocalTime: *mut i64) -> NTSTATUS;

    pub fn RtlTimeToTimeFields(Time: *mut i64, TimeFields: *mut TIME_FIELDS);
}

#[inline]
pub unsafe fn MmGetSystemAddressForMdlSafe(Mdl: PMDL, Priority: MM_PAGE_PRIORITY) -> *mut c_void {
    if Mdl.is_null() {
        return core::ptr::null_mut();
    }
    unsafe {
        let mdl_ref = &*Mdl;
        if (mdl_ref.MdlFlags & (MDL_MAPPED_TO_SYSTEM_VA | MDL_SOURCE_IS_NONPAGED_POOL)) != 0 {
            mdl_ref.MappedSystemVa
        } else {
            MmMapLockedPagesSpecifyCache(
                Mdl,
                0, // KernelMode
                1, // MmCached
                core::ptr::null_mut(),
                0, // FALSE
                Priority as u32,
            )
        }
    }
}

pub unsafe fn init_unicode_string(s: &str, buf: &mut [u16]) -> UNICODE_STRING {
    let mut len = 0;
    for (i, c) in s.encode_utf16().enumerate() {
        if i < buf.len() {
            buf[i] = c;
            len += 2;
        }
    }
    UNICODE_STRING {
        Length: len as u16,
        MaximumLength: (buf.len() * 2) as u16,
        Buffer: buf.as_mut_ptr(),
    }
}

pub unsafe fn get_formatted_time() -> alloc::string::String {
    let mut system_time: i64 = 0;
    let mut local_time: i64 = 0;
    let mut time_fields = TIME_FIELDS {
        Year: 0,
        Month: 0,
        Day: 0,
        Hour: 0,
        Minute: 0,
        Second: 0,
        Milliseconds: 0,
        Weekday: 0,
    };

    KeQuerySystemTimePrecise(&mut system_time);
    if RtlSystemTimeToLocalTime(&mut system_time, &mut local_time) == 0 {
        RtlTimeToTimeFields(&mut local_time, &mut time_fields);
    } else {
        RtlTimeToTimeFields(&mut system_time, &mut time_fields);
    }

    alloc::format!(
        "[{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}]",
        time_fields.Year,
        time_fields.Month,
        time_fields.Day,
        time_fields.Hour,
        time_fields.Minute,
        time_fields.Second,
        time_fields.Milliseconds
    )
}

pub fn write_to_log_file(msg: &str) {
    unsafe {
        if KeGetCurrentIrql() != 0 {
            // 0 is PASSIVE_LEVEL
            return;
        }

        let mut path_buf = [0u16; 64];
        let path_str = "\\SystemRoot\\vad_rs.log";
        let mut uni_str = init_unicode_string(path_str, &mut path_buf);

        let mut obj_attr = OBJECT_ATTRIBUTES {
            Length: core::mem::size_of::<OBJECT_ATTRIBUTES>() as u32,
            RootDirectory: core::ptr::null_mut(),
            ObjectName: &mut uni_str,
            Attributes: 0x00000040 | 0x00000200, // OBJ_CASE_INSENSITIVE | OBJ_KERNEL_HANDLE
            SecurityDescriptor: core::ptr::null_mut(),
            SecurityQualityOfService: core::ptr::null_mut(),
        };

        let mut io_status = IO_STATUS_BLOCK {
            Status: 0,
            Information: 0,
        };

        let mut handle = core::ptr::null_mut();

        let status = ZwCreateFile(
            &mut handle,
            0x0002 | 0x0004 | 0x00100000, // FILE_WRITE_DATA | FILE_APPEND_DATA | SYNCHRONIZE
            &mut obj_attr,
            &mut io_status,
            core::ptr::null_mut(),
            0x00000080,              // FILE_ATTRIBUTE_NORMAL
            0x00000001,              // FILE_SHARE_READ
            0x00000003,              // FILE_OPEN_IF
            0x00000020 | 0x00000002, // FILE_SYNCHRONOUS_IO_NONALERT | FILE_WRITE_THROUGH
            core::ptr::null_mut(),
            0,
        );

        if status == 0 {
            let mut write_status = IO_STATUS_BLOCK {
                Status: 0,
                Information: 0,
            };

            let timestamp = get_formatted_time();
            let formatted_msg = alloc::format!("{} {}\r\n", timestamp, msg);

            let write_status_code = ZwWriteFile(
                handle,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                &mut write_status,
                formatted_msg.as_ptr(),
                formatted_msg.len() as u32,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );

            if write_status_code != 0 {
                let err_msg = alloc::format!(
                    "Virtual-Audio-Driver-RS: ZwWriteFile failed: 0x{:X}\0",
                    write_status_code
                );
                DbgPrint(err_msg.as_ptr());
            }

            ZwClose(handle);
        } else {
            let err_msg = alloc::format!(
                "Virtual-Audio-Driver-RS: ZwCreateFile failed: 0x{:X}\0",
                status
            );
            DbgPrint(err_msg.as_ptr());
        }
    }
}

pub const RING_BUFFER_SIZE: usize = 65536;
pub static mut RING_BUFFER: [u8; RING_BUFFER_SIZE] = [0; RING_BUFFER_SIZE];
pub static RING_BUFFER_INDEX: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(0);

pub unsafe fn write_time_to_ring_buffer() {
    let mut system_time: i64 = 0;
    let mut local_time: i64 = 0;
    let mut time_fields = TIME_FIELDS {
        Year: 0,
        Month: 0,
        Day: 0,
        Hour: 0,
        Minute: 0,
        Second: 0,
        Milliseconds: 0,
        Weekday: 0,
    };

    KeQuerySystemTimePrecise(&mut system_time);
    if RtlSystemTimeToLocalTime(&mut system_time, &mut local_time) == 0 {
        RtlTimeToTimeFields(&mut local_time, &mut time_fields);
    } else {
        RtlTimeToTimeFields(&mut system_time, &mut time_fields);
    }

    let mut write_num = |mut num: u32, digits: usize| {
        let mut temp = [b'0'; 10];
        for i in 0..digits {
            temp[digits - 1 - i] = b'0' + (num % 10) as u8;
            num /= 10;
        }
        for i in 0..digits {
            let idx = RING_BUFFER_INDEX.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            RING_BUFFER[idx % RING_BUFFER_SIZE] = temp[i];
        }
    };

    let write_char = |c: u8| {
        let idx = RING_BUFFER_INDEX.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        RING_BUFFER[idx % RING_BUFFER_SIZE] = c;
    };

    write_char(b'[');
    write_num(time_fields.Year as u32, 4);
    write_char(b'-');
    write_num(time_fields.Month as u32, 2);
    write_char(b'-');
    write_num(time_fields.Day as u32, 2);
    write_char(b' ');
    write_num(time_fields.Hour as u32, 2);
    write_char(b':');
    write_num(time_fields.Minute as u32, 2);
    write_char(b':');
    write_num(time_fields.Second as u32, 2);
    write_char(b'.');
    write_num(time_fields.Milliseconds as u32, 3);
    write_char(b']');
    write_char(b' ');
}

pub fn write_to_ring_buffer(msg: &str) {
    unsafe {
        write_time_to_ring_buffer();
        for &b in msg.as_bytes().iter().chain(core::iter::once(&b'\n')) {
            let idx = RING_BUFFER_INDEX.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            RING_BUFFER[idx % RING_BUFFER_SIZE] = b;
        }
    }
}

#[macro_export]
macro_rules! dbg_print {
    ($($arg:tt)*) => {
        #[allow(unused_unsafe)]
        unsafe {
            let s = alloc::format!($($arg)*);
            let mut s_null = s.clone();
            s_null.push('\0');
            $crate::sys_defs::DbgPrint(s_null.as_ptr());
            $crate::sys_defs::write_to_ring_buffer(&s);
            $crate::sys_defs::write_to_log_file(&s);
        }
    };
}
