// XJEN collections: a palette kept from a scene file grows its descriptions' hair from the `.xgen` file beside the
// scene, on the meshes its patches name.

use aztek_scene::xjen::collections;
use aztek_scene::Session;
use serde_json::json;

const XGEN: &str = "# XGen Palette File\nFileVersion 18\n\nPalette\n\tname\t\t\tCoat\n\txgDataPath\t\t${PROJECT}xgen/collections/Coat\n\tendAttrs\n\n\
Description\n\tname\t\t\tFur\n\tgroom\t\t\t\n\tendAttrs\n\n\
SplinePrimitive\n\tlength\t\t\t$a=0.5000;#0.05,5.0\\n$a\n\twidth\t\t\t$a=0.0200;#0.005,0.5\\n$a\n\tiMethod\t\t\t0\n\tfxCVCount\t\t5\n\ttaper\t\t\t$a=1.0000;#-1.0,1.0\\n$a\n\ttaperStart\t\t$a=0.0000;#0.0,1.0\\n$a\n\twidthRamp\t\trampUI(0.0,1.0,1:1.0,1.0,1)\n\tendAttrs\n\n\
RandomGenerator\n\tdensity\t\t\t25.0\n\tmask\t\t\t1.0\n\toffset\t\t\t$a=0.0000;#-1.0,1.0\\n$a\n\tendAttrs\n\n\
\tActive\tSplinePrimitive\n\tActive\tRandomGenerator\n\n\
Description\n\tname\t\t\tWhisker\n\tgroom\t\t\t\n\tendAttrs\n\n\
SplinePrimitive\n\tlength\t\t\t$a=1.0;#0.05,5.0\\n$a\n\twidth\t\t\t0.05\n\tiMethod\t\t\t1\n\tfxCVCount\t\t3\n\tendAttrs\n\n\
GuideGenerator\n\toffset\t\t\t0.0\n\tendAttrs\n\n\
\tActive\tSplinePrimitive\n\tActive\tGuideGenerator\n\n\
Patches\tFur\t0\nPatch\tSubd\n\tname\t\tBody\n\tfaceIds\t\t4\t 0 1 2 3\n\tanimCurves\t0\t\nendObject\nendPatches\n\n\
Patches\tWhisker\t1\nPatch\tSubd\n\tname\t\tBody\n\tfaceIds\t\t1\t 0\n\tanimCurves\t0\t\nGuides\tSpline\t1\n\tid\t\t\t1\n\
\tloc\t\t\t0.5 0.5 0\n\tblend\t\t\t0.0\n\tCVs\t\t\t3\n\t0 1 0\n\t0 2 0\nendObject\nendPatches\n";

const SCENE: &str = "//Maya ASCII 2019 scene\n//Name: coat.ma\nrequires maya \"2019\";\nrequires \"xgenToolkit\" \"1.0\" -nodeType \"xgmPalette\" -nodeType \"xgmDescription\";\n\
createNode xgmPalette -n \"Coat\";\n\tsetAttr \".xfn\" -type \"string\" \"coat__Coat.xgen\";\n\
createNode transform -n \"Fur\" -p \"Coat\";\ncreateNode xgmDescription -n \"FurShape\" -p \"Fur\";\n\
createNode transform -n \"Whisker\" -p \"Coat\";\ncreateNode xgmDescription -n \"WhiskerShape\" -p \"Whisker\";\n";

#[test]
fn a_palette_grows_from_its_xgen_file() {
    let root = std::env::temp_dir().join(format!("aztek_coat_{}", std::process::id()));
    let scenes = root.join("scenes");
    std::fs::create_dir_all(&scenes).unwrap();
    std::fs::create_dir_all(root.join("xgen/collections/Coat/Fur")).unwrap();
    std::fs::write(scenes.join("coat__Coat.xgen"), XGEN).unwrap();
    let file = scenes.join("coat.ma");
    std::fs::write(&file, SCENE).unwrap();

    let mut s = Session::new();
    aztek_scene::ma_file::open_scene(&mut s, file.to_str().unwrap()).unwrap();
    // A 2 by 2 plane of four quads facing up: the patch's four Ptex faces.
    s.run("polyPlane", json!({"name": "Body", "width": 2.0, "height": 2.0, "subdivisionsX": 2, "subdivisionsY": 2, "constructionHistory": false})).unwrap();
    s.graph.evaluate();

    let pals = collections::palettes(&s.graph);
    assert_eq!(pals.len(), 1);
    let counts = collections::counts(&s.graph, pals[0]);
    assert!(collections::problems(pals[0]).iter().all(|p| !p.contains("not in the scene")), "{:?}", collections::problems(pals[0]));
    let fur = counts.iter().find(|(n, _)| n == "Fur").map(|c| c.1).unwrap();
    // Density 25 on an area of 4.
    assert!((80..=120).contains(&fur), "{fur} hairs");
    assert_eq!(counts.iter().find(|(n, _)| n == "Whisker").map(|c| c.1), Some(1));

    // The views get them: half a unit up from the plane, and the whisker from its guide, two units up at the centre.
    aztek_scene::xjen::register_strands();
    let strands = aztek_scene::harold::strands::view_gather(&s.graph);
    let fur_set = strands.iter().find(|st| st.counts.len() == fur).unwrap();
    let mut at = 0;
    for &c in &fur_set.counts {
        let (root, tip) = (fur_set.points[at], fur_set.points[at + c as usize - 1]);
        assert!(root.y.abs() < 1e-5 && (tip - root).length() > 0.49 && (tip - root).length() < 0.51, "{root} {tip}");
        assert!(fur_set.radius[at] > fur_set.radius[at + c as usize - 1], "tapered");
        at += c as usize;
    }
    let whisker = strands.iter().find(|st| st.counts == vec![3]).unwrap();
    let tip = whisker.points[2];
    assert!((tip - glam::Vec3::new(-0.5, 2.0, -0.5)).length() < 1e-4 || (tip.y - 2.0).abs() < 1e-4, "{tip}");
    let _ = std::fs::remove_dir_all(&root);
}
