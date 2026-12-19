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

#[test]
fn overlay_pull_tracks_visible_width_at_the_camera_target() {
    let mut cam = Camera::new(CamKind::Front);
    for (width, distance, zoom) in [(40.0, 250.0, 2.0), (12.0, 5000.0, 0.5)] {
        cam.ortho_width = width;
        cam.distance = distance;
        cam.pan_zoom = Some([0.25, -0.1, zoom, 1.417]);
        let proj = cam.proj(1.5);
        let target = proj.project_point3(glam::DVec3::new(0.0, 0.0, -distance));
        assert_eq!(cam.component_bias(0.0), 0.0);
        for bias in [1e-3, 2e-3, 0.03, 0.05] {
            let pull = target.z * f64::from(cam.component_bias(bias)) / proj.z_axis.z;
            assert!((pull - f64::from(bias) * width / zoom).abs() < 1e-6);
        }
    }
}
