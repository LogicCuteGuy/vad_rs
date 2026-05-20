use core::sync::atomic::{AtomicPtr, Ordering};
use core::ffi::c_void;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum DeviceType {
    Speaker,
    Microphone,
}

// Max streams supported by the virtual cable
pub const MAX_STREAMS: usize = 2;

// Global registry for Render and Capture streams
// Index 0: Render (Output)
// Index 1: Capture (Input)
pub static STREAM_REGISTRY: [AtomicPtr<c_void>; MAX_STREAMS] = [
    AtomicPtr::new(core::ptr::null_mut()),
    AtomicPtr::new(core::ptr::null_mut()),
];

pub fn register_stream(index: usize, stream: *mut c_void) {
    if index < MAX_STREAMS {
        STREAM_REGISTRY[index].store(stream, Ordering::SeqCst);
    }
}

pub fn unregister_stream(index: usize) {
    if index < MAX_STREAMS {
        STREAM_REGISTRY[index].store(core::ptr::null_mut(), Ordering::SeqCst);
    }
}

pub fn get_stream(index: usize) -> *mut c_void {
    if index < MAX_STREAMS {
        STREAM_REGISTRY[index].load(Ordering::SeqCst)
    } else {
        core::ptr::null_mut()
    }
}
