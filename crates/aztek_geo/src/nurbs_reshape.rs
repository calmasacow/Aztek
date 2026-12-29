//! A curve or surface put through a point with given tangents at a parameter: what the Curve Editing and Surface Editing tools
//! drag. The CVs move as little as they can, in the least squares sense, and only those with a say at the parameter move.

use glam::DVec3;

use crate::nurbs::{NurbsCurve, NurbsSurface};

/// Offsets for each CV that make every goal's weighted sum of them come to its amount, the smallest that do.
fn least_change<const K: usize>(weights: &[[f64; K]], amounts: [DVec3; K]) -> Vec<DVec3> {
    let mut m = [[0.0; K]; K];
    for w in weights {
        for a in 0..K {
            for b in 0..K {
                m[a][b] += w[a] * w[b];
            }
        }
    }
    let mut x = amounts;
    let size = (0..K).map(|i| m[i][i]).fold(0.0, f64::max);
    // Elimination with diagonal pivots: the matrix is symmetric and never negative. A goal the CVs can't meet on their own,
    // as a tangent at a pole or of a straight degree 1 span, has a pivot of nothing and is let go.
    let mut held = [false; K];
    for _ in 0..K {
        let Some(c) = (0..K).filter(|&i| !held[i]).max_by(|&a, &b| m[a][a].total_cmp(&m[b][b])) else { break };
        if m[c][c] <= size * 1e-10 {
            break;
        }
        held[c] = true;
        let d = m[c][c];
        for k in 0..K {
            m[c][k] /= d;
        }
        x[c] /= d;
        for r in 0..K {
            if r != c {
                let f = m[r][c];
                for k in 0..K {
                    m[r][k] -= f * m[c][k];
                }
                let v = x[c];
                x[r] -= v * f;
            }
        }
    }
    weights.iter().map(|w| (0..K).filter(|&k| held[k]).fold(DVec3::ZERO, |s, k| s + x[k] * w[k])).collect()
}

impl NurbsCurve {
    /// The derivative at a parameter, from the basis functions.
    pub fn derivative(&self, u: f64) -> DVec3 {
        self.cv_weights(u).iter().zip(self.distinct_cvs()).fold(DVec3::ZERO, |s, (w, p)| s + *p * w[1])
    }

    /// What each distinct CV gives the point and the derivative at a parameter.
    fn cv_weights(&self, u: f64) -> Vec<[f64; 2]> {
        let lap = self.distinct_cvs().len();
        let mut out = vec![[0.0; 2]; lap];
        if !self.is_valid() {
            return out;
        }
        for (i, v, d) in crate::nurbs::basis_at(&self.knots, self.degree, self.form, self.cvs.len(), u) {
            out[i % lap][0] += v;
            out[i % lap][1] += d;
        }
        out
    }

    /// The curve with its point and derivative at `u` as given.
    pub fn reshaped(&self, u: f64, point: DVec3, tangent: DVec3) -> NurbsCurve {
        let w = self.cv_weights(u);
        let by = least_change(&w, [point - self.eval(u), tangent - self.derivative(u)]);
        let mut c = self.clone();
        let lap = by.len();
        for (k, p) in c.cvs.iter_mut().enumerate() {
            *p += by[k % lap];
        }
        c
    }
}

impl NurbsSurface {
    /// The surface with its point and its derivatives along U and V at a parameter as given.
    pub fn reshaped(&self, u: f64, v: f64, point: DVec3, along_u: DVec3, along_v: DVec3) -> NurbsSurface {
        if !self.is_valid() {
            return self.clone();
        }
        let (du, dv) = (self.distinct_u(), self.distinct_v());
        let bu = crate::nurbs::basis_at(&self.knots_u, self.degree_u, self.form_u, self.nu, u);
        let bv = crate::nurbs::basis_at(&self.knots_v, self.degree_v, self.form_v, self.nv, v);
        let mut w = vec![[0.0; 3]; du * dv];
        for &(i, a, da) in &bu {
            for &(j, b, db) in &bv {
                let e = &mut w[(i % du) * dv + j % dv];
                e[0] += a * b;
                e[1] += da * b;
                e[2] += a * db;
            }
        }
        let (p, pu, pv) = self.eval_ders(u, v);
        let by = least_change(&w, [point - p, along_u - pu, along_v - pv]);
        let mut s = self.clone();
        for i in 0..self.nu {
            for j in 0..self.nv {
                s.cvs[i * self.nv + j] += by[(i % du) * dv + j % dv];
            }
        }
        s
    }
}
