use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn default_and_custom_filter_lists_update() {
 let mut c=Core::new(); ok(&mut c,"source filterUIUpdateDefaultFilters;");
 ok(&mut c,"filterUIClearDefaultFilters(); filterUIAddDefaultObjectFilters({\"mesh\",\"joint\"}); filterUIAddDefaultAttributeFilters({\"string\"}); filterUIAddDefaultObjectFilters({\"mesh\",\"camera\"});");
 assert_eq!(ok(&mut c,"size($gFilterUIDefaultObjectFilterList);"),Value::Number(3.into()));
 assert_eq!(ok(&mut c,"size($gFilterUIDefaultAttributeFilterList);"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"filterUIUpdateDefaultFilters();"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"size($gFilterUIDefaultObjectFilterList);"),Value::Number(0.into()));
 ok(&mut c,"string $views[] = {\"outliner1\"}; $gFilterUIViewList = $views; filterUIClearAllViews(); filterUIClearNonMenuFilters();");
 ok(&mut c,"addCustomOutlinerFilter \"transform\" \"myFilter\" \"My Filter\" \"\"; addCustomOutlinerFilterWithScript \"scriptFilter\" \"Script Filter\" \"Modeling\" \"true\" \"\" \"\";");
 assert_eq!(ok(&mut c,"size($gFilterUIPluginCustomObjectFilterList);"),Value::Number(2.into()));
 ok(&mut c,"deleteCustomOutlinerFilter \"myFilter\"; deleteCustomOutlinerFilter \"scriptFilter\"; deleteCustomOutlinerFilter \"absent\";");
 assert_eq!(ok(&mut c,"size($gFilterUIPluginCustomObjectFilterList);"),Value::Number(0.into()));
 ok(&mut c,"filterUIUpdateCustomFilters();");
}
