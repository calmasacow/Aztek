//! Collection maps: Ptex files, one per patch in each map's folder (`<folder>/<patch>.ptx`), read once at a small
//! resolution per face (fur attributes vary slowly over a face) and sampled at a root's Ptex face and (u, v).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ptex::{DataType, PtexReader, Res};

use super::expr::Value;

/// The finest a face is kept at: 2^3 = 8 texels a side.
const MAX_LOG2: i8 = 3;

pub struct PtexMap {
    pub channels: usize,
    /// Per face: its size (u, v) and its texels, channel-interleaved, rows of u.
    faces: Vec<(usize, usize, Vec<f32>)>,
}

impl PtexMap {
    pub fn load(path: &Path) -> Option<PtexMap> {
        let mut tx = PtexReader::open(path).ok()?;
        let channels = tx.num_channels();
        let dt: DataType = tx.data_type();
        let mut faces = Vec::with_capacity(tx.num_faces());
        for f in 0..tx.num_faces() {
            let res = tx.face_info(f).ok()?.res;
            let want = Res::new(res.ulog2.min(MAX_LOG2), res.vlog2.min(MAX_LOG2));
            let bytes = tx.get_data_at_res(f, want).ok()?;
            let (nu, nv) = (want.u(), want.v());
            let mut data = vec![0f32; nu * nv * channels];
            let count = data.len();
            ptex::utils::convert_to_float(&mut data, &bytes, dt, count);
            faces.push((nu, nv, data));
        }
        Some(PtexMap { channels, faces })
    }

    pub fn faces(&self) -> usize {
        self.faces.len()
    }

    /// The map at a face's (u, v), bilinear between texel centres; the channel asked for, or all three.
    pub fn sample(&self, face: u32, u: f64, v: f64, channel: Option<usize>) -> Value {
        let Some((nu, nv, data)) = self.faces.get(face as usize) else { return Value::Num(0.0) };
        let (nu, nv) = (*nu, *nv);
        let x = (u.clamp(0.0, 1.0) * nu as f64 - 0.5).clamp(0.0, (nu - 1) as f64);
        let y = (v.clamp(0.0, 1.0) * nv as f64 - 0.5).clamp(0.0, (nv - 1) as f64);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(nu - 1), (y0 + 1).min(nv - 1));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        let at = |xx: usize, yy: usize, c: usize| data.get((yy * nu + xx) * self.channels + c).copied().unwrap_or(0.0) as f64;
        let chan = |c: usize| {
            let c = c.min(self.channels.saturating_sub(1));
            let a = at(x0, y0, c) * (1.0 - fx) + at(x1, y0, c) * fx;
            let b = at(x0, y1, c) * (1.0 - fx) + at(x1, y1, c) * fx;
            a * (1.0 - fy) + b * fy
        };
        match channel {
            Some(c) => Value::Num(chan(c)),
            None if self.channels >= 3 => Value::Vec([chan(0), chan(1), chan(2)]),
            None => Value::Num(chan(0)),
        }
    }
}

/// Maps loaded so far, by file, shared by every description and evaluation.
fn loaded() -> &'static Mutex<HashMap<PathBuf, Option<Arc<PtexMap>>>> {
    static M: std::sync::OnceLock<Mutex<HashMap<PathBuf, Option<Arc<PtexMap>>>>> = std::sync::OnceLock::new();
    M.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A map file, loaded the first time it is asked for; None when it isn't there or doesn't read.
pub fn get(path: &Path) -> Option<Arc<PtexMap>> {
    if let Some(m) = loaded().lock().unwrap().get(path) {
        return m.clone();
    }
    let m = PtexMap::load(path).map(Arc::new);
    loaded().lock().unwrap().insert(path.to_path_buf(), m.clone());
    m
}

/// Forgets loaded maps, so files changed on disk are read again.
pub fn clear() {
    loaded().lock().unwrap().clear();
}
