//! Wiring real rigs use, read from .ma text laid out as the reference writes it: constraints to pivots and with driven weights, follicles,
//! deformed curves and surfaces, mirrored setups. Each of these was found wrong opening a production rig.

use aztek_scene::ma_file::read_text;
use aztek_scene::Session;
use serde_json::{json, Value};

const HEAD: &str = "//Maya ASCII 2020 scene\nrequires maya \"2020\";\ncurrentUnit -l centimeter -a degree -t film;\n";

fn load(body: &str) -> (Session, Vec<String>) {
    let mut s = Session::new();
    let w = read_text(&mut s, &format!("{HEAD}{body}"), false);
    s.graph.evaluate();
    (s, w)
}

fn get(s: &mut Session, plug: &str) -> Vec<f64> {
    match s.run("getAttr", json!({"args": [plug]})).unwrap_or_else(|e| panic!("{plug}: {e}")) {
        Value::Array(a) => a.iter().map(|x| x.as_f64().unwrap()).collect(),
        v => vec![v.as_f64().unwrap_or_else(|| panic!("{plug}: {v}"))],
    }
}

fn near(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
}

fn assert_near(got: Vec<f64>, want: &[f64], what: &str) {
    assert!(near(&got, want), "{what}: got {got:?}, want {want:?}");
}

/// The fourth column of a world matrix.
fn world_at(s: &mut Session, node: &str) -> Vec<f64> {
    get(s, &format!("{node}.worldMatrix"))[12..15].to_vec()
}

fn constraint(name: &str, parent: &str, target: &str, alias: &str, driven_outputs: bool) -> String {
    let mut t = format!(
        "createNode parentConstraint -n \"{name}\" -p \"{parent}\";\n\taddAttr -dcb 0 -ci true -k true -sn \"w0\" -ln \"{alias}\" -dv 1 -min 0 -at \"double\";\n\tsetAttr \".erp\" yes;\n"
    );
    t.push_str(&format!("connectAttr \"{target}.t\" \"{name}.tg[0].tt\";\nconnectAttr \"{target}.rp\" \"{name}.tg[0].trp\";\nconnectAttr \"{target}.pm\" \"{name}.tg[0].tpm\";\nconnectAttr \"{name}.w0\" \"{name}.tg[0].tw\";\n"));
    if driven_outputs {
        t.push_str(&format!("connectAttr \"{name}.ctx\" \"{parent}.tx\";\nconnectAttr \"{name}.cty\" \"{parent}.ty\";\nconnectAttr \"{name}.ctz\" \"{parent}.tz\";\nconnectAttr \"{name}.crx\" \"{parent}.rx\";\nconnectAttr \"{name}.cry\" \"{parent}.ry\";\nconnectAttr \"{name}.crz\" \"{parent}.rz\";\n"));
    }
    t
}

#[test]
fn constraints_go_to_the_targets_rotate_pivot() {
    let body = format!(
        "createNode transform -n \"tgt\";\n\tsetAttr \".rp\" -type \"double3\" 1 2 3 ;\n\tsetAttr \".sp\" -type \"double3\" 1 2 3 ;\ncreateNode transform -n \"obj\";\n{}",
        constraint("obj_parentConstraint1", "obj", "tgt", "tgtW0", true)
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.translate"), &[1.0, 2.0, 3.0], "at the pivot");
}

#[test]
fn a_set_driven_key_on_a_target_weight_is_kept() {
    let body = format!(
        "createNode transform -n \"a\";\n\tsetAttr \".t\" -type \"double3\" 5 0 0 ;\ncreateNode transform -n \"sw\";\n\taddAttr -ci true -sn \"Follow\" -ln \"Follow\" -at \"double\";\n\tsetAttr -k on \".Follow\" 0;\ncreateNode transform -n \"obj\";\n\tsetAttr \".t\" -type \"double3\" 0 7 0 ;\n{}\tsetAttr \".rst\" -type \"double3\" 0 7 0 ;\ncreateNode animCurveUU -n \"w_curve\";\n\tsetAttr -s 2 \".ktv[0:1]\"  0 0 1 1;\nconnectAttr \"sw.Follow\" \"w_curve.i\";\nconnectAttr \"w_curve.o\" \"obj_parentConstraint1.w0\";\n",
        constraint("obj_parentConstraint1", "obj", "a", "aW0", true)
    );
    let (mut s, _) = load(&body);
    assert_near(get(&mut s, "obj.translate"), &[0.0, 7.0, 0.0], "weight 0: at rest");
    s.run("setAttr", json!({"args": ["sw.Follow", 1.0]})).unwrap();
    assert_near(get(&mut s, "obj.translate"), &[5.0, 0.0, 0.0], "weight 1: on the target");
}

#[test]
fn a_constraint_stays_on_its_target_under_a_mirrored_parent() {
    // Rotation part of mirror X is 180 about X with scale -1 on every axis, which is how the offset was worked out.
    let body = format!(
        "createNode transform -n \"mirror\";\n\tsetAttr \".s\" -type \"double3\" -1 1 1 ;\ncreateNode transform -n \"tgt\";\ncreateNode transform -n \"grp\" -p \"mirror\";\n{}\tsetAttr \".tg[0].tor\" -type \"double3\" 180 0 0 ;\n",
        constraint("grp_parentConstraint1", "grp", "tgt", "tgtW0", true)
    );
    let (mut s, _) = load(&body);
    assert_near(get(&mut s, "grp.rotate"), &[0.0, 0.0, 0.0], "rest under a mirror");
}

#[test]
fn aim_constraints_work_in_the_parents_frame() {
    // The same setup with and without a mirror gives the same rotate: the mirror cancels out.
    let aim = |parent: &str| {
        format!(
            "createNode transform -n \"holder\";\n\tsetAttr \".s\" -type \"double3\" {parent} ;\ncreateNode transform -n \"tgt\" -p \"holder\";\n\tsetAttr \".t\" -type \"double3\" 0 0 5 ;\ncreateNode transform -n \"obj\" -p \"holder\";\ncreateNode aimConstraint -n \"obj_aimConstraint1\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -sn \"w0\" -ln \"tgtW0\" -dv 1 -at \"double\";\n\tsetAttr \".a\" -type \"double3\" 1 0 0 ;\n\tsetAttr \".u\" -type \"double3\" 0 1 0 ;\n\tsetAttr \".wu\" -type \"double3\" 0 1 0 ;\n\tsetAttr \".wut\" 3;\nconnectAttr \"tgt.t\" \"obj_aimConstraint1.tg[0].tt\";\nconnectAttr \"tgt.pm\" \"obj_aimConstraint1.tg[0].tpm\";\nconnectAttr \"obj_aimConstraint1.w0\" \"obj_aimConstraint1.tg[0].tw\";\nconnectAttr \"holder.pim\" \"obj_aimConstraint1.cpim\";\nconnectAttr \"obj_aimConstraint1.crx\" \"obj.rx\";\nconnectAttr \"obj_aimConstraint1.cry\" \"obj.ry\";\nconnectAttr \"obj_aimConstraint1.crz\" \"obj.rz\";\n"
        )
    };
    let (mut plain, _) = load(&aim("1 1 1"));
    let (mut mirrored, _) = load(&aim("-1 1 1"));
    let a = get(&mut plain, "obj.rotate");
    assert_near(get(&mut mirrored, "obj.rotate"), &a, "same under a mirror");
    assert!((a[1] + 90.0).abs() < 1e-3, "aims along Z: {a:?}");
}

#[test]
fn a_world_up_object_is_connected() {
    let body = "createNode transform -n \"tgt\";\n\tsetAttr \".t\" -type \"double3\" 5 0 0 ;\ncreateNode transform -n \"up\";\n\tsetAttr \".r\" -type \"double3\" 90 0 0 ;\ncreateNode transform -n \"obj\";\ncreateNode aimConstraint -n \"obj_aimConstraint1\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -sn \"w0\" -ln \"tgtW0\" -dv 1 -at \"double\";\n\tsetAttr \".a\" -type \"double3\" 1 0 0 ;\n\tsetAttr \".u\" -type \"double3\" 0 1 0 ;\n\tsetAttr \".wu\" -type \"double3\" 0 1 0 ;\n\tsetAttr \".wut\" 2;\nconnectAttr \"tgt.t\" \"obj_aimConstraint1.tg[0].tt\";\nconnectAttr \"obj_aimConstraint1.w0\" \"obj_aimConstraint1.tg[0].tw\";\nconnectAttr \"up.wm\" \"obj_aimConstraint1.wum\";\nconnectAttr \"obj_aimConstraint1.crx\" \"obj.rx\";\nconnectAttr \"obj_aimConstraint1.cry\" \"obj.ry\";\nconnectAttr \"obj_aimConstraint1.crz\" \"obj.rz\";\n";
    let (mut s, _) = load(body);
    assert_near(get(&mut s, "obj.rotate"), &[90.0, 0.0, 0.0], "up follows the object's rotation");
}

const PLANE: &str = "createNode transform -n \"sheet\";\ncreateNode nurbsSurface -n \"sheetShape\" -p \"sheet\";\ncreateNode makeNurbPlane -n \"makeNurbPlane1\";\n\tsetAttr \".ax\" -type \"double3\" 0 1 0 ;\n\tsetAttr \".w\" 2;\nconnectAttr \"makeNurbPlane1.os\" \"sheetShape.cr\";\n";

#[test]
fn a_follicle_drives_its_own_transform_with_u_v_and_the_normal_as_axes() {
    let body = format!(
        "{PLANE}createNode transform -n \"fol\";\n\tsetAttr \".it\" no;\ncreateNode follicle -n \"folShape\" -p \"fol\";\n\tsetAttr \".pu\" 0.75;\n\tsetAttr \".pv\" 0.5;\nconnectAttr \"sheetShape.l\" \"folShape.is\";\nconnectAttr \"sheetShape.wm\" \"folShape.iwm\";\nconnectAttr \"folShape.ot\" \"fol.t\";\nconnectAttr \"folShape.or\" \"fol.r\";\n"
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "fol.translate"), &[0.5, 0.0, 0.0], "at the UV");
    let m = get(&mut s, "fol.worldMatrix");
    assert_near(m[0..3].to_vec(), &[1.0, 0.0, 0.0], "X along U");
    assert_near(m[8..11].to_vec(), &[0.0, 1.0, 0.0], "Z the normal");
    s.run("setAttr", json!({"args": ["sheet.ty", 4.0]})).unwrap();
    assert_near(get(&mut s, "fol.translate"), &[0.5, 4.0, 0.0], "follows the surface");
}

#[test]
fn a_skinned_curve_follows_its_joint_through_the_deformer_chain() {
    let cv = "\t\t1 3 0 no 3\n\t\t4 0 1 2 3\n\t\t4\n\t\t0 0 0\n\t\t1 0 0\n\t\t2 0 0\n\t\t3 0 0\n\t\t;\n";
    let body = format!(
        "createNode joint -n \"j\";\ncreateNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\ncreateNode nurbsCurve -n \"cShapeOrig\" -p \"c\";\n\tsetAttr \".io\" yes;\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n{cv}createNode skinCluster -n \"sk\";\n\tsetAttr -s 4 \".wl\";\n\tsetAttr \".wl[0:3].w\"\n\t\t1 0 1\n\t\t1 0 1\n\t\t1 0 1\n\t\t1 0 1;\n\tsetAttr \".pm[0]\" -type \"matrix\" 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1;\n\tsetAttr \".gm\" -type \"matrix\" 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1;\n\tsetAttr \".mi\" 1;\ncreateNode tweak -n \"tw\";\n\tsetAttr -s 1 \".pl[0].cp[1]\" -type \"double3\" 0 0.5 0;\nconnectAttr \"j.wm\" \"sk.ma[0]\";\nconnectAttr \"cShapeOrig.ws\" \"tw.ip[0].ig\";\nconnectAttr \"tw.og[0]\" \"sk.ip[0].ig\";\nconnectAttr \"sk.og[0]\" \"cShape.cr\";\ncreateNode pointOnCurveInfo -n \"poc\";\n\tsetAttr \".pr\" 1;\ncreateNode transform -n \"loc\";\nconnectAttr \"cShape.ws\" \"poc.ic\";\nconnectAttr \"poc.p\" \"loc.t\";\n"
    );
    let (mut s, w) = load(&body);
    assert!(w.iter().all(|x| !x.contains("cShape")), "{w:?}");
    assert_near(get(&mut s, "loc.translate"), &[1.0, 0.5, 0.0], "the tweak applies");
    s.run("setAttr", json!({"args": ["j.ty", 2.0]})).unwrap();
    assert_near(get(&mut s, "loc.translate"), &[1.0, 2.5, 0.0], "follows the joint");
}

#[test]
fn something_can_drive_a_curves_control_points() {
    let cv = "\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t0 0 0\n\t\t1 0 0\n\t\t;\n";
    let body = format!(
        "createNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n{cv}createNode transform -n \"l\";\n\tsetAttr \".t\" -type \"double3\" 3 3 3 ;\ncreateNode locator -n \"lShape\" -p \"l\";\nconnectAttr \"lShape.wp\" \"cShape.cp[1]\";\ncreateNode pointOnCurveInfo -n \"poc\";\n\tsetAttr \".pr\" 1;\ncreateNode transform -n \"at\";\nconnectAttr \"cShape.ws\" \"poc.ic\";\nconnectAttr \"poc.p\" \"at.t\";\n"
    );
    let (mut s, _) = load(&body);
    assert_near(get(&mut s, "at.translate"), &[3.0, 3.0, 3.0], "the CV goes where the locator is");
}

#[test]
fn a_transform_geometry_moves_a_curve_with_no_stored_points() {
    let body = "createNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\ncreateNode makeNurbCircle -n \"mc\";\n\tsetAttr \".nr\" -type \"double3\" 0 1 0 ;\ncreateNode transformGeometry -n \"tg\";\n\tsetAttr \".txf\" -type \"matrix\" 2 0 0 0 0 2 0 0 0 0 2 0 0 5 0 1;\nconnectAttr \"mc.oc\" \"tg.ig\";\nconnectAttr \"tg.og\" \"cShape.cr\";\ncreateNode curveInfo -n \"ci\";\nconnectAttr \"cShape.ws\" \"ci.ic\";\n";
    let (mut s, w) = load(body);
    assert!(w.iter().all(|x| !x.contains("no stored")), "{w:?}");
    let len = get(&mut s, "ci.arcLength")[0];
    assert!((len - 4.0 * std::f64::consts::PI).abs() < 0.2, "radius 2: {len}");
}

const LEG: &str = "createNode joint -n \"a\" -p \"mirror\";\n\tsetAttr \".t\" -type \"double3\" 1 0 0 ;\n\tsetAttr \".jo\" -type \"double3\" 0 0 -90 ;\ncreateNode joint -n \"b\" -p \"a\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\n\tsetAttr \".pa\" -type \"double3\" 0 0 0 ;\n\tsetAttr \".jo\" -type \"double3\" 0 -20 0 ;\ncreateNode joint -n \"c\" -p \"b\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode ikEffector -n \"eff\" -p \"b\";\ncreateNode ikRPsolver -n \"ikRPsolver\";\nconnectAttr \"c.tx\" \"eff.tx\";\nconnectAttr \"a.msg\" \"h.hsj\";\nconnectAttr \"eff.hp\" \"h.hee\";\nconnectAttr \"ikRPsolver.msg\" \"h.hsv\";\n";

#[test]
fn a_handle_with_no_stored_translate_sits_at_its_parent() {
    let body = format!(
        "createNode transform -n \"mirror\";\ncreateNode transform -n \"ctl\";\n\tsetAttr \".t\" -type \"double3\" 1 -3.9 0.5 ;\ncreateNode ikHandle -n \"h\" -p \"ctl\";\n{LEG}"
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(world_at(&mut s, "h"), &[1.0, -3.9, 0.5], "a handle's translate left out of the file is zero");
}

#[test]
fn a_chain_under_a_mirror_matches_its_unmirrored_twin() {
    // The pole vector is held in the start joint's parent space, so a mirrored parent leaves the local pose alone.
    let rig = |scale: &str, x: f64| {
        format!(
            "createNode transform -n \"mirror\";\n\tsetAttr \".s\" -type \"double3\" {scale} ;\ncreateNode transform -n \"pole\";\n\tsetAttr \".t\" -type \"double3\" {} -2 5 ;\ncreateNode transform -n \"ctl\";\n\tsetAttr \".t\" -type \"double3\" {} -3.5 1 ;\ncreateNode ikHandle -n \"h\" -p \"ctl\";\ncreateNode poleVectorConstraint -n \"pv1\" -p \"h\";\n\taddAttr -dcb 0 -ci true -k true -sn \"w0\" -ln \"poleW0\" -dv 1 -min 0 -at \"double\";\nconnectAttr \"pole.t\" \"pv1.tg[0].tt\";\nconnectAttr \"pv1.w0\" \"pv1.tg[0].tw\";\nconnectAttr \"pv1.ctx\" \"h.pvx\";\nconnectAttr \"pv1.cty\" \"h.pvy\";\nconnectAttr \"pv1.ctz\" \"h.pvz\";\n{LEG}",
            x * 1.0,
            x * 1.0
        )
    };
    let (mut l, _) = load(&rig("1 1 1", 1.0));
    let (mut r, _) = load(&rig("-1 1 1", -1.0));
    assert_near(get(&mut r, "h.poleVector"), &get(&mut l, "h.poleVector"), "same in the parent's space");
    assert_near(get(&mut r, "a.rotate"), &get(&mut l, "a.rotate"), "start joint");
    assert_near(get(&mut r, "b.rotate"), &get(&mut l, "b.rotate"), "middle joint");
    let (lw, rw) = (world_at(&mut l, "c"), world_at(&mut r, "c"));
    assert_near(rw.clone(), &[-lw[0], lw[1], lw[2]], "the end is the mirror image");
}

#[test]
fn spline_ik_keeps_its_root_on_the_curve() {
    let cv = "\t\t3 1 0 no 3\n\t\t6 0 0 0 1 1 1\n\t\t4\n\t\t0 5 0\n\t\t0 6 0\n\t\t0 7 0\n\t\t0 8 0\n\t\t;\n";
    let body = format!(
        "createNode joint -n \"a\";\n\tsetAttr \".jo\" -type \"double3\" 0 0 90 ;\ncreateNode joint -n \"b\" -p \"a\";\n\tsetAttr \".t\" -type \"double3\" 3 0 0 ;\ncreateNode ikEffector -n \"eff\" -p \"a\";\ncreateNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n{cv}createNode ikSplineSolver -n \"ikSplineSolver\";\ncreateNode ikHandle -n \"h\";\n\tsetAttr \".roc\" yes;\nconnectAttr \"b.tx\" \"eff.tx\";\nconnectAttr \"a.msg\" \"h.hsj\";\nconnectAttr \"eff.hp\" \"h.hee\";\nconnectAttr \"ikSplineSolver.msg\" \"h.hsv\";\nconnectAttr \"cShape.ws\" \"h.ic\";\n"
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(world_at(&mut s, "a"), &[0.0, 5.0, 0.0], "the root on the curve's start");
    // Anything that dirties the chain runs the sync, which must not lose the setting.
    s.run("setAttr", json!({"args": ["c.ty", 1.0]})).unwrap();
    assert_near(world_at(&mut s, "a"), &[0.0, 6.0, 0.0], "still on it after a sync");
}

#[test]
fn utility_names_are_the_ones_the_reference_writes() {
    let body = "createNode transform -n \"o\";\ncreateNode angleBetween -n \"ab\";\n\tsetAttr \".v1\" -type \"double3\" 1 0 0 ;\n\tsetAttr \".v2\" -type \"double3\" 0 1 0 ;\ncreateNode pairBlend -n \"pb\";\n\tsetAttr \".w\" 0;\n\tsetAttr \".itx1\" 4;\nconnectAttr \"pb.otx\" \"o.tx\";\nconnectAttr \"ab.a\" \"o.ry\";\ncreateNode transform -n \"sum\";\ncreateNode transform -n \"x\";\n\tsetAttr \".t\" -type \"double3\" 2 3 0 ;\ncreateNode blendWeighted -n \"bw\";\nconnectAttr \"x.tx\" \"bw.i[0]\";\nconnectAttr \"x.ty\" \"bw.i[1]\";\nconnectAttr \"bw.o\" \"sum.tx\";\n";
    let (mut s, w) = load(body);
    assert!(w.iter().all(|x| !x.contains("->")), "{w:?}");
    assert_near(get(&mut s, "o.rotateY"), &[90.0], "angleBetween.a is the angle");
    assert_near(get(&mut s, "o.translateX"), &[4.0], "pairBlend's numbered children");
    assert_near(get(&mut s, "sum.translateX"), &[5.0], "blendWeighted comes through");
}

#[test]
fn a_live_mesh_target_follows_what_deforms_it() {
    let cube = |n: &str| format!("createNode transform -n \"{n}\";\ncreateNode mesh -n \"{n}Shape\" -p \"{n}\";\ncreateNode polyPlane -n \"{n}Make\";\n\tsetAttr \".sw\" 1;\n\tsetAttr \".sh\" 1;\nconnectAttr \"{n}Make.out\" \"{n}Shape.i\";\n");
    let body = format!(
        "{}{}createNode blendShape -n \"bs\";\n\tsetAttr -s 1 \".w[0]\" 1;\nconnectAttr \"tgtShape.w\" \"bs.it[0].itg[0].iti[6000].igt\";\nconnectAttr \"bsParts.og\" \"bs.ip[0].ig\";\ncreateNode groupParts -n \"bsParts\";\nconnectAttr \"baseMake.out\" \"bsParts.ig\";\nconnectAttr \"bs.og[0]\" \"baseShape.i\";\n",
        cube("base"),
        cube("tgt")
    );
    let (mut s, w) = load(&body.replace("connectAttr \"baseMake.out\" \"baseShape.i\";\n", ""));
    assert!(w.iter().all(|x| !x.contains("nothing to read")), "{w:?}");
    let before = s.run("pointPosition", json!({"args": ["base.vtx[0]"]})).unwrap();
    s.run("move", json!({"args": [0.0, 2.0, 0.0, "tgt.vtx[0]"], "r": true})).unwrap();
    let after = s.run("pointPosition", json!({"args": ["base.vtx[0]"]})).unwrap();
    assert_near(vec![after[1].as_f64().unwrap() - before[1].as_f64().unwrap()], &[2.0], "the base follows the target");
}

#[test]
fn a_blend_weight_with_a_driver_follows_it_not_the_value_in_the_file() {
    let body = "createNode transform -n \"base\";\ncreateNode mesh -n \"baseShape\" -p \"base\";\ncreateNode polyPlane -n \"make\";\ncreateNode transform -n \"sw\";\n\tsetAttr \".tx\" 0.25;\ncreateNode blendShape -n \"bs\";\n\tsetAttr -s 1 \".w[0]\" 0.75;\ncreateNode groupParts -n \"gp\";\nconnectAttr \"make.out\" \"gp.ig\";\nconnectAttr \"gp.og\" \"bs.ip[0].ig\";\nconnectAttr \"bs.og[0]\" \"baseShape.i\";\nconnectAttr \"sw.tx\" \"bs.w[0]\";\n";
    let (mut s, _) = load(body);
    assert_near(get(&mut s, "bs.weight[0]"), &[0.25], "the driver");
    s.run("setAttr", json!({"args": ["sw.tx", 0.5]})).unwrap();
    assert_near(get(&mut s, "bs.weight[0]"), &[0.5], "and it keeps following");
}

/// What matters of a rig after saving: it still moves the same.
fn after_saving(body: &str) -> Session {
    let (mut s, _) = load(body);
    let (text, _) = aztek_scene::ma_file::write_text(&mut s, "rig.ma", None);
    let mut again = Session::new();
    let w = read_text(&mut again, &text, false);
    assert!(w.is_empty(), "{w:?}\n{text}");
    again.graph.evaluate();
    again
}

#[test]
fn spline_ik_survives_saving() {
    let cv = "\t\t3 1 0 no 3\n\t\t6 0 0 0 1 1 1\n\t\t4\n\t\t0 5 0\n\t\t0 6 0\n\t\t0 7 0\n\t\t0 8 0\n\t\t;\n";
    let body = format!(
        "createNode joint -n \"a\";\n\tsetAttr \".jo\" -type \"double3\" 0 0 90 ;\ncreateNode joint -n \"b\" -p \"a\";\n\tsetAttr \".t\" -type \"double3\" 3 0 0 ;\ncreateNode ikEffector -n \"eff\" -p \"a\";\ncreateNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n{cv}createNode ikSplineSolver -n \"ikSplineSolver\";\ncreateNode ikHandle -n \"h\";\n\tsetAttr \".roc\" yes;\nconnectAttr \"b.tx\" \"eff.tx\";\nconnectAttr \"a.msg\" \"h.hsj\";\nconnectAttr \"eff.hp\" \"h.hee\";\nconnectAttr \"ikSplineSolver.msg\" \"h.hsv\";\nconnectAttr \"cShape.ws\" \"h.ic\";\n"
    );
    let mut s = after_saving(&body);
    s.run("setAttr", json!({"args": ["c.ty", 1.0]})).unwrap();
    assert_near(world_at(&mut s, "a"), &[0.0, 6.0, 0.0], "still follows the curve");
}

#[test]
fn a_skinned_curve_and_its_tweak_survive_saving() {
    let cv = "\t\t1 3 0 no 3\n\t\t4 0 1 2 3\n\t\t4\n\t\t0 0 0\n\t\t1 0 0\n\t\t2 0 0\n\t\t3 0 0\n\t\t;\n";
    let body = format!(
        "createNode joint -n \"j\";\ncreateNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\ncreateNode nurbsCurve -n \"cShapeOrig\" -p \"c\";\n\tsetAttr \".io\" yes;\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n{cv}createNode skinCluster -n \"sk\";\n\tsetAttr -s 4 \".wl\";\n\tsetAttr \".wl[0:3].w\"\n\t\t1 0 1\n\t\t1 0 1\n\t\t1 0 1\n\t\t1 0 1;\n\tsetAttr \".pm[0]\" -type \"matrix\" 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1;\n\tsetAttr \".gm\" -type \"matrix\" 1 0 0 0 0 1 0 0 0 0 1 0 0 0 0 1;\n\tsetAttr \".mi\" 1;\ncreateNode tweak -n \"tw\";\n\tsetAttr -s 1 \".pl[0].cp[1]\" -type \"double3\" 0 0.5 0;\nconnectAttr \"j.wm\" \"sk.ma[0]\";\nconnectAttr \"cShapeOrig.ws\" \"tw.ip[0].ig\";\nconnectAttr \"tw.og[0]\" \"sk.ip[0].ig\";\nconnectAttr \"sk.og[0]\" \"cShape.cr\";\ncreateNode pointOnCurveInfo -n \"poc\";\n\tsetAttr \".pr\" 1;\ncreateNode transform -n \"loc\";\nconnectAttr \"cShape.ws\" \"poc.ic\";\nconnectAttr \"poc.p\" \"loc.t\";\n"
    );
    let mut s = after_saving(&body);
    assert_near(get(&mut s, "loc.translate"), &[1.0, 0.5, 0.0], "the tweak");
    s.run("setAttr", json!({"args": ["j.ty", 2.0]})).unwrap();
    assert_near(get(&mut s, "loc.translate"), &[1.0, 2.5, 0.0], "the skin");
}

#[test]
fn a_driven_weight_survives_saving() {
    let body = format!(
        "createNode transform -n \"a\";\n\tsetAttr \".t\" -type \"double3\" 5 0 0 ;\ncreateNode transform -n \"sw\";\n\taddAttr -ci true -sn \"Follow\" -ln \"Follow\" -at \"double\";\n\tsetAttr -k on \".Follow\" 0;\ncreateNode transform -n \"obj\";\n\tsetAttr \".t\" -type \"double3\" 0 7 0 ;\n{}\tsetAttr \".rst\" -type \"double3\" 0 7 0 ;\ncreateNode animCurveUU -n \"w_curve\";\n\tsetAttr -s 2 \".ktv[0:1]\"  0 0 1 1;\nconnectAttr \"sw.Follow\" \"w_curve.i\";\nconnectAttr \"w_curve.o\" \"obj_parentConstraint1.w0\";\n",
        constraint("obj_parentConstraint1", "obj", "a", "aW0", true)
    );
    let mut s = after_saving(&body);
    assert_near(get(&mut s, "obj.translate"), &[0.0, 7.0, 0.0], "weight 0");
    s.run("setAttr", json!({"args": ["sw.Follow", 1.0]})).unwrap();
    assert_near(get(&mut s, "obj.translate"), &[5.0, 0.0, 0.0], "weight 1");
}

#[test]
fn opening_a_file_keeps_the_scenes_cameras_where_it_says() {
    let dir = std::env::temp_dir().join(format!("aztek_rig_files_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("cam.ma");
    let text = format!("{HEAD}createNode transform -s -n \"persp\";\n\tsetAttr \".t\" -type \"double3\" 1 2 3 ;\ncreateNode camera -s -n \"perspShape\" -p \"persp\";\n\tsetAttr \".fl\" 50;\n\tsetAttr \".coi\" 7;\n");
    std::fs::write(&path, text).unwrap();
    let mut s = Session::new();
    aztek_scene::ma_file::open_scene(&mut s, path.to_str().unwrap()).unwrap();
    assert_near(get(&mut s, "persp.translate"), &[1.0, 2.0, 3.0], "where the file has it");
    assert_near(get(&mut s, "perspShape.focalLength"), &[50.0], "the lens");
    assert!(s.graph.find("top").unwrap().is_some(), "the others exist too");
    // And it goes round.
    let (saved, _) = aztek_scene::ma_file::write_text(&mut s, "cam.ma", None);
    assert!(saved.contains("createNode transform -s -n \"persp\""), "{saved}");
    std::fs::write(&path, saved).unwrap();
    let mut again = Session::new();
    aztek_scene::ma_file::open_scene(&mut again, path.to_str().unwrap()).unwrap();
    assert_near(get(&mut again, "persp.translate"), &[1.0, 2.0, 3.0], "after saving");
    assert_near(get(&mut again, "perspShape.focalLength"), &[50.0], "the lens after saving");
    std::fs::remove_dir_all(dir).ok();
}

// Faults found opening two more production rigs, written small.

#[test]
fn every_node_has_a_message() {
    let body = "createNode transform -n \"obj\";\ncreateNode multiplyDivide -n \"md\";\ncreateNode transform -n \"hub\";\n\taddAttr -s false -ci true -m -sn \"links\" -ln \"links\" -at \"message\";\nconnectAttr \"obj.msg\" \"hub.links[0]\";\nconnectAttr \"md.msg\" \"hub.links[1]\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    let listed = s.run("listAttr", json!({"args": ["md"]})).unwrap();
    assert!(listed.as_array().unwrap().iter().any(|a| a == "message"), "{listed}");
    let c = s.run("listConnections", json!({"args": ["hub.links"], "source": true, "destination": false})).unwrap();
    assert_eq!(c, json!(["obj", "md"]));
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "m.ma", None);
    assert!(out.contains("-m -sn \"links\" -ln \"links\" -at \"message\""), "{out}");
    assert!(out.contains("connectAttr \"md.message\" \"hub.links[1]\";"), "{out}");
    let mut b = Session::new();
    let w = read_text(&mut b, &out, false);
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(b.run("listConnections", json!({"args": ["hub.links"], "source": true, "destination": false})).unwrap(), json!(["obj", "md"]));
}

#[test]
fn a_node_may_read_its_own_parent_inverse_matrix() {
    let body = "createNode transform -n \"grp\";\n\tsetAttr \".t\" -type \"double3\" 1 2 3 ;\ncreateNode transform -n \"src\";\n\tsetAttr \".t\" -type \"double3\" 5 5 5 ;\ncreateNode joint -n \"jnt\" -p \"grp\";\ncreateNode multMatrix -n \"mm\";\ncreateNode decomposeMatrix -n \"dm\";\nconnectAttr \"src.wm\" \"mm.i[0]\";\nconnectAttr \"jnt.pim\" \"mm.i[1]\";\nconnectAttr \"mm.o\" \"dm.imat\";\nconnectAttr \"dm.ot\" \"jnt.t\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(world_at(&mut s, "jnt"), &[5.0, 5.0, 5.0], "on the source");
    s.run("setAttr", json!({"args": ["grp.tx", 3.0]})).unwrap();
    assert_near(world_at(&mut s, "jnt"), &[5.0, 5.0, 5.0], "after the parent moved");
}

#[test]
fn a_point_constraint_reads_no_rotation_from_its_target() {
    // The target turns as what the constraint drives moves, as an IK chain's start joint does in a stretch setup. No cycle in the reference.
    let body = "createNode transform -n \"tgt\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode transform -n \"obj\";\ncreateNode pointConstraint -n \"pc\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -k true -sn \"w0\" -ln \"tgtW0\" -dv 1 -min 0 -at \"double\";\nconnectAttr \"tgt.t\" \"pc.tg[0].tt\";\nconnectAttr \"tgt.rp\" \"pc.tg[0].trp\";\nconnectAttr \"tgt.rpt\" \"pc.tg[0].trt\";\nconnectAttr \"tgt.pm\" \"pc.tg[0].tpm\";\nconnectAttr \"pc.w0\" \"pc.tg[0].tw\";\nconnectAttr \"pc.ctx\" \"obj.tx\";\nconnectAttr \"pc.cty\" \"obj.ty\";\nconnectAttr \"pc.ctz\" \"obj.tz\";\ncreateNode locator -n \"reader\";\ncreateNode multiplyDivide -n \"md\";\nconnectAttr \"obj.t\" \"md.i1\";\nconnectAttr \"md.o\" \"tgt.r\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.t"), &[2.0, 0.0, 0.0], "on the target");
    // A file's connection joins stored values: 2 from a translate is 2 radians with no conversion node between.
    assert_near(get(&mut s, "tgt.r"), &[2_f64.to_degrees(), 0.0, 0.0], "and what it drives turns the target");
}

#[test]
fn an_added_attribute_driven_from_below_is_no_cycle() {
    // A control showing a length measured from the joints it moves.
    let body = "createNode transform -n \"ctrl\";\n\taddAttr -ci true -sn \"len\" -ln \"len\" -at \"double\";\ncreateNode transform -n \"obj\" -p \"ctrl\";\n\tsetAttr \".t\" -type \"double3\" 4 0 0 ;\ncreateNode decomposeMatrix -n \"dm\";\nconnectAttr \"obj.wm\" \"dm.imat\";\nconnectAttr \"dm.otx\" \"ctrl.len\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "ctrl.len"), &[4.0], "read after everything computed");
    s.run("setAttr", json!({"args": ["ctrl.tx", 3.0]})).unwrap();
    assert_near(get(&mut s, "ctrl.len"), &[7.0], "follows");
    // The same on a utility node, whose added attribute a save keeps.
    let body = "createNode distanceBetween -n \"db\";\n\taddAttr -ci true -k true -sn \"extra\" -ln \"extra\" -at \"double\";\ncreateNode addDoubleLinear -n \"adl\";\nconnectAttr \"db.d\" \"adl.i1\";\nconnectAttr \"adl.o\" \"db.extra\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "e.ma", None);
    let mut b = Session::new();
    let w = read_text(&mut b, &out, false);
    assert!(w.is_empty(), "{w:?}");
}

#[test]
fn a_motion_path_drives_translate_with_trans_minus_rotate_pivot() {
    let body = "createNode transform -n \"curve1\";\ncreateNode nurbsCurve -n \"curveShape1\" -p \"curve1\";\n\tsetAttr -k off \".v\";\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t0 0 0\n\t\t10 0 0\n\t\t;\ncreateNode transform -n \"obj\";\n\tsetAttr \".rp\" -type \"double3\" 0 1 0 ;\ncreateNode motionPath -n \"mp\";\n\tsetAttr \".u\" 0.5;\n\tsetAttr \".fm\" yes;\ncreateNode addDoubleLinear -n \"ax\";\ncreateNode addDoubleLinear -n \"ay\";\nconnectAttr \"curveShape1.ws\" \"mp.gp\";\nconnectAttr \"obj.tmrx\" \"ax.i1\";\nconnectAttr \"mp.xc\" \"ax.i2\";\nconnectAttr \"obj.tmry\" \"ay.i1\";\nconnectAttr \"mp.yc\" \"ay.i2\";\nconnectAttr \"ax.o\" \"obj.tx\";\nconnectAttr \"ay.o\" \"obj.ty\";\nconnectAttr \"mp.msg\" \"obj.sml\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.t"), &[5.0, -1.0, 0.0], "its pivot on the curve");
    assert_near(get(&mut s, "obj.tmrp"), &[0.0, -1.0, 0.0], "minus the pivot");
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "m.ma", None);
    let mut b = Session::new();
    let w = read_text(&mut b, &out, false);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut b, "obj.t"), &[5.0, -1.0, 0.0], "after a save");
}

#[test]
fn make_nurbs_square_gives_a_curve_per_side() {
    let body = "createNode makeNurbsSquare -n \"sq\";\ncreateNode transformGeometry -n \"tg\";\n\tsetAttr \".txf\" -type \"matrix\" 2 0 0 0 0 2 0 0 0 0 2 0 0 5 0 1;\ncreateNode transform -n \"side\";\ncreateNode nurbsCurve -n \"sideShape\" -p \"side\";\nconnectAttr \"sq.oc1\" \"tg.ig\";\nconnectAttr \"tg.og\" \"sideShape.cr\";\ncreateNode curveInfo -n \"ci\";\nconnectAttr \"sideShape.ws\" \"ci.ic\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "ci.al"), &[2.0], "one unit side, scaled by 2");
}

#[test]
fn controller_tags_are_wired_as_the_reference_wires_them() {
    let body = "createNode transform -n \"a\";\ncreateNode transform -n \"b\";\ncreateNode controller -n \"a_tag\";\ncreateNode controller -n \"b_tag\";\nconnectAttr \"a.msg\" \"a_tag.act\";\nconnectAttr \"b.msg\" \"b_tag.act\";\nconnectAttr \"b_tag.pare\" \"a_tag.child[0]\";\nconnectAttr \"a_tag.prep\" \"b_tag.prep\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(s.run("controller", json!({"args": ["b"], "query": true, "parent": true})).unwrap(), json!("a"));
    assert_eq!(s.run("controller", json!({"args": ["a"], "query": true, "children": true})).unwrap(), json!(["b"]));
    s.run("controller", json!({"args": ["b", "a"], "parent": "a"})).ok();
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "c.ma", None);
    assert!(out.contains("connectAttr \"b_tag.parent\" \"a_tag.children[0]\";"), "{out}");
    assert!(out.contains("connectAttr \"a.message\" \"a_tag.controllerObject\";"), "{out}");
}

#[test]
fn renderer_nodes_are_quiet() {
    let body = "createNode rmanGlobals -s -n \"rmanGlobals\";\ncreateNode PxrPathTracer -n \"tracer\";\ncreateNode d_openexr -n \"exr\";\ncreateNode rmanDisplay -n \"disp\";\ncreateNode aiOptions -s -n \"defaultArnoldRenderOptions\";\ncreateNode aiAOVFilter -n \"filter\";\ncreateNode displayPoints -n \"dp\";\n";
    let (_, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
}

#[test]
fn a_long_expression_is_read_whole() {
    let body = "createNode transform -n \"a\";\ncreateNode transform -n \"b\";\ncreateNode expression -n \"ex\";\n\tsetAttr -s 1 \".in\";\n\tsetAttr -s 1 \".out\";\n\tsetAttr \".ixp\" -type \"string\" (\n\t\t\"float $v = .I[0];\\n\"\n\t\t+ \".O[0] = $v + 1;\");\nconnectAttr \"a.tx\" \"ex.in[0]\";\nconnectAttr \"ex.out[0]\" \"b.tx\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "b.tx"), &[1.0], "ran");
    s.run("setAttr", json!({"args": ["a.tx", 2.0]})).unwrap();
    assert_near(get(&mut s, "b.tx"), &[3.0], "follows");
}

#[test]
fn an_expression_may_hold_or_and_a_set_attr() {
    let body = "createNode transform -n \"a\";\ncreateNode transform -n \"b\";\ncreateNode expression -n \"ex\";\n\tsetAttr \".ixp\" -type \"string\" \"if((.I[0]>0)||(.I[0]<-1)){\\nsetAttr a.ty (.I[0]*2);}\\n.O[0] = .I[0]+1;\";\nconnectAttr \"a.tx\" \"ex.in[0]\";\nconnectAttr \"ex.out[0]\" \"b.tx\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "b.tx"), &[1.0], "ran");
}

#[test]
fn a_cluster_on_some_of_a_curves_cvs_moves_only_those() {
    let body = "createNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\n\tsetAttr -k off \".v\";\ncreateNode nurbsCurve -n \"cShapeOrig\" -p \"c\";\n\tsetAttr -k off \".v\";\n\tsetAttr \".io\" yes;\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 2 0 no 3\n\t\t3 0 1 2\n\t\t3\n\t\t0 0 0\n\t\t1 0 0\n\t\t2 0 0\n\t\t;\ncreateNode transform -n \"h\";\n\tsetAttr \".t\" -type \"double3\" 0 5 0 ;\ncreateNode clusterHandle -n \"hShape\" -p \"h\";\ncreateNode cluster -n \"cl\";\ncreateNode groupParts -n \"gp\";\n\tsetAttr \".ic\" -type \"componentList\" 1 \"cv[2]\";\nconnectAttr \"cShapeOrig.ws\" \"gp.ig\";\nconnectAttr \"gp.og\" \"cl.ip[0].ig\";\nconnectAttr \"cl.og[0]\" \"cShape.cr\";\nconnectAttr \"h.wm\" \"cl.ma\";\nconnectAttr \"hShape.x\" \"cl.x\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    let id = s.graph.find("cShape").unwrap().unwrap();
    let c = aztek_scene::curves::world_curve(&mut s.graph, id).unwrap();
    assert_near(c.cvs[2].to_array().to_vec(), &[2.0, 5.0, 0.0], "the member moved");
    assert_near(c.cvs[0].to_array().to_vec(), &[0.0, 0.0, 0.0], "the others did not");
}

#[test]
fn a_constraint_drives_only_the_channels_the_file_wires() {
    let body = "createNode transform -n \"tgt\";\n\tsetAttr \".t\" -type \"double3\" 1 2 3 ;\ncreateNode transform -n \"obj\";\n\tsetAttr \".t\" -type \"double3\" 0 9 0 ;\ncreateNode pointConstraint -n \"pc\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -k true -sn \"w0\" -ln \"tgtW0\" -dv 1 -min 0 -at \"double\";\nconnectAttr \"tgt.t\" \"pc.tg[0].tt\";\nconnectAttr \"tgt.pm\" \"pc.tg[0].tpm\";\nconnectAttr \"pc.w0\" \"pc.tg[0].tw\";\nconnectAttr \"pc.ctx\" \"obj.tx\";\nconnectAttr \"pc.ctz\" \"obj.tz\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.t"), &[1.0, 9.0, 3.0], "Y as stored");
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "p.ma", None);
    let mut b = Session::new();
    let w = read_text(&mut b, &out, false);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut b, "obj.t"), &[1.0, 9.0, 3.0], "and after a save");
}

#[test]
fn a_blocked_constraint_holds_its_rest() {
    let body = "createNode transform -n \"tgt\";\n\tsetAttr \".t\" -type \"double3\" 1 2 3 ;\ncreateNode transform -n \"sw\";\n\taddAttr -ci true -k true -sn \"st\" -ln \"st\" -dv 2 -at \"double\";\ncreateNode transform -n \"obj\";\n\tsetAttr \".t\" -type \"double3\" 4 5 6 ;\ncreateNode pointConstraint -n \"pc\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -k true -sn \"w0\" -ln \"tgtW0\" -dv 1 -min 0 -at \"double\";\n\tsetAttr \".rst\" -type \"double3\" 4 5 6 ;\nconnectAttr \"tgt.t\" \"pc.tg[0].tt\";\nconnectAttr \"tgt.pm\" \"pc.tg[0].tpm\";\nconnectAttr \"pc.w0\" \"pc.tg[0].tw\";\nconnectAttr \"pc.ctx\" \"obj.tx\";\nconnectAttr \"pc.cty\" \"obj.ty\";\nconnectAttr \"pc.ctz\" \"obj.tz\";\nconnectAttr \"sw.st\" \"pc.nds\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.t"), &[4.0, 5.0, 6.0], "blocked");
    s.run("setAttr", json!({"args": ["sw.st", 0.0]})).unwrap();
    assert_near(get(&mut s, "obj.t"), &[1.0, 2.0, 3.0], "running");
}

#[test]
fn an_extrude_and_a_colour_set_come_from_a_file() {
    let curve = |n: &str, pts: &str| format!("createNode transform -n \"{n}\";\ncreateNode nurbsCurve -n \"{n}Shape\" -p \"{n}\";\n\tsetAttr -k off \".v\";\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t{pts}\n\t\t;\n");
    let body = format!("{}{}createNode extrude -n \"ex\";\n\tsetAttr \".fpt\" yes;\ncreateNode reverseSurface -n \"rs\";\ncreateNode transform -n \"srf\";\ncreateNode nurbsSurface -n \"srfShape\" -p \"srf\";\nconnectAttr \"prof1Shape.ws\" \"ex.pr\";\nconnectAttr \"path1Shape.ws\" \"ex.pt\";\nconnectAttr \"ex.os\" \"rs.is\";\nconnectAttr \"rs.os\" \"srfShape.cr\";\ncreateNode transform -n \"m\";\ncreateNode mesh -n \"mShape\" -p \"m\";\ncreateNode mesh -n \"mShapeOrig\" -p \"m\";\n\tsetAttr \".io\" yes;\n\tsetAttr -s 3 \".vt[0:2]\" 0 0 0 1 0 0 0 1 0;\n\tsetAttr -s 3 \".ed[0:2]\" 0 1 0 1 2 0 2 0 0;\n\tsetAttr -ch 3 \".fc[0]\" -type \"polyFaces\" f 3 0 1 2;\ncreateNode createColorSet -n \"cc\";\nconnectAttr \"mShapeOrig.w\" \"cc.ig\";\nconnectAttr \"cc.og\" \"mShape.i\";\n", curve("prof1", "0 0 0\n\t\t1 0 0"), curve("path1", "0 0 0\n\t\t0 5 0"));
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    let id = s.graph.find("srfShape").unwrap().unwrap();
    assert!(s.graph.source(&aztek_scene::plug::PlugRef::new(id, aztek_scene::surfaces::SurfaceShape::CREATE as i32)).is_some(), "wired");
    assert_eq!(s.run("polyEvaluate", json!({"args": ["mShape"], "vertex": true})).unwrap(), json!(3));
}

#[test]
fn a_ramp_reads_its_entries() {
    let body = "createNode ramp -n \"rp\";\n\tsetAttr -s 2 \".cel\";\n\tsetAttr \".cel[0].ep\" 0;\n\tsetAttr \".cel[0].ec\" -type \"float3\" 0 0 0 ;\n\tsetAttr \".cel[1].ep\" 1;\n\tsetAttr \".cel[1].ec\" -type \"float3\" 4 0 0 ;\n\tsetAttr \".v\" 0.25;\ncreateNode transform -n \"o\";\nconnectAttr \"rp.ocr\" \"o.tx\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "o.tx"), &[1.0], "a quarter of the way");
}

#[test]
fn a_curve_fed_by_its_original_has_its_points_and_percentage_is_of_the_range() {
    let body = "createNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\n\tsetAttr -k off \".v\";\ncreateNode nurbsCurve -n \"cShapeOrig\" -p \"c\";\n\tsetAttr -k off \".v\";\n\tsetAttr \".io\" yes;\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 2 0 no 3\n\t\t3 0 1 2\n\t\t3\n\t\t0 0 0\n\t\t1 0 0\n\t\t11 0 0\n\t\t;\nconnectAttr \"cShapeOrig.ws\" \"cShape.cr\";\ncreateNode pointOnCurveInfo -n \"pc\";\n\tsetAttr \".pr\" 0.5;\n\tsetAttr \".top\" yes;\nconnectAttr \"cShape.ws\" \"pc.ic\";\ncreateNode transform -n \"o\";\nconnectAttr \"pc.p\" \"o.t\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "o.t"), &[1.0, 0.0, 0.0], "half the range is the middle CV, a sixth of the length");
}

#[test]
fn a_transform_limit_can_be_driven() {
    let body = "createNode transform -n \"sw\";\n\taddAttr -ci true -k true -sn \"on\" -ln \"on\" -min 0 -max 1 -at \"bool\";\ncreateNode transform -n \"o\";\n\tsetAttr \".t\" -type \"double3\" 5 0 0 ;\n\tsetAttr \".mxtl\" -type \"double3\" 2 0 0 ;\nconnectAttr \"sw.on\" \"o.xtxe\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(world_at(&mut s, "o"), &[5.0, 0.0, 0.0], "off");
    s.run("setAttr", json!({"args": ["sw.on", true]})).unwrap();
    assert_near(world_at(&mut s, "o"), &[2.0, 0.0, 0.0], "held");
}

#[test]
fn a_control_point_on_a_curve_with_history_is_a_move() {
    let body = "createNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\n\tsetAttr -k off \".v\";\n\tsetAttr \".tw\" yes;\ncreateNode nurbsCurve -n \"cShapeOrig\" -p \"c\";\n\tsetAttr -k off \".v\";\n\tsetAttr \".io\" yes;\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t1 0 0\n\t\t2 0 0\n\t\t;\ncreateNode transform -n \"j\";\n\tsetAttr \".t\" -type \"double3\" 0 3 0 ;\nconnectAttr \"cShapeOrig.ws\" \"cShape.cr\";\nconnectAttr \"j.t\" \"cShape.cp[1]\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    let id = s.graph.find("cShape").unwrap().unwrap();
    let c = aztek_scene::curves::world_curve(&mut s.graph, id).unwrap();
    assert_near(c.cvs[1].to_array().to_vec(), &[2.0, 3.0, 0.0], "on top of the original");
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "p.ma", None);
    let mut b = Session::new();
    let w = read_text(&mut b, &out, false);
    assert!(w.is_empty(), "{w:?}");
    let id = b.graph.find("cShape").unwrap().unwrap();
    let c = aztek_scene::curves::world_curve(&mut b.graph, id).unwrap();
    assert_near(c.cvs[1].to_array().to_vec(), &[2.0, 3.0, 0.0], "and after a save");
}

#[test]
fn an_offset_rotation_is_in_the_driven_objects_rotate_order() {
    // One turn in YZX order. Read in XYZ it is a different turn, so the object would miss the stored rotation.
    let body = format!(
        "createNode transform -n \"tgt\";\ncreateNode transform -n \"obj\";\n\tsetAttr \".ro\" 1;\n{}\tsetAttr \".tg[0].tor\" -type \"double3\" 30 40 50 ;\nconnectAttr \"obj.ro\" \"obj_parentConstraint1.cro\";\n",
        constraint("obj_parentConstraint1", "obj", "tgt", "tgtW0", true)
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.r"), &[30.0, 40.0, 50.0], "the same three angles");
}

fn spline_chain(extra: &str) -> String {
    format!("createNode joint -n \"j1\";\ncreateNode joint -n \"j2\" -p \"j1\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode joint -n \"j3\" -p \"j2\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode transform -n \"c\";\ncreateNode nurbsCurve -n \"cShape\" -p \"c\";\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t0 0 0\n\t\t4 0 0\n\t\t;\ncreateNode transform -n \"up\";\n\tsetAttr \".r\" -type \"double3\" 90 0 0 ;\ncreateNode ikHandle -n \"h\";\n\tsetAttr \".roc\" yes;\n\tsetAttr \".dtce\" yes;\n\tsetAttr \".dwut\" 4;\n{extra}createNode ikEffector -n \"e\" -p \"j2\";\ncreateNode ikSplineSolver -n \"ikSplineSolver\";\nconnectAttr \"j1.msg\" \"h.hsj\";\nconnectAttr \"e.hp\" \"h.hee\";\nconnectAttr \"ikSplineSolver.msg\" \"h.hsv\";\nconnectAttr \"cShape.ws\" \"h.ic\";\nconnectAttr \"j3.tx\" \"e.tx\";\nconnectAttr \"up.wm\" \"h.dwum\";\nconnectAttr \"up.wm\" \"h.dwue\";\n")
}

#[test]
fn spline_ik_advanced_twist_follows_its_up_objects() {
    // Up, Y in the up object's space, is world Z there, so the joints roll 90 about X.
    let (mut s, w) = load(&spline_chain(""));
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "j1.r"), &[90.0, 0.0, 0.0], "start");
    assert_near(world_at(&mut s, "j3"), &[4.0, 0.0, 0.0], "on the curve");
}

#[test]
fn spline_ik_twist_can_come_from_a_ramp() {
    let body = format!("{}createNode ramp -n \"rp\";\n\tsetAttr -s 2 \".cel\";\n\tsetAttr \".cel[0].ep\" 0;\n\tsetAttr \".cel[0].ec\" -type \"float3\" 0 0 0 ;\n\tsetAttr \".cel[1].ep\" 1;\n\tsetAttr \".cel[1].ec\" -type \"float3\" 1 0 0 ;\nconnectAttr \"rp.oc\" \"h.dtra\";\n", spline_chain("\tsetAttr \".dtvt\" 2;\n\tsetAttr \".dtrm\" 40;\n"));
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "j1.r"), &[90.0, 0.0, 0.0], "none at the start");
    assert_near(get(&mut s, "j2.r"), &[40.0, 0.0, 0.0], "all of the ramp at the last joint, on top of the first");
    s.run("setAttr", json!({"args": ["rp.colorGain", 0.5, 0.5, 0.5]})).unwrap();
    assert_near(get(&mut s, "j2.r"), &[20., 0., 0.], "half gain");
    s.run("setKeyframe", json!({"args": ["rp.colorGainR"], "time": 2, "value": 0.25})).unwrap();
    s.run("currentTime", json!({"args": [2]})).unwrap();
    assert_near(get(&mut s, "j2.r"), &[10., 0., 0.], "animated red gain");
}

#[test]
fn a_unit_conversion_with_a_factor_of_its_own_scales() {
    let body = "createNode transform -n \"a\";\n\tsetAttr \".tx\" 10;\ncreateNode transform -n \"b\";\ncreateNode unitConversion -n \"tenth\";\n\tsetAttr \".cf\" 0.1;\nconnectAttr \"a.tx\" \"tenth.i\";\nconnectAttr \"tenth.o\" \"b.tx\";\ncreateNode transform -n \"c\";\ncreateNode unitConversion -n \"toDegrees\";\n\tsetAttr \".cf\" 0.017453292519943295;\nconnectAttr \"a.tx\" \"toDegrees.i\";\nconnectAttr \"toDegrees.o\" \"c.rx\";\ncreateNode transform -n \"d\";\ncreateNode unitConversion -n \"twoAndAHalf\";\n\tsetAttr \".cf\" 0.043633231299858237;\nconnectAttr \"a.tx\" \"twoAndAHalf.i\";\nconnectAttr \"twoAndAHalf.o\" \"d.rx\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "b.tx"), &[1.0], "a tenth");
    assert_near(get(&mut s, "c.rx"), &[10.0], "only a change of units");
    assert_near(get(&mut s, "d.rx"), &[25.0], "2.5 degrees per unit");
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "u.ma", None);
    let mut b = Session::new();
    let w = read_text(&mut b, &out, false);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut b, "b.tx"), &[1.0], "after a save");
    assert_near(get(&mut b, "d.rx"), &[25.0], "after a save");
}

#[test]
fn a_preferred_angle_comes_from_the_file_and_goes_back_to_it() {
    let body = "createNode joint -n \"a\";\ncreateNode joint -n \"b\" -p \"a\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\n\tsetAttr \".pa\" -type \"double3\" 0 -60 0 ;\ncreateNode joint -n \"c\" -p \"b\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode ikHandle -n \"h\";\n\tsetAttr \".t\" -type \"double3\" 3 0 0 ;\ncreateNode ikEffector -n \"e\" -p \"b\";\ncreateNode ikRPsolver -n \"ikRPsolver\";\nconnectAttr \"a.msg\" \"h.hsj\";\nconnectAttr \"e.hp\" \"h.hee\";\nconnectAttr \"ikRPsolver.msg\" \"h.hsv\";\nconnectAttr \"c.tx\" \"e.tx\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "b.pa"), &[0.0, -60.0, 0.0], "read");
    let first = get(&mut s, "b.worldMatrix");
    let (out, _) = aztek_scene::ma_file::write_text(&mut s, "p.ma", None);
    assert!(out.contains("setAttr \".pa\" -type \"double3\" 0 -60 0 ;"), "{out}");
    let mut b = Session::new();
    let w = read_text(&mut b, &out, false);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut b, "b.worldMatrix"), &first, "solves the same way after a save");
}

/// The spine control has a nonzero rest rotation but no local up axis (#2048).
#[test]
fn a_zero_local_up_does_not_twist_the_driven_control() {
    let (mut s, warnings) = load(r#"
createNode transform -n "target";
    setAttr ".t" -type "double3" 0 1 1;
createNode transform -n "driven";
createNode transform -n "tip" -p "driven";
    setAttr ".t" -type "double3" 0 0 2;
createNode aimConstraint -n "ac" -p "driven";
    addAttr -ci true -sn "w0" -ln "targetW0" -dv 1 -at "double";
    setAttr ".a" -type "double3" 0 1 0;
    setAttr ".u" -type "double3" 0 0 0;
    setAttr ".wut" 0;
    setAttr ".erp" yes;
    setAttr ".rsrr" -type "double3" 0 0 90;
connectAttr "target.t" "ac.tg[0].tt";
connectAttr "target.pm" "ac.tg[0].tpm";
connectAttr "ac.w0" "ac.tg[0].tw";
connectAttr "driven.t" "ac.ct";
connectAttr "ac.crx" "driven.rx";
connectAttr "ac.cry" "driven.ry";
connectAttr "ac.crz" "driven.rz";
"#);
    assert!(warnings.is_empty(), "{warnings:?}");
    let d = 2.0_f64.sqrt();
    assert_near(world_at(&mut s, "tip"), &[0.0, -d, d], "no sideways motion");
    for up in [[1e-12, 0.0, 0.0], [0.0, 1e-12, 0.0]] {
        s.run("setAttr", json!({"args": ["ac.upVector", up[0], up[1], up[2]]})).unwrap();
        assert_near(world_at(&mut s, "tip"), &[0.0, -d, d], "negligible local up");
    }
    s.run("setAttr", json!({"args": ["target.tz", -1.0]})).unwrap();
    assert_near(world_at(&mut s, "tip"), &[0.0, d, d], "across the up axis");
    s.run("setAttr", json!({"args": ["target.translate", 0., -1., 0.]})).unwrap();
    assert_near(world_at(&mut s, "tip"), &[0., 0., -2.], "half turn about X for a Y aim");
    let frame = get(&mut s, "driven.worldMatrix");
    let (text, _) = aztek_scene::ma_file::write_text(&mut s, "aim.ma", None);
    let (mut s, warnings) = load(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_near(get(&mut s, "driven.worldMatrix"), &frame, "same half turn after reload");
    s.run("setAttr", json!({"args": ["ac.targetW0", 0.0]})).unwrap();
    assert_near(get(&mut s, "driven.rotate"), &[0.0, 0.0, 90.0], "rest with no weight");
}

#[test]
fn an_aim_with_a_zero_up_vector_turns_the_shortest_way() {
    let body = "createNode transform -n \"tgt\";\n\tsetAttr \".t\" -type \"double3\" 1 0 1 ;\ncreateNode transform -n \"obj\";\ncreateNode aimConstraint -n \"ac\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -sn \"w0\" -ln \"tgtW0\" -dv 1 -at \"double\";\n\tsetAttr \".a\" -type \"double3\" 0 0 1 ;\n\tsetAttr \".wu\" -type \"double3\" 0 0 0 ;\nconnectAttr \"tgt.t\" \"ac.tg[0].tt\";\nconnectAttr \"tgt.pm\" \"ac.tg[0].tpm\";\nconnectAttr \"ac.w0\" \"ac.tg[0].tw\";\nconnectAttr \"obj.t\" \"ac.ct\";\nconnectAttr \"ac.crx\" \"obj.rx\";\nconnectAttr \"ac.cry\" \"obj.ry\";\nconnectAttr \"ac.crz\" \"obj.rz\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.r"), &[0.0, 45.0, 0.0], "about Y alone");
}

#[test]
fn a_target_weight_can_come_from_a_utility_node() {
    let body = format!(
        "createNode transform -n \"tgt\";\n\tsetAttr \".t\" -type \"double3\" 5 0 0 ;\ncreateNode transform -n \"sw\";\n\taddAttr -ci true -sn \"on\" -ln \"on\" -at \"double\";\ncreateNode condition -n \"cd\";\n\tsetAttr \".ct\" -type \"float3\" 1 0 0 ;\n\tsetAttr \".cf\" -type \"float3\" 0 0 0 ;\n\tsetAttr \".st\" 1;\ncreateNode transform -n \"obj\";\n\tsetAttr \".t\" -type \"double3\" 0 7 0 ;\n{}\tsetAttr \".rst\" -type \"double3\" 0 7 0 ;\nconnectAttr \"sw.on\" \"cd.ft\";\nconnectAttr \"cd.ocr\" \"obj_parentConstraint1.w0\";\n",
        constraint("obj_parentConstraint1", "obj", "tgt", "tgtW0", true)
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.t"), &[0.0, 7.0, 0.0], "off: at rest");
    s.run("setAttr", json!({"args": ["sw.on", 1.0]})).unwrap();
    assert_near(get(&mut s, "obj.t"), &[5.0, 0.0, 0.0], "on: on the target");
}

#[test]
fn a_single_chain_handle_keeps_the_rotation_it_was_stored_with() {
    let body = "createNode joint -n \"j1\";\n\tsetAttr \".r\" -type \"double3\" 0 0 0 ;\ncreateNode joint -n \"j2\" -p \"j1\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode transform -n \"grp\";\ncreateNode ikHandle -n \"h\" -p \"grp\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\n\tsetAttr \".r\" -type \"double3\" 30 0 0 ;\ncreateNode ikEffector -n \"e\" -p \"j1\";\ncreateNode ikSCsolver -n \"ikSCsolver\";\nconnectAttr \"j1.msg\" \"h.hsj\";\nconnectAttr \"e.hp\" \"h.hee\";\nconnectAttr \"ikSCsolver.msg\" \"h.hsv\";\nconnectAttr \"j2.tx\" \"e.tx\";\nconnectAttr \"j2.ty\" \"e.ty\";\nconnectAttr \"j2.tz\" \"e.tz\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "j1.r"), &[0.0, 0.0, 0.0], "as stored, the handle at 30 degrees");
    // Turning the handle about the chain turns the chain by as much.
    s.run("setAttr", json!({"args": ["h.rx", 75.0]})).unwrap();
    assert_near(world_at(&mut s, "j2"), &[2.0, 0.0, 0.0], "still reaches the handle");
    assert_near(get(&mut s, "j1.r"), &[45.0, 0.0, 0.0], "turned as the handle did");
}

#[test]
fn a_scale_constraint_on_a_mirrored_target_has_z_negative() {
    let body = "createNode transform -n \"mirror\";\n\tsetAttr \".s\" -type \"double3\" 1 1 -1 ;\ncreateNode transform -n \"tgt\" -p \"mirror\";\ncreateNode transform -n \"obj\";\ncreateNode scaleConstraint -n \"sc\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -k true -sn \"w0\" -ln \"tgtW0\" -dv 1 -min 0 -at \"double\";\n\tsetAttr \".o\" -type \"double3\" 1 1 -1 ;\nconnectAttr \"tgt.s\" \"sc.tg[0].ts\";\nconnectAttr \"tgt.pm\" \"sc.tg[0].tpm\";\nconnectAttr \"sc.w0\" \"sc.tg[0].tw\";\nconnectAttr \"sc.csx\" \"obj.sx\";\nconnectAttr \"sc.csy\" \"obj.sy\";\nconnectAttr \"sc.csz\" \"obj.sz\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.s"), &[1.0, 1.0, 1.0], "the offset cancels the mirror");
}

#[test]
fn matrix_nodes_have_the_reference_short_names() {
    let body = "createNode transform -n \"src\";\n\tsetAttr \".t\" -type \"double3\" 3 0 0 ;\n\tsetAttr \".r\" -type \"double3\" 0 0 90 ;\ncreateNode pickMatrix -n \"pick\";\n\tsetAttr \".rot\" no;\ncreateNode blendMatrix -n \"bm\";\n\tsetAttr \".tgt[0].wgt\" 0.5;\ncreateNode aimMatrix -n \"am\";\n\tsetAttr \".sm\" 0;\ncreateNode transform -n \"aimAt\";\n\tsetAttr \".t\" -type \"double3\" 0 0 4 ;\ncreateNode setRange -n \"sr\";\n\tsetAttr \".m\" -type \"float3\" 10 0 0 ;\n\tsetAttr \".om\" -type \"float3\" 2 0 0 ;\n\tsetAttr \".v\" -type \"float3\" 1 0 0 ;\ncreateNode decomposeMatrix -n \"dp\";\ncreateNode decomposeMatrix -n \"db\";\ncreateNode decomposeMatrix -n \"da\";\ncreateNode transform -n \"out\";\nconnectAttr \"src.wm\" \"pick.imat\";\nconnectAttr \"pick.tmat\" \"dp.imat\";\nconnectAttr \"pick.tmat\" \"bm.tgt[0].tmat\";\nconnectAttr \"bm.omat\" \"db.imat\";\nconnectAttr \"aimAt.wm\" \"am.pmat\";\nconnectAttr \"am.tmat\" \"da.imat\";\nconnectAttr \"sr.ox\" \"out.tx\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "dp.or"), &[0.0, 0.0, 0.0], "no rotation picked");
    assert_near(get(&mut s, "dp.ot"), &[3.0, 0.0, 0.0], "translation picked");
    assert_near(get(&mut s, "db.ot"), &[1.5, 0.0, 0.0], "half way");
    assert_near(get(&mut s, "da.or"), &[0.0, -90.0, 0.0], "X aimed along Z");
    assert_near(get(&mut s, "out.tx"), &[5.0], "setRange's outValueX");
}

#[test]
fn a_pair_blend_rotate_mode_takes_one_input() {
    let body = "createNode pairBlend -n \"pb\";\n\tsetAttr \".w\" 0.25;\n\tsetAttr \".rm\" 2;\n\tsetAttr \".txm\" 1;\n\tsetAttr \".ir1\" -type \"double3\" 10 0 0 ;\n\tsetAttr \".ir2\" -type \"double3\" 20 0 0 ;\n\tsetAttr \".it1\" -type \"double3\" 1 1 0 ;\n\tsetAttr \".it2\" -type \"double3\" 3 3 0 ;\ncreateNode transform -n \"obj\";\nconnectAttr \"pb.or\" \"obj.r\";\nconnectAttr \"pb.ot\" \"obj.t\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.r"), &[20.0, 0.0, 0.0], "input 2 only");
    assert_near(get(&mut s, "obj.t"), &[1.0, 1.5, 0.0], "input 1 only on X, blended on Y");
}

#[test]
fn ik_blend_can_be_driven_by_a_switch() {
    let body = "createNode joint -n \"j1\";\ncreateNode joint -n \"j2\" -p \"j1\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode transform -n \"sw\";\n\taddAttr -ci true -k true -sn \"ik\" -ln \"ik\" -dv 1 -at \"double\";\ncreateNode ikHandle -n \"h\";\n\tsetAttr \".t\" -type \"double3\" 0 2 0 ;\ncreateNode ikEffector -n \"e\" -p \"j1\";\ncreateNode ikRPsolver -n \"ikRPsolver\";\nconnectAttr \"j1.msg\" \"h.hsj\";\nconnectAttr \"e.hp\" \"h.hee\";\nconnectAttr \"ikRPsolver.msg\" \"h.hsv\";\nconnectAttr \"j2.tx\" \"e.tx\";\nconnectAttr \"sw.ik\" \"h.ikb\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(world_at(&mut s, "j2"), &[0.0, 2.0, 0.0], "IK on");
    s.run("setAttr", json!({"args": ["sw.ik", 0.0]})).unwrap();
    assert_near(world_at(&mut s, "j2"), &[2.0, 0.0, 0.0], "IK off");
}

/// A file's `connectAttr "a.s" "b.is"` holds: a joint doesn't take on its parent joint's scale.
#[test]
fn a_joint_compensates_for_its_parents_scale() {
    let (mut s, _) = load(
        "createNode joint -n \"a\";\n\tsetAttr \".s\" -type \"double3\" 2 2 2 ;\n\
         createNode joint -n \"b\" -p \"a\";\n\tsetAttr \".t\" -type \"double3\" 1 0 0 ;\n\
         connectAttr \"a.s\" \"b.is\";\n",
    );
    assert_near(get(&mut s, "b.is"), &[2.0, 2.0, 2.0], "inverseScale");
    let m = get(&mut s, "b.worldMatrix");
    assert_near(m[0..3].to_vec(), &[1.0, 0.0, 0.0], "b keeps its own size");
    assert_near(m[12..15].to_vec(), &[2.0, 0.0, 0.0], "and sits where the scaled parent puts it");
}

/// A motion path made with createNode keeps the reference node's defaults: front axis y, up axis z, a vector up. mGear
/// sets only the up axis and follow, so its spine took the curve's line on x and its joints turned a quarter on all axes.
#[test]
fn a_bare_motion_path_fronts_on_y() {
    let (mut s, w) = load(concat!(
        "createNode transform -n \"path\";\n",
        "createNode nurbsCurve -n \"pathShape\" -p \"path\";\n",
        "\tsetAttr -k off \".v\";\n",
        "\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t0 0 0\n\t\t0 10 0\n\t\t;\n",
        "createNode transform -n \"loc\";\n",
        "createNode motionPath -n \"motionPath1\";\n",
        "\tsetAttr \".u\" 0.5;\n",
        "\tsetAttr \".f\" yes;\n",
        "\tsetAttr \".ua\" 0;\n",
        "\tsetAttr \".fm\" yes;\n",
        "\tsetAttr \".wu\" -type \"double3\" 1 0 0 ;\n",
        "connectAttr \"pathShape.ws\" \"motionPath1.gp\";\n",
        "connectAttr \"motionPath1.ac\" \"loc.t\";\n",
        "connectAttr \"motionPath1.r\" \"loc.r\";\n",
        "connectAttr \"motionPath1.ro\" \"loc.ro\";\n",
    ));
    assert!(w.is_empty(), "{w:?}");
    let m = get(&mut s, "loc.worldMatrix");
    assert_near(m[0..3].to_vec(), &[1.0, 0.0, 0.0], "x toward the up vector");
    assert_near(m[4..7].to_vec(), &[0.0, 1.0, 0.0], "y along the path");
    assert_near(m[12..15].to_vec(), &[0.0, 5.0, 0.0], "halfway");
    assert_eq!(s.run("getAttr", json!({"args": ["motionPath1.frontAxis"]})).unwrap(), json!(1));
    assert_eq!(s.run("getAttr", json!({"args": ["motionPath1.worldUpType"]})).unwrap(), json!(3));
}

/// A wire whose rest curve is a shape in the scene reads it live, as the reference's baseWire: moved with its driver
/// under the same group, there is nothing to deform, and the deformed curve moves once with the group.
#[test]
fn a_wire_rest_curve_moves_with_its_driver() {
    let line = |name: &str, x: f64| {
        format!(
            "createNode transform -n \"{name}\" -p \"grp\";\ncreateNode nurbsCurve -n \"{name}Shape\" -p \"{name}\";\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t{x} 0 0\n\t\t{x} 0 10\n\t\t;\n"
        )
    };
    let body = format!(
        "createNode transform -n \"grp\";\n{}{}{}createNode nurbsCurve -n \"ropeShapeOrig\" -p \"rope\";\n\tsetAttr -k off \".v\";\n\tsetAttr \".io\" yes;\n\tsetAttr \".cc\" -type \"nurbsCurve\" \n\t\t1 1 0 no 3\n\t\t2 0 1\n\t\t2\n\t\t0.5 0 0\n\t\t0.5 0 10\n\t\t;\n{}",
        line("rope", 0.5),
        line("drv", 0.0),
        line("drvBaseWire", 0.0),
        concat!(
            "createNode wire -n \"wire1\";\n",
            "\tsetAttr \".dds[0]\"  1000;\n",
            "\tsetAttr \".sc[0]\"  1;\n",
            "connectAttr \"wire1.og[0]\" \"ropeShape.cr\";\n",
            "connectAttr \"ropeShapeOrig.ws\" \"wire1.ip[0].ig\";\n",
            "connectAttr \"ropeShapeOrig.l\" \"wire1.orggeom[0]\";\n",
            "connectAttr \"drvBaseWireShape.ws\" \"wire1.bw[0]\";\n",
            "connectAttr \"drvShape.ws\" \"wire1.dw[0]\";\n",
        )
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    let pos = |s: &mut Session| match s.run("pointPosition", json!({"args": ["ropeShape.cv[1]"], "world": true})).unwrap() {
        Value::Array(a) => a.iter().map(|x| x.as_f64().unwrap()).collect::<Vec<f64>>(),
        v => panic!("{v}"),
    };
    assert_near(pos(&mut s), &[0.5, 0.0, 10.0], "at rest");
    s.run("setAttr", json!({"args": ["grp.tx", 30.0]})).unwrap();
    assert_near(pos(&mut s), &[30.5, 0.0, 10.0], "moved once with the group");
    // The driver alone moving still pulls the rope.
    s.run("setAttr", json!({"args": ["drv.ty", 2.0]})).unwrap();
    assert_near(pos(&mut s), &[30.5, 2.0, 10.0], "pulled by the driver");
}

/// A node's object sets come back from listConnections on its instObjGroups, transforms included, as scripts look
/// for them in the reference (mGear's Extract Controls finds a control's sets this way).
#[test]
fn object_sets_through_inst_obj_groups() {
    let (mut s, _) = load("createNode transform -n \"ctl\";\ncreateNode transform -n \"other\";\n");
    s.run("sets", json!({"args": ["ctl"], "name": "controls_grp"})).unwrap();
    let got = s.run("listConnections", json!({"args": ["ctl.instObjGroups[0]"], "type": "objectSet"})).unwrap();
    assert_eq!(got, json!(["controls_grp"]));
    assert_eq!(s.run("listConnections", json!({"args": ["other.instObjGroups[0]"], "type": "objectSet"})).unwrap(), json!([]));
    assert_eq!(s.run("attributeQuery", json!({"args": ["instObjGroups"], "node": "ctl", "exists": true})).unwrap(), json!(true));
}

#[test]
fn leg_control_drives_fk_without_replacing_ik() {
    for attr in ["r", "rz"] {
        let input = format!(
            r#"
createNode transform -n "mirror";
createNode transform -n "control";
createNode ikHandle -n "h";
    setAttr ".t" -type "double3" 1 -3.9 0.5;
{LEG}
connectAttr "control.{attr}" "b.{attr}";
"#
        );
        let (mut s, warnings) = load(&input);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_near(world_at(&mut s, "c"), &[1.0, -3.9, 0.5], "IK on");
        s.run("setAttr", json!({"args": ["h.ikBlend", 0.0]})).unwrap();
        s.run("setAttr", json!({"args": ["control.rz", 25.0]})).unwrap();
        assert_near(get(&mut s, "b.rotate"), &[0.0, 0.0, 25.0], "FK on");
        let (text, _) = aztek_scene::ma_file::write_text(&mut s, "leg.ma", None);
        let (mut back, warnings) = load(&text);
        assert!(warnings.is_empty(), "{warnings:?}");
        back.run("setAttr", json!({"args": ["control.rz", 40.0]})).unwrap();
        assert_near(get(&mut back, "b.rotate"), &[0.0, 0.0, 40.0], "reloaded FK");
    }
}

#[test]
fn imported_surface_controls_keep_live_primitive_history() {
    for kind in ["makeNurbSphere", "makeNurbCylinder", "makeNurbCone", "makeNurbTorus"] {
        let (mut s, warnings) = load(&format!(r#"
createNode transform -n "ctrl";
createNode nurbsSurface -n "ctrlShape" -p "ctrl";
createNode {kind} -n "make";
    setAttr ".r" 2;
connectAttr "make.os" "ctrlShape.cr";
"#));
        assert!(warnings.is_empty(), "{kind}: {warnings:?}");
        let extent = |s: &mut Session| {
            let id = s.graph.find("ctrlShape").unwrap().unwrap();
            let surface = aztek_scene::surfaces::local_surface(&mut s.graph, id).unwrap();
            surface.cvs.iter().map(|p| p.length()).fold(0.0, f64::max)
        };
        let size = extent(&mut s);
        assert!(size > 1.0, "{kind}");
        let (text, _) = aztek_scene::ma_file::write_text(&mut s, "control.ma", None);
        let (mut s, warnings) = load(&text);
        assert!(warnings.is_empty(), "{kind}: {warnings:?}");
        assert_near(get(&mut s, "make.radius"), &[2.0], kind);
        s.run("setAttr", json!({"args": ["make.radius", 4.0]})).unwrap();
        assert!((extent(&mut s) - 2.0 * size).abs() < 1e-5, "{kind}");
    }
}

#[test]
fn imported_surface_samples_and_isoparms_follow_the_surface() {
    let (mut s, warnings) = load(&format!(r#"{PLANE}
createNode closestPointOnSurface -n "nearest";
    setAttr ".ip" -type "double3" 0.5 3 0;
createNode pointOnSurfaceInfo -n "sample";
createNode curveFromSurfaceIso -n "iso";
    setAttr ".iv" 0.5;
    setAttr ".idr" 0;
createNode transform -n "line";
createNode nurbsCurve -n "lineShape" -p "line";
connectAttr "sheetShape.ws" "nearest.is";
connectAttr "sheetShape.ws" "sample.is";
connectAttr "nearest.u" "sample.u";
connectAttr "nearest.v" "sample.v";
connectAttr "sheetShape.ws" "iso.is";
connectAttr "iso.oc" "lineShape.cr";
"#));
    assert!(warnings.is_empty(), "{warnings:?}");
    for y in [0.0, 2.0] {
        if y != 0.0 {
            let (text, _) = aztek_scene::ma_file::write_text(&mut s, "sample.ma", None);
            let (reopened, warnings) = load(&text);
            assert!(warnings.is_empty(), "{warnings:?}");
            s = reopened;
        }
        s.run("setAttr", json!({"args": ["sheet.ty", y]})).unwrap();
        assert_near(get(&mut s, "sample.position"), &[0.5, y, 0.0], "nearest point");
        let id = s.graph.find("lineShape").unwrap().unwrap();
        let curve = aztek_scene::curves::local_curve(&mut s.graph, id).unwrap();
        assert!(!curve.cvs.is_empty() && curve.cvs.iter().all(|p| (p.y - y).abs() < 1e-5));
        // The default runs along U, so only X varies on this plane.
        let span = curve.cvs.last().unwrap() - curve.cvs[0];
        assert_near(span.abs().to_array().to_vec(), &[2.0, 0.0, 0.0], "along U");
    }
    s.run("setAttr", json!({"args": ["iso.isoparmDirection", 1]})).unwrap();
    let (text, _) = aztek_scene::ma_file::write_text(&mut s, "iso.ma", None);
    let (mut s, warnings) = load(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    let id = s.graph.find("lineShape").unwrap().unwrap();
    let curve = aztek_scene::curves::local_curve(&mut s.graph, id).unwrap();
    let span = curve.cvs.last().unwrap() - curve.cvs[0];
    assert_near(span.abs().to_array().to_vec(), &[0.0, 0.0, 2.0], "along V");
}

#[test]
fn surface_history_short_names_and_cube_outputs_survive_reload() {
    let (mut s, warnings) = load(r#"
createNode makeNurbSphere -n "rig:ball";
    setAttr ".ut" yes;
    setAttr ".ax" -type "double3" 0 1 0;
    setAttr ".esw" 180;
    setAttr ".r" 3;
createNode pointOnSurfaceInfo -n "rig:sample";
    setAttr ".top" yes;
    setAttr ".u" 0.25;
    setAttr ".v" 0.5;
createNode transform -n "follower";
createNode makeNurbCube -n "box";
    setAttr ".w" 2;
createNode surfaceInfo -n "info";
createNode nurbsTessellate -n "tess";
    setAttr ".pt" 1;
createNode transform -n "ctrl";
createNode nurbsSurface -n "first" -p "ctrl";
createNode nurbsSurface -n "last" -p "ctrl";
connectAttr "rig:ball.os" "rig:sample.is";
connectAttr "rig:sample.position" "follower.t";
connectAttr "box.os" "first.cr";
connectAttr "box.os5" "last.cr";
connectAttr "box.os" "info.is";
connectAttr "box.os5" "tess.is";
"#);
    assert!(warnings.is_empty(), "{warnings:?}");
    for reload in [false, true] {
        if reload {
            let (text, _) = aztek_scene::ma_file::write_text(&mut s, "box.ma", None);
            let (back, warnings) = load(&text);
            assert!(warnings.is_empty(), "{warnings:?}");
            s = back;
        }
        for plug in ["rig:ball.useTolerance", "rig:sample.turnOnPercentage"] {
            assert_eq!(s.run("getAttr", json!({"args": [plug]})).unwrap(), json!(true), "{plug}");
        }
        assert_near(get(&mut s, "rig:ball.axis"), &[0., 1., 0.], "axis");
        assert_near(get(&mut s, "rig:ball.endSweep"), &[180.], "sweep");
        let point = get(&mut s, "rig:sample.position");
        assert!(point.iter().map(|x| x * x).sum::<f64>() > 7.);
        assert_near(world_at(&mut s, "follower"), &point, "driven translation");
        assert_near(get(&mut s, "info.degreeU"), &[3.], "cube degree");
        assert_near(get(&mut s, "tess.polygonType"), &[1.], "quads");
        let faces = ["first", "last"].map(|name| {
            let id = s.graph.find(name).unwrap().unwrap();
            aztek_scene::surfaces::local_surface(&mut s.graph, id).unwrap().cvs.clone()
        });
        assert!(!faces[0].is_empty() && !faces[1].is_empty() && faces[0] != faces[1]);
    }
}

#[test]
fn ramp_colour_gain_stays_connected_on_reopen() {
    let (mut s, warnings) = load(r#"
createNode ramp -n "gain";
    setAttr ".cel[0].ep" 0;
    setAttr ".cel[0].ec" -type "float3" 0.5 1 0.25;
    setAttr ".cel[1].ep" 1;
    setAttr ".cel[1].ec" -type "float3" 1 0.5 0.75;
createNode ramp -n "iris";
    setAttr ".cel[0].ep" 0;
    setAttr ".cel[0].ec" -type "float3" 0.8 0.4 1;
connectAttr "gain.oc" "iris.cg";
"#);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_near(get(&mut s, "gain.colorGain"), &[1.; 3], "default gain");
    assert_near(get(&mut s, "iris.outColor"), &[0.4, 0.4, 0.25], "product");
    let (text, _) = aztek_scene::ma_file::write_text(&mut s, "iris.ma", None);
    let (mut s, warnings) = load(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    s.run("setAttr", json!({"args": ["gain.colorGain", 0.5, 0.5, 0.5]})).unwrap();
    assert_near(get(&mut s, "iris.outColor"), &[0.2, 0.2, 0.125], "live gain after reopen");

    // Harold samples the gain at each UV, not just at the scene's default V of zero.
    let id = s.graph.find("iris").unwrap().unwrap();
    let out = aztek_scene::harold::network::attr(&s.graph, id, "outColor").unwrap();
    let pic = aztek_scene::harold::swatch::flat(&mut s.graph, &out, 4, None, None).unwrap();
    assert_near(pic.mean.map(f64::from).to_vec(), &[0.3, 0.15, 0.25], "shaded colour");
}

#[test]
fn ramp_gain_components_can_be_saved_and_animated() {
    let (mut s, warnings) = load(r#"
createNode ramp -n "rp";
    setAttr ".cel[0].ep" 0;
    setAttr ".cel[0].ec" -type "float3" 1 1 1;
    setAttr ".cg" -type "float3" 0.5 0.25 0.75;
"#);
    assert!(warnings.is_empty(), "{warnings:?}");
    let (text, _) = aztek_scene::ma_file::write_text(&mut s, "gain.ma", None);
    let (mut s, warnings) = load(&text);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_near(get(&mut s, "rp.outColor"), &[0.5, 0.25, 0.75], "saved gain");
    assert_near(get(&mut s, "rp.outAlpha"), &[1.], "gain affects colour only");
    for (t, value) in [(1, 0.1), (2, 0.8)] {
        s.run("setKeyframe", json!({"args": ["rp.colorGainR"], "time": t, "value": value})).unwrap();
    }
    for (t, value) in [(1, 0.1), (2, 0.8)] {
        s.run("currentTime", json!({"args": [t]})).unwrap();
        assert_near(get(&mut s, "rp.outColor"), &[value, 0.25, 0.75], "animated red gain");
    }
    let id = s.graph.find("rp").unwrap().unwrap();
    let out = aztek_scene::harold::network::attr(&s.graph, id, "outAlpha").unwrap();
    let pic = aztek_scene::harold::swatch::flat(&mut s.graph, &out, 4, None, None).unwrap();
    assert_near(pic.mean.map(f64::from).to_vec(), &[1.; 3], "shaded alpha");
}

#[test]
fn ramp_gain_preserves_file_source_depth() {
    use aztek_render::shader::{Input, Network, Out};
    use aztek_scene::harold::network::NetBuilder;
    let path = std::env::temp_dir().join(format!("aztek-ramp-gain-{}.png", std::process::id()));
    image::RgbImage::new(1, 1).save(&path).unwrap();
    let (mut s, warnings) = load(r#"
createNode file -n "source";
createNode ramp -n "rp";
connectAttr "source.oc" "rp.cg";
"#);
    assert!(warnings.is_empty(), "{warnings:?}");
    s.run("setAttr", json!({"args": ["source.fileTextureName", path], "type": "string"})).unwrap();
    let id = s.graph.find("rp").unwrap().unwrap();
    let mut net = Network::default();
    let mut builder = NetBuilder {
        g: &mut s.graph, net: &mut net, built: Default::default(), warnings: Vec::new(),
        scene_path: None, project: None, ignore_textures: false, textures: Default::default(), uv_layer_of: Default::default(),
    };
    let ramp = builder.node(id).unwrap();
    let depth = net.source_depth(Input::Link(ramp, Out::Rgb));
    std::fs::remove_file(path).unwrap();
    assert_eq!(depth, 8);
}

/// A deformer that takes its own output back in at another index acts twice: a lattice round a head, holding a hat's
/// controls once by themselves and once with the rest (#2117).
#[test]
fn a_deformer_can_be_in_a_chain_twice() {
    let cv = "\t\t1 3 0 no 3\n\t\t4 0 1 2 3\n\t\t4\n\t\t0 0 0\n\t\t1 0 0\n\t\t2 0 0\n\t\t3 0 0\n\t\t;\n";
    let sf = "\t\t1 1 0 0 no\n\t\t2 0 1\n\t\t2 0 1\n\t\t4\n\t\t0 0 0\n\t\t0 0 1\n\t\t1 0 0\n\t\t1 0 1\n\t\t;\n";
    for (ty, data) in [("nurbsCurve", cv), ("nurbsSurface", sf)] {
        let body = format!(
            "createNode transform -n \"c\";\ncreateNode {ty} -n \"cShape\" -p \"c\";\ncreateNode {ty} -n \"cShapeOrig\" -p \"c\";\n\tsetAttr \".io\" yes;\n\tsetAttr \".cc\" -type \"{ty}\" \n{data}\
             createNode transform -n \"hand\";\n\tsetAttr \".t\" -type \"double3\" 0 1 0 ;\ncreateNode clusterHandle -n \"handShape\" -p \"hand\";\ncreateNode cluster -n \"cl\";\n\
             \tsetAttr -s 2 \".ip\";\n\tsetAttr -s 2 \".og\";\ncreateNode groupParts -n \"gp\";\n\tsetAttr \".ic\" -type \"componentList\" 1 \"cv[*]\";\n\
             connectAttr \"hand.wm\" \"cl.ma\";\nconnectAttr \"handShape.x\" \"cl.x\";\n\
             connectAttr \"cShapeOrig.ws\" \"cl.ip[3].ig\";\nconnectAttr \"cl.og[3]\" \"gp.ig\";\nconnectAttr \"gp.og\" \"cl.ip[8].ig\";\nconnectAttr \"cl.og[8]\" \"cShape.cr\";\n"
        );
        let (mut s, w) = load(&body);
        assert!(w.iter().all(|x| !x.contains("cShape")), "{w:?}");
        let y = |s: &mut Session| {
            let at = if ty == "nurbsCurve" { "c.cv[1]" } else { "c.cv[1][1]" };
            s.run("xform", json!({"args": [at], "query": true, "translation": true, "worldSpace": true})).unwrap()[1].as_f64().unwrap()
        };
        let stored = y(&mut s);
        s.run("setAttr", json!({"args": ["hand.ty", 2.0]})).unwrap();
        assert!((y(&mut s) - stored - 2.0).abs() < 1e-6, "{ty}: {stored} then {}", y(&mut s));
    }
}

/// A chain whose start joint is held to the body by a parent constraint and solved by IK at once, as limbs on a body are.
/// Both drive the start joint's rotate: IK has it while it is on, the constraint's applies under it (#2117).
#[test]
fn a_constrained_start_joint_is_still_solved_by_ik() {
    let body = format!(
        "createNode transform -n \"body\";\n\tsetAttr \".t\" -type \"double3\" 0 5 0 ;\n\tsetAttr \".r\" -type \"double3\" 0 0 90 ;\n\
         createNode joint -n \"j1\";\ncreateNode joint -n \"j2\" -p \"j1\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\n\tsetAttr \".pa\" -type \"double3\" 0 0 -90 ;\n\
         createNode joint -n \"j3\" -p \"j2\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode ikEffector -n \"e\" -p \"j2\";\n\
         createNode ikHandle -n \"h\";\n\tsetAttr \".t\" -type \"double3\" 0 2 0 ;\n\tsetAttr \".pv\" -type \"double3\" 0 0 1 ;\ncreateNode ikRPsolver -n \"ikRPsolver\";\n\
         {}connectAttr \"j1.msg\" \"h.hsj\";\nconnectAttr \"e.hp\" \"h.hee\";\nconnectAttr \"ikRPsolver.msg\" \"h.hsv\";\nconnectAttr \"j3.tx\" \"e.tx\";\n",
        constraint("j1_parentConstraint1", "j1", "body", "bodyW0", true)
    );
    let check = |s: &mut Session| {
        assert_near(world_at(s, "j1"), &[0.0, 5.0, 0.0], "on the body");
        assert_near(world_at(s, "j3"), &[0.0, 2.0, 0.0], "the end reaches the handle");
        s.run("setAttr", json!({"args": ["body.ty", 5.5]})).unwrap();
        assert_near(world_at(s, "j1"), &[0.0, 5.5, 0.0], "follows the body");
        assert_near(world_at(s, "j3"), &[0.0, 2.0, 0.0], "and the end stays put");
        s.run("setAttr", json!({"args": ["body.ty", 5.0]})).unwrap();
        s.run("setAttr", json!({"args": ["h.ikBlend", 0.0]})).unwrap();
        assert_near(get(s, "j1.r"), &[0.0, 0.0, 90.0], "IK off: the constraint's rotation");
    };
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    check(&mut s);
    check(&mut after_saving(&body));
}

/// The same made by the commands: a constraint added to a joint IK already solves doesn't take it from the solver, and a
/// query on the joint finds it (#2117).
#[test]
fn constraining_an_ik_start_joint_leaves_it_to_ik() {
    let mut s = Session::new();
    for (name, x) in [("j1", 0.0), ("j2", 2.0), ("j3", 4.0)] {
        s.run("joint", json!({"position": [x, 0.0, if name == "j2" { 0.5 } else { 0.0 }], "name": name})).unwrap();
    }
    s.run("ikHandle", json!({"startJoint": "j1", "endEffector": "j3", "solver": "ikRPsolver", "name": "h"})).unwrap();
    s.run("spaceLocator", json!({"name": "body"})).unwrap();
    s.run("orientConstraint", json!({"args": ["body", "j1"], "name": "oc"})).unwrap();
    s.run("setAttr", json!({"args": ["h.t", 2.0, 2.0, 0.0], "type": "double3"})).unwrap();
    assert_near(world_at(&mut s, "j3"), &[2.0, 2.0, 0.0], "the end reaches the handle");
    assert_eq!(s.run("orientConstraint", json!({"args": ["j1"], "query": true, "queried": ["targetList"]})).unwrap(), json!(["body"]));
    s.run("setAttr", json!({"args": ["body.ry", 30.0]})).unwrap();
    s.run("setAttr", json!({"args": ["h.ikBlend", 0.0]})).unwrap();
    assert_near(get(&mut s, "j1.r"), &[0.0, 30.0, 0.0], "IK off: the constraint's rotation");
}

/// Two parent constraints on one control: position from one target, rotation from another (#2117).
#[test]
fn position_and_rotation_can_come_from_two_parent_constraints() {
    let only = |text: String, keep: [&str; 3]| -> String {
        text.lines().filter(|l| !l.contains("\" \"ctrl.") || keep.iter().any(|k| l.contains(&format!("\"ctrl.{k}\"")))).map(|l| format!("{l}\n")).collect()
    };
    let body = format!(
        "createNode transform -n \"a\";\n\tsetAttr \".t\" -type \"double3\" 1 2 3 ;\ncreateNode transform -n \"b\";\n\tsetAttr \".r\" -type \"double3\" 0 0 40 ;\ncreateNode transform -n \"ctrl\";\n{}{}",
        only(constraint("posConstraint", "ctrl", "a", "aW0", true), ["tx", "ty", "tz"]),
        only(constraint("oriConstraint", "ctrl", "b", "bW0", true), ["rx", "ry", "rz"])
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    for s in [&mut s, &mut after_saving(&body)] {
        assert_near(get(s, "ctrl.t"), &[1.0, 2.0, 3.0], "position");
        s.run("setAttr", json!({"args": ["b.rz", 70.0]})).unwrap();
        assert_near(get(s, "ctrl.r"), &[0.0, 0.0, 70.0], "rotation");
        assert_near(get(s, "ctrl.t"), &[1.0, 2.0, 3.0], "position still");
    }
    // By the commands: a call for the channels a constraint drives adds to it, one for others makes a second.
    let mut s = Session::new();
    for n in ["a", "b", "ctrl"] {
        s.run("spaceLocator", json!({"name": n})).unwrap();
    }
    let xyz = json!(["x", "y", "z"]);
    let one = s.run("parentConstraint", json!({"args": ["a", "ctrl"], "skipRotate": xyz})).unwrap();
    let two = s.run("parentConstraint", json!({"args": ["b", "ctrl"], "skipTranslate": xyz})).unwrap();
    assert_ne!(one, two);
    assert_eq!(s.run("parentConstraint", json!({"args": ["a", "ctrl"], "skipTranslate": xyz})).unwrap(), two);
}

/// An arm with both: IK on the joints, and a control for each joint that turns it, the lower one carried by the upper
/// joint. The lower joint's own rotate waits on the solved upper one (#2117).
#[test]
fn fk_controls_under_an_ik_chain_apply_when_ik_is_off() {
    let orient = |joint: &str, ctrl: &str| {
        format!(
            "createNode orientConstraint -n \"{joint}_oc\" -p \"{joint}\";\n\taddAttr -dcb 0 -ci true -k true -sn \"w0\" -ln \"{ctrl}W0\" -dv 1 -min 0 -at \"double\";\n\
             connectAttr \"{ctrl}.r\" \"{joint}_oc.tg[0].tr\";\nconnectAttr \"{ctrl}.pm\" \"{joint}_oc.tg[0].tpm\";\nconnectAttr \"{joint}_oc.w0\" \"{joint}_oc.tg[0].tw\";\n\
             connectAttr \"{joint}_oc.crx\" \"{joint}.rx\";\nconnectAttr \"{joint}_oc.cry\" \"{joint}.ry\";\nconnectAttr \"{joint}_oc.crz\" \"{joint}.rz\";\n"
        )
    };
    let body = format!(
        "createNode joint -n \"j1\";\ncreateNode joint -n \"j2\" -p \"j1\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\n\tsetAttr \".pa\" -type \"double3\" 0 0 -90 ;\n\
         createNode joint -n \"j3\" -p \"j2\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\ncreateNode ikEffector -n \"e\" -p \"j2\";\n\
         createNode transform -n \"c1\";\n\tsetAttr \".r\" -type \"double3\" 0 0 90 ;\ncreateNode transform -n \"c2\" -p \"j1\";\n\tsetAttr \".t\" -type \"double3\" 2 0 0 ;\n\tsetAttr \".r\" -type \"double3\" 0 0 -90 ;\n\
         createNode ikHandle -n \"h\";\n\tsetAttr \".t\" -type \"double3\" 0 -3 0 ;\n\tsetAttr \".pv\" -type \"double3\" 1 0 0 ;\ncreateNode ikRPsolver -n \"ikRPsolver\";\n\
         {}{}connectAttr \"j1.msg\" \"h.hsj\";\nconnectAttr \"e.hp\" \"h.hee\";\nconnectAttr \"ikRPsolver.msg\" \"h.hsv\";\nconnectAttr \"j3.tx\" \"e.tx\";\n",
        orient("j1", "c1"),
        orient("j2", "c2")
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    for s in [&mut s, &mut after_saving(&body)] {
        assert_near(world_at(s, "j3"), &[0.0, -3.0, 0.0], "IK on: at the handle");
        s.run("setAttr", json!({"args": ["h.snapEnable", false]})).unwrap();
        s.run("setAttr", json!({"args": ["h.ikBlend", 0.0]})).unwrap();
        assert_near(world_at(s, "j2"), &[0.0, 2.0, 0.0], "IK off: the upper control");
        assert_near(world_at(s, "j3"), &[2.0, 2.0, 0.0], "and the lower one, on top of it");
        s.run("setAttr", json!({"args": ["c2.rz", 0.0]})).unwrap();
        assert_near(world_at(s, "j3"), &[0.0, 4.0, 0.0], "the lower control turns the lower joint");
        s.run("setAttr", json!({"args": ["h.ikBlend", 1.0]})).unwrap();
        assert_near(world_at(s, "j3"), &[0.0, -3.0, 0.0], "IK on again");
        // The handle goes, and its parts with it.
        s.run("delete", json!({"args": ["h"]})).unwrap();
        assert!(!s.graph.nodes().iter().any(|&n| s.graph.node(n).is_some_and(|x| x.ty().name.starts_with("ikJointBlend"))));
    }
}

// #2117: a rig takes the up direction from a joint's Y axis through a vectorProduct, and a limb's twist is read from the result.
#[test]
fn a_connected_world_up_vector_is_kept() {
    let body = "createNode transform -n \"tgt\";\n\tsetAttr \".t\" -type \"double3\" 5 0 0 ;\ncreateNode transform -n \"ref\";\n\tsetAttr \".r\" -type \"double3\" 90 0 0 ;\ncreateNode transform -n \"obj\";\ncreateNode aimConstraint -n \"obj_aimConstraint1\" -p \"obj\";\n\taddAttr -dcb 0 -ci true -sn \"w0\" -ln \"tgtW0\" -dv 1 -at \"double\";\ncreateNode vectorProduct -n \"axis\";\n\tsetAttr \".op\" 3;\n\tsetAttr \".i1\" -type \"float3\" 0 1 0 ;\nconnectAttr \"ref.wm\" \"axis.m\";\nconnectAttr \"axis.o\" \"obj_aimConstraint1.wu\";\nconnectAttr \"tgt.t\" \"obj_aimConstraint1.tg[0].tt\";\nconnectAttr \"obj_aimConstraint1.w0\" \"obj_aimConstraint1.tg[0].tw\";\nconnectAttr \"obj_aimConstraint1.crx\" \"obj.rx\";\nconnectAttr \"obj_aimConstraint1.cry\" \"obj.ry\";\nconnectAttr \"obj_aimConstraint1.crz\" \"obj.rz\";\n";
    let (mut s, w) = load(body);
    assert!(w.is_empty(), "{w:?}");
    assert_near(get(&mut s, "obj.rotate"), &[90.0, 0.0, 0.0], "up is the other object's Y");
    s.run("setAttr", json!({"args": ["ref.rx", 30.0]})).unwrap();
    assert_near(get(&mut s, "obj.rotate"), &[30.0, 0.0, 0.0], "and follows it");
    let (text, _) = aztek_scene::ma_file::write_text(&mut s, "aim.ma", None);
    assert!(text.contains("obj_aimConstraint1.wu\""), "written back: {text}");
}

// #2117: a follicle at the start of a surface leaves its parameter out of the file, since 0 is the default.
#[test]
fn a_follicle_with_no_stored_parameter_sits_at_the_start() {
    let body = format!(
        "{PLANE}createNode transform -n \"fol\";\n\tsetAttr \".it\" no;\ncreateNode follicle -n \"folShape\" -p \"fol\";\n\tsetAttr \".pv\" 0.5;\nconnectAttr \"sheetShape.l\" \"folShape.is\";\nconnectAttr \"sheetShape.wm\" \"folShape.iwm\";\nconnectAttr \"folShape.ot\" \"fol.t\";\nconnectAttr \"folShape.or\" \"fol.r\";\n"
    );
    let (mut s, _) = load(&body);
    assert_near(get(&mut s, "fol.translate"), &[-1.0, 0.0, 0.0], "U 0, V half");
}

/// A square mesh of side 2 at height y, under the transform its name gives.
fn quad(name: &str, y: f64, more: &str) -> String {
    format!(
        "createNode mesh -n \"{name}\" -p \"{}\";\n{more}\tsetAttr -s 4 \".vt[0:3]\"  -1 {y} -1 1 {y} -1 1 {y} 1 -1 {y} 1;\n\tsetAttr -s 4 \".ed[0:3]\"  0 1 0 1 2 0 2 3 0 3 0 0;\n\tsetAttr \".fc[0]\" -type \"polyFaces\"\n\t\tf 4 0 1 2 3;\n",
        name.trim_end_matches("Orig").trim_end_matches("Shape")
    )
}

// #2117: clothes wrapped to a body stayed behind when the body moved. A file holds no binding, only the driver's shape when it was wrapped.
#[test]
fn a_wrap_binds_to_the_drivers_base_shape() {
    let body = format!(
        "createNode transform -n \"body\";\n\tsetAttr \".t\" -type \"double3\" 0 2 0 ;\n{}createNode transform -n \"bodyBase\";\n{}createNode transform -n \"cloth\";\n{}{}\
         createNode wrap -n \"wrap1\";\n\tsetAttr \".md\" 1;\n\tsetAttr \".awt\" 1;\n\
         connectAttr \"clothShapeOrig.w\" \"wrap1.ip[0].ig\";\nconnectAttr \"clothShape.wm\" \"wrap1.gm\";\nconnectAttr \"wrap1.og[0]\" \"clothShape.i\";\n\
         connectAttr \"bodyShape.w\" \"wrap1.dp[0]\";\nconnectAttr \"bodyBaseShape.w\" \"wrap1.bp[0]\";\n",
        quad("bodyShape", 0.0, ""),
        quad("bodyBaseShape", 0.0, ""),
        quad("clothShape", 0.5, ""),
        quad("clothShapeOrig", 0.5, "\tsetAttr \".io\" yes;\n"),
    );
    let (mut s, w) = load(&body);
    assert!(w.is_empty(), "{w:?}");
    let at = |s: &mut Session| {
        let v = s.run("xform", json!({"args": ["cloth.vtx[0]"], "query": true, "worldSpace": true, "translation": true})).unwrap();
        v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>()
    };
    assert_near(at(&mut s), &[-1.0, 2.5, -1.0], "the driver moved after it was wrapped");
    s.run("setAttr", json!({"args": ["body.ty", 5.0]})).unwrap();
    assert_near(at(&mut s), &[-1.0, 5.5, -1.0], "follows the driver");
}

// A wrap with two drivers and a base for only one of them: the other is bound where it is.
#[test]
fn a_wrap_driver_with_no_base_is_still_bound() {
    for base in [false, true] {
        let body = format!(
            "createNode transform -n \"body\";\n\tsetAttr \".t\" -type \"double3\" 0 2 0 ;\n{}createNode transform -n \"bodyBase\";\n{}createNode transform -n \"near\";\n{}createNode transform -n \"cloth\";\n{}{}\
             createNode wrap -n \"wrap1\";\n\tsetAttr \".md\" 1;\n\tsetAttr \".awt\" 1;\n\
             connectAttr \"clothShapeOrig.w\" \"wrap1.ip[0].ig\";\nconnectAttr \"clothShape.wm\" \"wrap1.gm\";\nconnectAttr \"wrap1.og[0]\" \"clothShape.i\";\n\
             connectAttr \"bodyShape.w\" \"wrap1.dp[0]\";\nconnectAttr \"nearShape.w\" \"wrap1.dp[1]\";\n{}",
            quad("bodyShape", 20.0, ""),
            quad("bodyBaseShape", 20.0, ""),
            quad("nearShape", 0.0, ""),
            quad("clothShape", 0.5, ""),
            quad("clothShapeOrig", 0.5, "\tsetAttr \".io\" yes;\n"),
            if base { "connectAttr \"bodyBaseShape.w\" \"wrap1.bp[0]\";\n" } else { "" },
        );
        let (mut s, w) = load(&body);
        assert!(w.is_empty(), "{w:?}");
        s.run("setAttr", json!({"args": ["near.ty", 5.0]})).unwrap();
        let v = s.run("xform", json!({"args": ["cloth.vtx[0]"], "query": true, "worldSpace": true, "translation": true})).unwrap();
        let at = v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        assert_near(at, &[-1.0, 5.5, -1.0], if base { "one base" } else { "no base" });
    }
}
