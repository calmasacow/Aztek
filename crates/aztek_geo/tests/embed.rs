//! Joints found inside a figure made of capsules, whose own joints are known.
use aztek_geo::embed::{embed, Fill};
use glam::DVec3;

/// A closed tube of rings between two points, rounded at the ends.
fn capsule(out: &mut Vec<[DVec3; 3]>, a: DVec3, b: DVec3, ra: f64, rb: f64, holes: bool) {
    let axis = (b - a).normalize();
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let mut rings = Vec::new();
    for k in 0..=5 {
        let t = (1.0 - k as f64 / 5.0) * std::f64::consts::FRAC_PI_2;
        rings.push((a - axis * ra * t.sin(), ra * t.cos()));
    }
    for k in 0..=5 {
        let t = k as f64 / 5.0 * std::f64::consts::FRAC_PI_2;
        rings.push((b + axis * rb * t.sin(), rb * t.cos()));
    }
    let n = 16;
    let p = |r: usize, k: usize| {
        let t = (k % n) as f64 / n as f64 * std::f64::consts::TAU;
        rings[r].0 + (u * t.cos() + v * t.sin()) * rings[r].1
    };
    for r in 0..rings.len() - 1 {
        for k in 0..n {
            if holes && r == 5 && k == 3 {
                continue;
            }
            out.push([p(r, k), p(r, k + 1), p(r + 1, k + 1)]);
            out.push([p(r, k), p(r + 1, k + 1), p(r + 1, k)]);
        }
    }
}

/// `down` turns the arms from a T towards the hips, in degrees; `front` is 1 facing +Z and -1 facing -Z.
fn figure(down: f64, front: f64, holes: bool) -> (Vec<[DVec3; 3]>, Vec<(&'static str, DVec3)>) {
    let mut t = Vec::new();
    let v = DVec3::new;
    let mut c = |a, b, ra, rb| capsule(&mut t, a, b, ra, rb, holes);
    c(v(0.0, 100.0, 0.0), v(0.0, 112.0, 0.0), 15.0, 13.0);
    c(v(0.0, 112.0, 0.0), v(0.0, 134.0, 0.0), 13.0, 15.0);
    c(v(0.0, 140.0, 0.0), v(0.0, 156.0, 0.0), 5.5, 5.5);
    c(v(0.0, 162.0, 1.0), v(0.0, 169.0, 1.0), 9.5, 9.5);
    let d = down.to_radians();
    let mut want = Vec::new();
    for x in [1.0, -1.0] {
        let sh = v(16.0 * x, 141.0, 0.0);
        let dir = v(d.cos() * x, -d.sin(), 0.0);
        c(v(3.0 * x, 141.0, 0.0), sh, 6.0, 6.0);
        c(sh, sh + dir * 28.0, 5.5, 4.0);
        c(sh + dir * 28.0, sh + dir * 53.0, 4.0, 2.8);
        c(sh + dir * 53.0, sh + dir * 69.0, 3.6, 3.0);
        c(v(9.0 * x, 90.0, 0.0), v(9.5 * x, 50.0, 0.0), 8.0, 5.5);
        c(v(9.5 * x, 50.0, 0.0), v(9.5 * x, 9.0, 0.0), 5.5, 4.0);
        c(v(9.5 * x, 4.5, 0.0), v(9.5 * x, 4.0, 16.0 * front), 4.0, 3.5);
        if x * front > 0.0 {
            want.extend([("left_shoulder", sh), ("left_elbow", sh + dir * 28.0), ("left_hand", sh + dir * 53.0), ("left_knee", v(9.5 * x, 50.0, 0.0)), ("left_ankle", v(9.5 * x, 8.0, 0.0)), ("left_hip", v(9.0 * x, 90.0, 0.0))]);
        }
    }
    want.extend([("hips", v(0.0, 96.0, 0.0)), ("neck", v(0.0, 146.0, 0.0)), ("head", v(0.0, 157.0, 0.0))]);
    (t, want)
}

fn check(name: &str, down: f64, front: f64, holes: bool, fill: Fill) {
    let (tris, want) = figure(down, front, holes);
    let got = embed(&tris, fill, 160).unwrap();
    for (n, at) in want {
        let d = (got[n] - at).length();
        assert!(d < 9.0, "{name}: {n} at {:?}, wanted {at:?}, {d:.1} off", got[n]);
    }
}

#[test]
fn a_t_pose() {
    check("T", 0.0, 1.0, false, Fill::Boundary);
}

#[test]
fn an_a_pose_and_hanging_arms() {
    check("A", 45.0, 1.0, false, Fill::Boundary);
    check("hanging", 65.0, 1.0, false, Fill::Boundary);
}

#[test]
fn facing_backwards_its_left_is_at_minus_x() {
    check("back", 20.0, -1.0, false, Fill::Depth);
}

#[test]
fn a_mesh_with_holes() {
    check("holes", 45.0, 1.0, true, Fill::All);
}

#[test]
fn no_embedding_uses_the_bounds() {
    let (tris, _) = figure(0.0, 1.0, false);
    let got = embed(&tris, Fill::None, 0).unwrap();
    assert!((got["left_fingers"].x + got["right_fingers"].x).abs() < 1e-6);
    assert!(got["head"].y > got["neck"].y && got["neck"].y > got["hips"].y);
}
