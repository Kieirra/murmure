#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn release_freed_memory() {
    use log::debug;
    use std::os::raw::c_int;

    extern "C" {
        fn malloc_trim(pad: usize) -> c_int;
    }

    let result = unsafe { malloc_trim(0) };
    debug!("malloc_trim(0) returned {}", result);
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub fn release_freed_memory() {}
