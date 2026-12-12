//! Issue 1841: the Bind Skin option box and its partition list.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn the_bind_skin_option_box_round_trips_its_settings() {
    let mut c = Core::new();
    ok(&mut c, "source getOptionBox; source performBindSkin;");
    ok(&mut c, "bindSkinOptions();");
    assert_eq!(ok(&mut c, "optionMenuGrp -exists bindSkinBindTo;"), json!(true));
    assert_eq!(ok(&mut c, "intSliderGrp -exists bindSkinMaxInfluences;"), json!(true));
    ok(&mut c, "bindSkinSetup(\"bindSkinOptionsLayout\", 1);");
    assert_eq!(int(&mut c, "optionMenuGrp -q -select bindSkinBindMethod;"), 1);
    assert_eq!(int(&mut c, "intSliderGrp -q -value bindSkinMaxInfluences;"), 5);
    ok(&mut c, "optionMenuGrp -e -select 3 bindSkinSkinMethod; checkBoxGrp -e -value1 false bindSkinMultipleBindPose; intSliderGrp -e -value 7 bindSkinMaxInfluences; bindSkinCallback(\"bindSkinOptionsLayout\", 0);");
    assert_eq!(int(&mut c, "optionVar -q bindSkinSkinMethod;"), 3);
    assert_eq!(int(&mut c, "optionVar -q bindSkinMultipleBindPose;"), 0);
    assert_eq!(int(&mut c, "optionVar -q bindSkinMaxInfluences;"), 7);
}

#[test]
fn the_partition_list_fills_and_records_the_picked_partition() {
    let mut c = Core::new();
    ok(&mut c, "source performBindSkin; createNode partition -n partOne; createNode partition -n partTwo; window partWin; columnLayout partCol; text partitionLabelText; textScrollList partitionScrollList;");
    ok(&mut c, "fillPartitionList();");
    assert!(int(&mut c, "textScrollList -q -numberOfItems partitionScrollList;") >= 2);
    ok(&mut c, "textScrollList -e -selectItem partOne partitionScrollList; updatePartitionCallback();");
    assert_eq!(ok(&mut c, "optionVar -q bindSkinPartition;"), json!("partOne"));
}
