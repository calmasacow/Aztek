//! polySelectBorderShell: the UV shells of the selection, or their borders.

use aztek_host::Core;
use serde_json::Value;

fn ok(c: &mut Core, src: &str) -> Value {
    c.mel_checked(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn count(c: &mut Core) -> usize {
    ok(c, "filterExpand -sm 35 -ex 1;").as_array().map_or(0, Vec::len)
}

#[test]
fn shell_and_border() {
    let mut c = Core::new();
    // A 2 by 2 plane is one shell of 9 UVs, 8 of them on its border.
    ok(&mut c, "polyPlane -sx 2 -sy 2 -n sp;");
    ok(&mut c, "select -r sp.map[0]; polySelectBorderShell 0;");
    assert_eq!(count(&mut c), 9);
    ok(&mut c, "select -r sp.f[0]; polySelectBorderShell 1;");
    assert_eq!(count(&mut c), 8);
    let sel = ok(&mut c, "ls -sl;");
    assert!(sel.as_array().unwrap().iter().all(|v| v.as_str().unwrap().contains(".map[")), "{sel}");
    // A second plane's shell is left out.
    ok(&mut c, "polyPlane -sx 1 -sy 1 -n other; select -r sp.map[4]; polySelectBorderShell 0;");
    assert_eq!(count(&mut c), 9);
}

#[test]
fn conversion_to_uv_shells_and_borders() {
    let mut c = Core::new();
    // A cube's default UVs are one shell of 14 UVs, all on its border.
    ok(&mut c, "polyCube -n cb;");
    let all = ok(&mut c, "polyListComponentConversion -fuv -tuv -uvs cb.map[0];");
    let flat = ok(&mut c, &format!("filterExpand -sm 35 -ex 1 {};", all.as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>().join(" ")));
    assert_eq!(flat.as_array().unwrap().len(), 14, "{flat}");
    // Cut a face's edges: two shells, which together hold every UV once.
    ok(&mut c, "polyMapCut cb.e[4] cb.e[5] cb.e[6] cb.e[7];");
    assert_eq!(ok(&mut c, "polyEvaluate -uvShell cb;").as_i64(), Some(2));
    let total = ok(&mut c, "polyEvaluate -uv cb;").as_i64().unwrap() as usize;
    let list = |c: &mut Core, from: &str| -> Vec<String> {
        let v = ok(c, &format!("filterExpand -sm 35 -ex 1 `polyListComponentConversion -fuv -tuv -uvs {from}`;"));
        v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
    };
    let a = list(&mut c, "cb.map[0]");
    let other = (0..total).map(|i| format!("cb.map[{i}]")).find(|m| !a.contains(m)).expect("a second shell");
    let b = list(&mut c, &other);
    assert_eq!(a.len() + b.len(), total, "{a:?} {b:?}");
    assert!(b.iter().all(|m| !a.contains(m)));
}
