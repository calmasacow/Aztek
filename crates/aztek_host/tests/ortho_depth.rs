use aztek_host::camera::{CamKind, Camera};
use glam::Vec3;

#[test]
fn rear_components_stay_behind_the_front_of_a_unit_sphere() {
    for kind in [CamKind::Front, CamKind::Side, CamKind::Top] {
        let cam = Camera::new(kind);
        let proj = cam.proj(1.0).as_mat4();
        let depth = |offset| proj.project_point3(Vec3::new(0.0, 0.0, -(cam.distance as f32) + offset)).z;
        let front = depth(1.0);
        for bias in [2e-4, 1.5e-3, 2e-3, 2.5e-3] {
            // The vertex shaders multiply reversed clip depth by this factor.
            let factor = 1.0 + cam.component_bias(bias);
            assert!(depth(-1.0) * factor < front, "{kind:?} bias {bias}");
            assert!(front * factor > front);
            assert_eq!(Camera::new(CamKind::Persp).component_bias(bias), bias);
        }
    }
}
