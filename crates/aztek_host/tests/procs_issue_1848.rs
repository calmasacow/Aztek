//! Issue 1848: duplicating a clip from a Trax argument list.

use aztek_host::Core;
use serde_json::{json, Value};

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

#[test]
fn a_clip_is_duplicated_from_the_argument_list() {
    let mut c = Core::new();
    ok(&mut c, "source doDuplicateClipArgList; polyCube -n clipBox; setKeyframe -at tx -t 1 -v 0 clipBox; setKeyframe -at tx -t 10 -v 5 clipBox; character -n clipHero clipBox.tx; clip -n walkClip -s 1 -e 10 clipHero;");
    let made = ok(&mut c, "string $args[] = {\"1\", \"none\", \"0\", \"walkClip\"}; doDuplicateClipArgList(\"v2\", $args);");
    let made = made.as_str().unwrap_or("");
    assert!(!made.is_empty(), "{made}");
    assert_ne!(made, "walkClip");
    assert!(!made.is_empty());
    assert_eq!(ok(&mut c, "doDuplicateClipArgList(\"v2\", {});"), json!(""));
}
