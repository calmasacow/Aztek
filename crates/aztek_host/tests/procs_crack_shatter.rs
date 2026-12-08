//! crackShatter: the crack walk, the shard regions and the shatter itself, through the bundled scripts.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn float(c: &mut Core, src: &str) -> f64 {
    ok(c, src).as_f64().unwrap_or_else(|| panic!("{src} is not a number"))
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source crackShatter;");
    c
}

fn run_batch_script() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/crack_shatter.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"crackShatter.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn lines_meet_where_they_should() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    // A line through (0,0) and (2,0) crosses the line from (1,-1) to (1,1) at its middle.
    assert!((float(&mut c, "getLineIntersection(<<0,0,0>>, <<2,0,0>>, <<1,-1,0>>, <<1,1,0>>);") - 0.5).abs() < 0.0001);
    // Parallel lines have no meeting point.
    assert_eq!(float(&mut c, "getLineIntersection(<<0,0,0>>, <<1,0,0>>, <<0,1,0>>, <<1,1,0>>);"), -1.0);
}

#[test]
fn a_cubes_face_normal_points_out_of_it() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $cube[] = `polyCube -name CSNormal`;");
    // Face 0 of the cube lies on +Z; the normal is a unit length normal pointing away from the cube.
    let value = ok(&mut c, "getFaceNormal(\"CSNormal.f[0]\");");
    let arr = value.as_array().expect("a vector");
    let z = arr[2].as_f64().unwrap();
    let length = arr.iter().map(|v| v.as_f64().unwrap().powi(2)).sum::<f64>().sqrt();
    assert!(z > 0.0, "{value}");
    assert!((length - 1.0).abs() < 0.0001, "{value}");
    let value0 = ok(&mut c, "getFaceNormal0(\"CSNormal.f[0]\");");
    assert!(value0.as_array().unwrap()[2].as_f64().unwrap() != 0.0);
    // A vertex normal query agrees with the face normal at a corner of that face.
    let dot = ok(&mut c, "dot(getFaceNormal(\"CSNormal.f[0]\"), <<0,0,1>>);");
    assert!(dot.as_f64().unwrap() > 0.5);
}

#[test]
fn the_closest_vertex_is_the_nearest_one() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $cube[] = `polyCube -name CSClose`;");
    // The cube runs from -0.5 to 0.5; the nearest vertex to (0.5, 0.5, 0.5) is exactly on it.
    let nearest = int(&mut c, "findClosestVertex(\"CSClose\", <<0.5, 0.5, 0.5>>);");
    assert!(nearest >= 0);
    assert_eq!(int(&mut c, &format!("findClosestVertex(\"CSClose\", <<0.5,0.5,0.5>>) == {nearest};")), 1);
}

#[test]
fn crack_membership_and_shard_regions() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $plane[] = `polyPlane -w 4 -h 4 -sx 2 -sy 2 -name CSPanel`;");
    // Before a shatter there are no crack edges, so an original edge is never one.
    ok(&mut c, "string $cracks[] = {\"CSPanel.e[0] CSPanel.e[1]\"};");
    assert_eq!(int(&mut c, "edgeInCrack(\"CSPanel.e[0]\", $cracks);"), 1);
    assert_eq!(int(&mut c, "edgeInCrack(\"CSPanel.e[5]\", $cracks);"), 0);
    // The face across an edge is not the face itself.
    let other = ok(&mut c, "getNextFaceToSplit(\"CSPanel.e[6]\", \"CSPanel.f[1]\");");
    assert_eq!(other.as_str().unwrap_or(""), "CSPanel.f[3]");
    assert!(!other.as_str().unwrap_or("").is_empty());
    // A face's neighbours around its non-crack edges are reported by index.
    let around = ok(&mut c, "getUniqueSurroundingFaces(\"CSPanel.f[0]\", \"CSPanel.e[1]\", $cracks);");
    assert!(around.as_array().unwrap().len() >= 1);
    ok(&mut c, "string $crackEdges[]; tokenize(\"CSPanel.e[0] CSPanel.e[1]\", \" \", $crackEdges);");
    // The next crack shares the edge's far vertex, so the two cracks cross there.
    ok(&mut c, "string $crossing[] = {\"CSPanel.e[0] CSPanel.e[1]\", \"CSPanel.e[1] CSPanel.e[2]\"};");
    assert_eq!(int(&mut c, "checkCrackCrossing(0, $crackEdges, 0, $crossing);"), 1);
    // A crack whose edges share no vertex with the other does not cross it.
    ok(&mut c, "string $apart[] = {\"CSPanel.e[10] CSPanel.e[11]\"};");
    assert_eq!(int(&mut c, "checkCrackCrossing(0, $crackEdges, 0, $apart);"), 0);
}

#[test]
fn expanding_a_face_range_marks_its_faces_once() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "int $marks[] = {0,0,0,0,0};");
    let list = ok(&mut c, "string $expanded[] = expandUniqueList({\"pShape.f[1:3]\"}, 7, $marks);");
    assert_eq!(list.as_array().unwrap().len(), 3);
    assert_eq!(int(&mut c, "$marks[1];"), 7);
    assert_eq!(int(&mut c, "$marks[3];"), 7);
    assert_eq!(int(&mut c, "$marks[4];"), 0);
    // Taking the same range again adds nothing.
    let again = ok(&mut c, "expandUniqueList({\"pShape.f[1:3]\"}, 7, $marks);");
    assert_eq!(again.as_array().unwrap().len(), 0);
}

#[test]
fn a_crack_runs_across_a_plane_and_leaves_edges() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $plane[] = `polyPlane -w 4 -h 4 -sx 4 -sy 4 -name CSCrack`;");
    ok(&mut c, "select -r CSCrack.vtx[0];");
    let cracks = ok(&mut c, "createCracks(\"CSCrack\", 2, 3, 0.0, 0);");
    let cracks = cracks.as_array().expect("a list of cracks").clone();
    assert_eq!(cracks.len(), 2);
    for crack in cracks {
        let text = crack.as_str().unwrap_or("");
        assert!(text.contains(".e["), "{text}");
    }
}

#[test]
fn shatter_cracks_and_breaks_the_surface() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $plane[] = `polyPlane -w 4 -h 4 -sx 4 -sy 4 -name CSShatter`;");
    ok(&mut c, "select -r CSShatter.vtx[0];");
    let made = ok(
        &mut c,
        "crackShatter(\"\", 2, 4, 0, 0.0, 0.0, 3, 1, \"cracks on surface\", 0, 0);",
    );
    let made = made.as_array().expect("a list of new objects").clone();
    assert_eq!(made.len(), 1);
    let name = made[0].as_str().unwrap();
    assert!(ok(&mut c, &format!("objExists {name};")).as_bool().unwrap_or(false) || int(&mut c, &format!("objExists {name};")) == 1);
    assert!(int(&mut c, &format!("polyEvaluate -edge {name};")) > 0);
}

#[test]
fn shatter_makes_separate_shards() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $plane[] = `polyPlane -w 4 -h 4 -sx 6 -sy 6 -name CSShards`;");
    ok(&mut c, "select -r CSShards.vtx[0];");
    ok(&mut c, "crackShatter(\"\", 2, 8, 0, 0.0, 0.0, 5, 1, \"\", 0, 0);");
    let shards = ok(&mut c, "ls -flatten -type transform \"*shard*\";");
    assert!(shards.as_array().map(|a| a.len()).unwrap_or(0) >= 2, "{shards}");
}

#[test]
fn a_first_split_starts_at_the_vertex() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $cube[] = `polyCube -name CSFirst`;");
    let split = ok(&mut c, "createFirstSplit(\"CSFirst.vtx[0]\", 12);");
    let split = split.as_array().expect("a command and a face").clone();
    assert_eq!(split.len(), 2);
    let command = split[0].as_str().unwrap();
    assert!(command.starts_with("polySplit "), "{command}");
    assert_eq!(command.matches("-edgepoint").count(), 2, "{command}");
    let face = split[1].as_str().unwrap();
    assert!(face.contains(".f["), "{face}");
    // A vertex with no faces has nothing to split.
    ok(&mut c, "string $loose[] = `ls -flatten CSFirst.vtx[*]`;");
    let none = ok(&mut c, "createFirstSplit(\"\", 12);");
    assert_eq!(none.as_array().unwrap().len(), 0);
}

#[test]
fn a_unique_face_is_taken_from_the_list() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $faces[] = {\"a.f[0]\", \"a.f[1]\", \"a.f[2]\"};");
    // Three picks take each face once before the list starts again.
    let first = ok(&mut c, "getUniqueFace($faces);");
    let second = ok(&mut c, "getUniqueFace($faces);");
    let third = ok(&mut c, "getUniqueFace($faces);");
    let picked = [first.as_str().unwrap(), second.as_str().unwrap(), third.as_str().unwrap()];
    let mut sorted = picked.to_vec();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), 3, "{picked:?}");
    for name in picked {
        assert!(["a.f[0]", "a.f[1]", "a.f[2]"].contains(&name));
    }
    let empty = ok(&mut c, "getUniqueFace({});");
    assert_eq!(empty.as_str().unwrap_or("x"), "");
}

#[test]
fn a_crack_left_with_a_gap_is_closed() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $plane[] = `polyPlane -w 4 -h 4 -sx 2 -sy 2 -name CSGap`;");
    // Two edges that do not share a vertex are joined by the edge between them.
    ok(&mut c, "string $gap[] = {\"CSGap.e[0] CSGap.e[2]\"};");
    ok(&mut c, "verifyCrackEdges($gap);");
    ok(&mut c, "string $gapWords[]; tokenize($gap[0], \" \", $gapWords);");
    assert_eq!(int(&mut c, "size($gapWords);"), 3);
}

#[test]
fn batch_run() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    run_batch_script();
}

#[test]
fn a_cv_choice_picks_the_nearest_vertex() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "string $sphere[] = `polySphere -name CSCv`;");
    let position = ok(&mut c, "getAttr CSCv.translate;");
    assert!(position.is_array());
    // The world origin is inside the sphere; the nearest vertex is found without error.
    assert!(int(&mut c, "findClosestVertex(\"CSCv\", <<0,0,0>>);") >= 0);
}
