use aztek_host::camera::CamKind;
use aztek_host::viewport::{gather, Tool, Viewport};
use aztek_host::Core;
use glam::DVec2;

#[test]
fn falloff_stays_on_selected_vertices_even_without_handles() {
    let mut c = Core::new();
    c.mel_checked("polyCube -n box; select box.vtx[0:3];").unwrap();
    let items = gather(&mut c.s.graph);
    let mut vp = Viewport::new(CamKind::Persp);
    vp.rect = [0.0, 0.0, 1000.0, 800.0];
    vp.tool = Tool::Move;
    let pivot = vp.manip_pivot(&mut c.s, &items).unwrap();
    for tool in [Tool::Move, Tool::Select] {
        vp.tool = tool;
        for px in [DVec2::new(100.0, 200.0), DVec2::new(800.0, 600.0)] {
            assert_eq!(vp.soft_circle(&mut c.s, &items, px).0, pivot);
        }
    }
}
