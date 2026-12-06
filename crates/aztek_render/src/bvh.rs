//! A bounding volume hierarchy over boxes: binned surface area heuristic build, refit for deforming geometry, and
//! four-wide traversal that visits the nearer children first. Used for triangles inside a mesh and for instances over
//! the scene.

use glam::{Vec3, Vec4};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Default for Aabb {
    fn default() -> Self {
        Aabb::EMPTY
    }
}

impl Aabb {
    pub const EMPTY: Aabb = Aabb { min: Vec3::splat(f32::INFINITY), max: Vec3::splat(f32::NEG_INFINITY) };
    pub fn of_points(ps: &[Vec3]) -> Aabb {
        let mut b = Aabb::EMPTY;
        for &p in ps {
            b.grow(p);
        }
        b
    }
    pub fn grow(&mut self, p: Vec3) {
        self.min = self.min.min(p);
        self.max = self.max.max(p);
    }
    pub fn join(&self, o: &Aabb) -> Aabb {
        Aabb { min: self.min.min(o.min), max: self.max.max(o.max) }
    }
    pub fn valid(&self) -> bool {
        self.min.x <= self.max.x
    }
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
    pub fn area(&self) -> f32 {
        if !self.valid() {
            return 0.0;
        }
        let d = self.max - self.min;
        2.0 * (d.x * d.y + d.y * d.z + d.z * d.x)
    }
    /// Entry distance of a ray, or infinity when it misses within [0, tmax].
    #[inline]
    pub fn hit(&self, o: Vec3, inv: Vec3, tmax: f32) -> f32 {
        let t0 = (self.min - o) * inv;
        let t1 = (self.max - o) * inv;
        let tn = t0.min(t1).max_element().max(0.0);
        let tf = t0.max(t1).min_element().min(tmax);
        // Robust against rounding at grazing angles (Ize 2013).
        if tn <= tf * 1.000_000_24 { tn } else { f32::INFINITY }
    }
    /// The box around this one through a matrix.
    pub fn transformed(&self, m: &glam::Mat4) -> Aabb {
        let mut b = Aabb::EMPTY;
        if !self.valid() {
            return b;
        }
        for i in 0..8 {
            let p = Vec3::new(if i & 1 == 0 { self.min.x } else { self.max.x }, if i & 2 == 0 { self.min.y } else { self.max.y }, if i & 4 == 0 { self.min.z } else { self.max.z });
            b.grow(m.transform_point3(p));
        }
        b
    }
}

/// High bit of a child reference: a leaf index rather than an inner node index.
const LEAF_BIT: u32 = 1 << 31;

/// A four-wide inner node: up to four child boxes in `Vec4` columns and a reference per child.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub minx: Vec4,
    pub miny: Vec4,
    pub minz: Vec4,
    pub maxx: Vec4,
    pub maxy: Vec4,
    pub maxz: Vec4,
    /// Per lane, a leaf with [`LEAF_BIT`] set or an inner node index; `u32::MAX` for an unused lane.
    pub child: [u32; 4],
    /// The binary split lane in the low two bits and the used lane count above them.
    pub meta: u8,
}

impl Default for Node {
    fn default() -> Self {
        Node {
            minx: Vec4::splat(f32::INFINITY),
            miny: Vec4::splat(f32::INFINITY),
            minz: Vec4::splat(f32::INFINITY),
            maxx: Vec4::splat(f32::NEG_INFINITY),
            maxy: Vec4::splat(f32::NEG_INFINITY),
            maxz: Vec4::splat(f32::NEG_INFINITY),
            child: [u32::MAX; 4],
            meta: 0,
        }
    }
}

impl Node {
    #[inline]
    fn split(&self) -> usize {
        (self.meta & 3) as usize
    }

    #[inline]
    fn used(&self) -> usize {
        (self.meta >> 2) as usize
    }

    #[inline]
    fn set_meta(&mut self, split: usize, used: usize) {
        self.meta = split as u8 | ((used as u8) << 2);
    }

    #[inline]
    fn set(&mut self, slot: usize, b: Aabb, child: u32) {
        self.minx[slot] = b.min.x;
        self.miny[slot] = b.min.y;
        self.minz[slot] = b.min.z;
        self.maxx[slot] = b.max.x;
        self.maxy[slot] = b.max.y;
        self.maxz[slot] = b.max.z;
        self.child[slot] = child;
    }

    /// The box around all children.
    #[inline]
    fn bounds(&self) -> Aabb {
        Aabb { min: Vec3::new(self.minx.min_element(), self.miny.min_element(), self.minz.min_element()), max: Vec3::new(self.maxx.max_element(), self.maxy.max_element(), self.maxz.max_element()) }
    }

    /// One slab test for all four children. Returns each lane's entry distance and the hit mask. The arithmetic is the
    /// scalar `Aabb::hit` done in lanes, including its grazing-angle tolerance.
    #[inline]
    fn hit(&self, o: Vec3, inv: Vec3, tmax: f32) -> (Vec4, u32) {
        let (ox, oy, oz) = (Vec4::splat(o.x), Vec4::splat(o.y), Vec4::splat(o.z));
        let (ix, iy, iz) = (Vec4::splat(inv.x), Vec4::splat(inv.y), Vec4::splat(inv.z));
        let t0x = (self.minx - ox) * ix;
        let t1x = (self.maxx - ox) * ix;
        let t0y = (self.miny - oy) * iy;
        let t1y = (self.maxy - oy) * iy;
        let t0z = (self.minz - oz) * iz;
        let t1z = (self.maxz - oz) * iz;
        let tn = t0x.min(t1x).max(t0y.min(t1y)).max(t0z.min(t1z)).max(Vec4::ZERO);
        let tf = t0x.max(t1x).min(t0y.max(t1y)).min(t0z.max(t1z)).min(Vec4::splat(tmax));
        let hit = tn.cmple(tf * Vec4::splat(1.000_000_24));
        (tn, hit.bitmask())
    }

    /// The hit children in the binary tree's near-first order: the nearer binary child's subtree first, and within
    /// each child the nearer grandchild first. `(entry, child)` pairs and their count.
    #[inline]
    fn hits(&self, o: Vec3, inv: Vec3, tmax: f32, out: &mut [(f32, u32); 4]) -> usize {
        let (tn, mask) = self.hit(o, inv, tmax);
        if mask == 0 {
            return 0;
        }
        let split = self.split();
        let used = self.used();
        let ta = tn.to_array();
        if used == 4 && split == 2 {
            let (m0, m1, m2, m3) = (mask & 1, mask & 2, mask & 4, mask & 8);
            if m0 | m1 | m2 | m3 == 0 {
                return 0;
            }
            // Nearer child in each binary pair first; equal entries keep the left lane, as the stable order did.
            let left = if m0 != 0 && m1 != 0 {
                if ta[1] < ta[0] { [1usize, 0] } else { [0usize, 1] }
            } else if m0 != 0 {
                [0usize, usize::MAX]
            } else if m1 != 0 {
                [1usize, usize::MAX]
            } else {
                [usize::MAX, usize::MAX]
            };
            let right = if m2 != 0 && m3 != 0 {
                if ta[3] < ta[2] { [3usize, 2] } else { [2usize, 3] }
            } else if m2 != 0 {
                [2usize, usize::MAX]
            } else if m3 != 0 {
                [3usize, usize::MAX]
            } else {
                [usize::MAX, usize::MAX]
            };
            let nl = if left[0] != usize::MAX { if left[1] != usize::MAX { 2 } else { 1 } } else { 0 };
            let nr = if right[0] != usize::MAX { if right[1] != usize::MAX { 2 } else { 1 } } else { 0 };
            let (first, second) = if nl > 0 && (nr == 0 || ta[left[0]] <= ta[right[0]]) { (left, right) } else { (right, left) };
            let mut m = 0;
            for lane in first {
                if lane != usize::MAX {
                    out[m] = (ta[lane], self.child[lane]);
                    m += 1;
                }
            }
            for lane in second {
                if lane != usize::MAX {
                    out[m] = (ta[lane], self.child[lane]);
                    m += 1;
                }
            }
            return m;
        }
        if used == 2 && split == 1 {
            let (m0, m1) = (mask & 1, mask & 2);
            if m0 != 0 && m1 != 0 {
                if ta[0] <= ta[1] {
                    out[0] = (ta[0], self.child[0]);
                    out[1] = (ta[1], self.child[1]);
                } else {
                    out[0] = (ta[1], self.child[1]);
                    out[1] = (ta[0], self.child[0]);
                }
                return 2;
            }
            if m0 != 0 {
                out[0] = (ta[0], self.child[0]);
                return 1;
            }
            if m1 != 0 {
                out[0] = (ta[1], self.child[1]);
                return 1;
            }
            return 0;
        }
        let mut left = [(0.0f32, u32::MAX); 2];
        let mut right = [(0.0f32, u32::MAX); 2];
        let (mut nl, mut nr) = (0, 0);
        for lane in 0..used {
            if mask & (1 << lane) == 0 || self.child[lane] == u32::MAX {
                continue;
            }
            if lane < split {
                left[nl] = (ta[lane], self.child[lane]);
                nl += 1;
            } else {
                right[nr] = (ta[lane], self.child[lane]);
                nr += 1;
            }
        }
        if nl + nr == 0 {
            return 0;
        }
        if nl == 2 && left[1].0 < left[0].0 {
            left.swap(0, 1);
        }
        if nr == 2 && right[1].0 < right[0].0 {
            right.swap(0, 1);
        }
        let el = if nl > 0 { left[0].0 } else { f32::INFINITY };
        let er = if nr > 0 { right[0].0 } else { f32::INFINITY };
        let (first, nf, second, ns) = if el <= er { (&left, nl, &right, nr) } else { (&right, nr, &left, nl) };
        let mut m = 0;
        for &(t, c) in &first[..nf] {
            out[m] = (t, c);
            m += 1;
        }
        for &(t, c) in &second[..ns] {
            out[m] = (t, c);
            m += 1;
        }
        m
    }
}

/// A run of primitives in leaf order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Leaf {
    pub first: u32,
    pub count: u32,
}

/// The four-wide tree. Inner nodes are in creation order, children before parents; `order` maps leaf positions to
/// primitive indices and never changes when the tree is rebuilt or refitted.
#[derive(Clone, Debug, Default)]
pub struct Bvh {
    pub nodes: Vec<Node>,
    pub leaves: Vec<Leaf>,
    /// Primitive indices in leaf order.
    pub order: Vec<u32>,
    /// Index of the root inner node.
    pub root: u32,
    pub root_bounds: Aabb,
    /// A plain binary tree, used for curve meshes where transparent accumulation order must stay exactly as before.
    binary: Vec<BNode>,
}

const BINS: usize = 12;
const MAX_LEAF: usize = 8;

struct Prim {
    b: Aabb,
    c: Vec3,
}

/// The binary binned-SAH tree the four-wide tree is collapsed from.
#[derive(Clone, Copy, Debug, Default)]
struct BNode {
    bounds: Aabb,
    /// First primitive of a leaf, or the left child of an inner node; the right child is next to it.
    first: u32,
    /// Primitives in a leaf, 0 for an inner node.
    count: u32,
}

impl Bvh {
    /// The four-wide tree used for triangle meshes and the instance hierarchy.
    pub fn build(bounds: &[Aabb]) -> Bvh {
        let n = bounds.len();
        if n == 0 {
            return Bvh::default();
        }
        let (bin, order) = build_binary(bounds);
        let mut c = Collapse { bin: &bin, nodes: Vec::new(), leaves: Vec::new() };
        let top = c.collapse_ref(0);
        let (root, root_bounds) = match top {
            CRef::Node(i) => (i, c.nodes[i as usize].bounds()),
            CRef::Leaf(li) => {
                let b = bin[0].bounds;
                let mut node = Node::default();
                node.set(0, b, LEAF_BIT | li);
                c.push_node(node, 1, 1);
                ((c.nodes.len() - 1) as u32, b)
            }
        };
        Bvh { nodes: c.nodes, leaves: c.leaves, order, root, root_bounds, binary: Vec::new() }
    }

    /// The original binary tree, for curve meshes. Curves need the exact visit order of the binary tree so transparent
    /// accumulation stays bit-identical; four-wide traversal was measurably slower on the hair scene.
    pub fn build_curve(bounds: &[Aabb]) -> Bvh {
        let n = bounds.len();
        if n == 0 {
            return Bvh::default();
        }
        let (binary, order) = build_binary(bounds);
        let root_bounds = binary[0].bounds;
        Bvh { nodes: Vec::new(), leaves: Vec::new(), order, root: 0, root_bounds, binary }
    }

    /// New bounds for the same primitives, keeping the tree and leaf order: for a mesh whose points moved. Inner
    /// nodes are stored children first, so a forward pass has every child's bounds ready when its parent needs them.
    pub fn refit(&mut self, bounds: &[Aabb]) {
        if !self.binary.is_empty() {
            for i in (0..self.binary.len()).rev() {
                let n = self.binary[i];
                let b = if n.count > 0 {
                    let mut b = Aabb::EMPTY;
                    for &p in &self.order[n.first as usize..(n.first + n.count) as usize] {
                        b = b.join(&bounds[p as usize]);
                    }
                    b
                } else {
                    self.binary[n.first as usize].bounds.join(&self.binary[n.first as usize + 1].bounds)
                };
                self.binary[i].bounds = b;
            }
            self.root_bounds = self.binary.first().map_or(Aabb::EMPTY, |n| n.bounds);
            return;
        }
        for i in 0..self.nodes.len() {
            let mut n = self.nodes[i];
            for slot in 0..4 {
                let c = n.child[slot];
                if c == u32::MAX {
                    continue;
                }
                let b = if c & LEAF_BIT != 0 {
                    let l = self.leaves[(c & !LEAF_BIT) as usize];
                    let mut b = Aabb::EMPTY;
                    for &p in &self.order[l.first as usize..(l.first + l.count) as usize] {
                        b = b.join(&bounds[p as usize]);
                    }
                    b
                } else {
                    self.nodes[c as usize].bounds()
                };
                n.set(slot, b, c);
            }
            self.nodes[i] = n;
        }
        self.root_bounds = self.nodes.get(self.root as usize).map_or(Aabb::EMPTY, |n| n.bounds());
    }

    pub fn bounds(&self) -> Aabb {
        self.root_bounds
    }

    /// Bytes held by the nodes, leaves, primitive order and per-node metadata, for the memory report.
    pub fn memory_bytes(&self) -> usize {
        self.nodes.len() * std::mem::size_of::<Node>() + self.binary.len() * std::mem::size_of::<BNode>() + self.leaves.len() * std::mem::size_of::<Leaf>() + self.order.len() * 4
    }

    /// Visits every leaf with primitives along a ray, nearest first. `leaf` gets a primitive and the current far limit,
    /// and returns a new far limit (smaller on a hit), or a negative number to stop at once.
    #[inline]
    pub fn traverse(&self, o: Vec3, d: Vec3, tmax: f32, mut leaf: impl FnMut(u32, f32) -> f32) -> f32 {
        if !self.binary.is_empty() {
            return self.traverse_binary(o, d, tmax, &mut leaf);
        }
        self.traverse_leaves(o, d, tmax, |first, count, mut tm| {
            for k in first..first + count {
                let r = leaf(self.order[k as usize], tm);
                if r < 0.0 {
                    return r;
                }
                tm = r;
            }
            tm
        })
    }

    /// Like [`Bvh::traverse`], but hands each leaf's primitive range to `leaf` so a mesh can test several primitives at
    /// once. `leaf` returns a new far limit (smaller on a hit), or a negative number to stop at once.
    #[inline]
    pub fn traverse_leaves(&self, o: Vec3, d: Vec3, mut tmax: f32, mut leaf: impl FnMut(u32, u32, f32) -> f32) -> f32 {
        if !self.binary.is_empty() {
            return self.traverse_binary_leaves(o, d, tmax, &mut leaf);
        }
        if self.nodes.is_empty() {
            return tmax;
        }
        let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
        let mut stack = [(0u32, 0.0f32); 64];
        let mut sp = 0usize;
        let mut next = Some((self.root, 0.0f32));
        loop {
            let (r, entry) = match next.take() {
                Some(x) => x,
                None => {
                    if sp == 0 {
                        return tmax;
                    }
                    sp -= 1;
                    stack[sp]
                }
            };
            // A box stored under an older, larger limit may enter a hair past the new one; keep the same
            // grazing-angle tolerance the scalar box test applies when a stacked child is re-tested.
            if entry > tmax * 1.000_000_24 {
                continue;
            }
            if r & LEAF_BIT != 0 {
                let l = self.leaves[(r & !LEAF_BIT) as usize];
                let nr = leaf(l.first, l.count, tmax);
                if nr < 0.0 {
                    return nr;
                }
                tmax = nr;
                continue;
            }
            let node = &self.nodes[r as usize];
            let mut hits = [(0.0f32, u32::MAX); 4];
            let m = node.hits(o, inv, tmax, &mut hits);
            if m == 0 {
                continue;
            }
            for &(t, c) in hits[1..m].iter().rev() {
                if sp < stack.len() {
                    stack[sp] = (c, t);
                    sp += 1;
                }
            }
            next = Some((hits[0].1, hits[0].0));
        }
    }

    /// Visits every leaf whose box the segment meets, nearest first, without pruning. `leaf` returns false to stop.
    /// Returns true when it stopped early.
    #[inline]
    pub fn traverse_all(&self, o: Vec3, d: Vec3, tmax: f32, mut leaf: impl FnMut(u32, u32) -> bool) -> bool {
        if !self.binary.is_empty() {
            return self.traverse_binary_all(o, d, tmax, &mut leaf);
        }
        if self.nodes.is_empty() {
            return false;
        }
        let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
        let mut stack = [0u32; 64];
        let mut sp = 0usize;
        let mut next = Some(self.root);
        loop {
            let r = match next.take() {
                Some(x) => x,
                None => {
                    if sp == 0 {
                        return false;
                    }
                    sp -= 1;
                    stack[sp]
                }
            };
            if r & LEAF_BIT != 0 {
                let l = self.leaves[(r & !LEAF_BIT) as usize];
                if !leaf(l.first, l.count) {
                    return true;
                }
                continue;
            }
            let node = &self.nodes[r as usize];
            let mut hits = [(0.0f32, u32::MAX); 4];
            let m = node.hits(o, inv, tmax, &mut hits);
            if m == 0 {
                continue;
            }
            for &(_, c) in hits[1..m].iter().rev() {
                if sp < stack.len() {
                    stack[sp] = c;
                    sp += 1;
                }
            }
            next = Some(hits[0].1);
        }
    }

    /// The original binary nearest-hit traversal, for curve meshes. Calls the primitive closure directly inside each
    /// leaf, as the pre-four-wide code did.
    #[inline]
    fn traverse_binary(&self, o: Vec3, d: Vec3, mut tmax: f32, leaf: &mut impl FnMut(u32, f32) -> f32) -> f32 {
        let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
        let mut stack = [0u32; 64];
        let mut sp = 0usize;
        if self.binary[0].bounds.hit(o, inv, tmax) == f32::INFINITY {
            return tmax;
        }
        let mut at = 0u32;
        loop {
            let n = &self.binary[at as usize];
            if n.count > 0 {
                for k in n.first..n.first + n.count {
                    let r = leaf(self.order[k as usize], tmax);
                    if r < 0.0 {
                        return r;
                    }
                    tmax = r;
                }
            } else {
                let (a, b) = (n.first, n.first + 1);
                let ta = self.binary[a as usize].bounds.hit(o, inv, tmax);
                let tb = self.binary[b as usize].bounds.hit(o, inv, tmax);
                let (near, far, tn, tf) = if ta <= tb { (a, b, ta, tb) } else { (b, a, tb, ta) };
                if tn != f32::INFINITY {
                    if tf != f32::INFINITY && sp < 64 {
                        stack[sp] = far;
                        sp += 1;
                    }
                    at = near;
                    continue;
                }
            }
            loop {
                if sp == 0 {
                    return tmax;
                }
                sp -= 1;
                let c = stack[sp];
                if self.binary[c as usize].bounds.hit(o, inv, tmax) != f32::INFINITY {
                    at = c;
                    break;
                }
            }
        }
    }

    /// The original binary nearest-hit traversal, for curve meshes.
    #[inline]
    fn traverse_binary_leaves(&self, o: Vec3, d: Vec3, mut tmax: f32, leaf: &mut impl FnMut(u32, u32, f32) -> f32) -> f32 {
        let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
        let mut stack = [0u32; 64];
        let mut sp = 0usize;
        if self.binary[0].bounds.hit(o, inv, tmax) == f32::INFINITY {
            return tmax;
        }
        let mut at = 0u32;
        loop {
            let n = &self.binary[at as usize];
            if n.count > 0 {
                let r = leaf(n.first, n.count, tmax);
                if r < 0.0 {
                    return r;
                }
                tmax = r;
            } else {
                let (a, b) = (n.first, n.first + 1);
                let ta = self.binary[a as usize].bounds.hit(o, inv, tmax);
                let tb = self.binary[b as usize].bounds.hit(o, inv, tmax);
                let (near, far, tn, tf) = if ta <= tb { (a, b, ta, tb) } else { (b, a, tb, ta) };
                if tn != f32::INFINITY {
                    if tf != f32::INFINITY && sp < 64 {
                        stack[sp] = far;
                        sp += 1;
                    }
                    at = near;
                    continue;
                }
            }
            loop {
                if sp == 0 {
                    return tmax;
                }
                sp -= 1;
                let c = stack[sp];
                if self.binary[c as usize].bounds.hit(o, inv, tmax) != f32::INFINITY {
                    at = c;
                    break;
                }
            }
        }
    }

    /// The original binary any-hit traversal, preserving curve order and transparent accumulation.
    #[inline]
    fn traverse_binary_all(&self, o: Vec3, d: Vec3, tmax: f32, leaf: &mut impl FnMut(u32, u32) -> bool) -> bool {
        let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
        let mut stack = [0u32; 64];
        let mut sp = 0usize;
        if self.binary[0].bounds.hit(o, inv, tmax) == f32::INFINITY {
            return false;
        }
        let mut at = 0u32;
        loop {
            let n = &self.binary[at as usize];
            if n.count > 0 {
                if !leaf(n.first, n.count) {
                    return true;
                }
            } else {
                let (a, b) = (n.first, n.first + 1);
                let ta = self.binary[a as usize].bounds.hit(o, inv, tmax);
                let tb = self.binary[b as usize].bounds.hit(o, inv, tmax);
                let (near, far, tn, tf) = if ta <= tb { (a, b, ta, tb) } else { (b, a, tb, ta) };
                if tn != f32::INFINITY {
                    if tf != f32::INFINITY && sp < 64 {
                        stack[sp] = far;
                        sp += 1;
                    }
                    at = near;
                    continue;
                }
            }
            loop {
                if sp == 0 {
                    return false;
                }
                sp -= 1;
                let c = stack[sp];
                if self.binary[c as usize].bounds.hit(o, inv, tmax) != f32::INFINITY {
                    at = c;
                    break;
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum CRef {
    Node(u32),
    Leaf(u32),
}

struct Collapse<'a> {
    bin: &'a [BNode],
    nodes: Vec<Node>,
    leaves: Vec<Leaf>,
}

impl Collapse<'_> {
    fn push_node(&mut self, mut node: Node, split: usize, used: usize) {
        node.set_meta(split, used);
        self.nodes.push(node);
    }

    fn make_leaf(&mut self, first: u32, count: u32) -> CRef {
        let i = self.leaves.len() as u32;
        self.leaves.push(Leaf { first, count });
        CRef::Leaf(i)
    }

    fn collapse_ref(&mut self, bi: u32) -> CRef {
        let n = self.bin[bi as usize];
        if n.count > 0 {
            return self.make_leaf(n.first, n.count);
        }
        CRef::Node(self.collapse_node(bi))
    }

    /// A binary node becomes one four-wide node. Its two binary children are expanded one level, so an inner child
    /// contributes its two children directly; that keeps the four-way node full without changing which primitives
    /// share a subtree. A node whose binary child is a leaf keeps that leaf as one child.
    fn collapse_node(&mut self, bi: u32) -> u32 {
        let n = self.bin[bi as usize];
        let mut groups = [(0u32, CRef::Leaf(0)); 4];
        let mut m = 0usize;
        let mut split = 0usize;
        for (ci, child) in [n.first, n.first + 1].into_iter().enumerate() {
            let c = self.bin[child as usize];
            if c.count > 0 {
                groups[m] = (child, self.make_leaf(c.first, c.count));
                m += 1;
            } else {
                for gc in [c.first, c.first + 1] {
                    groups[m] = (gc, self.collapse_ref(gc));
                    m += 1;
                }
            }
            if ci == 0 {
                split = m;
            }
        }
        let mut node = Node::default();
        for (slot, &(gbi, r)) in groups[..m].iter().enumerate() {
            let b = self.bin[gbi as usize].bounds;
            let child = match r {
                CRef::Node(i) => i,
                CRef::Leaf(i) => LEAF_BIT | i,
            };
            node.set(slot, b, child);
        }
        self.push_node(node, split, m);
        (self.nodes.len() - 1) as u32
    }
}

fn build_binary(bounds: &[Aabb]) -> (Vec<BNode>, Vec<u32>) {
    let n = bounds.len();
    let prims: Vec<Prim> = bounds.iter().map(|b| Prim { b: *b, c: b.center() }).collect();
    let mut order: Vec<u32> = (0..n as u32).collect();
    let mut nodes = Vec::with_capacity(2 * n);
    nodes.push(BNode::default());
    let mut stack = vec![(0usize, 0usize, n)];
    while let Some((ni, start, end)) = stack.pop() {
        let mut b = Aabb::EMPTY;
        let mut cb = Aabb::EMPTY;
        for &i in &order[start..end] {
            b = b.join(&prims[i as usize].b);
            cb.grow(prims[i as usize].c);
        }
        nodes[ni].bounds = b;
        let count = end - start;
        let split = if count <= 2 { None } else { best_split(&prims, &order[start..end], &b, &cb) };
        let leaf_cost = count as f32;
        let median = |order: &mut [u32]| {
            let ext = cb.max - cb.min;
            let axis = if ext.x >= ext.y && ext.x >= ext.z {
                0
            } else if ext.y >= ext.z {
                1
            } else {
                2
            };
            let s = &mut order[start..end];
            let h = s.len() / 2;
            s.select_nth_unstable_by(h, |a, b| prims[*a as usize].c[axis].total_cmp(&prims[*b as usize].c[axis]));
            start + h
        };
        let mid = match split {
            Some((axis, pos, cost)) if cost < leaf_cost || count > MAX_LEAF => {
                let s = &mut order[start..end];
                let mut l = 0;
                for k in 0..s.len() {
                    if prims[s[k] as usize].c[axis] < pos {
                        s.swap(k, l);
                        l += 1;
                    }
                }
                if l == 0 || l == s.len() { if count > MAX_LEAF { median(&mut order) } else { end } } else { start + l }
            }
            _ if count > MAX_LEAF => median(&mut order),
            _ => end,
        };
        if mid == end {
            nodes[ni].first = start as u32;
            nodes[ni].count = count as u32;
            continue;
        }
        let left = nodes.len();
        nodes.push(BNode::default());
        nodes.push(BNode::default());
        nodes[ni].first = left as u32;
        nodes[ni].count = 0;
        stack.push((left + 1, mid, end));
        stack.push((left, start, mid));
    }
    (nodes, order)
}

#[inline]
fn safe_inv(x: f32) -> f32 {
    if x.abs() < 1e-30 { 1e30f32.copysign(x) } else { 1.0 / x }
}

fn best_split(prims: &[Prim], ids: &[u32], _b: &Aabb, cb: &Aabb) -> Option<(usize, f32, f32)> {
    let ext = cb.max - cb.min;
    let mut best: Option<(usize, f32, f32)> = None;
    for axis in 0..3 {
        if ext[axis] <= 1e-12 {
            continue;
        }
        let mut bins = [(Aabb::EMPTY, 0u32); BINS];
        let scale = BINS as f32 / ext[axis];
        for &i in ids {
            let p = &prims[i as usize];
            let k = (((p.c[axis] - cb.min[axis]) * scale) as usize).min(BINS - 1);
            bins[k].0 = bins[k].0.join(&p.b);
            bins[k].1 += 1;
        }
        let mut right_area = [0.0f32; BINS];
        let mut right_count = [0u32; BINS];
        let (mut rb, mut rc) = (Aabb::EMPTY, 0);
        for k in (1..BINS).rev() {
            rb = rb.join(&bins[k].0);
            rc += bins[k].1;
            right_area[k] = rb.area();
            right_count[k] = rc;
        }
        let (mut lb, mut lc) = (Aabb::EMPTY, 0);
        for k in 0..BINS - 1 {
            lb = lb.join(&bins[k].0);
            lc += bins[k].1;
            if lc == 0 || right_count[k + 1] == 0 {
                continue;
            }
            let cost = lb.area() * lc as f32 + right_area[k + 1] * right_count[k + 1] as f32;
            if best.is_none_or(|b| cost < b.2) {
                best = Some((axis, cb.min[axis] + (k + 1) as f32 / scale, cost));
            }
        }
    }
    // Relative to the parent's area, with the cost of one traversal step.
    let area = _b.area().max(1e-30);
    best.map(|(a, p, c)| (a, p, 0.5 + c / area))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nearest_box() {
        let boxes: Vec<Aabb> = (0..100).map(|i| Aabb { min: Vec3::new(i as f32 * 2.0, 0.0, 0.0), max: Vec3::new(i as f32 * 2.0 + 1.0, 1.0, 1.0) }).collect();
        let bvh = Bvh::build(&boxes);
        let mut hit = None;
        bvh.traverse(Vec3::new(-5.0, 0.5, 0.5), Vec3::X, 1e30, |p, tmax| {
            let t = boxes[p as usize].hit(Vec3::new(-5.0, 0.5, 0.5), Vec3::new(1.0, 1e30, 1e30), tmax);
            if t < tmax {
                hit = Some(p);
                t
            } else {
                tmax
            }
        });
        assert_eq!(hit, Some(0));
        let mut b2 = bvh.clone();
        let moved: Vec<Aabb> = boxes.iter().map(|b| Aabb { min: b.min + Vec3::Y * 3.0, max: b.max + Vec3::Y * 3.0 }).collect();
        b2.refit(&moved);
        assert!((b2.bounds().min.y - 3.0).abs() < 1e-6);
    }

    fn reference_all(bin: &[BNode], o: Vec3, d: Vec3, tmax: f32) -> Vec<(u32, u32)> {
        let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
        let mut out = Vec::new();
        if bin.is_empty() || bin[0].bounds.hit(o, inv, tmax) == f32::INFINITY {
            return out;
        }
        let mut stack = [0u32; 64];
        let mut sp = 0usize;
        let mut at = 0u32;
        loop {
            let n = bin[at as usize];
            if n.count > 0 {
                out.push((n.first, n.count));
            } else {
                let (a, b) = (n.first, n.first + 1);
                let ta = bin[a as usize].bounds.hit(o, inv, tmax);
                let tb = bin[b as usize].bounds.hit(o, inv, tmax);
                let (near, far, tn, tf) = if ta <= tb { (a, b, ta, tb) } else { (b, a, tb, ta) };
                if tn != f32::INFINITY {
                    if tf != f32::INFINITY && sp < 64 {
                        stack[sp] = far;
                        sp += 1;
                    }
                    at = near;
                    continue;
                }
            }
            loop {
                if sp == 0 {
                    return out;
                }
                sp -= 1;
                let c = stack[sp];
                if bin[c as usize].bounds.hit(o, inv, tmax) != f32::INFINITY {
                    at = c;
                    break;
                }
            }
        }
    }

    #[test]
    fn four_wide_order_matches_the_binary_tree() {
        let mut h = 0x7f4a_7c15u32;
        let mut next = || {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            h as f32 / u32::MAX as f32
        };
        for _ in 0..12 {
            let n = 50 + (next() * 600.0) as usize;
            let boxes: Vec<Aabb> = (0..n)
                .map(|_| {
                    let c = Vec3::new(next() * 12.0 - 6.0, next() * 12.0 - 6.0, next() * 12.0 - 6.0);
                    let s = Vec3::new(next() * 1.0 + 0.01, next() * 1.0 + 0.01, next() * 1.0 + 0.01);
                    Aabb { min: c - s, max: c + s }
                })
                .collect();
            let (bin, _) = build_binary(&boxes);
            let bvh = Bvh::build_curve(&boxes);
            for _ in 0..300 {
                let dir = Vec3::new(next() * 2.0 - 1.0, next() * 2.0 - 1.0, next() * 2.0 - 1.0).normalize();
                let o = dir * 30.0;
                let target = Vec3::new(next() * 10.0 - 5.0, next() * 10.0 - 5.0, next() * 10.0 - 5.0);
                let d = (target - o).normalize();
                let tmax = 1e30;
                let want = reference_all(&bin, o, d, tmax);
                let mut got = Vec::new();
                bvh.traverse_all(o, d, tmax, |first, count| {
                    got.push((first, count));
                    true
                });
                assert_eq!(got, want, "{o:?} {d:?}");
            }
        }
    }

    fn reference_nearest_leaves(bin: &[BNode], o: Vec3, d: Vec3, tmax: f32, leaf: &mut impl FnMut(u32, u32, f32) -> f32) -> Vec<(u32, u32)> {
        let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
        let mut out = Vec::new();
        if bin.is_empty() || bin[0].bounds.hit(o, inv, tmax) == f32::INFINITY {
            return out;
        }
        let mut tm = tmax;
        let mut stack = [0u32; 64];
        let mut sp = 0usize;
        let mut at = 0u32;
        loop {
            let n = bin[at as usize];
            if n.count > 0 {
                out.push((n.first, n.count));
                tm = leaf(n.first, n.count, tm);
                if tm < 0.0 {
                    return out;
                }
            } else {
                let (a, b) = (n.first, n.first + 1);
                let ta = bin[a as usize].bounds.hit(o, inv, tm);
                let tb = bin[b as usize].bounds.hit(o, inv, tm);
                let (near, far, tn, tf) = if ta <= tb { (a, b, ta, tb) } else { (b, a, tb, ta) };
                if tn != f32::INFINITY {
                    if tf != f32::INFINITY && sp < 64 {
                        stack[sp] = far;
                        sp += 1;
                    }
                    at = near;
                    continue;
                }
            }
            loop {
                if sp == 0 {
                    return out;
                }
                sp -= 1;
                let c = stack[sp];
                if bin[c as usize].bounds.hit(o, inv, tm) != f32::INFINITY {
                    at = c;
                    break;
                }
            }
        }
    }

    #[test]
    fn four_wide_nearest_order_matches_the_binary_tree() {
        let mut h = 0x2545_f491u32;
        let mut next = || {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            h as f32 / u32::MAX as f32
        };
        for _ in 0..12 {
            let n = 50 + (next() * 600.0) as usize;
            let boxes: Vec<Aabb> = (0..n)
                .map(|_| {
                    let c = Vec3::new(next() * 12.0 - 6.0, next() * 12.0 - 6.0, next() * 12.0 - 6.0);
                    let s = Vec3::new(next() * 1.0 + 0.01, next() * 1.0 + 0.01, next() * 1.0 + 0.01);
                    Aabb { min: c - s, max: c + s }
                })
                .collect();
            let (bin, _) = build_binary(&boxes);
            let bvh = Bvh::build_curve(&boxes);
            for _ in 0..300 {
                let dir = Vec3::new(next() * 2.0 - 1.0, next() * 2.0 - 1.0, next() * 2.0 - 1.0).normalize();
                let o = dir * 30.0;
                let target = Vec3::new(next() * 10.0 - 5.0, next() * 10.0 - 5.0, next() * 10.0 - 5.0);
                let d = (target - o).normalize();
                let tmax = 1e30;
                let mut fake = |first: u32, _count: u32, tm: f32| {
                    let t = 0.001 + (first as f32 * 0.37).sin().abs() * 0.02;
                    if t < tm { t } else { tm }
                };
                let want = reference_nearest_leaves(&bin, o, d, tmax, &mut fake);
                let mut got = Vec::new();
                bvh.traverse_leaves(o, d, tmax, |first, count, tm| {
                    got.push((first, count));
                    fake(first, count, tm)
                });
                assert_eq!(got, want, "{o:?} {d:?}");
            }
        }
    }

    #[test]
    fn four_wide_box_test_matches_scalar_lanes() {
        let mut h = 0xdead_beefu32;
        let mut next = || {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            h as f32 / u32::MAX as f32
        };
        for _ in 0..2000 {
            let boxes: Vec<Aabb> = (0..4)
                .map(|_| {
                    let c = Vec3::new(next() * 10.0 - 5.0, next() * 10.0 - 5.0, next() * 10.0 - 5.0);
                    let s = Vec3::new(next() * 2.0 + 0.01, next() * 2.0 + 0.01, next() * 2.0 + 0.01);
                    Aabb { min: c - s, max: c + s }
                })
                .collect();
            let mut node = Node::default();
            for (i, b) in boxes.iter().enumerate() {
                node.set(i, *b, i as u32);
            }
            for _ in 0..20 {
                let o = Vec3::new(next() * 14.0 - 7.0, next() * 14.0 - 7.0, next() * 14.0 - 7.0);
                // Exact zeros and tiny directions exercise safe_inv and the grazing tolerance.
                let mut d = Vec3::new(next() * 2.0 - 1.0, next() * 2.0 - 1.0, next() * 2.0 - 1.0);
                if next() < 0.2 {
                    d.x = 0.0;
                }
                if next() < 0.2 {
                    d.y = 0.0;
                }
                let d = d.normalize();
                let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
                let tmax = next() * 20.0;
                let (tn, mask) = node.hit(o, inv, tmax);
                let ta = tn.to_array();
                for i in 0..4 {
                    let want = boxes[i].hit(o, inv, tmax);
                    let got = mask & (1 << i) != 0;
                    assert_eq!(got, want != f32::INFINITY, "lane {i} {o:?} {d:?} {tmax}");
                    if got {
                        assert_eq!(ta[i].to_bits(), want.to_bits(), "entry {i} {o:?} {d:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn four_wide_traversal_finds_the_nearest_box() {
        let mut h = 0x51ed_270bu32;
        let mut next = || {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            h as f32 / u32::MAX as f32
        };
        let boxes: Vec<Aabb> = (0..900)
            .map(|_| {
                let c = Vec3::new(next() * 20.0 - 10.0, next() * 20.0 - 10.0, next() * 20.0 - 10.0);
                let s = Vec3::new(next() * 0.8 + 0.05, next() * 0.8 + 0.05, next() * 0.8 + 0.05);
                Aabb { min: c - s, max: c + s }
            })
            .collect();
        let bvh = Bvh::build(&boxes);
        for _ in 0..20_000 {
            let dir = Vec3::new(next() * 2.0 - 1.0, next() * 2.0 - 1.0, next() * 2.0 - 1.0).normalize();
            let o = dir * 40.0;
            let target = Vec3::new(next() * 16.0 - 8.0, next() * 16.0 - 8.0, next() * 16.0 - 8.0);
            let d = (target - o).normalize();
            let inv = Vec3::new(safe_inv(d.x), safe_inv(d.y), safe_inv(d.z));
            let mut best: Option<(f32, u32)> = None;
            bvh.traverse(o, d, 1e30, |p, tm| {
                let t = boxes[p as usize].hit(o, inv, tm);
                if t < tm && best.map_or(true, |(bt, bp)| t < bt || (t == bt && p < bp)) {
                    best = Some((t, p));
                }
                best.map_or(tm, |(bt, _)| bt)
            });
            let mut want: Option<(f32, u32)> = None;
            for (p, b) in boxes.iter().enumerate() {
                let t = b.hit(o, inv, 1e30);
                if t != f32::INFINITY && want.map_or(true, |(bt, bp)| t < bt || (t == bt && (p as u32) < bp)) {
                    want = Some((t, p as u32));
                }
            }
            assert_eq!(best.map(|x| x.1), want.map(|x| x.1), "{o:?} {d:?} best {best:?} want {want:?}");
            if let (Some(a), Some(b)) = (best, want) {
                assert_eq!(a.0.to_bits(), b.0.to_bits());
            }
        }
    }

    #[test]
    fn four_wide_leaves_cover_every_primitive_once() {
        let boxes: Vec<Aabb> = (0..1000)
            .map(|i| {
                let x = (i % 37) as f32;
                let y = (i % 11) as f32;
                Aabb { min: Vec3::new(x, y, 0.0), max: Vec3::new(x + 0.5, y + 0.5, 1.0) }
            })
            .collect();
        let bvh = Bvh::build(&boxes);
        let mut seen = vec![false; boxes.len()];
        for l in &bvh.leaves {
            for k in l.first..l.first + l.count {
                let p = bvh.order[k as usize] as usize;
                assert!(!seen[p]);
                seen[p] = true;
            }
        }
        assert!(seen.iter().all(|&s| s));
        assert!(bvh.nodes.len() < boxes.len());
    }
}
