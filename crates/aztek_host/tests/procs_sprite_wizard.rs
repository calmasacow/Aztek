//! The particle sprite wizard: file range, page navigation, callbacks and applying the sprite to a particle shape.

use aztek_host::Core;
use serde_json::json;

fn ok(c: &mut Core, src: &str) -> serde_json::Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn setup(c: &mut Core) -> String {
    ok(c, "source spriteWizard;");
    ok(c, "window swTestWin; columnLayout swTestCol;");
    ok(c, "particle -n swParticle -p 0 0 0;");
    let shape = ok(c, "particle -q -shapeName swParticle;");
    shape.as_str().unwrap().to_string()
}

#[test]
fn the_wizard_window_and_page_callbacks_run() {
    let mut c = Core::new();
    let shape = setup(&mut c);
    ok(&mut c, "select -replace swParticle;");
    assert_eq!(ok(&mut c, "particleIsSelected();"), json!(1));
    ok(&mut c, &format!("spriteWizard(\"{shape}\", \"/tmp/sprites.0001.iff\");"));
    assert_eq!(ok(&mut c, "window -exists spriteWizardWindow;"), json!(true));
    assert_eq!(ok(&mut c, "text -exists spriteWizardPageTitle;"), json!(true));
    ok(&mut c, "wizardExampleWindowSelectFileSelection(); wizardExampleWindowSelectImageSelection();");
    ok(&mut c, "wizardExampleWindowSelectAnimation(); wizardExampleWindowSelectCycle(); wizardExampleWindowSelectSummary();");
    ok(&mut c, "swBackCallback();");
    assert_eq!(ok(&mut c, "optionVar -q spriteWizard_page;"), json!("cycle"));
    ok(&mut c, "swApplyContinueCallback();");
    assert_eq!(ok(&mut c, "optionVar -q spriteWizard_page;"), json!("summary"));
    ok(&mut c, "swApplyContinueCallback();");
    assert_eq!(ok(&mut c, "optionVar -q spriteWizard_applied;"), json!("1"));
    assert_eq!(ok(&mut c, "window -exists spriteWizardWindow;"), json!(false));
    ok(&mut c, "swMoreHelpCallback();");
    assert_eq!(ok(&mut c, "window -exists spriteWizardHelp;"), json!(true));
    ok(&mut c, "swCloseCallback();");
}

#[test]
fn file_information_and_update_controls_work() {
    let mut c = Core::new();
    let shape = setup(&mut c);
    ok(&mut c, &format!("spriteWizard(\"{shape}\", \"/tmp/sprites.0001.iff\");"));
    assert!(ok(&mut c, "getSpriteBaseFile();").as_str().unwrap().ends_with("sprites.iff"));
    let range = ok(&mut c, "getConnectedFrameRange(\"/tmp/sprites.0001.iff\");");
    assert_eq!(range.as_array().unwrap().len(), 2);
    ok(&mut c, "textField -edit -text \"/tmp/sprites.0001.iff\" spriteWizardImageField; updateSelectedFileInfo();");
    ok(&mut c, "intField -edit -value 5 spriteWizardCycleLength; updateCycleLength();");
    assert_eq!(ok(&mut c, "intField -q -value spriteWizardCycleLength;"), json!(1));
    ok(&mut c, "checkBox -edit -value 1 spriteWizardInvertRamp; updateInvertRampCheckbox();");
    assert_eq!(ok(&mut c, "optionVar -q spriteWizard_invertRamp;"), json!(1));
    ok(&mut c, "updateAnimationApplyButton();");
    assert_eq!(ok(&mut c, "button -q -enable spriteWizardApply;"), json!(true));
}

#[test]
fn particle_sprite_state_and_initialisation_work() {
    let mut c = Core::new();
    let shape = setup(&mut c);
    ok(&mut c, &format!("initializeWizardFromParticleShape(\"{shape}\", \"/tmp/init.0001.iff\");"));
    assert_eq!(ok(&mut c, "optionVar -q spriteWizard_selectedFile;"), json!("/tmp/init.0001.iff"));
    assert_eq!(ok(&mut c, &format!("particleSpriteFileTexture(\"{shape}\");")), json!(""));
    ok(&mut c, &format!("spriteWizardVisor(\"/tmp/visor.0001.iff\");"));
    assert_eq!(ok(&mut c, "optionVar -q spriteWizard_image;"), json!("/tmp/visor.0001.iff"));
    ok(&mut c, "resetSpriteSettings();");
    assert_eq!(ok(&mut c, "optionVar -exists spriteWizard_image;"), json!(false));
    ok(&mut c, &format!("initializeWizardFromParticleShape(\"{shape}\", \"/tmp/apply.0001.iff\"); wizardWindow(\"{shape}\", \"/tmp/apply.0001.iff\");"));
    ok(&mut c, "swApplyContinueCallback(); swApplyContinueCallback(); swApplyContinueCallback(); swApplyContinueCallback(); swApplyContinueCallback();");
    assert_eq!(ok(&mut c, "optionVar -q spriteWizard_applied;"), json!("1"));
}

#[test]
fn the_menu_and_reset_are_made() {
    let mut c = Core::new();
    setup(&mut c);
    ok(&mut c, "window swMenuWin; spriteWizardMenu();");
    assert_eq!(ok(&mut c, "menu -exists spriteWizardMenu;"), json!(true));
    assert!(ok(&mut c, "menu -q -numberOfItems spriteWizardMenu;").as_i64().unwrap() >= 1);
    ok(&mut c, "resetSpriteSettings();");
    assert_eq!(ok(&mut c, "optionVar -exists spriteWizard_selectedFile;"), json!(false));
}
