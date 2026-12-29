//! Tests: render mesh.

use std::time::Instant;

use aztek_geo::normals::*;
use aztek_geo::primitives::*;
use aztek_geo::render_mesh::*;
use aztek_geo::triangulate::{triangulate, TriangulateOptions};
use aztek_geo::{colors, names, Mesh};
use glam::{DVec3, Vec3};

#[test]
fn render_mesh_splits() {
    let mut cube = make_cube(&CubeOptions::default());
    let r = build_render_mesh(&cube, &RenderMeshOptions::default());
    assert_eq!(r.vertex_count(), 24);
    assert_eq!(r.triangle_count(), 12);
    assert_eq!(r.line_indices.len(), 24);
    assert_eq!(r.sections.len(), 1);
    assert!(r.indices.iter().all(|&i| i < r.vertex_count()));

    // Soft cube: uv seams still split, normals no longer do.
    set_soft_edges(&mut cube, &[]);
    let r = build_render_mesh(&cube, &RenderMeshOptions::default());
    assert_eq!(r.vertex_count(), 14);

    let sphere = make_sphere(&SphereOptions { radius: 50.0, subdiv_axis: 8, subdiv_height: 4, ..Default::default() });
    let ro = RenderMeshOptions { tangents: true, ..Default::default() };
    let r = build_render_mesh(&sphere, &ro);
    // Rings duplicate one point on the uv seam; each pole splits per triangle.
    assert_eq!(r.vertex_count(), 3 * 9 + 2 * 8);
    assert_eq!(r.tangents.len(), r.vertex_count() as usize);

    let mut two = make_cube(&CubeOptions::default());
    let mat = two.face_attrs_mut().get_or_add::<i32>(names::MATERIAL);
    mat[1] = 2;
    mat[3] = 2;
    let r = build_render_mesh(&two, &RenderMeshOptions::default());
    assert_eq!(r.sections.len(), 2);
    assert_eq!(r.sections[0].material, 0);
    assert_eq!(r.sections[0].index_count, 24);
    assert_eq!(r.sections[1].material, 2);
    assert_eq!(r.sections[1].first_index, 24);
    assert_eq!(two.face_attrs().get::<i32>(names::MATERIAL)[r.triangle_faces[8] as usize], 2);
}

/// Two quads side by side in the XY plane, every edge hard and stored smooth normals (+Z) on every corner.
fn stored_smooth_strip() -> Mesh {
    let pts = [
        DVec3::new(0.0, 0.0, 0.0),
        DVec3::new(1.0, 0.0, 0.0),
        DVec3::new(2.0, 0.0, 0.0),
        DVec3::new(0.0, 2.0, 0.0),
        DVec3::new(1.0, 2.0, 0.0),
        DVec3::new(2.0, 2.0, 0.0),
    ];
    let mut m = Mesh::from_polygons(&pts, &[4, 4], &[0, 1, 4, 3, 1, 2, 5, 4]);
    for h in m.edge_attrs_mut().get_or_add::<bool>(names::HARD) {
        *h = true;
    }
    for n in m.corner_attrs_mut().get_or_add::<[f32; 3]>(names::NORMAL) {
        *n = [0.0, 0.0, 1.0];
    }
    m.mark_normals_current();
    m
}

#[test]
fn stored_normals_follow_moved_points_and_keep_smooth_groups() {
    let m = stored_smooth_strip();
    let opts = RenderMeshOptions::default();
    let bind = build_render_mesh(&m, &opts);
    assert_eq!(bind.positions.len(), 6);
    assert!(bind.normals.iter().all(|n| (n.normalize_or_zero().z - 1.0).abs() < 1e-5), "{:?}", bind.normals);
    assert!(!m.normals_stale());

    // Move one point out of plane. Every edge is hard, but the stored smooth normals say all corners at a point shade
    // together; the recomputed normals have to bend with the quads and stay smooth across them.
    let mut positions = m.positions().to_vec();
    positions[4].z = 1.5;
    let moved = m.with_positions(positions);
    assert!(moved.normals_stale());
    let full = build_render_mesh(&moved, &opts);
    assert_eq!(full.positions.len(), 6);
    assert!(full.normals.iter().any(|n| n.normalize_or_zero().z < 0.99), "{:?}", full.normals);
    for p in 0..6u32 {
        let ns: Vec<Vec3> = (0..full.vertex_point.len()).filter(|&i| full.vertex_point[i] == p).map(|i| full.normals[i]).collect();
        assert!(!ns.is_empty(), "point {p}");
        assert!(ns.iter().all(|n| (*n - ns[0]).length() < 1e-5), "smooth fan at point {p}: {ns:?}");
    }
    for n in &full.normals {
        assert!(n.is_finite() && (n.length() - 1.0).abs() < 1e-5, "{n:?}");
    }
    let moved_fast = moved_vertices(&moved, &bind.vertex_point, &bind.vertex_corner, &bind.corner_vertex, &opts).expect("same split");
    assert_eq!(moved_fast.0.len(), full.positions.len());
    for v in 0..full.positions.len() {
        assert!((moved_fast.0[v] - full.positions[v]).length() < 1e-6, "{v}");
        assert!((moved_fast.1[v] - full.normals[v]).length() < 1e-5, "{v}");
    }

    // Split groups come from different stored normals at a point: the two quads keep separate normals after moving.
    let mut split = stored_smooth_strip();
    for f in 0..2 {
        let n = if f == 0 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        for c in split.face_corners(f) {
            split.corner_attrs_mut().get_mut::<[f32; 3]>(names::NORMAL)[c as usize] = n;
        }
    }
    split.mark_normals_current();
    let mut positions = split.positions().to_vec();
    positions[4].z = 1.5;
    let moved = split.with_positions(positions);
    let full = build_render_mesh(&moved, &opts);
    assert_eq!(full.positions.len(), 8, "shared points keep one vertex per stored-normal group");
    for n in &full.normals {
        assert!(n.is_finite() && (n.length() - 1.0).abs() < 1e-5, "{n:?}");
    }
    // Same positions again keeps the stored layer as it is, for the bind pose.
    let same = m.with_positions(m.positions().to_vec());
    assert!(!same.normals_stale());
    let bind_again = build_render_mesh(&same, &opts);
    assert_eq!(bind_again.normals, bind.normals);
}

#[test]
fn render_mesh_color_sets_split() {
    let mut cube = make_cube(&CubeOptions::default());
    set_soft_edges(&mut cube, &[]);
    let set = colors::unique_name(&cube, "");
    colors::add_white(&mut cube, &set);
    let r = build_render_mesh(&cube, &RenderMeshOptions::default());
    assert_eq!(r.colors.len(), r.vertex_count() as usize);
    assert_eq!(r.vertex_count(), 14);
    // One face red: its four corners split from their neighbours.
    let f = 0;
    let corners = cube.face_corners(f);
    for c in corners {
        colors::values_mut(&mut cube, &set)[c as usize] = [1.0, 0.0, 0.0, 1.0];
    }
    let r = build_render_mesh(&cube, &RenderMeshOptions::default());
    assert!(r.vertex_count() > 14);
    let ro = RenderMeshOptions { colors: false, ..Default::default() };
    assert!(build_render_mesh(&cube, &ro).colors.is_empty());
}

#[test]
#[ignore = "perf"]
fn perf_1m_faces() {
    let t0 = Instant::now();
    let mut m = make_plane(&PlaneOptions { width: 1000.0, depth: 1000.0, subdiv_x: 1000, subdiv_z: 1000, ..Default::default() });
    let t_build = t0.elapsed().as_secs_f64();
    assert_eq!(m.num_faces(), 1_000_000);
    for p in m.positions_mut() {
        p.y = 10.0 * (p.x * 0.05).sin() * (p.z * 0.05).cos();
    }
    let t0 = Instant::now();
    let _fnorm = face_normals(&m);
    let t_face = t0.elapsed().as_secs_f64();
    let t0 = Instant::now();
    let cn = corner_normals(&m, &CornerNormalOptions::default());
    let t_corner = t0.elapsed().as_secs_f64();
    let t0 = Instant::now();
    let tris = triangulate(&m, &TriangulateOptions::default());
    let t_tri = t0.elapsed().as_secs_f64();
    assert_eq!(tris.triangle_count(), 2_000_000);
    let t0 = Instant::now();
    let _tan = corner_tangents(&m, &tris, &cn, "uv0", true);
    let t_tan = t0.elapsed().as_secs_f64();
    let t0 = Instant::now();
    let r = build_render_mesh(&m, &RenderMeshOptions::default());
    let t_render = t0.elapsed().as_secs_f64();
    assert_eq!(r.vertex_count(), m.num_points());
    let t0 = Instant::now();
    let _copy = m.clone();
    let t_copy = t0.elapsed().as_secs_f64();
    println!(
        "1M quads: build {t_build}s, face normals {t_face}s, corner normals {t_corner}s, triangulate {t_tri}s, \
         mikktspace {t_tan}s, render build {t_render}s, copy {t_copy}s"
    );
}
