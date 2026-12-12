//! The Preferences window's lifecycle: save, cancel, revert, the category list and the disabled-tab
//! bookkeeping. The window itself is the native PreferencesWindow command; these tests drive the
//! procedures scripts call and the script-window fallback.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn int(c: &mut Core, src: &str) -> i64 {
    ok(c, src).as_i64().unwrap_or_else(|| panic!("{src} is not an int"))
}

#[test]
fn all_the_lifecycle_procedures_exist() {
    let mut c = Core::new();
    for p in [
        "revertToSavedPrefs",
        "revertToFactoryPrefs",
        "canSavePrefsChanges",
        "savePrefsChanges",
        "cancelPrefsChanges",
        "disableTab",
        "enableTab",
        "switchPrefTabs",
        "preferencesWnd",
    ] {
        assert_eq!(ok(&mut c, &format!("exists {p};")), json!(1), "{p}");
    }
    assert_eq!(ok(&mut c, "canSavePrefsChanges();"), json!(1));
}

#[test]
fn tabs_can_be_disabled_and_enabled() {
    let mut c = Core::new();
    ok(&mut c, "source preferencesWnd;");
    ok(&mut c, "global int $gDisabledTabs[]; disableTab(2); disableTab(0);");
    assert_eq!(int(&mut c, "global int $gDisabledTabs[]; size($gDisabledTabs);"), 2);
    assert_eq!(ok(&mut c, "global int $gDisabledTabs[]; $gDisabledTabs;"), json!([0, 2]));
    ok(&mut c, "enableTab(2);");
    assert_eq!(ok(&mut c, "global int $gDisabledTabs[]; $gDisabledTabs;"), json!([0]));
    ok(&mut c, "enableTab(0);");
    assert_eq!(int(&mut c, "global int $gDisabledTabs[]; size($gDisabledTabs);"), 0);
}

#[test]
fn a_category_builds_its_page() {
    let mut c = Core::new();
    ok(&mut c, "source preferencesWnd;");
    ok(&mut c, "global string $gPreferenceWindow; $gPreferenceWindow = `window -title \"Preferences\" prefsTestWin`;");
    ok(&mut c, "setParent $gPreferenceWindow; textScrollList -numberOfRows 4 prefIndex;");
    ok(&mut c, "textScrollList -edit -append \"Animation\" -uniqueTag \"Animation\" prefIndex;");
    ok(&mut c, "textScrollList -edit -append \"Interface\" -uniqueTag \"Interface\" prefIndex;");
    ok(&mut c, "textScrollList -edit -selectIndexedItem 1 prefIndex;");
    ok(&mut c, "switchPrefTabs(0);");
    assert_eq!(ok(&mut c, "control -exists aztekPrefKeysPage;"), json!(true));
    // A tag selects the same page, and an unknown tag falls back to Interface.
    ok(&mut c, "switchPrefTabsString(\"Interface\");");
    assert_eq!(ok(&mut c, "control -exists aztekPrefAppearPage;"), json!(true));
    ok(&mut c, "switchPrefTabsString(\"NoSuchCategory\");");
    assert_eq!(ok(&mut c, "control -exists aztekPrefAppearPage;"), json!(true));
    ok(&mut c, "deleteUI -window prefsTestWin;");
}

#[test]
fn saving_and_cancelling_close_the_script_window() {
    let mut c = Core::new();
    ok(&mut c, "source preferencesWnd;");
    ok(&mut c, "global string $gPreferenceWindow; $gPreferenceWindow = `window -title \"Preferences\" prefsSaveWin`;");
    ok(&mut c, "savePrefsChanges();");
    assert_eq!(ok(&mut c, "window -exists prefsSaveWin;"), json!(false));

    ok(&mut c, "global string $gPreferenceWindow; $gPreferenceWindow = `window -title \"Preferences\" prefsCancelWin`;");
    ok(&mut c, "cancelPrefsChanges();");
    assert_eq!(ok(&mut c, "window -exists prefsCancelWin;"), json!(false));

    ok(&mut c, "global string $gPreferenceWindow; $gPreferenceWindow = `window -title \"Preferences\" prefsRevertWin`;");
    let before = int(&mut c, "optionVar -query prefsUpdatedAll;");
    ok(&mut c, "revertToSavedPrefs(); revertToFactoryPrefs();");
    assert!(int(&mut c, "optionVar -query prefsUpdatedAll;") > before);
    ok(&mut c, "deleteUI -window prefsRevertWin;");
}

#[test]
fn the_window_remembers_the_requested_category() {
    let mut c = Core::new();
    ok(&mut c, "preferencesWnd(\"animation\");");
    assert_eq!(ok(&mut c, "optionVar -query preferencesRequestedCategory;"), json!("animation"));
    assert_eq!(ok(&mut c, "exists PreferencesWindow;"), json!(1));
}

#[test]
fn saving_presses_the_native_preferences_save() {
    let mut c = Core::new();
    ok(&mut c, "global int $gPrefsSavePressed = 0;");
    ok(&mut c, "global proc SavePreferencesWindow() { global int $gPrefsSavePressed; $gPrefsSavePressed = 1; }");
    ok(&mut c, "global string $gPreferenceWindow; $gPreferenceWindow = `window -title \"Preferences\" prefsSaveHookWin`;");
    ok(&mut c, "savePrefsChanges();");
    assert_eq!(ok(&mut c, "global int $gPrefsSavePressed; $gPrefsSavePressed;"), json!(1));
    assert_eq!(ok(&mut c, "window -exists prefsSaveHookWin;"), json!(false));
}
