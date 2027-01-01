//! Tests that need no camera. The test that needs Vimba X is ignored by default.

use vmbc_sys::{
    VMB_PATH_SEPARATOR_CHAR, VMB_PATH_SEPARATOR_STRING, VimbaC, VmbErrorType, VmbVersionInfo_t,
    gVmbHandle,
};

#[test]
fn vmb_handle_has_the_value_of_the_header() {
    // `VMB_API_HANDLE` of VmbC.h, for pointers of 64 bits.
    assert_eq!(gVmbHandle.addr(), 0x1000_0000_0000_0001);
}

#[test]
fn path_separator() {
    let separator = if cfg!(windows) { b';' } else { b':' };
    assert_eq!(
        VMB_PATH_SEPARATOR_STRING.map(i64::from),
        [separator.into(), 0]
    );
    assert_eq!(VMB_PATH_SEPARATOR_CHAR, VMB_PATH_SEPARATOR_STRING[0]);
}

#[test]
fn a_missing_library_is_an_error() {
    // SAFETY: no library is loaded, so no code of one runs.
    let result = unsafe { VimbaC::new("this-library-does-not-exist") };
    assert!(result.is_err());
}

/// Set `VMBC_LIBRARY` to the path of the library of VmbC, for example
/// `/opt/VimbaX_2024-1/api/lib/libVmbC.so`.
#[test]
#[ignore = "needs Vimba X"]
fn version_query() {
    let path = std::env::var_os("VMBC_LIBRARY").expect("VMBC_LIBRARY is set");
    // SAFETY: loading VmbC runs its initialization, which has no preconditions.
    let vmbc = unsafe { VimbaC::new(path) }.expect("VmbC can be loaded");
    let mut version = VmbVersionInfo_t::default();
    let size = u32::try_from(size_of::<VmbVersionInfo_t>()).expect("the struct is small");
    // SAFETY: `version` is valid for writes and has the size that is passed.
    // This function may be called before `VmbStartup()`.
    let error = unsafe { vmbc.VmbVersionQuery(&raw mut version, size) };
    assert_eq!(error, VmbErrorType::VmbErrorSuccess);
    assert_eq!(version.major, 1);
}
