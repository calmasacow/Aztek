//! Run with AZTEK_BIN pointing to AppRun and DISPLAY on a Vulkan-capable test display.
use std::process::Command;

#[test]
fn planar_reflection_receives_scene_shadows() {
    let (Some(bin), Some(_)) = (std::env::var_os("AZTEK_BIN"), std::env::var_os("DISPLAY")) else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("aztek_planar_shadows_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let scene = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/rendering/reflections.ma");
    let capture = |shadows| {
        let script = dir.join("view.py");
        let image = dir.join(format!("shadows_{shadows}.png"));
        std::fs::write(&script, format!(r#"
import os
import aztek.cmds as cmds
cmds.setAttr("keyLight.rotateY", 0)
caster = cmds.polyCube(width=1.2, height=1.2, depth=1.2, name="shadowCaster")[0]
cmds.move(-2, 3.6, 2.7, caster)
cmds.select(clear=True)
cmds.file(rename=os.environ["AZTEK_TEST_SCENE"])
cmds.file(save=True, type="mayaAscii")
cmds.lookThru("shotCam")
cmds.modelEditor(cmds.playblast(q=True, activeEditor=True), edit=True,
                 displayLights="all", shadows={shadows})
"#)).unwrap();
        let output = Command::new(&bin)
            .arg("--script").arg(script)
            .arg("--viewport-screenshot").arg(&image)
            .arg(scene)
            .env("XDG_CONFIG_HOME", dir.join("config"))
            .env("XDG_DATA_HOME", dir.join("data"))
            .env("AZTEK_REFLECTION_DEBUG", "6")
            .env("AZTEK_TEST_SCENE", dir.join("scene.ma"))
            .output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        image::open(&image).unwrap_or_else(|e| panic!("{}: {e}", image.display())).to_rgb8()
    };
    let unshadowed = capture("False");
    let shadowed = capture("True");
    assert_eq!(unshadowed.dimensions(), shadowed.dimensions());
    // The planar-only debug image shows the reflected red sphere against the floor.
    let darkened = unshadowed.pixels().zip(shadowed.pixels()).filter(|(lit, shadow)| {
        lit[0] > 80 && lit[0] > lit[1].saturating_mul(2) && lit[0] > shadow[0].saturating_add(30)
    }).count();
    assert!(darkened >= 50, "only {darkened} red reflection pixels darkened");
    std::fs::remove_dir_all(dir).unwrap();
}
