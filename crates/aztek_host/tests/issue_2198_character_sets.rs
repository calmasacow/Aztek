//! Issue 2198: Character Set nodes in the Outliner, their Attribute Editor data and the character command's options.

use aztek_host::{query, Core};
use serde_json::{json, Value};

fn mel(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn find<'a>(list: &'a Value, name: &str) -> Option<&'a Value> {
    list.as_array()?.iter().find_map(|n| if n["name"] == name { Some(n) } else { find(&n["children"], name) })
}

fn attr<'a>(tab: &'a Value, name: &str) -> &'a Value {
    tab["attrs"].as_array().unwrap().iter().find(|a| a["attr"] == name).unwrap_or_else(|| panic!("no {name} in {tab}"))
}

#[test]
fn character_sets_are_listed_in_the_outliner_even_with_dag_objects_only() {
    let mut c = Core::new();
    mel(&mut c, "polyCube -n ball; character -n hero ball.tx ball.ry;");
    let list = query::outliner(&c, "");
    let hero = find(&list, "hero").expect("character listed with DAG Objects Only");
    assert_eq!(hero["type"], "character");
    assert_eq!(hero["icon"], "character");
    assert_eq!(hero["children"].as_array().unwrap().len(), 0);

    let members = query::outliner(&c, "setMembers");
    let hero = find(&members, "hero").unwrap();
    let names: Vec<&str> = hero["children"].as_array().unwrap().iter().map(|n| n["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"ball.translateX"), "{names:?}");
    assert!(names.contains(&"ball.rotateY"), "{names:?}");

    mel(&mut c, "setAttr hero.hiddenInOutliner 1;");
    assert!(find(&query::outliner(&c, ""), "hero").is_none());
    assert!(find(&query::outliner(&c, "showHidden"), "hero").is_some());
}

#[test]
fn the_character_attribute_editor_has_its_sections_and_member_channels() {
    let mut c = Core::new();
    mel(&mut c, "polyCube -n ball; character -n hero ball.tx ball.ry;");
    let ae = query::attribute_editor(&c, "hero");
    let tab = &ae["tabs"][0];
    assert_eq!(tab["type"], "character");
    assert!(tab["uuid"].as_str().is_some_and(|u| u.len() > 10));

    for name in ["caching", "nodeState", "hiddenInOutliner", "overrideEnabled", "matchNode"] {
        attr(tab, name);
    }
    assert_eq!(attr(tab, "nodeState")["enum"][0], "Normal");
    assert_eq!(attr(tab, "matchNode")["type"], "string");

    let members = tab["characterMembers"].as_array().unwrap();
    assert_eq!(members.len(), 2);
    assert_eq!(members[0]["plug"], "ball.translateX");
    assert_eq!(members[0]["label"], "ball.tx");
    assert_eq!(members[0]["sliderMin"], -100.0);
    assert_eq!(members[0]["sliderMax"], 100.0);
    assert_eq!(members[1]["label"], "ball.ry");
    assert_eq!(members[1]["sliderMin"], -360.0);

    mel(&mut c, "setAttr ball.translateX 2.5; setAttr hero.caching 1; setAttr hero.nodeState 2; setAttr hero.hiddenInOutliner 1; setAttr hero.overrideEnabled 1;");
    let ae = query::attribute_editor(&c, "hero");
    let tab = &ae["tabs"][0];
    assert_eq!(tab["characterMembers"][0]["value"], 2.5);
    assert_eq!(attr(tab, "caching")["value"], true);
    assert_eq!(attr(tab, "nodeState")["value"], 2);
    assert_eq!(attr(tab, "hiddenInOutliner")["value"], true);
    assert_eq!(attr(tab, "overrideEnabled")["value"], true);

    mel(&mut c, "connectAttr ball.message hero.matchNode;");
    let ae = query::attribute_editor(&c, "hero");
    assert_eq!(attr(&ae["tabs"][0], "matchNode")["value"], "ball");
}

#[test]
fn character_excludes_dynamic_channels_and_flags() {
    let mut c = Core::new();
    mel(&mut c, "polyCube -n ball; addAttr -ln spin -at double -dv 0 -k 1 ball;");
    let hero = mel(&mut c, "character -n hero -excludeRotate -excludeDynamic ball;");
    assert_eq!(hero, "hero");
    let members = mel(&mut c, "character -q hero;");
    let names: Vec<&str> = members.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert!(names.contains(&"ball.translateX"), "{names:?}");
    assert!(names.contains(&"ball.scaleX"), "{names:?}");
    assert!(!names.iter().any(|n| n.contains("rotate")), "{names:?}");
    assert!(!names.iter().any(|n| n.ends_with(".spin")), "{names:?}");
    assert_eq!(mel(&mut c, "character -q -at hero;").as_array().unwrap().len(), names.len());
}

#[test]
fn a_skin_cluster_has_a_deformer_set_of_its_vertices() {
    let mut c = Core::new();
    mel(&mut c, "polySphere -n body; select -cl; joint -n root; select -cl; skinCluster -n sk root body;");
    assert_eq!(mel(&mut c, "listConnections -type objectSet sk;"), serde_json::json!(["skSet"]));
    let members = mel(&mut c, "sets -q skSet;");
    assert!(members.as_array().is_some_and(|a| a.iter().any(|m| m.as_str().is_some_and(|s| s.contains("vtx[")))), "{members}");
    assert_eq!(mel(&mut c, "listConnections skSet.usedBy;"), serde_json::json!(["sk"]));
}

#[test]
fn the_scripted_create_character_options_include_dynamic() {
    let mut c = Core::new();
    for key in [
        "createCharacterName", "createCharacterHierarchy", "createCharacterAttributes",
        "createCharacterExcludeTranslate", "createCharacterExcludeRotate", "createCharacterExcludeScale",
        "createCharacterExcludeVisibility", "createCharacterExcludeDynamic", "createCharacterRedirect",
        "createCharacterRedirection", "createSubCharacterName", "createSubCharacterAttributes",
        "createSubCharacterExcludeTranslate", "createSubCharacterExcludeRotate", "createSubCharacterExcludeScale",
        "createSubCharacterExcludeVisibility", "createSubCharacterExcludeDynamic",
    ] {
        mel(&mut c, &format!("optionVar -remove {key};"));
    }
    mel(&mut c, "polyCube -n body; addAttr -ln spin -at double -dv 0 -k 1 body; select -r body; performCreateCharacter 1;");
    assert_eq!(mel(&mut c, "checkBoxGrp -q -ncb createCharacterExclude;"), json!(5));
    assert_eq!(mel(&mut c, "checkBoxGrp -q -label5 createCharacterExclude;"), json!("Dynamic"));
    mel(&mut c, "radioButtonGrp -e -sl 3 createCharacterAttributesGrp; updateCharWidgetsCB;");
    assert_eq!(mel(&mut c, "checkBoxGrp -q -en createCharacterExclude;"), json!(true));
    mel(&mut c, "textFieldGrp -e -tx dynhero createCharacterNameField; checkBoxGrp -e -v1 0 -v2 0 -v3 0 -v4 1 -v5 1 createCharacterExclude; createCharacterCallback createCharacterOptionsLayout 0;");
    assert_eq!(mel(&mut c, "optionVar -q createCharacterExcludeDynamic;"), json!(1));
    mel(&mut c, "select -r body; createCharacterCallback createCharacterOptionsLayout 1;");
    let members = mel(&mut c, "character -q dynhero;");
    let names: Vec<&str> = members.as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert!(names.contains(&"body.translateX"), "{names:?}");
    assert!(names.contains(&"body.rotateX"), "{names:?}");
    assert!(names.contains(&"body.scaleX"), "{names:?}");
    assert!(!names.iter().any(|n| n.ends_with(".visibility")), "{names:?}");
    assert!(!names.iter().any(|n| n.ends_with(".spin")), "{names:?}");
    mel(&mut c, "createCharacterSetup createCharacterOptionsLayout 0;");
    assert_eq!(mel(&mut c, "checkBoxGrp -q -value5 createCharacterExclude;"), json!(true));
    mel(&mut c, "performCreateSubcharacter 1;");
    assert_eq!(mel(&mut c, "checkBoxGrp -q -ncb createSubCharacterExclude;"), json!(5));
    assert_eq!(mel(&mut c, "checkBoxGrp -q -label5 createSubCharacterExclude;"), json!("Dynamic"));
}
