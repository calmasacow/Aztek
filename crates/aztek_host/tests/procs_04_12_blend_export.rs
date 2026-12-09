//! blendShapeExportTargets: named targets of a blend shape written to a file blendShape -import reads.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn targets_in(path: &std::path::Path) -> usize {
    let text = std::fs::read_to_string(path).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    v["targets"].as_array().map(|t| t.len()).unwrap_or(0)
}

#[test]
fn export_named_targets() {
    let dir = std::env::temp_dir().join(format!("aztek_bs_export_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let one = dir.join("one.bs");
    let all = dir.join("all.bs");
    // MEL drops the backslash before an unknown escape, so a Windows path goes in with forward slashes.
    let one_mel = one.to_string_lossy().replace('\\', "/");
    let all_mel = all.to_string_lossy().replace('\\', "/");
    let mut c = Core::new();
    ok(&mut c, "polyCube -n a; polyCube -n up; polyCube -n down; move -r 0 1 0 up.vtx[0]; move -r 0 -1 0 down.vtx[0];");
    ok(&mut c, "blendShape -n bs up down a;");
    ok(&mut c, &format!("blendShapeExportTargets \"{}\" bs {{\"down\"}};", one_mel));
    assert_eq!(targets_in(&one), 1);
    ok(&mut c, &format!("blendShapeExportTargets \"{}\" bs {{}};", all_mel));
    assert_eq!(targets_in(&all), 2);
    assert!(c.mel_checked(&format!("blendShapeExportTargets \"{}\" bs {{\"sideways\"}};", one_mel)).is_err());

    // What was written comes back on another blend shape.
    ok(&mut c, "polyCube -n b2; blendShape -n bs2 b2;");
    ok(&mut c, &format!("blendShape -e -import \"{}\" bs2;", one_mel));
    assert_eq!(ok(&mut c, "blendShape -q -wc bs2;"), json!(1));
    let _ = std::fs::remove_dir_all(&dir);
}
