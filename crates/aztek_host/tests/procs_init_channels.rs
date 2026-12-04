use aztek_host::Core;
use serde_json::Value;
fn ok(c:&mut Core,s:&str)->Value{c.mel_checked(s).unwrap_or_else(|e|panic!("{s}: {e}"))}
#[test]
fn creates_sets_width_and_visibility() {
    let mut c=Core::new();
    ok(&mut c,"source initChannels;");
    ok(&mut c,"window channelsWin; formLayout channelsParent; createChannels \"channelsParent\";");
    assert_eq!(ok(&mut c,"formLayout -exists ChannelBoxForm;"), Value::Bool(true));
    assert_eq!(ok(&mut c,"formLayout -exists ChannelButtonForm;"), Value::Bool(true));
    ok(&mut c,"setChannelsWidth 300;");
    assert_eq!(ok(&mut c,"optionVar -query channelsWidth;"), Value::Number(300.into()));
    ok(&mut c,"setChannelsWidth 50; setChannelsWidth 500;");
    assert_eq!(ok(&mut c,"optionVar -query channelsWidth;"), Value::Number(398.into()));
    ok(&mut c,"setChannelsVisible 0; showChannels 1; raiseChannels;");
    assert_eq!(ok(&mut c,"isChannelsRaised;"), Value::Number(1.into()));
    ok(&mut c,"showChannels 0; setChannelsWidth 0;");
}
