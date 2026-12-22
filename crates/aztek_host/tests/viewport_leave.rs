use aztek_host::camera::CamKind;
use aztek_host::viewport::{Drag, Handle, Viewport};
use glam::{DVec2, DVec3};

#[test]
fn leaving_clears_hover_and_keeps_the_last_drag_preview() {
    let mut vp = Viewport::new(CamKind::Persp);
    vp.hover = Some(Handle::Axis(1));
    let start = DVec2::new(40.0, 60.0);
    vp.drag = Some(Drag {
        handle: Handle::Axis(1),
        start,
        pivot: DVec3::ZERO,
        applied: true,
        components: false,
        choose_axis: false,
        targets: vec!["joint1".into()],
        snap_points: vec![],
        snap_curves: vec![],
        start_rotate: Some(DVec3::ZERO),
        start_scale: None,
    });
    assert!(vp.clear_hover());
    assert!(vp.hover.is_none());
    assert!(!vp.clear_hover());
    let drag = vp.drag.unwrap();
    assert!(drag.applied);
    assert_eq!(drag.start, start);
    assert_eq!(drag.handle, Handle::Axis(1));
}
