use aztek_host::Core; use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn utilities_return_and_store_values() {
 let mut c=Core::new(); ok(&mut c,"source hikGlobalUtils;");
 ok(&mut c,"hikSetCurrentCharacter \"charA\"; hikSetCurrentSource \"sourceA\"; hikSetCurrentSourceFromCharacter \"charA\";");
 assert_eq!(ok(&mut c,"hikGetCurrentCharacter();"),Value::String("charA".into()));
 assert_eq!(ok(&mut c,"hikGetCurrentSource();"),Value::String("charA".into()));
 assert_eq!(ok(&mut c,"hikIsNoneCharacter \"None\";"),Value::Number(1.into()));
 assert_eq!(ok(&mut c,"hikNoneString();"),Value::String("None".into()));
 ok(&mut c,"hikGetSceneCharacters(); hikGetRawRemoteCharacters 1; hikGetRemoteCharacters; hikGetCharacterInputString \"c\";");
 ok(&mut c,"hikIsCharacterEnabled \"c\"; hikHasCustomRig \"c\"; hikHasControlRig \"c\"; hikHasDefinition \"c\"; hikHasSkeletonGenerator \"c\"; hikIsDefinitionLocked \"c\"; hikIsCharacterLiveActive \"c\";");
 ok(&mut c,"hikExecuteDelayedCommand 1 \"x\"; string $ps = `hikCreatePropertyState()`; string $ch = `hikCreateCharacterNoUpdateOfCurrent()`; string $ch2 = `hikCreateCharacter \"charB\"`;");
 assert!(!ok(&mut c,"hikGetCurrentCharacter();").as_str().unwrap_or("").is_empty());
 ok(&mut c,"hikConnectPropState $ps $ch; hikConnectAttribute $ch \"message\" $ps \"message\"; hikConnectAttributeInv $ps \"message\" $ch \"message\"; hikConnectArrayAttribute $ch \"x\" 0 $ps \"y\" 0;");
 assert_eq!(ok(&mut c,"hikGetNodeNameFromNode \"a|b|c\";"),Value::String("c".into()));
 ok(&mut c,"hikGetRetargeterFromCharacter \"c\"; hikGetSolverFromCharacter \"c\"; hikTurnOffUndo; hikRestoreUndo 0; hikGetDefaultResourcesDir;");
}
