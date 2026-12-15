#![cfg_attr(feature = "guest", no_std)]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh

#[jolt::provable(heap_size = 65536)]
fn alloc(val: i32) -> u32 {
    // The C functions are linked by the build script
    extern "C" {
        fn alloc_and_set(val: i32) -> *mut i32;
        fn free_me(ptr: *mut i32);
    }

    let ptr = unsafe { alloc_and_set(val) };

    assert_eq!(unsafe { *ptr }, val);

    unsafe { free_me(ptr) };

    0
}
