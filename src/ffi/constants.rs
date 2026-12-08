use core::ffi::c_char;

extern "C" {
    pub fn cd_coredata_version_number() -> f64;
    pub fn cd_coredata_copy_string_constant(symbol: *const c_char) -> *mut c_char;
}
