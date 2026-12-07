//! Create ATOM Template: the shared choices kept in option variables, the view and channel switches and the command
//! the option box assembles.

use aztek_host::Core;
use serde_json::Value;

static GLOBAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn text(c: &mut Core, src: &str) -> String {
    ok(c, src).as_str().unwrap_or_else(|| panic!("{src} is not a string")).to_string()
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

fn core() -> Core {
    let mut c = Core::new();
    ok(&mut c, "source createATOMTemplate;");
    c
}

#[test]
fn every_procedure_is_there() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    for line in include_str!("../../../parity/mel_procs.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(3) == Some(&"createATOMTemplate.mel") {
            assert_eq!(int(&mut c, &format!("exists {};", fields[0])), 1, "{}", fields[0]);
        }
    }
}

#[test]
fn shared_options_and_defaults() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "atomTemplateSetup(\"\", 1);");
    assert_eq!(int(&mut c, "atomTemplateGetHierarchy();"), 1);
    assert_eq!(int(&mut c, "atomTemplateGetCreateView();"), 1);
    assert_eq!(int(&mut c, "atomTemplateGetChannels();"), 1);
    assert_eq!(text(&mut c, "atomTemplateGetViewName();"), "");

    ok(&mut c, "optionVar -intValue atomTemplateHierarchy 2; optionVar -intValue atomTemplateChannels 2;");
    assert_eq!(int(&mut c, "atomTemplateGetHierarchy();"), 2);
    assert_eq!(int(&mut c, "atomTemplateGetChannels();"), 2);
    assert_eq!(text(&mut c, "atomTemplateGetChannelAttributes();"), "");

    ok(&mut c, "atomTemplateSetup(\"\", 1);");
    assert_eq!(int(&mut c, "atomTemplateGetHierarchy();"), 1);
    assert_eq!(int(&mut c, "atomTemplateGetChannels();"), 1);
}

#[test]
fn directory_and_file() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "optionVar -stringValue atomTemplateDirName \"CurrentProject\";");
    let project = text(&mut c, "atomTemplateGetCurrentDir();");
    assert!(project.ends_with("data"), "{project}");
    assert_eq!(int(&mut c, "atomTemplateSetFile(\"/tmp/hero.template\", \"\");"), 1);
    assert_eq!(text(&mut c, "optionVar -query atomTemplateFileName;"), "hero.template");
    ok(&mut c, "optionVar -stringValue atomTemplateDirName \"/tmp\";");
    assert_eq!(text(&mut c, "atomTemplateGetCurrentDir();"), "/tmp");
    ok(&mut c, "atomTemplateBrowseForFile();");
}

#[test]
fn assembled_command() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = core();
    ok(&mut c, "optionVar -stringValue atomTemplateDirName \"/tmp\"; optionVar -stringValue atomTemplateFileName \"hero.template\";");
    ok(&mut c, "optionVar -intValue atomTemplateCreateView 0; optionVar -intValue atomTemplateHierarchy 2; optionVar -intValue atomTemplateChannels 1;");
    let command = text(&mut c, "createATOMTemplate(2);");
    assert!(command.contains("-useHierarchy"), "{command}");
    assert!(command.contains("-allKeyable"), "{command}");
    assert!(command.contains("containerTemplate -save -fileName \"/tmp/hero.template\" hero;"), "{command}");
    assert!(!command.contains("-addView"), "{command}");

    ok(&mut c, "optionVar -intValue atomTemplateCreateView 1; optionVar -stringValue atomTemplateViewName \"Front\";");
    let command = text(&mut c, "createATOMTemplate(2);");
    assert!(command.contains("-addView Front"), "{command}");

    // Applying without the container template command keeps the text for the caller.
    ok(&mut c, "createATOMTemplate(0);");
    assert_eq!(text(&mut c, "optionVar -query atomTemplatePendingCommand;"), command);
    ok(&mut c, "atomTemplateCallback(\"\", 0); atomTemplateCallback(\"\", 1);");
}

#[test]
fn option_box_builds() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = Core::new();
    ok(&mut c, "source getOptionBox; source createATOMTemplate; atomTemplateSetup(\"\", 1);");
    ok(&mut c, "createATOMTemplate(1);");
    assert_eq!(ok(&mut c, "window -exists OptionBoxWindow;"), true);
    assert_eq!(text(&mut c, "window -query -title OptionBoxWindow;"), "ATOM Template Options");
    assert_eq!(ok(&mut c, "checkBoxGrp -exists atomTemplateCreateView;"), true);
    assert_eq!(ok(&mut c, "textFieldGrp -exists viewWidget;"), true);
    assert_eq!(ok(&mut c, "radioButtonGrp -exists hierarchyGrp;"), true);
    assert_eq!(ok(&mut c, "radioButtonGrp -exists channelBoxGrp;"), true);
    assert_eq!(int(&mut c, "radioButtonGrp -query -select hierarchyGrp;"), 1);
    assert_eq!(int(&mut c, "radioButtonGrp -query -select channelBoxGrp;"), 1);

    ok(&mut c, "optionVar -intValue atomTemplateHierarchy 2; optionVar -intValue atomTemplateChannels 2; \
        optionVar -intValue atomTemplateCreateView 0; optionVar -stringValue atomTemplateViewName \"Side\";");
    ok(&mut c, "atomTemplateUpdateSharedOptions();");
    assert_eq!(int(&mut c, "radioButtonGrp -query -select hierarchyGrp;"), 2);
    assert_eq!(int(&mut c, "radioButtonGrp -query -select channelBoxGrp;"), 2);
    assert_eq!(ok(&mut c, "checkBoxGrp -query -value1 atomTemplateCreateView;"), false);
    assert_eq!(text(&mut c, "textFieldGrp -query -text viewWidget;"), "Side");
    assert_eq!(ok(&mut c, "textFieldGrp -query -enable viewWidget;"), false);
    ok(&mut c, "atomTemplateWidgetsEnable();");

    ok(&mut c, "atomTemplateSharedOptionsCallback();");
    assert_eq!(int(&mut c, "optionVar -query atomTemplateHierarchy;"), 2);
    assert_eq!(text(&mut c, "optionVar -query atomTemplateViewName;"), "Side");
    ok(&mut c, "hideOptionBox();");
}

#[test]
fn batch_check() {
    let _guard = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/batch/create_atom_template.mel");
    let args: Vec<String> = ["aztek", "--batch", "--script", path].iter().map(|s| s.to_string()).collect();
    assert_eq!(aztek_host::batch_run(&args), 0);
}
