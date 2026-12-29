//! Curves and surfaces put through a point with given tangents.

use aztek_geo::nurbs::{circle, patch_surface, sphere_surface, NurbsCurve};
use glam::DVec3;

fn near(a: DVec3, b: DVec3) {
    assert!((a - b).length() < 1e-8, "{a} is not {b}");
}

#[test]
fn a_curve_takes_a_point_and_tangent() {
    let open = NurbsCurve::open(3, (0..7).map(|i| DVec3::new(i as f64, (i % 2) as f64, 0.0)).collect());
    let ring = circle(DVec3::ZERO, DVec3::Y, DVec3::X, 2.0, 3, 8, 360.0);
    for c in [open, ring] {
        let (lo, hi) = c.domain();
        for t in [0.0, 0.31, 0.5, 1.0] {
            let u = lo + (hi - lo) * t;
            let (p, d) = (c.eval(u) + DVec3::new(0.2, 1.0, -0.4), c.derivative(u) * 1.5 + DVec3::Z);
            let r = c.reshaped(u, p, d);
            near(r.eval(u), p);
            near(r.derivative(u), d);
            // Only the span's own CVs move, and a periodic curve stays closed.
            let moved = c.distinct_cvs().iter().zip(r.distinct_cvs()).filter(|(a, b)| (**a - **b).length() > 1e-9).count();
            assert!(moved <= c.degree + 1, "{moved} CVs moved");
            let lap = r.distinct_cvs().len();
            (lap..r.cvs.len()).for_each(|i| near(r.cvs[i], r.cvs[i % lap]));
        }
    }
}

#[test]
fn a_straight_line_still_takes_a_point() {
    let c = NurbsCurve::open(1, vec![DVec3::ZERO, DVec3::X * 2.0]);
    let r = c.reshaped(0.5, DVec3::new(1.0, 1.0, 0.0), c.derivative(0.5));
    near(r.eval(0.5), DVec3::new(1.0, 1.0, 0.0));
}

#[test]
fn a_surface_takes_a_point_and_both_tangents() {
    for s in [patch_surface(DVec3::ZERO, DVec3::X * 4.0, DVec3::Z * 4.0, 4, 4, 3), sphere_surface(0.0, 360.0, 8, 4, 3)] {
        let ((u0, u1), (v0, v1)) = (s.domain_u(), s.domain_v());
        let (u, v) = (u0 + (u1 - u0) * 0.4, v0 + (v1 - v0) * 0.6);
        let (p, pu, pv) = s.eval_ders(u, v);
        let (p, pu, pv) = (p + DVec3::Y, pu * 2.0, pv + DVec3::Y * 0.5);
        let (q, qu, qv) = s.reshaped(u, v, p, pu, pv).eval_ders(u, v);
        near(q, p);
        near(qu, pu);
        near(qv, pv);
    }
    // At a pole every U is the same point: it moves, and the tangent round it is let go.
    let s = sphere_surface(0.0, 360.0, 8, 4, 3);
    for v in [s.domain_v().0, s.domain_u().0] {
        let (p, pu, pv) = s.eval_ders(s.domain_u().0, v);
        let r = s.reshaped(s.domain_u().0, v, p + DVec3::Y, pu, pv);
        assert!(r.cvs.iter().all(|c| c.is_finite() && c.length() < 10.0));
    }
}
