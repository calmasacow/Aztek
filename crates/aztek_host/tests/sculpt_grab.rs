use aztek_host::camera::CamKind;
use aztek_host::viewport::{gather, Tool, Viewport};
use aztek_host::Core;
use glam::DVec2;

#[test]
fn grab_keeps_depth_across_the_sphere_and_past_its_silhouette() {
    let mut c = Core::new();
    c.mel_checked("polySphere -r 100 -n ball; select ball;").unwrap();
    let items = gather(&mut c.s.graph);
    for kind in [CamKind::Front, CamKind::Persp] {
        let mut vp = Viewport::new(kind);
        vp.rect = [0.0, 0.0, 1000.0, 800.0];
        vp.cam.distance = 400.0;
        vp.cam.ortho_width = 400.0;
        vp.tool = Tool::Sculpt;
        let (_, start, _) = vp.brush_hit(&c.s, &items, DVec2::new(610.0, 400.0)).unwrap();
        for x in [650.0, 950.0] {
            let px = DVec2::new(x, 400.0);
            let (point, _) = vp.grab_hit(px, start).unwrap();
            assert!((point - start).dot(vp.cam.dir_to_eye()).abs() < 1e-7);
            assert!((vp.screen().project(point).unwrap() - px).length() < 1e-5);
        }
    }
}
