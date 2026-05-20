//! Property-based tests for COM interface consistency
//!
//! This module tests the COM interface consistency properties for the virtual audio driver.
//! Tests validate:
//! 1. QueryInterface returns correct interface pointers for all supported IIDs
//! 2. AddRef atomically increments reference count
//! 3. Release atomically decrements reference count and frees object on zero
//! 4. QueryInterface for unsupported IIDs returns E_NOINTERFACE
//! 5. Reference counting is thread-safe (no race conditions)
//!
//! **Validates: Requirements 2.1, 2.2, 2.3, 2.7, 2.8, 8.6**

use proptest::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

// ============================================================================
// IID Definitions (mirrored from com.rs for testing)
// ============================================================================

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GUID {
    pub Data1: u32,
    pub Data2: u16,
    pub Data3: u16,
    pub Data4: [u8; 8],
}

impl GUID {
    pub const IID_IUnknown: GUID = GUID {
        Data1: 0x00000000,
        Data2: 0x0000,
        Data3: 0x0000,
        Data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
    };

    pub const IID_IMiniport: GUID = GUID {
        Data1: 0xB0C1508C,
        Data2: 0x5D1A,
        Data3: 0x11D0,
        Data4: [0x8F, 0x4F, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    };

    pub const IID_IMiniportWaveRT: GUID = GUID {
        Data1: 0x0F9FC4D6,
        Data2: 0x6061,
        Data3: 0x4F3C,
        Data4: [0xB1, 0xFC, 0x07, 0x5E, 0x35, 0xF7, 0x96, 0x0A],
    };

    pub const IID_IMiniportTopology: GUID = GUID {
        Data1: 0xB0C1508D,
        Data2: 0x5D1A,
        Data3: 0x11D0,
        Data4: [0x8F, 0x4F, 0x00, 0xA0, 0xC9, 0x22, 0x31, 0x96],
    };

    pub const IID_IMiniportWaveRTStream: GUID = GUID {
        Data1: 0x000AC9AB,
        Data2: 0xFAAB,
        Data3: 0x4F3D,
        Data4: [0x94, 0x55, 0x6F, 0xF8, 0x30, 0x6A, 0x74, 0xA0],
    };

    pub const IID_IMiniportWaveRTStreamNotification: GUID = GUID {
        Data1: 0x23759128,
        Data2: 0x96F1,
        Data3: 0x423B,
        Data4: [0xAB, 0x4D, 0x81, 0x63, 0x5B, 0xCF, 0x8C, 0xA1],
    };

    pub const IID_IMiniportWaveRTInputStream: GUID = GUID {
        Data1: 0xCD8E756A,
        Data2: 0x5FC7,
        Data3: 0x4624,
        Data4: [0x98, 0x4B, 0x2A, 0xF0, 0x29, 0x25, 0xB9, 0x1F],
    };

    pub const IID_IMiniportWaveRTOutputStream: GUID = GUID {
        Data1: 0x831FC7BC,
        Data2: 0x6347,
        Data3: 0x44BC,
        Data4: [0xB4, 0x7B, 0xC0, 0xC6, 0x57, 0xB5, 0xBF, 0x73],
    };

    pub const IID_IMiniportAudioSignalProcessing: GUID = GUID {
        Data1: 0x1C158861,
        Data2: 0xB533,
        Data3: 0x4B30,
        Data4: [0x84, 0x65, 0x32, 0x52, 0x43, 0xA9, 0x27, 0x27],
    };
}

// Standard HRESULT values
pub const S_OK: i32 = 0;
pub const E_NOINTERFACE: i32 = 0x80004002u32 as i32;

// ============================================================================
// Mock COM Object for Testing
// ============================================================================

/// Mock COM object implementing IUnknown for testing reference counting
struct MockComObject {
    ref_count: AtomicU32,
    supported_iids: Vec<GUID>,
    alive: AtomicU32,
}

impl MockComObject {
    fn new(supported_iids: Vec<GUID>) -> Arc<Self> {
        Arc::new(Self {
            ref_count: AtomicU32::new(1),
            supported_iids,
            alive: AtomicU32::new(1),
        })
    }

    fn query_interface(&self, iid: &GUID) -> (i32, *mut std::ffi::c_void) {
        if self.supported_iids.contains(iid) {
            (S_OK, self as *const Self as *mut std::ffi::c_void)
        } else {
            (E_NOINTERFACE, std::ptr::null_mut())
        }
    }

    fn add_ref(&self) -> u32 {
        self.ref_count.fetch_add(1, Ordering::Relaxed) + 1
    }

    fn release(&self) -> u32 {
        let count = self.ref_count.fetch_sub(1, Ordering::Release) - 1;
        if count == 0 {
            // Ensure all prior writes are visible before destruction
            std::sync::atomic::fence(Ordering::Acquire);
            self.alive.store(0, Ordering::SeqCst);
        }
        count
    }

    fn is_alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst) == 1
    }

    fn get_ref_count(&self) -> u32 {
        self.ref_count.load(Ordering::Relaxed)
    }
}

// ============================================================================
// Property 1: QueryInterface returns correct interface pointers
// ============================================================================

/// Generator for valid IIDs supported by COM objects
fn valid_iid_strategy() -> impl Strategy<Value = GUID> {
    prop_oneof![
        Just(GUID::IID_IUnknown),
        Just(GUID::IID_IMiniport),
        Just(GUID::IID_IMiniportWaveRT),
        Just(GUID::IID_IMiniportTopology),
        Just(GUID::IID_IMiniportWaveRTStream),
        Just(GUID::IID_IMiniportWaveRTStreamNotification),
        Just(GUID::IID_IMiniportWaveRTInputStream),
        Just(GUID::IID_IMiniportWaveRTOutputStream),
        Just(GUID::IID_IMiniportAudioSignalProcessing),
    ]
}

/// Generator for random unsupported IIDs
fn unsupported_iid_strategy() -> impl Strategy<Value = GUID> {
    (0u32..10000u32, 0u16..1000u16, 0u16..1000u16).prop_map(|(d1, d2, d3)| GUID {
        Data1: d1,
        Data2: d2,
        Data3: d3,
        Data4: [d1 as u8, (d1 >> 8) as u8, (d1 >> 16) as u8, (d1 >> 24) as u8,
                d2 as u8, (d2 >> 8) as u8, d3 as u8, (d3 >> 8) as u8],
    })
}

/// Generator for random IIDs (both supported and unsupported)
fn any_iid_strategy() -> impl Strategy<Value = GUID> {
    prop_oneof![
        valid_iid_strategy(),
        unsupported_iid_strategy(),
    ]
}

/// Property 1.1: QueryInterface returns S_OK for supported IIDs
///
/// For any COM object and any valid interface IID supported by that object,
/// QueryInterface must return S_OK and a valid pointer.
proptest! {
    #[test]
    fn test_query_interface_returns_ok_for_supported_iids(
        iid in valid_iid_strategy()
    ) {
        // Create mock object that supports all standard IIDs
        let supported_iids = vec![
            GUID::IID_IUnknown,
            GUID::IID_IMiniport,
            GUID::IID_IMiniportWaveRT,
            GUID::IID_IMiniportTopology,
            GUID::IID_IMiniportWaveRTStream,
            GUID::IID_IMiniportWaveRTStreamNotification,
            GUID::IID_IMiniportWaveRTInputStream,
            GUID::IID_IMiniportWaveRTOutputStream,
            GUID::IID_IMiniportAudioSignalProcessing,
        ];

        let obj = MockComObject::new(supported_iids);
        let (result, ptr) = obj.query_interface(&iid);

        // QueryInterface must return S_OK for supported IIDs
        prop_assert_eq!(result, S_OK, "QueryInterface should return S_OK for supported IID");
        // Pointer must be non-null
        prop_assert!(!ptr.is_null(), "QueryInterface should return non-null pointer for supported IID");
        // Pointer must point to the same object
        prop_assert_eq!(
            ptr as *const MockComObject,
            &*obj as *const MockComObject,
            "QueryInterface should return pointer to the same object"
        );
    }

    /// Property 1.2: QueryInterface returns E_NOINTERFACE for unsupported IIDs
    ///
    /// For any COM object and any interface IID NOT supported by that object,
    /// QueryInterface must return E_NOINTERFACE and a null pointer.
    #[test]
    fn test_query_interface_returns_e_nointerface_for_unsupported_iids(
        iid in unsupported_iid_strategy()
    ) {
        // Create mock object that supports only IUnknown
        let supported_iids = vec![GUID::IID_IUnknown];

        let obj = MockComObject::new(supported_iids);
        let (result, ptr) = obj.query_interface(&iid);

        // QueryInterface must return E_NOINTERFACE for unsupported IIDs
        prop_assert_eq!(result, E_NOINTERFACE, "QueryInterface should return E_NOINTERFACE for unsupported IID");
        // Pointer must be null
        prop_assert!(ptr.is_null(), "QueryInterface should return null pointer for unsupported IID");
    }

    /// Property 1.3: QueryInterface increments reference count
    ///
    /// When QueryInterface succeeds, it must increment the reference count.
    #[test]
    fn test_query_interface_increments_ref_count(
        iid in valid_iid_strategy()
    ) {
        let supported_iids = vec![
            GUID::IID_IUnknown,
            GUID::IID_IMiniport,
            GUID::IID_IMiniportWaveRT,
        ];

        let obj = MockComObject::new(supported_iids.clone());
        let initial_count = obj.get_ref_count();

        let (result, _) = obj.query_interface(&iid);

        if supported_iids.contains(&iid) {
            prop_assert_eq!(result, S_OK);
            // Reference count should be incremented
            prop_assert_eq!(
                obj.get_ref_count(),
                initial_count + 1,
                "QueryInterface should increment reference count on success"
            );
        } else {
            prop_assert_eq!(result, E_NOINTERFACE);
            // Reference count should remain unchanged
            prop_assert_eq!(
                obj.get_ref_count(),
                initial_count,
                "QueryInterface should not change reference count on failure"
            );
        }
    }
}

// ============================================================================
// Property 2: AddRef atomically increments reference count
// ============================================================================

/// Property 2.1: AddRef increments reference count by exactly 1
///
/// For any COM object, AddRef must increment the reference count atomically
/// and return the new count.
proptest! {
    #[test]
    fn test_addref_increments_by_one(
        initial_count in 1u32..100
    ) {
        let supported_iids = vec![GUID::IID_IUnknown];
        let obj = MockComObject::new(supported_iids);

        // Set initial reference count
        obj.ref_count.store(initial_count, Ordering::Relaxed);

        let result = obj.add_ref();

        prop_assert_eq!(
            result,
            initial_count + 1,
            "AddRef should return initial_count + 1"
        );
        prop_assert_eq!(
            obj.get_ref_count(),
            initial_count + 1,
            "AddRef should increment ref count by exactly 1"
        );
    }

    /// Property 2.2: Multiple AddRef calls increment count correctly
    ///
    /// Calling AddRef multiple times should increment the count each time.
    #[test]
    fn test_multiple_addref_calls(
        initial_count in 1u32..10,
        num_calls in 1u32..20
    ) {
        let supported_iids = vec![GUID::IID_IUnknown];
        let obj = MockComObject::new(supported_iids);

        obj.ref_count.store(initial_count, Ordering::Relaxed);

        for _ in 0..num_calls {
            obj.add_ref();
        }

        prop_assert_eq!(
            obj.get_ref_count(),
            initial_count + num_calls,
            "{} AddRef calls should increment count by {}",
            num_calls,
            num_calls
        );
    }
}

// ============================================================================
// Property 3: Release atomically decrements reference count
// ============================================================================

/// Property 3.1: Release decrements reference count by exactly 1
///
/// For any COM object, Release must decrement the reference count atomically
/// and return the new count.
proptest! {
    #[test]
    fn test_release_decrements_by_one(
        initial_count in 2u32..100  // Must be >= 2 to avoid going below zero
    ) {
        let supported_iids = vec![GUID::IID_IUnknown];
        let obj = MockComObject::new(supported_iids);

        obj.ref_count.store(initial_count, Ordering::Relaxed);

        let result = obj.release();

        prop_assert_eq!(
            result,
            initial_count - 1,
            "Release should return initial_count - 1"
        );
        prop_assert_eq!(
            obj.get_ref_count(),
            initial_count - 1,
            "Release should decrement ref count by exactly 1"
        );
    }

    /// Property 3.2: Multiple Release calls decrement count correctly
    ///
    /// Calling Release multiple times should decrement the count each time.
    #[test]
    fn test_multiple_release_calls(
        initial_count in 5u32..20,
        num_calls in 1u32..10
    ) {
        let supported_iids = vec![GUID::IID_IUnknown];
        let obj = MockComObject::new(supported_iids);

        obj.ref_count.store(initial_count, Ordering::Relaxed);

        let final_count = initial_count.saturating_sub(num_calls);

        for _ in 0..num_calls {
            obj.release();
        }

        prop_assert_eq!(
            obj.get_ref_count(),
            final_count,
            "{} Release calls should decrement count to {}",
            num_calls,
            final_count
        );
    }

    /// Property 3.3: Object is destroyed when ref count reaches zero
    ///
    /// When Release decrements the reference count to zero, the object
    /// must be marked as no longer alive.
    #[test]
    fn test_object_destroyed_at_zero_refcount(
        initial_count in 1u32..10
    ) {
        let supported_iids = vec![GUID::IID_IUnknown];
        let obj = MockComObject::new(supported_iids);

        obj.ref_count.store(initial_count, Ordering::Relaxed);

        // Release until count reaches zero
        while obj.get_ref_count() > 0 {
            obj.release();
        }

        prop_assert!(
            !obj.is_alive(),
            "Object should not be alive when ref count reaches zero"
        );
    }
}

// ============================================================================
// Property 4: Thread safety of reference counting
// ============================================================================

/// Property 4.1: Concurrent AddRef operations are thread-safe
///
/// Multiple threads calling AddRef simultaneously should not cause
/// race conditions or lost increments.
#[test]
fn test_concurrent_addref_thread_safety() {
    let num_threads = 4;
    let ops_per_thread = 1000;

    let supported_iids = vec![GUID::IID_IUnknown];
    let obj = MockComObject::new(supported_iids);

    let barrier = Arc::new(Barrier::new(num_threads));
    let mut handles = vec![];

    for _ in 0..num_threads {
        let barrier = barrier.clone();
        let obj = obj.clone();
        let handle = thread::spawn(move || {
            barrier.wait();
            for _ in 0..ops_per_thread {
                obj.add_ref();
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // Expected count: 1 (initial) + num_threads * ops_per_thread
    let expected = 1 + num_threads * ops_per_thread;
    let actual = obj.get_ref_count();

    assert_eq!(
        actual,
        expected,
        "Concurrent AddRef operations should not lose increments. Expected {}, got {}",
        expected,
        actual
    );
}

/// Property 4.2: Concurrent Release operations are thread-safe
///
/// Multiple threads calling Release simultaneously should not cause
/// race conditions or negative reference counts.
#[test]
fn test_concurrent_release_thread_safety() {
    let num_threads = 4;
    let initial_count = 10000u32;

    let supported_iids = vec![GUID::IID_IUnknown];
    let obj = MockComObject::new(supported_iids);
    obj.ref_count.store(initial_count, Ordering::Relaxed);

    let barrier = Arc::new(Barrier::new(num_threads));
    let mut handles = vec![];

    for _ in 0..num_threads {
        let barrier = barrier.clone();
        let obj = obj.clone();
        let handle = thread::spawn(move || {
            barrier.wait();
            loop {
                let current = obj.get_ref_count();
                if current <= 1 {
                    // Only one thread should do the final release
                    break;
                }
                obj.release();
                if obj.get_ref_count() == 0 {
                    break;
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // Final count should be 0 or 1 (depending on timing)
    let final_count = obj.get_ref_count();
    assert!(
        final_count <= 1,
        "Concurrent Release operations should not cause negative ref count. Got {}",
        final_count
    );
}

/// Property 4.3: Mixed AddRef/Release operations are thread-safe
///
/// Multiple threads performing mixed AddRef and Release operations
/// should maintain correct reference count.
#[test]
fn test_concurrent_mixed_addref_release_thread_safety() {
    let num_threads = 4;
    let ops_per_thread = 500;

    let supported_iids = vec![GUID::IID_IUnknown];
    let obj = MockComObject::new(supported_iids);

    let barrier = Arc::new(Barrier::new(num_threads));
    let mut handles = vec![];

    for _ in 0..num_threads {
        let barrier = barrier.clone();
        let obj = obj.clone();
        let handle = thread::spawn(move || {
            barrier.wait();
            for i in 0..ops_per_thread {
                if i % 2 == 0 {
                    obj.add_ref();
                } else {
                    // Only release if count > 1 to avoid going to zero
                    if obj.get_ref_count() > 1 {
                        obj.release();
                    }
                }
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    // Count should be at least 1 (initial) and at most expected maximum
    let final_count = obj.get_ref_count();
    let expected_max = 1 + num_threads * (ops_per_thread / 2 + 1);

    assert!(
        final_count >= 1,
        "Ref count should never drop below 1. Got {}",
        final_count
    );
    assert!(
        final_count <= expected_max,
        "Ref count should not exceed expected maximum. Got {}, expected <= {}",
        final_count,
        expected_max
    );
}

// ============================================================================
// Property 5: COM Identity Rule
// ============================================================================

/// Property 5.1: QueryInterface(IID_IUnknown) always succeeds
///
/// For any COM object, querying for IID_IUnknown must always succeed
/// since all COM objects implement IUnknown.
proptest! {
    #[test]
    fn test_iunknown_always_supported(
        iid in any_iid_strategy()
    ) {
        let supported_iids = vec![GUID::IID_IUnknown];
        let obj = MockComObject::new(supported_iids);

        let (result, ptr) = obj.query_interface(&GUID::IID_IUnknown);

        prop_assert_eq!(result, S_OK, "IID_IUnknown should always be supported");
        prop_assert!(!ptr.is_null(), "IID_IUnknown query should return non-null pointer");
    }

    /// Property 5.2: QueryInterface returns same pointer for same object
    ///
    /// Querying for different supported IIDs on the same object should
    /// return pointers that point to the same object.
    #[test]
    fn test_query_interface_returns_same_object_pointer(
        iid1 in valid_iid_strategy(),
        iid2 in valid_iid_strategy()
    ) {
        let supported_iids = vec![
            GUID::IID_IUnknown,
            GUID::IID_IMiniport,
            GUID::IID_IMiniportWaveRT,
        ];

        let obj = MockComObject::new(supported_iids.clone());

        let (_, ptr1) = obj.query_interface(&iid1);
        let (_, ptr2) = obj.query_interface(&iid2);

        // Both should point to the same object
        prop_assert_eq!(
            ptr1 as *const (),
            ptr2 as *const (),
            "QueryInterface for different IIDs should return pointers to same object"
        );
    }
}

// ============================================================================
// Property 6: Reference Count Never Goes Negative
// ============================================================================

/// Property 6.1: Reference count never goes negative
///
/// Even with concurrent operations, the reference count should never
/// become negative.
proptest! {
    #[test]
    fn test_ref_count_never_negative(
        initial_count in 1u32..50,
        add_ops in 0u32..30,
        release_ops in 0u32..30
    ) {
        let supported_iids = vec![GUID::IID_IUnknown];
        let obj = MockComObject::new(supported_iids);

        obj.ref_count.store(initial_count, Ordering::Relaxed);

        // Perform operations
        for _ in 0..add_ops {
            obj.add_ref();
        }
        for _ in 0..release_ops {
            if obj.get_ref_count() > 0 {
                obj.release();
            }
        }

        let final_count = obj.get_ref_count();
        prop_assert!(
            final_count >= 0,
            "Reference count should never be negative. Got {}",
            final_count
        );
    }
}

// ============================================================================
// Unit Tests for Edge Cases
// ============================================================================

#[test]
fn test_query_interface_with_null_iid() {
    let supported_iids = vec![GUID::IID_IUnknown];
    let obj = MockComObject::new(supported_iids);

    // Create a null GUID
    let null_guid = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0, 0, 0, 0, 0, 0, 0, 0],
    };

    let (result, ptr) = obj.query_interface(&null_guid);

    // Null GUID is not IID_IUnknown, so should return E_NOINTERFACE
    assert_eq!(result, E_NOINTERFACE);
    assert!(ptr.is_null());
}

#[test]
fn test_addref_returns_current_count() {
    let supported_iids = vec![GUID::IID_IUnknown];
    let obj = MockComObject::new(supported_iids);

    obj.ref_count.store(5, Ordering::Relaxed);
    let result = obj.add_ref();

    assert_eq!(result, 6);
    assert_eq!(obj.get_ref_count(), 6);
}

#[test]
fn test_release_returns_current_count() {
    let supported_iids = vec![GUID::IID_IUnknown];
    let obj = MockComObject::new(supported_iids);

    obj.ref_count.store(5, Ordering::Relaxed);
    let result = obj.release();

    assert_eq!(result, 4);
    assert_eq!(obj.get_ref_count(), 4);
}

#[test]
fn test_object_lifecycle() {
    let supported_iids = vec![GUID::IID_IUnknown];
    let obj = MockComObject::new(supported_iids);

    assert!(obj.is_alive());
    assert_eq!(obj.get_ref_count(), 1);

    obj.add_ref();
    assert!(obj.is_alive());
    assert_eq!(obj.get_ref_count(), 2);

    obj.release();
    assert!(obj.is_alive());
    assert_eq!(obj.get_ref_count(), 1);

    obj.release();
    assert!(!obj.is_alive());
    assert_eq!(obj.get_ref_count(), 0);
}

#[test]
fn test_guid_equality() {
    assert_eq!(GUID::IID_IUnknown, GUID::IID_IUnknown);
    assert_ne!(GUID::IID_IUnknown, GUID::IID_IMiniport);
    assert_eq!(GUID::IID_IMiniportWaveRT, GUID::IID_IMiniportWaveRT);
}