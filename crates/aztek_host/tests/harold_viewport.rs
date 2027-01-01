//! Harold drawing a view (the panel's Renderer menu), on the machine's own graphics device through a hidden window: his
//! picture takes the surfaces' place, the guides lie over it, and one view at a time has him. Windows and Linux, and only
//! where a Vulkan device can draw to a window; elsewhere there is nothing to check here, and with AZTEK_NEED_VIEW set
//! that is a failure. On Linux without a display or a graphics card, Xvfb and Mesa's software device do:
//! `AZTEK_NEED_VIEW=1 xvfb-run -a -s "-screen 0 1280x800x24" cargo test -p aztek_host --test harold_viewport`.
#![cfg(any(windows, target_os = "linux"))]

use std::ffi::{c_char, c_void, CStr, CString};
use std::time::{Duration, Instant};

use aztek_host::*;

const W: i32 = 320;
const H: i32 = 200;

/// A window that is never shown, as aztek_view_create takes it: platform, display, window, instance.
type Window = (i32, *mut c_void, u64, *mut c_void);

#[cfg(windows)]
mod native {
    use super::{c_void, Window, H, W};

    #[link(name = "user32")]
    extern "system" {
        #[allow(clippy::too_many_arguments)]
        fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: *mut c_void, menu: *mut c_void, instance: *mut c_void, param: *mut c_void) -> *mut c_void;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }

    pub fn window() -> Option<Window> {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let none = std::ptr::null_mut();
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            // WS_POPUP, never shown.
            let window = CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0x8000_0000, 0, 0, W, H, none, none, instance, none);
            assert!(!window.is_null());
            Some((aztek_host::PLATFORM_WIN32, none, window as u64, instance))
        }
    }
}

/// X11, through the libxcb the shell's Qt draws with. It is loaded when the test runs, so building needs nothing more.
#[cfg(target_os = "linux")]
mod native {
    use super::{c_void, Window, H, W};
    use std::ffi::{c_char, c_int};

    #[repr(C)]
    struct Screens {
        /// xcb_screen_t, whose first field is the root window.
        screen: *const u32,
        rem: c_int,
        index: c_int,
    }
    #[repr(C)]
    struct Cookie(u32);

    type Connect = unsafe extern "C" fn(*const c_char, *mut c_int) -> *mut c_void;
    type HasError = unsafe extern "C" fn(*mut c_void) -> c_int;
    type GetSetup = unsafe extern "C" fn(*mut c_void) -> *const c_void;
    type Roots = unsafe extern "C" fn(*const c_void) -> Screens;
    type GenerateId = unsafe extern "C" fn(*mut c_void) -> u32;
    type CreateWindow = unsafe extern "C" fn(*mut c_void, u8, u32, u32, i16, i16, u16, u16, u16, u16, u32, u32, *const c_void) -> Cookie;
    type Flush = unsafe extern "C" fn(*mut c_void) -> c_int;

    /// None where there is no X server. The connection and the library stay open: the views draw through them.
    pub fn window() -> Option<Window> {
        unsafe {
            let xcb: &'static libloading::Library = Box::leak(Box::new(libloading::Library::new("libxcb.so.1").ok()?));
            let connection = xcb.get::<Connect>(b"xcb_connect\0").ok()?(std::ptr::null(), std::ptr::null_mut());
            if xcb.get::<HasError>(b"xcb_connection_has_error\0").ok()?(connection) != 0 {
                return None;
            }
            let setup = xcb.get::<GetSetup>(b"xcb_get_setup\0").ok()?(connection);
            let root = *xcb.get::<Roots>(b"xcb_setup_roots_iterator\0").ok()?(setup).screen;
            let id = xcb.get::<GenerateId>(b"xcb_generate_id\0").ok()?(connection);
            // The root's depth, class and visual (0 copies them), never mapped.
            xcb.get::<CreateWindow>(b"xcb_create_window\0").ok()?(connection, 0, id, root, 0, 0, W as u16, H as u16, 0, 0, 0, 0, std::ptr::null());
            xcb.get::<Flush>(b"xcb_flush\0").ok()?(connection);
            Some((aztek_host::PLATFORM_XCB, connection, id as u64, std::ptr::null_mut()))
        }
    }
}

fn mel(text: &str) {
    let c = CString::new(text).unwrap();
    take(aztek_mel(c.as_ptr()));
}

fn take(p: *mut c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    aztek_free(p);
    s
}

/// 0 where no view can be made.
fn view() -> i32 {
    let Some((platform, display, window, instance)) = native::window() else { return 0 };
    let camera = CString::new("persp").unwrap();
    aztek_view_create(platform, display, window, instance, W, H, 1.0, camera.as_ptr())
}

fn set(id: i32, key: &str, json: &str) {
    let (k, v) = (CString::new(key).unwrap(), CString::new(json).unwrap());
    aztek_view_set(id, k.as_ptr(), v.as_ptr());
}

fn get(id: i32, key: &str) -> String {
    let k = CString::new(key).unwrap();
    take(aztek_view_get(id, k.as_ptr()))
}

/// The view's picture as RGB rows.
fn capture(id: i32, name: &str) -> Vec<[u8; 3]> {
    let path = std::env::temp_dir().join(format!("aztek_harold_view_{}_{name}.ppm", std::process::id()));
    let c = CString::new(path.to_str().unwrap()).unwrap();
    assert_eq!(aztek_view_capture(id, c.as_ptr()), 1, "{name}: no capture");
    let data = std::fs::read(&path).unwrap();
    match std::env::var_os("AZTEK_KEEP_CAPTURES") {
        Some(dir) => drop(std::fs::copy(&path, std::path::Path::new(&dir).join(format!("{name}.ppm")))),
        None => {}
    }
    let _ = std::fs::remove_file(&path);
    data[data.len() - (W * H * 3) as usize..].chunks(3).map(|p| [p[0], p[1], p[2]]).collect()
}

/// Draws the view as the shell does, until its render has nothing more to show.
fn settle(id: i32) {
    let end = Instant::now() + Duration::from_secs(300);
    let mut quiet = Instant::now();
    aztek_view_render(id);
    while quiet.elapsed() < Duration::from_millis(1500) {
        assert!(Instant::now() < end, "the render does not end");
        if aztek_view_harold(id) == 1 {
            aztek_view_render(id);
            quiet = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn at(px: &[[u8; 3]], x: i32, y: i32) -> [u8; 3] {
    px[(y * W + x) as usize]
}

#[test]
fn harold_draws_a_view_under_its_guides() {
    aztek_init();
    let id = view();
    if id == 0 {
        assert!(std::env::var_os("AZTEK_NEED_VIEW").is_none(), "no view: {}", take(aztek_view_error()));
        eprintln!("no Vulkan device draws to a window here: nothing checked");
        return;
    }
    set(id, "grid", "false");
    mel("polySphere -r 4; pointLight; move 12 14 12; setAttr pointLightShape1.intensity 3000; select -cl; setAttr defaultHaroldRenderOptions.AASamples 2;");
    let default = capture(id, "default");
    assert_eq!(aztek_view_harold(id), -1);

    set(id, "renderer", "\"harold\"");
    assert_eq!(get(id, "renderer"), "\"harold\"");
    settle(id);
    let harold = capture(id, "harold");
    let differ = harold.iter().zip(&default).filter(|(a, b)| a != b).count();
    assert!(differ > harold.len() / 2, "Harold's picture shows: {differ} pixels differ");
    let centre = at(&harold, W / 2, H / 2);
    assert!(centre.iter().all(|&c| c > 20), "the sphere is lit: {centre:?}");
    // Where nothing is, Harold's background: black, not the view's grey.
    assert_eq!(at(&harold, W / 2 + 90, 12), [0, 0, 0]);
    // The grid, icons and manipulators lie over his picture, unless his option hides them.
    let hide = |on: bool| set(id, "haroldOptions", &format!("{{\"hideGizmos\": {on}}}"));
    hide(true);
    let bare = capture(id, "bare");
    assert!(bare != harold, "the light's icon is hidden");
    set(id, "grid", "true");
    set(id, "disp", "{\"highlight\": false}");
    mel("select -r pSphere1; setToolTo moveSuperContext;");
    assert!(capture(id, "bare_all") == bare, "and so are the grid and the manipulator");
    hide(false);
    let shown = capture(id, "gizmos");
    assert!(shown.iter().zip(&harold).filter(|(a, b)| a != b).count() > 200);
    set(id, "grid", "false");
    set(id, "disp", "{\"highlight\": true}");
    mel("select -cl; setToolTo selectSuperContext;");
    assert!(capture(id, "gizmos_off") == harold);

    // The selected sphere's outline goes over the picture, with nothing inside it, and renders nothing again.
    mel("select -r pSphere1; setToolTo selectSuperContext;");
    settle(id);
    let selected = capture(id, "selected");
    let mut over = 0;
    for y in 0..H {
        for x in 0..W {
            let (a, b) = (at(&harold, x, y), at(&selected, x, y));
            if a != b {
                over += 1;
                assert!((x - W / 2).abs() < 110 && (y - H / 2).abs() < 95, "a guide away from the sphere at {x}, {y}");
            }
        }
    }
    assert!(over > 200, "the outline shows: {over} pixels");
    let inside = |a: &[[u8; 3]], b: &[[u8; 3]]| (H / 2 - 17..H / 2 + 17).flat_map(|y| (W / 2 - 17..W / 2 + 17).map(move |x| (x, y))).filter(|&(x, y)| at(a, x, y) != at(b, x, y)).count();
    assert_eq!(inside(&selected, &harold), 0, "no wireframe");
    // A group's child as well; components still show their mesh's wire.
    mel("group -n grp pSphere1; select -r grp;");
    settle(id);
    let grouped = capture(id, "grouped");
    let count = |a: &[[u8; 3]], b: &[[u8; 3]]| a.iter().zip(b).filter(|(a, b)| a != b).count();
    assert!(count(&grouped, &harold) > 200 && inside(&grouped, &harold) == 0, "{} {}", count(&grouped, &harold), inside(&grouped, &harold));
    mel("ungroup grp; select -r pSphere1.vtx[0:5];");
    settle(id);
    assert!(inside(&capture(id, "components"), &harold) > 60);
    // Default keeps the wireframe.
    mel("selectMode -object; select -r pSphere1;");
    set(id, "renderer", "\"realtime\"");
    assert!(inside(&capture(id, "default_selected"), &default) > 60);
    set(id, "renderer", "\"harold\"");
    settle(id);

    // Render Region: a drag gives him a part of the view, and the rest is drawn as Default draws it.
    mel("select -cl;");
    let drawing = |id| serde_json::from_str::<serde_json::Value>(&get(id, "haroldState")).unwrap()["drawing"] == true;
    set(id, "haroldRegion", "\"draw\"");
    assert!(drawing(id));
    aztek_view_mouse(id, 0, 1, 100.0, 50.0, 0, 1);
    aztek_view_mouse(id, 1, 0, 130.0, 100.0, 0, 1);
    aztek_view_mouse(id, 2, 1, 160.0, 150.0, 0, 0);
    assert!(!drawing(id));
    let region: Vec<f64> = serde_json::from_str(&get(id, "haroldRegion")).unwrap();
    assert!(region.iter().zip([100.0 / 320.0, 0.25, 0.5, 0.75]).all(|(a, b)| (a - b).abs() < 1e-9), "{region:?}");
    settle(id);
    let part = capture(id, "region");
    let same = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 2);
    for (x, y) in [(150, 100), (140, 110), (110, 60)] {
        assert!(same(at(&part, x, y), at(&harold, x, y)), "Harold's inside, at {x}, {y}");
    }
    for (x, y) in [(175, 100), (180, 110), (40, 40), (250, 150)] {
        assert!(same(at(&part, x, y), at(&default, x, y)), "Default's outside, at {x}, {y}");
    }
    assert!(!same(at(&harold, 175, 100), at(&default, 175, 100)), "the two tell apart");
    // Test Resolution: the same place, a softer image.
    set(id, "haroldRegion", "null");
    set(id, "haroldResolution", "50");
    settle(id);
    let half = capture(id, "half");
    assert!(half != harold && at(&half, W / 2, H / 2).iter().zip(at(&harold, W / 2, H / 2)).all(|(a, b)| a.abs_diff(b) < 25));
    set(id, "haroldResolution", "100");

    // Pause holds the picture whatever changes, going on takes the change up, and an option is this view's alone.
    let state = |id| serde_json::from_str::<serde_json::Value>(&get(id, "haroldState")).unwrap();
    settle(id);
    assert_eq!(state(id)["state"], "done");
    set(id, "haroldPause", "true");
    mel("setAttr pSphere1.visibility 0;");
    settle(id);
    assert!(at(&capture(id, "paused"), W / 2, H / 2)[0] > 20, "the picture stays");
    mel("setAttr pSphere1.visibility 1;");
    set(id, "haroldPause", "false");
    set(id, "haroldOptions", "{\"samples\": 1, \"displacement\": false}");
    settle(id);
    let st = state(id);
    assert_eq!((st["samples"].as_u64(), st["displacement"].as_bool(), st["subdivision"].as_bool()), (Some(1), Some(false), Some(true)));
    assert_eq!(st["before"], "realtime");

    // An edit shows.
    mel("select -cl; setAttr pSphere1.visibility 0;");
    settle(id);
    assert_eq!(at(&capture(id, "hidden"), W / 2, H / 2), [0, 0, 0]);

    // The red line a refused Render View render leaves, gone as Harold stops.
    let red = |px: &[[u8; 3]]| (0..H / 2).flat_map(|y| (0..W).map(move |x| (x, y))).filter(|&(x, y)| { let p = at(px, x, y); p[0] > 150 && p[1] < 90 && p[2] < 90 }).count();
    assert_eq!(red(&capture(id, "no_notice")), 0);
    set(id, "notice", "\"Viewport render needs to be stopped before rendering in RenderView\"");
    assert!(red(&capture(id, "notice")) > 100);
    set(id, "renderer", "\"viewport2\"");
    assert_eq!(red(&capture(id, "stopped")), 0);

    // Selection Highlighting off: a mesh, a curve, a joint, a light and a surface selected look as they do unselected.
    set(id, "disp", "{\"manipulators\": false}");
    mel("setAttr pSphere1.visibility 1; curve -d 1 -p -6 0 5 -p 6 1 5 -n crv; select -cl; joint -p 0 5 0 -n jnt; sphere -r 1 -n srf; move 6 0 0; select -cl;");
    let plain = capture(id, "unselected");
    for name in ["pSphere1", "crv", "jnt", "pointLight1", "srf"] {
        mel(&format!("select -r {name};"));
        assert!(capture(id, "lit") != plain, "{name} is highlighted");
        set(id, "disp", "{\"highlight\": false}");
        assert!(capture(id, "unlit") == plain, "{name} is not");
        set(id, "disp", "{\"highlight\": true}");
    }
    mel("select -cl;");

    // Default Light: off, a drawn view has the scene's lights alone.
    let lights = |id| serde_json::from_str::<serde_json::Value>(&get(id, "disp")).unwrap()["displayLights"].clone();
    assert_eq!((get(id, "defaultLight").as_str(), lights(id)), ("true", "default".into()));
    set(id, "defaultLight", "false");
    assert_eq!((get(id, "defaultLight").as_str(), lights(id)), ("false", "all".into()));
    set(id, "renderer", "\"harold\"");
    assert_eq!(get(id, "defaultLight"), "false");
    set(id, "defaultLight", "true");

    // Another view takes him, and the first goes back to the renderer it had.
    let other = view();
    assert_ne!(other, 0);
    set(other, "renderer", "\"harold\"");
    assert_eq!((get(id, "renderer").as_str(), get(other, "renderer").as_str()), ("\"viewport2\"", "\"harold\""));
    assert_eq!(aztek_view_harold(id), -1);
    settle(other);
    aztek_view_render(id);
    aztek_view_destroy(other);
    aztek_view_destroy(id);
}
