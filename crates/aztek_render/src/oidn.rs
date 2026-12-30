//! Intel Open Image Denoise, loaded when it is first needed from the copy the build ships beside the program
//! (`tools/oidn/fetch-oidn.sh`). Nothing links it, so the crate builds and its tests run without it; with no library
//! found, `denoise` says so and the caller falls back on Harold's own denoiser (`denoise.rs`).
//!
//! Where it looks, in order: `AZTEK_OIDN` (the library itself or the folder holding it), the program's folder, `../lib`
//! and `../Frameworks` beside it, then the system's own search.

use glam::Vec4;
use libloading::Library;
use std::ffi::{c_char, c_void, CStr};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Which device the denoiser runs on, as the imager's `renderDevice` gives it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    /// A GPU when one is supported, else the CPU.
    #[default]
    Auto,
    Cpu,
    /// As Auto: the library takes the fastest supported GPU and falls back to the CPU.
    Gpu,
}

impl Device {
    pub fn from_index(i: i64) -> Device {
        match i {
            1 => Device::Cpu,
            2 => Device::Gpu,
            _ => Device::Auto,
        }
    }

    fn oidn_type(self) -> i32 {
        match self {
            Device::Cpu => 1,
            Device::Auto | Device::Gpu => 0,
        }
    }
}

#[cfg(windows)]
const NAMES: &[&str] = &["OpenImageDenoise.dll"];
#[cfg(target_os = "macos")]
const NAMES: &[&str] = &["libOpenImageDenoise.2.dylib", "libOpenImageDenoise.dylib"];
#[cfg(all(unix, not(target_os = "macos")))]
const NAMES: &[&str] = &["libOpenImageDenoise.so.2", "libOpenImageDenoise.so"];

type Handle = *mut c_void;
const FORMAT_FLOAT3: i32 = 3;

struct Api {
    _lib: Library,
    new_device: unsafe extern "C" fn(i32) -> Handle,
    commit_device: unsafe extern "C" fn(Handle),
    release_device: unsafe extern "C" fn(Handle),
    get_device_error: unsafe extern "C" fn(Handle, *mut *const c_char) -> i32,
    get_device_int: unsafe extern "C" fn(Handle, *const c_char) -> i32,
    new_buffer: unsafe extern "C" fn(Handle, usize) -> Handle,
    write_buffer: unsafe extern "C" fn(Handle, usize, usize, *const c_void),
    read_buffer: unsafe extern "C" fn(Handle, usize, usize, *mut c_void),
    release_buffer: unsafe extern "C" fn(Handle),
    new_filter: unsafe extern "C" fn(Handle, *const c_char) -> Handle,
    set_filter_image: unsafe extern "C" fn(Handle, *const c_char, Handle, i32, usize, usize, usize, usize, usize),
    set_filter_bool: unsafe extern "C" fn(Handle, *const c_char, bool),
    commit_filter: unsafe extern "C" fn(Handle),
    execute_filter: unsafe extern "C" fn(Handle),
    release_filter: unsafe extern "C" fn(Handle),
    /// Devices are slow to make, so one of each kind is kept, made when first asked for.
    devices: Mutex<Vec<(Device, Owned)>>,
    path: PathBuf,
}

/// A device handle. The library's device may be used from any thread, one call at a time: `devices` holds the lock.
struct Owned(Handle);
unsafe impl Send for Owned {}

fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(v) = std::env::var_os("AZTEK_OIDN").filter(|v| !v.is_empty()) {
        let p = PathBuf::from(v);
        if p.is_dir() {
            out.extend(NAMES.iter().map(|n| p.join(n)));
        } else {
            out.push(p);
        }
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        for sub in [dir.clone(), dir.join("../lib"), dir.join("../Frameworks")] {
            out.extend(NAMES.iter().map(|n| sub.join(n)).filter(|p| p.is_file()));
        }
    }
    // Last, the bare names: the system's search, LD_LIBRARY_PATH and the like.
    out.extend(NAMES.iter().map(PathBuf::from));
    out
}

fn open(path: &Path) -> Result<Library, libloading::Error> {
    #[cfg(windows)]
    {
        // A full path loads the library's own DLLs (the core, the device modules, TBB) from its folder.
        const LOAD_WITH_ALTERED_SEARCH_PATH: u32 = 0x8;
        if path.is_absolute() {
            return unsafe { libloading::os::windows::Library::load_with_flags(path, LOAD_WITH_ALTERED_SEARCH_PATH) }.map(Library::from);
        }
    }
    unsafe { Library::new(path) }
}

fn load() -> Result<Api, String> {
    let mut tried = Vec::new();
    for path in candidates() {
        let lib = match open(&path) {
            Ok(l) => l,
            Err(e) => {
                tried.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        macro_rules! sym {
            ($name:literal) => {
                match unsafe { lib.get::<*const ()>(concat!($name, "\0").as_bytes()) } {
                    Ok(s) => unsafe { std::mem::transmute(*s) },
                    Err(e) => return Err(format!("{}: {}: {e}", path.display(), $name)),
                }
            };
        }
        let api = Api {
            new_device: sym!("oidnNewDevice"),
            commit_device: sym!("oidnCommitDevice"),
            release_device: sym!("oidnReleaseDevice"),
            get_device_error: sym!("oidnGetDeviceError"),
            get_device_int: sym!("oidnGetDeviceInt"),
            new_buffer: sym!("oidnNewBuffer"),
            write_buffer: sym!("oidnWriteBuffer"),
            read_buffer: sym!("oidnReadBuffer"),
            release_buffer: sym!("oidnReleaseBuffer"),
            new_filter: sym!("oidnNewFilter"),
            set_filter_image: sym!("oidnSetFilterImage"),
            set_filter_bool: sym!("oidnSetFilterBool"),
            commit_filter: sym!("oidnCommitFilter"),
            execute_filter: sym!("oidnExecuteFilter"),
            release_filter: sym!("oidnReleaseFilter"),
            devices: Mutex::new(Vec::new()),
            path,
            _lib: lib,
        };
        return Ok(api);
    }
    Err(format!("Open Image Denoise not found ({})", tried.join("; ")))
}

fn api() -> Result<&'static Api, &'static str> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(|| {
        let r = load();
        match &r {
            Ok(a) => log::info!("Open Image Denoise from {}", a.path.display()),
            Err(e) => log::warn!("{e}; Harold's own denoiser runs instead"),
        }
        r
    })
    .as_ref()
    .map_err(String::as_str)
}

/// True when the library was found and loads.
pub fn available() -> bool {
    api().is_ok()
}

/// Where the library was loaded from, when it was.
pub fn library_path() -> Option<&'static Path> {
    api().ok().map(|a| a.path.as_path())
}

impl Api {
    fn error(&self, device: Handle) -> Option<String> {
        let mut msg: *const c_char = std::ptr::null();
        let code = unsafe { (self.get_device_error)(device, &mut msg) };
        if code == 0 {
            return None;
        }
        let text = if msg.is_null() { String::new() } else { unsafe { CStr::from_ptr(msg) }.to_string_lossy().into_owned() };
        Some(format!("Open Image Denoise error {code}: {text}"))
    }

    fn device(&self, list: &mut Vec<(Device, Owned)>, kind: Device) -> Result<Handle, String> {
        if let Some((_, d)) = list.iter().find(|(k, _)| *k == kind) {
            return Ok(d.0);
        }
        let d = unsafe { (self.new_device)(kind.oidn_type()) };
        if d.is_null() {
            return Err("Open Image Denoise: no device".into());
        }
        unsafe { (self.commit_device)(d) };
        if let Some(e) = self.error(d) {
            unsafe { (self.release_device)(d) };
            return Err(e);
        }
        let ty = unsafe { (self.get_device_int)(d, c"type".as_ptr()) };
        log::info!("Open Image Denoise device {} for {kind:?}", ["default", "CPU", "SYCL", "CUDA", "HIP", "Metal"].get(ty as usize).unwrap_or(&"?"));
        list.push((kind, Owned(d)));
        Ok(d)
    }
}

/// Denoises `color` with the library's ray tracing filter, HDR, guided by `albedo` and `normal` when given (the normals
/// only with an albedo, as the library asks). Alpha is kept. An error when the library is missing or fails.
pub fn denoise(w: u32, h: u32, color: &[Vec4], albedo: Option<&[Vec4]>, normal: Option<&[Vec4]>, device: Device) -> Result<Vec<Vec4>, String> {
    let api = api().map_err(str::to_string)?;
    let n = w as usize * h as usize;
    if n == 0 || color.len() < n {
        return Ok(color.to_vec());
    }
    let albedo = albedo.filter(|a| a.len() >= n);
    let normal = normal.filter(|a| a.len() >= n && albedo.is_some());
    let mut list = api.devices.lock().unwrap_or_else(|e| e.into_inner());
    let dev = api.device(&mut list, device)?;
    let bytes = n * std::mem::size_of::<Vec4>();
    // Images are float4 on the host and read as float3 with a 16 byte pixel stride; the library wants finite values.
    let finite = |x: f32| if x.is_finite() { x } else { 0.0 };
    let clean = |px: &[Vec4]| -> Vec<Vec4> { px[..n].iter().map(|p| Vec4::new(finite(p.x), finite(p.y), finite(p.z), finite(p.w))).collect() };
    let mut buffers = Vec::new();
    let mut filter: Handle = std::ptr::null_mut();
    let result = (|| -> Result<Vec<Vec4>, String> {
        filter = unsafe { (api.new_filter)(dev, c"RT".as_ptr()) };
        if filter.is_null() {
            return Err(api.error(dev).unwrap_or_else(|| "Open Image Denoise: no RT filter".into()));
        }
        let mut image = |name: &CStr, px: Option<&[Vec4]>| -> Result<Handle, String> {
            let b = unsafe { (api.new_buffer)(dev, bytes) };
            if b.is_null() {
                return Err(api.error(dev).unwrap_or_else(|| "Open Image Denoise: out of memory".into()));
            }
            buffers.push(b);
            if let Some(px) = px {
                let data = clean(px);
                unsafe { (api.write_buffer)(b, 0, bytes, data.as_ptr().cast()) };
            }
            unsafe { (api.set_filter_image)(filter, name.as_ptr(), b, FORMAT_FLOAT3, w as usize, h as usize, 0, 16, 16 * w as usize) };
            Ok(b)
        };
        image(c"color", Some(color))?;
        if let Some(a) = albedo {
            image(c"albedo", Some(a))?;
        }
        if let Some(nm) = normal {
            image(c"normal", Some(nm))?;
        }
        let out = image(c"output", None)?;
        unsafe {
            (api.set_filter_bool)(filter, c"hdr".as_ptr(), true);
            (api.commit_filter)(filter);
        }
        if let Some(e) = api.error(dev) {
            return Err(e);
        }
        unsafe { (api.execute_filter)(filter) };
        if let Some(e) = api.error(dev) {
            return Err(e);
        }
        let mut px = vec![Vec4::ZERO; n];
        unsafe { (api.read_buffer)(out, 0, bytes, px.as_mut_ptr().cast()) };
        if let Some(e) = api.error(dev) {
            return Err(e);
        }
        // The output's fourth channel is untouched memory: alpha comes from the input.
        for (o, c) in px.iter_mut().zip(color) {
            o.w = c.w;
        }
        Ok(px)
    })();
    unsafe {
        if !filter.is_null() {
            (api.release_filter)(filter);
        }
        for b in buffers {
            (api.release_buffer)(b);
        }
    }
    result
}
