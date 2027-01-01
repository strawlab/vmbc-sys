//! Grabs one frame from the first camera that Vimba X finds.
//!
//! The path of the library of VmbC can be given as the first argument.

use std::{
    ffi::{CStr, OsString, c_char},
    ptr,
};

use anyhow::Context;
use vmbc_sys::{
    VimbaC, VmbAccessModeType, VmbCameraInfo_t, VmbError_t, VmbErrorType, VmbFrame_t,
    VmbFrameStatusType, VmbHandle_t, VmbVersionInfo_t,
};

fn error_name(error: VmbError_t) -> &'static str {
    match error {
        VmbErrorType::VmbErrorSuccess => "VmbErrorSuccess",
        VmbErrorType::VmbErrorInternalFault => "VmbErrorInternalFault",
        VmbErrorType::VmbErrorApiNotStarted => "VmbErrorApiNotStarted",
        VmbErrorType::VmbErrorNotFound => "VmbErrorNotFound",
        VmbErrorType::VmbErrorBadHandle => "VmbErrorBadHandle",
        VmbErrorType::VmbErrorDeviceNotOpen => "VmbErrorDeviceNotOpen",
        VmbErrorType::VmbErrorInvalidAccess => "VmbErrorInvalidAccess",
        VmbErrorType::VmbErrorBadParameter => "VmbErrorBadParameter",
        VmbErrorType::VmbErrorStructSize => "VmbErrorStructSize",
        VmbErrorType::VmbErrorMoreData => "VmbErrorMoreData",
        VmbErrorType::VmbErrorWrongType => "VmbErrorWrongType",
        VmbErrorType::VmbErrorInvalidValue => "VmbErrorInvalidValue",
        VmbErrorType::VmbErrorTimeout => "VmbErrorTimeout",
        VmbErrorType::VmbErrorOther => "VmbErrorOther",
        VmbErrorType::VmbErrorResources => "VmbErrorResources",
        VmbErrorType::VmbErrorInvalidCall => "VmbErrorInvalidCall",
        VmbErrorType::VmbErrorNoTL => "VmbErrorNoTL",
        VmbErrorType::VmbErrorNotImplemented => "VmbErrorNotImplemented",
        VmbErrorType::VmbErrorNotSupported => "VmbErrorNotSupported",
        VmbErrorType::VmbErrorIncomplete => "VmbErrorIncomplete",
        VmbErrorType::VmbErrorIO => "VmbErrorIO",
        _ => "another error",
    }
}

/// Turns what a function of VmbC returns into a `Result`.
fn check(error: VmbError_t) -> anyhow::Result<()> {
    if error == VmbErrorType::VmbErrorSuccess {
        Ok(())
    } else {
        Err(anyhow::anyhow!("VmbC error {error}: {}", error_name(error)))
    }
}

/// The size of a struct of VmbC, as VmbC takes it.
fn size_of_u32<T>() -> u32 {
    u32::try_from(size_of::<T>()).expect("the structs of VmbC are small")
}

/// Copies a string of VmbC.
///
/// # Safety
///
/// `text` must point to a string that ends in zero.
unsafe fn string(text: *const c_char) -> String {
    // SAFETY: the caller guarantees it.
    unsafe { CStr::from_ptr(text) }
        .to_string_lossy()
        .into_owned()
}

/// VmbC, started. It is shut down when this is dropped.
struct Vmb {
    lib: VimbaC,
}

impl Vmb {
    fn start(lib: VimbaC) -> anyhow::Result<Self> {
        // SAFETY: a null pointer is allowed, and means the default configuration.
        check(unsafe { lib.VmbStartup(ptr::null()) })?;
        Ok(Self { lib })
    }
}

impl Drop for Vmb {
    fn drop(&mut self) {
        // SAFETY: `VmbStartup()` succeeded, and this is not a callback of VmbC.
        unsafe { self.lib.VmbShutdown() };
    }
}

/// The path of the library of VmbC where Vimba X installs it.
#[cfg(target_os = "windows")]
fn default_library() -> anyhow::Result<OsString> {
    // Tell Windows to add this directory to the DLL search path.
    let directory = windows::core::s!(r"C:\Program Files\Allied Vision\Vimba X\bin");
    // SAFETY: `directory` is a string that ends in zero.
    unsafe { windows::Win32::System::LibraryLoader::SetDllDirectoryA(directory) }?;
    // The DLL is now on the search path.
    Ok("VmbC.dll".into())
}

/// The path of the library of VmbC where Vimba X installs it.
#[cfg(not(target_os = "windows"))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "the signature of the function for Windows"
)]
fn default_library() -> anyhow::Result<OsString> {
    Ok(if cfg!(target_os = "macos") {
        "/Library/Frameworks/VmbC.framework/Versions/A/VmbC"
    } else {
        "/opt/VimbaX_2024-1/api/lib/libVmbC.so"
    }
    .into())
}

/// Prints some features of the camera, then waits for one frame.
fn grab(
    vmb: &Vmb,
    camera: VmbHandle_t,
    payload: &mut Vec<u8>,
    frame: *mut VmbFrame_t,
) -> anyhow::Result<()> {
    let lib = &vmb.lib;

    let mut firmware_version: [c_char; 100] = [0; 100];
    let mut filled = 0;
    // SAFETY: `camera` is open, the name ends in zero, the buffer has the size
    // that is passed and `filled` is valid for writes.
    let error = unsafe {
        lib.VmbFeatureStringGet(
            camera,
            c"DeviceFirmwareVersion".as_ptr(),
            firmware_version.as_mut_ptr(),
            u32::try_from(firmware_version.len())?,
            &raw mut filled,
        )
    };
    // Not every camera has this feature. The simulated cameras of Vimba X do
    // not have it.
    if error == VmbErrorType::VmbErrorNotFound {
        println!("DeviceFirmwareVersion: the camera does not have this feature");
    } else {
        check(error)?;
        // SAFETY: the buffer started as zeros and VmbC wrote a string that
        // ends in zero into it.
        let firmware_version = unsafe { string(firmware_version.as_ptr()) };
        println!("DeviceFirmwareVersion: {firmware_version}");
    }

    let mut pixel_format = ptr::null();
    // SAFETY: `camera` is open, the name ends in zero and `pixel_format` is
    // valid for writes.
    check(unsafe {
        lib.VmbFeatureEnumGet(camera, c"PixelFormat".as_ptr(), &raw mut pixel_format)
    })?;
    // SAFETY: VmbC set `pixel_format` to a string that ends in zero and that
    // lives as long as VmbC is started.
    let pixel_format = unsafe { string(pixel_format) };
    println!("PixelFormat: {pixel_format}");

    let mut payload_size = 0;
    // SAFETY: `camera` is open, the name ends in zero and `payload_size` is
    // valid for writes.
    check(unsafe { lib.VmbFeatureIntGet(camera, c"PayloadSize".as_ptr(), &raw mut payload_size) })?;
    println!("PayloadSize: {payload_size}");

    payload.resize(usize::try_from(payload_size)?, 0);
    let buffer_size = u32::try_from(payload.len())?;
    // SAFETY: the caller passes a frame that is valid for writes.
    unsafe { (*frame).buffer = payload.as_mut_ptr().cast() };
    // SAFETY: as above.
    unsafe { (*frame).bufferSize = buffer_size };

    // From here on VmbC keeps `frame`, and writes to it and to its buffer.
    // SAFETY: `camera` is open. The frame and its buffer stay where they are,
    // are not used otherwise, and are freed only after VmbC is shut down.
    check(unsafe { lib.VmbFrameAnnounce(camera, frame, size_of_u32::<VmbFrame_t>()) })?;
    // SAFETY: `camera` is open.
    check(unsafe { lib.VmbCaptureStart(camera) })?;
    // SAFETY: `camera` is open and `frame` is announced. No callback is wanted.
    check(unsafe { lib.VmbCaptureFrameQueue(camera, frame, None) })?;
    // SAFETY: `camera` is open and the name ends in zero.
    check(unsafe { lib.VmbFeatureCommandRun(camera, c"AcquisitionStart".as_ptr()) })?;
    let timeout_milliseconds = 2000;
    // SAFETY: `camera` is open and `frame` is queued.
    check(unsafe { lib.VmbCaptureFrameWait(camera, frame, timeout_milliseconds) })?;

    // SAFETY: `frame` is valid for reads. The one frame that was queued is
    // complete, so VmbC does not write to it any more.
    let frame = unsafe { frame.read() };
    if frame.receiveStatus == VmbFrameStatusType::VmbFrameStatusComplete {
        println!("frame complete");
        println!("bufferSize {}", frame.bufferSize);
        println!("{}x{}", frame.width, frame.height);
    } else {
        println!("frame not complete. status: {}", frame.receiveStatus);
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let library = match std::env::args_os().nth(1) {
        Some(library) => library,
        None => default_library()?,
    };

    // VmbC writes to the frame and to its buffer for as long as it is started.
    // They are declared before `vmb` and so dropped after it, which means
    // after VmbC is shut down.
    let mut payload = Vec::new();
    let mut frame = VmbFrame_t::default();

    // SAFETY: loading VmbC runs its initialization, which has no preconditions.
    let lib = unsafe { VimbaC::new(&library) }.with_context(|| {
        format!(
            "Failed loading the library of VmbC from {}",
            library.display()
        )
    })?;
    let vmb = Vmb::start(lib)?;
    let lib = &vmb.lib;

    let mut version = VmbVersionInfo_t::default();
    // SAFETY: `version` is valid for writes and has the size that is passed.
    check(unsafe { lib.VmbVersionQuery(&raw mut version, size_of_u32::<VmbVersionInfo_t>()) })?;
    println!(
        "VmbC version: {}.{}.{}",
        version.major, version.minor, version.patch
    );

    let mut count = 0;
    // SAFETY: without a list, VmbC only writes the number of cameras to `count`.
    check(unsafe {
        lib.VmbCamerasList(
            ptr::null_mut(),
            0,
            &raw mut count,
            size_of_u32::<VmbCameraInfo_t>(),
        )
    })?;
    println!("{count} cameras found");

    let mut cameras = vec![VmbCameraInfo_t::default(); usize::try_from(count)?];
    let mut found = 0;
    // SAFETY: `cameras` has `count` elements of the size that is passed, and
    // `found` is valid for writes.
    check(unsafe {
        lib.VmbCamerasList(
            cameras.as_mut_ptr(),
            count,
            &raw mut found,
            size_of_u32::<VmbCameraInfo_t>(),
        )
    })?;
    // Fewer, if a camera was unplugged between the two calls.
    cameras.truncate(usize::try_from(found)?);

    for (i, camera) in cameras.iter().enumerate() {
        // SAFETY: VmbC set the five pointers to strings that end in zero and
        // that live until the list of cameras changes.
        let [id, id_extended, name, model, serial] = [
            camera.cameraIdString,
            camera.cameraIdExtended,
            camera.cameraName,
            camera.modelName,
            camera.serialString,
        ]
        .map(|text| unsafe { string(text) });
        println!("Camera {i}:");
        println!("  cameraIdString: {id}");
        println!("  cameraIdExtended: {id_extended}");
        println!("  cameraName: {name}");
        println!("  modelName: {model}");
        println!("  serialString: {serial}");
        println!("  permittedAccess: {}", camera.permittedAccess);
        println!("  streamCount: {}", camera.streamCount);
    }

    if let Some(first) = cameras.first() {
        println!("Opening camera 0...");
        let mut camera = ptr::null_mut();
        // SAFETY: the ID is a string of VmbC that ends in zero, and `camera` is
        // valid for writes.
        check(unsafe {
            lib.VmbCameraOpen(
                first.cameraIdString,
                VmbAccessModeType::VmbAccessModeFull,
                &raw mut camera,
            )
        })?;
        println!("...OK");
        grab(&vmb, camera, &mut payload, &raw mut frame)?;
    }

    Ok(())
}
