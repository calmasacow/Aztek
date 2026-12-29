//! Batch Render writes where the render settings say. As the shelf does it: the scene is exported to a temporary folder and
//! rendered by `aztek -render -rd` with the images folder, the parent of renderSettings -fullPathTemp.
use std::ffi::{c_char, c_int, CString};
use std::path::Path;

use aztek_host::Core;
use serde_json::Value;

unsafe extern "C" {
    fn aztek_render_batch(argc: c_int, argv: *const *const c_char) -> c_int;
}

mod support;

fn ok(c: &mut Core, s: &str) -> Value {
    c.mel_checked(s).unwrap_or_else(|e| panic!("{s}: {e}"))
}

fn render(args: &[&str]) -> c_int {
    let held: Vec<CString> = args.iter().map(|a| CString::new(*a).unwrap()).collect();
    let argv: Vec<*const c_char> = held.iter().map(|a| a.as_ptr()).collect();
    unsafe { aztek_render_batch(argv.len() as c_int, argv.as_ptr()) }
}

#[test]
fn batch_render_writes_where_the_settings_say() {
    let root = std::env::temp_dir().join(format!("aztek_batch_paths_{}", std::process::id()));
    let slashes = |p: &Path| p.to_string_lossy().replace('\\', "/");
    let elsewhere = slashes(&root.join("elsewhere/<Scene>"));
    for (k, prefix) in ["", "plain", "shots/<Scene>", elsewhere.as_str()].into_iter().enumerate() {
        let (project, out) = (root.join(format!("p{k}")), root.join(format!("t{k}")));
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&out).unwrap();
        let mut c = Core::new();
        ok(&mut c, &format!("workspace -openWorkspace {};", support::mel_path(&project)));
        ok(&mut c, &format!("file -rename {}; polyCube;", support::mel_path(&project.join("a.ma"))));
        ok(&mut c, "file -save -type \"mayaAscii\";");
        ok(&mut c, &format!("setAttr -type \"string\" defaultRenderGlobals.imageFilePrefix \"{prefix}\";"));
        let expected = ok(&mut c, "renderSettings -firstImageName -fullPath;")[0].as_str().unwrap().to_string();
        let temp = ok(&mut c, "renderSettings -fullPathTemp;")[0].as_str().unwrap().to_string();
        let dir = slashes(Path::new(&temp).parent().unwrap());
        let file = out.join("a.ma");
        ok(&mut c, &format!("file -exportAll -type \"mayaAscii\" {};", support::mel_path(&file)));
        assert_eq!(render(&["aztek", "-render", "-rd", &dir, "-x", "8", "-y", "8", "-as", "1", &file.to_string_lossy()]), 0);
        assert!(expected.starts_with(&slashes(&root)), "{prefix:?}: {expected}");
        assert!(Path::new(&expected).exists(), "{prefix:?}: no {expected}");
    }
    std::fs::remove_dir_all(&root).unwrap();
}
