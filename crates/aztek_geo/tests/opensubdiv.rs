//! subdivide against OpenSubdiv's Catmull-Clark (the opensubdiv-rs port, #222): the same points for the same cage,
//! creases and boundaries. Points are matched by position, as the two order them differently.

use aztek_geo::ops::{subdivide, SubdivideOptions};
use aztek_geo::primitives::*;
use aztek_geo::{names, Index, Mesh};
use glam::DVec3;
use opensubdiv_rs::far::{PrimvarRefiner, TopologyDescriptor, TopologyRefinerFactory, UniformOptions};
use opensubdiv_rs::sdc;

/// OpenSubdiv's points for the cage at `levels`, with its edge creases and boundaries pinned as subdivide's
/// sharp_boundary pins them (edges and corners).
fn opensubdiv(mesh: &Mesh, levels: usize) -> Vec<DVec3> {
    let mut index = vec![Index::MAX; mesh.point_capacity() as usize];
    let mut positions = Vec::new();
    for p in 0..mesh.point_capacity() {
        if mesh.point_valid(p) {
            index[p as usize] = positions.len() as Index;
            let x = mesh.position(p);
            positions.push([x.x, x.y, x.z]);
        }
    }
    let (mut sizes, mut verts) = (Vec::new(), Vec::new());
    for f in 0..mesh.face_capacity() {
        if mesh.face_valid(f) {
            let corners = mesh.face_corners(f);
            sizes.push(corners.len());
            verts.extend(corners.iter().map(|&c| index[mesh.corner_point(c) as usize]));
        }
    }
    let (mut pairs, mut weights) = (Vec::new(), Vec::new());
    let crease = mesh.edge_attrs().get::<f32>(names::CREASE);
    for e in 0..mesh.edge_capacity() {
        if mesh.edge_valid(e) && !crease.is_empty() && crease[e as usize] > 0.0 {
            pairs.push([index[mesh.edge_point(e, 0) as usize], index[mesh.edge_point(e, 1) as usize]]);
            weights.push(crease[e as usize]);
        }
    }
    let descriptor = TopologyDescriptor::new(positions.len(), &sizes, &verts).with_creases(&pairs, &weights);
    let options = sdc::Options::default().with_vtx_boundary_interpolation(sdc::VtxBoundaryInterpolation::EdgeAndCorner);
    let mut refiner = TopologyRefinerFactory::create(descriptor, sdc::SchemeType::Catmark, options).expect("a valid cage");
    refiner.refine_uniform(UniformOptions::new(levels));
    let primvars = PrimvarRefiner::new(&refiner);
    let mut points = positions;
    for level in 1..=refiner.max_level() {
        let mut next = vec![[0.0f64; 3]; refiner.level(level).num_vertices()];
        primvars.interpolate(level, &points, &mut next);
        points = next;
    }
    points.into_iter().map(DVec3::from_array).collect()
}

/// The largest distance from a point of one set to the nearest of the other, both ways, and the two counts.
fn compare(name: &str, mesh: &Mesh, levels: i32) {
    let ours = subdivide(mesh, &SubdivideOptions { levels, sharp_boundary: true, keep_hard_edges: false }, None);
    let ours: Vec<DVec3> = (0..ours.point_capacity()).filter(|&p| ours.point_valid(p)).map(|p| ours.position(p)).collect();
    let theirs = opensubdiv(mesh, levels as usize);
    assert_eq!(ours.len(), theirs.len(), "{name}: point counts");
    let size = ours.iter().fold(0.0f64, |m, p| m.max(p.abs().max_element())).max(1.0);
    let nearest = |p: DVec3, set: &[DVec3]| set.iter().map(|q| q.distance(p)).fold(f64::MAX, f64::min);
    for (a, b, which) in [(&ours, &theirs, "ours"), (&theirs, &ours, "OpenSubdiv's")] {
        for &p in a.iter() {
            let d = nearest(p, b);
            assert!(d < 1e-6 * size, "{name} at {levels} levels: {which} point {p} is {d} from the nearest of the other");
        }
    }
}

#[test]
fn a_cube_subdivides_as_opensubdiv() {
    let cube = make_cube(&CubeOptions::default());
    for levels in 1..=3 {
        compare("cube", &cube, levels);
    }
}

#[test]
fn triangles_and_ngons_subdivide_as_opensubdiv() {
    compare("pyramid", &make_pyramid(2.0, 5, 1, 1), 2);
    compare("cone", &make_cone(&ConeOptions::default()), 2);
    compare("soccer ball", &make_soccer_ball(1.0), 1);
}

#[test]
fn open_boundaries_subdivide_as_opensubdiv() {
    compare("plane", &make_plane(&PlaneOptions { width: 4.0, depth: 3.0, subdiv_x: 3, subdiv_z: 2 }), 2);
    compare("disc", &make_disc(&DiscOptions::default()), 1);
}

#[test]
fn creases_subdivide_as_opensubdiv() {
    for sharpness in [0.5f32, 1.0, 1.7, 3.0] {
        let mut cube = make_cube(&CubeOptions::default());
        let n = cube.edge_capacity() as usize;
        let crease = cube.edge_attrs_mut().get_or_add::<f32>(names::CREASE);
        for e in (0..n).step_by(3) {
            crease[e] = sharpness;
        }
        compare(&format!("cube creased {sharpness}"), &cube, 2);
    }
}
