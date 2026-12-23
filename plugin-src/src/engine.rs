//! Measuring engine. The same method as the Rhino version: same welding, border, sign and statistics rules, one thread.
//! Positive distance: the reference lies outside the test item, so the test item is missing material.
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default, Clone, Copy)]
pub struct Fx(u64);
impl Hasher for Fx {
    fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
    fn write(&mut self, b: &[u8]) { for &x in b { self.write_u64(x as u64) } }
    fn write_u32(&mut self, x: u32) { self.write_u64(x as u64) }
    fn write_i64(&mut self, x: i64) { self.write_u64(x as u64) }
    fn write_u64(&mut self, x: u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95); }
}
type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;
type V3 = [f64; 3];
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn len(a: V3) -> f64 { dot(a, a).sqrt() }
fn wide(p: [f32; 3]) -> V3 { [p[0] as f64, p[1] as f64, p[2] as f64] }
fn key(p: [f32; 3]) -> [u32; 3] { [(p[0] + 0.0).to_bits(), (p[1] + 0.0).to_bits(), (p[2] + 0.0).to_bits()] }

/// Plain triangles, with the source object of each one.
#[derive(Default, Clone)]
pub struct Soup { pub v: Vec<[f32; 3]>, pub n: Vec<[f32; 3]>, pub t: Vec<[u32; 3]>, pub part: Vec<u16>, pub facing: Vec<i8> }

/// Reads binary STL data piece by piece, joining corners at the same position within each object.
pub struct StlReader { pub soup: Soup, seen: Map<[u32; 3], u32>, rest: Vec<u8>, header: usize, left: u32, part: u16 }
impl StlReader {
    pub fn new() -> Self { StlReader { soup: Soup::default(), seen: Map::default(), rest: vec![], header: 0, left: 0, part: 0 } }
    pub fn push(&mut self, data: &[u8]) -> Result<(), String> {
        let mut d = data;
        if self.header < 84 {
            let k = d.len().min(84 - self.header); self.rest.extend_from_slice(&d[..k]); self.header += k; d = &d[k..];
            if self.header < 84 { return Ok(()); }
            self.left = u32::from_le_bytes(self.rest[80..84].try_into().unwrap()); self.rest.clear();
            self.soup.t.reserve(self.left as usize); self.soup.v.reserve(self.left as usize / 2 + 3);
        }
        if !self.rest.is_empty() {
            let k = d.len().min(50 - self.rest.len()); self.rest.extend_from_slice(&d[..k]); d = &d[k..];
            if self.rest.len() < 50 { return Ok(()); }
            let r = std::mem::take(&mut self.rest); self.triangle(&r)?;
        }
        let whole = d.len() / 50 * 50; for r in d[..whole].chunks_exact(50) { self.triangle(r)?; }
        self.rest.extend_from_slice(&d[whole..]); Ok(())
    }
    fn triangle(&mut self, r: &[u8]) -> Result<(), String> {
        if self.left == 0 { return Err("the STL file is longer than it says".into()); }
        self.left -= 1; let mut t = [0u32; 3];
        for k in 0..3 {
            let f = |q: usize| f32::from_le_bytes(r[12 + 12 * k + 4 * q..16 + 12 * k + 4 * q].try_into().unwrap()); let p = [f(0), f(1), f(2)];
            if !p.iter().all(|x| x.is_finite()) { return Err("the STL file holds a corner that is not a number".into()); }
            let next = self.soup.v.len() as u32; let id = *self.seen.entry(key(p)).or_insert(next); if id == next { self.soup.v.push(p); } t[k] = id;
        }
        self.soup.t.push(t); self.soup.part.push(self.part); Ok(())
    }
    /// Finish one object; another STL file may follow.
    pub fn end_object(&mut self) -> Result<(), String> {
        if self.header < 84 || self.left != 0 || !self.rest.is_empty() { return Err("the STL file is not a complete binary STL file".into()); }
        self.seen = Map::default(); self.header = 0; self.part += 1; Ok(())
    }
    pub fn finish(self) -> Soup {
        let mut s = self.soup; s.n = normals(&s.v, &s.t); let parts = self.part as usize; s.facing = vec![0; parts];
        for p in 0..parts { s.facing[p] = facing(&s, p as u16); } s
    }
}

pub fn normals(v: &[[f32; 3]], t: &[[u32; 3]]) -> Vec<[f32; 3]> {
    let mut n = vec![[0f64; 3]; v.len()];
    for q in t { let (a, b, c) = (wide(v[q[0] as usize]), wide(v[q[1] as usize]), wide(v[q[2] as usize])); let x = cross(sub(b, a), sub(c, a)); for &i in q { for k in 0..3 { n[i as usize][k] += x[k]; } } }
    n.iter().map(|&x| { let l = len(x); let l = if l == 0.0 { 1.0 } else { l }; [(x[0] / l) as f32, (x[1] / l) as f32, (x[2] / l) as f32] }).collect()
}

/// +1 when a closed object's faces point outward, -1 inward, 0 when it is open and so has no inside.
fn facing(s: &Soup, part: u16) -> i8 {
    let t: Vec<[u32; 3]> = s.t.iter().zip(&s.part).filter(|(_, &p)| p == part).map(|(t, _)| *t).filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).collect();
    if t.is_empty() || twins(s.v.len(), &t).iter().any(|&x| x == NONE) { return 0; }
    let o = wide(s.v[t[0][0] as usize]); let vol: f64 = t.iter().map(|q| { let p = |k: usize| sub(wide(s.v[q[k] as usize]), o); dot(p(0), cross(p(1), p(2))) }).sum();
    if vol < 0.0 { -1 } else { 1 }
}

impl Soup {
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]); for p in &self.v { for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } } (lo, hi)
    }
    pub fn diagonal(&self) -> f64 { if self.v.is_empty() { return 0.0; } let (a, b) = self.bounds(); len(sub(wide(b), wide(a))) }

    /// Split long edges so colours and statistics describe large flat triangles too.
    pub fn refine(mut self, max_edge: f64, max_tris: usize) -> Soup {
        let m2 = max_edge * max_edge; let long = |v: &Vec<[f32; 3]>, a: u32, b: u32| { let d = sub(wide(v[a as usize]), wide(v[b as usize])); dot(d, d) > m2 };
        for _ in 0..14 {
            if self.t.len() >= max_tris { break; }
            if !self.t.iter().any(|t| long(&self.v, t[0], t[1]) || long(&self.v, t[1], t[2]) || long(&self.v, t[2], t[0])) { break; }
            let mut mid: Map<u64, u32> = Map::default(); let mut nt = Vec::with_capacity(self.t.len() + 1024); let mut np = Vec::with_capacity(self.t.len() + 1024);
            for i in 0..self.t.len() {
                let [mut a, mut b, mut c] = self.t[i]; let p = self.part[i];
                let mut m = |a: u32, b: u32| -> u32 {
                    if !long(&self.v, a, b) { return NONE; }
                    let k = ((a.min(b) as u64) << 32) | a.max(b) as u64; if let Some(&x) = mid.get(&k) { return x; }
                    let id = self.v.len() as u32; let (p, q) = (self.v[a as usize], self.v[b as usize]); self.v.push([(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5, (p[2] + q[2]) * 0.5]);
                    let (p, q) = (wide(self.n[a as usize]), wide(self.n[b as usize])); let s = [p[0] + q[0], p[1] + q[1], p[2] + q[2]]; let l = len(s); let l = if l < 1e-12 { 1.0 } else { l };
                    self.n.push([(s[0] / l) as f32, (s[1] / l) as f32, (s[2] / l) as f32]); mid.insert(k, id); id
                };
                let (mut ab, mut bc, ca) = (m(a, b), m(b, c), m(c, a)); let mut add = |t: [u32; 3]| { nt.push(t); np.push(p); };
                match (ab != NONE) as u8 + (bc != NONE) as u8 + (ca != NONE) as u8 {
                    0 => add([a, b, c]),
                    3 => { add([a, ab, ca]); add([ab, b, bc]); add([ca, bc, c]); add([ab, bc, ca]); }
                    1 => { if bc != NONE { (a, b, c, ab) = (b, c, a, bc); } else if ca != NONE { (a, b, c, ab) = (c, a, b, ca); } add([a, ab, c]); add([ab, b, c]); }
                    _ => { if ab == NONE { (a, b, c, ab, bc) = (b, c, a, bc, ca); } else if bc == NONE { (a, b, c, ab, bc) = (c, a, b, ca, ab); } add([ab, b, bc]); add([a, ab, bc]); add([a, bc, c]); }
                }
            }
            self.t = nt; self.part = np;
        }
        self
    }

    /// One third of the area of the surrounding triangles, per vertex.
    pub fn vertex_areas(&self) -> Vec<f32> {
        let mut a = vec![0f64; self.v.len()];
        for t in &self.t { let p = |k: usize| wide(self.v[t[k] as usize]); let s = len(cross(sub(p(1), p(0)), sub(p(2), p(0)))) / 6.0; for &i in t { a[i as usize] += s; } }
        a.iter().map(|&x| x as f32).collect()
    }
}

const NONE: u32 = u32::MAX;
fn next(h: usize) -> usize { if h % 3 == 2 { h - 2 } else { h + 1 } }
fn corner(t: &[[u32; 3]], h: usize) -> u32 { t[h / 3][h % 3] }

fn twins(vc: usize, t: &[[u32; 3]]) -> Vec<u32> {
    let hc = t.len() * 3; let lo = |h: usize| corner(t, h).min(corner(t, next(h))) as usize; let hi = |h: usize| corner(t, h).max(corner(t, next(h)));
    let mut start = vec![0u32; vc + 1]; for h in 0..hc { start[lo(h) + 1] += 1; } for i in 0..vc { start[i + 1] += start[i]; }
    let mut fill = start.clone(); let mut he = vec![0u32; hc]; for h in 0..hc { let m = lo(h); he[fill[m] as usize] = h as u32; fill[m] += 1; }
    let mut twin = vec![NONE; hc];
    for v in 0..vc {
        let r = &he[start[v] as usize..start[v + 1] as usize];
        for (i, &h) in r.iter().enumerate() {
            if twin[h as usize] != NONE { continue; } let mx = hi(h as usize);
            for (j, &g) in r.iter().enumerate() { if i != j && hi(g as usize) == mx { twin[h as usize] = g / 3; if twin[g as usize] == NONE { twin[g as usize] = h / 3; } break; } }
        }
    }
    twin
}

fn remap(t: &[[u32; 3]], part: &[u16], map: &[u32]) -> (Vec<[u32; 3]>, Vec<u16>) {
    let mut r = Vec::with_capacity(t.len()); let mut p = Vec::with_capacity(t.len());
    for (q, &o) in t.iter().zip(part) { let [a, b, c] = q.map(|i| map[i as usize]); if a != b && b != c && c != a { r.push([a, b, c]); p.push(o); } } (r, p)
}

#[derive(Clone, Copy)]
pub struct Hit { pub dist2: f64, pub at: V3, pub tri: u32, pub feature: u8 }
const MISS: Hit = Hit { dist2: f64::MAX, at: [0.0; 3], tri: NONE, feature: 0 };
#[derive(Clone, Copy)]
struct Node { lo: [f32; 3], hi: [f32; 3], first: u32, count: u32 }

/// Welded triangles with a bounding-volume tree.
pub struct Target { p: Vec<[f32; 3]>, t: Vec<[u32; 3]>, part: Vec<u16>, twin: Vec<u32>, open_edge: Vec<bool>, open_vert: Vec<bool>, vn: Vec<[f32; 3]>, weld: f64, nodes: Vec<Node>, order: Vec<u32> }

impl Target {
    pub fn new(s: &Soup, diag: f64) -> Target {
        let weld = (diag * 2e-6).max(1e-5);
        let (p, t, part) = Self::weld(s, weld); let twin = twins(p.len(), &t);
        let mut g = Target { open_edge: vec![false; t.len() * 3], open_vert: vec![false; p.len()], vn: vec![], nodes: vec![], order: vec![], p, t, part, twin, weld };
        g.mark_borders(); g.vertex_normals(); g.build(); g
    }
    pub fn tri_count(&self) -> usize { self.t.len() }

    // Exact first, then a small tolerance for vertices left on open edges.
    fn weld(s: &Soup, eps: f64) -> (Vec<[f32; 3]>, Vec<[u32; 3]>, Vec<u16>) {
        let mut seen: Map<[u32; 3], u32> = Map::with_capacity_and_hasher(s.v.len(), Default::default()); let mut p: Vec<[f32; 3]> = Vec::with_capacity(s.v.len());
        let map: Vec<u32> = s.v.iter().map(|&q| { let n = p.len() as u32; let id = *seen.entry(key(q)).or_insert(n); if id == n { p.push(q); } id }).collect(); drop(seen);
        let (t, part) = remap(&s.t, &s.part, &map); let twin = twins(p.len(), &t);
        let mut open: Vec<u32> = vec![]; let mut listed: HashSet<u32, BuildHasherDefault<Fx>> = HashSet::default();
        for h in 0..twin.len() { if twin[h] == NONE { for i in [corner(&t, h), corner(&t, next(h))] { if listed.insert(i) { open.push(i); } } } }
        if open.is_empty() { return (p, t, part); }
        let inv = 1.0 / (eps * 2.0); let mut cell: Map<(i64, i64, i64), Vec<u32>> = Map::default(); let mut m2: Vec<u32> = (0..p.len() as u32).collect(); let mut any = false;
        for i in open {
            let q = wide(p[i as usize]); let c = q.map(|x| (x * inv).floor() as i64); let mut found = NONE;
            'near: for a in c[0] - 1..=c[0] + 1 { for b in c[1] - 1..=c[1] + 1 { for d in c[2] - 1..=c[2] + 1 { if let Some(l) = cell.get(&(a, b, d)) { for &j in l { let e = sub(wide(p[j as usize]), q); if dot(e, e) <= eps * eps { found = j; break 'near; } } } } } }
            if found != NONE { m2[i as usize] = found; any = true; } else { cell.entry((c[0], c[1], c[2])).or_default().push(i); }
        }
        if any { let (t, part) = remap(&t, &part, &m2); (p, t, part) } else { (p, t, part) }
    }

    fn edge_len(&self, h: usize) -> f64 { len(sub(wide(self.p[corner(&self.t, h) as usize]), wide(self.p[corner(&self.t, next(h)) as usize]))) }
    // Border loops shorter than about six average edges are cracks, not gaps.
    fn mark_borders(&mut self) {
        let hc = self.t.len() * 3; if hc == 0 { return; } let step = (hc / 100_000).max(1); let (mut sum, mut cnt) = (0.0, 0); let mut h = 0; while h < hc { sum += self.edge_len(h); cnt += 1; h += step; } let tiny = 6.0 * sum / cnt as f64;
        let mut id: Map<u32, usize> = Map::default(); let mut parent: Vec<usize> = vec![]; let mut size: Vec<f64> = vec![];
        fn root(p: &mut [usize], mut i: usize) -> usize { while p[i] != i { p[i] = p[p[i]]; i = p[i]; } i }
        for h in 0..hc {
            if self.twin[h] != NONE { continue; } let l = self.edge_len(h);
            let mut get = |v: u32| *id.entry(v).or_insert_with(|| { parent.push(parent.len()); size.push(0.0); parent.len() - 1 }); let (a, b) = (get(corner(&self.t, h)), get(corner(&self.t, next(h))));
            let (a, b) = (root(&mut parent, a), root(&mut parent, b)); if a != b { parent[b] = a; size[a] += size[b]; } size[a] += l;
        }
        for h in 0..hc { if self.twin[h] == NONE { let (a, b) = (corner(&self.t, h), corner(&self.t, next(h))); let r = root(&mut parent, id[&a]); if size[r] > tiny { self.open_edge[h] = true; self.open_vert[a as usize] = true; self.open_vert[b as usize] = true; } } }
    }

    pub fn face_normal(&self, tri: u32) -> V3 {
        let q = self.t[tri as usize]; let p = |k: usize| wide(self.p[q[k] as usize]); let n = cross(sub(p(1), p(0)), sub(p(2), p(0))); let l = len(n); if l > 1e-30 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0; 3] }
    }
    fn vertex_normals(&mut self) {
        let mut n = vec![[0f64; 3]; self.p.len()];
        for i in 0..self.t.len() {
            let f = self.face_normal(i as u32); let q = self.t[i];
            for k in 0..3 { let p = |j: usize| wide(self.p[q[(k + j) % 3] as usize]); let (u, v) = (sub(p(1), p(0)), sub(p(2), p(0))); let l = (dot(u, u) * dot(v, v)).sqrt(); if l < 1e-30 { continue; } let w = (dot(u, v) / l).clamp(-1.0, 1.0).acos(); for j in 0..3 { n[q[k] as usize][j] += w * f[j]; } }
        }
        self.vn = n.iter().map(|x| [x[0] as f32, x[1] as f32, x[2] as f32]).collect();
    }

    fn build(&mut self) {
        let n = self.t.len(); if n == 0 { return; }
        let c: Vec<[f32; 3]> = self.t.iter().map(|q| { let mut o = [0f32; 3]; for k in 0..3 { o[k] = (self.p[q[0] as usize][k] + self.p[q[1] as usize][k] + self.p[q[2] as usize][k]) / 3.0; } o }).collect();
        let mut order: Vec<u32> = (0..n as u32).collect(); let empty = Node { lo: [f32::MAX; 3], hi: [f32::MIN; 3], first: 0, count: 0 }; let mut nodes = Vec::with_capacity(n); nodes.push(empty);
        let mut todo = vec![(0usize, 0usize, n)];
        while let Some((node, lo, hi)) = todo.pop() {
            let mut b = empty; let (mut cl, mut ch) = ([f32::MAX; 3], [f32::MIN; 3]);
            for &t in &order[lo..hi] { for &v in &self.t[t as usize] { let p = self.p[v as usize]; for k in 0..3 { b.lo[k] = b.lo[k].min(p[k]); b.hi[k] = b.hi[k].max(p[k]); } } let q = c[t as usize]; for k in 0..3 { cl[k] = cl[k].min(q[k]); ch[k] = ch[k].max(q[k]); } }
            if hi - lo <= 4 { b.first = lo as u32; b.count = (hi - lo) as u32; nodes[node] = b; continue; }
            let e = [ch[0] - cl[0], ch[1] - cl[1], ch[2] - cl[2]]; let ax = if e[0] >= e[1] && e[0] >= e[2] { 0 } else if e[1] >= e[2] { 1 } else { 2 };
            let mid = (lo + hi) / 2; order[lo..hi].select_nth_unstable_by(mid - lo, |&a, &b| c[a as usize][ax].total_cmp(&c[b as usize][ax]));
            let child = nodes.len(); b.first = child as u32; nodes[node] = b; nodes.push(empty); nodes.push(empty); todo.push((child + 1, mid, hi)); todo.push((child, lo, mid));
        }
        self.nodes = nodes; self.order = order;
    }
    #[inline]
    fn box2(b: &Node, q: V3) -> f64 { let mut s = 0.0; for k in 0..3 { let (l, h) = (b.lo[k] as f64, b.hi[k] as f64); let d = if q[k] < l { l - q[k] } else if q[k] > h { q[k] - h } else { 0.0 }; s += d * d; } s }

    /// Closest point on one triangle, with the feature it lies on: 0 face, 1..3 edge, 4..6 corner.
    fn tri_closest(&self, tri: u32, p: V3, best: &mut Hit) {
        let t = self.t[tri as usize]; let a = wide(self.p[t[0] as usize]); let ab = sub(wide(self.p[t[1] as usize]), a); let ac = sub(wide(self.p[t[2] as usize]), a); let ap = sub(p, a);
        let (d1, d2) = (dot(ab, ap), dot(ac, ap));
        let (v, w, f) = 'r: {
            if d1 <= 0.0 && d2 <= 0.0 { break 'r (0.0, 0.0, 4); }
            let bp = sub(ap, ab); let (d3, d4) = (dot(ab, bp), dot(ac, bp)); if d3 >= 0.0 && d4 <= d3 { break 'r (1.0, 0.0, 5); }
            let vc = d1 * d4 - d3 * d2; if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { break 'r (d1 / (d1 - d3), 0.0, 1); }
            let cp = sub(ap, ac); let (d5, d6) = (dot(ab, cp), dot(ac, cp)); if d6 >= 0.0 && d5 <= d6 { break 'r (0.0, 1.0, 6); }
            let vb = d5 * d2 - d1 * d6; if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { break 'r (0.0, d2 / (d2 - d6), 3); }
            let va = d3 * d6 - d5 * d4; if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 { let w = (d4 - d3) / ((d4 - d3) + (d5 - d6)); break 'r (1.0 - w, w, 2); }
            let s = 1.0 / (va + vb + vc); (vb * s, vc * s, 0)
        };
        let q = [a[0] + ab[0] * v + ac[0] * w, a[1] + ab[1] * v + ac[1] * w, a[2] + ab[2] * v + ac[2] * w]; let e = sub(p, q); let e = dot(e, e);
        if e < best.dist2 { *best = Hit { dist2: e, at: q, tri, feature: f }; }
    }
    pub fn one_triangle(&self, tri: u32, p: V3) -> f64 { let mut h = MISS; self.tri_closest(tri, p, &mut h); h.dist2 }

    pub fn closest(&self, p: V3, hint: u32) -> Hit {
        let mut best = MISS; if self.t.is_empty() { return best; } if hint != NONE { self.tri_closest(hint, p, &mut best); }
        let mut st = [(0u32, 0f64); 128]; let mut sp = 1; st[0] = (0, Self::box2(&self.nodes[0], p));
        while sp > 0 {
            sp -= 1; let (i, d) = st[sp]; if d >= best.dist2 { continue; } let n = self.nodes[i as usize];
            if n.count > 0 { for j in n.first..n.first + n.count { self.tri_closest(self.order[j as usize], p, &mut best); } continue; }
            let (a, b) = (Self::box2(&self.nodes[n.first as usize], p), Self::box2(&self.nodes[n.first as usize + 1], p));
            let (near, far) = if a <= b { ((n.first, a), (n.first + 1, b)) } else { ((n.first + 1, b), (n.first, a)) };
            if far.1 < best.dist2 { st[sp] = far; sp += 1; } if near.1 < best.dist2 { st[sp] = near; sp += 1; }
        }
        best
    }
    /// The closest point lies on a real border of this mesh, so there is no data beyond it.
    pub fn on_border(&self, h: &Hit) -> bool { match h.feature { 0 => false, f @ 1..=3 => self.open_edge[3 * h.tri as usize + f as usize - 1], f => self.open_vert[self.t[h.tri as usize][f as usize - 4] as usize] } }

    /// A normal that gives the right side even when the closest point is on an edge or corner.
    fn side_normal(&self, h: &Hit, p: V3) -> V3 {
        let n = self.face_normal(h.tri); if h.feature == 0 { return n; }
        if h.feature <= 3 { let o = self.twin[3 * h.tri as usize + h.feature as usize - 1]; if o != NONE { let m = self.face_normal(o); return [n[0] + m[0], n[1] + m[1], n[2] + m[2]]; } }
        else { let v = self.t[h.tri as usize][h.feature as usize - 4] as usize; if self.twin[3 * h.tri as usize + h.feature as usize - 4] != NONE && !self.open_vert[v] { return wide(self.vn[v]); } }
        // Faces that do not share vertices here: combine every distinct face meeting at this point.
        let r = h.dist2.sqrt() + 2.0 * self.weld; let r2 = r * r; let mut s = [0f64; 3]; let mut seen: Vec<V3> = vec![]; let mut st = vec![0u32];
        while let Some(i) = st.pop() {
            let nd = self.nodes[i as usize]; if Self::box2(&nd, p) > r2 { continue; } if nd.count == 0 { st.push(nd.first); st.push(nd.first + 1); continue; }
            for j in nd.first..nd.first + nd.count {
                let tri = self.order[j as usize]; let mut q = MISS; self.tri_closest(tri, p, &mut q); if q.dist2 > r2 { continue; } let e = sub(q.at, h.at); if dot(e, e) > 16.0 * self.weld * self.weld { continue; }
                let f = self.face_normal(tri); if seen.iter().any(|x| dot(*x, f) > 0.999) { continue; } seen.push(f); for k in 0..3 { s[k] += f[k]; }
            }
        }
        if dot(s, s) > 1e-12 { s } else { n }
    }
}

/// Distances for one coloured object.
pub struct Comparison { pub d: Vec<f32>, pub border: Vec<bool>, pub area: Vec<f32> }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side { Scan, Model }

impl Comparison {
    pub fn run(src: &Soup, target: &Target, target_facing: &[i8], side: Side, mut progress: impl FnMut(f64) -> bool) -> Option<Comparison> {
        let n = src.v.len(); let area = src.vertex_areas(); let (mut d, mut border, mut part) = (vec![0f32; n], vec![false; n], vec![0u16; n]); let mut vote = vec![0f64; target_facing.len()]; let mut hint = NONE;
        for i in 0..n {
            if i % 65536 == 0 && !progress(i as f64 / n as f64) { return None; }
            let p = wide(src.v[i]); let h = target.closest(p, hint); if h.tri == NONE { continue; } hint = h.tri;
            let s = dot(sub(p, h.at), target.side_normal(&h, p)); let l = h.dist2.sqrt(); d[i] = if s < 0.0 { -l } else { l } as f32; border[i] = target.on_border(&h); part[i] = target.part[h.tri as usize];
            // Every point votes on which way the target faces; points past its border hardly count.
            vote[part[i] as usize] += if border[i] { 0.01 } else { 1.0 } * area[i] as f64 / (1.0 + l) * dot(target.face_normal(h.tri), wide(src.n[i]));
        }
        let to = if side == Side::Scan { 1.0 } else { -1.0 }; let flip: Vec<f32> = target_facing.iter().zip(&vote).map(|(&f, &v)| if f != 0 { f as f32 } else if v < 0.0 { -1.0 } else { 1.0 }).collect();
        for i in 0..n { d[i] *= flip[part[i] as usize] * to; }
        if side == Side::Scan { border.iter_mut().for_each(|b| *b = false); }
        Some(Comparison { d, border, area })
    }
    pub fn no_data(&self, i: usize, tol: f64) -> bool { self.border[i] && self.d[i].abs() as f64 > tol }
    pub fn stats(&self, k: &Scale) -> Stats {
        let mut s = Stats { min: f64::MAX, max: f64::MIN, ..Default::default() }; let (mut a_in, mut up, mut dn, mut gray, mut far, mut sq) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64); let mut abs: Vec<(f32, f32)> = Vec::with_capacity(self.d.len());
        for i in 0..self.d.len() {
            let (d, a) = (self.d[i] as f64, self.area[i] as f64); if a <= 0.0 { continue; } if self.no_data(i, k.tol) { gray += a; s.max_no_data = s.max_no_data.max(d.abs()); continue; }
            if !k.in_range(d) { far += a; } s.points += 1; if d.abs() <= k.tol { a_in += a } else if d > 0.0 { up += a } else { dn += a } sq += a * d * d; abs.push((d.abs() as f32, a as f32));
            if d < s.min { s.min = d; s.min_at = i; } if d > s.max { s.max = d; s.max_at = i; }
        }
        let used = a_in + up + dn; if used + gray > 0.0 { s.no_data_pct = 100.0 * gray / (used + gray); s.out_of_range_pct = 100.0 * far / (used + gray); }
        if used <= 0.0 { s.min = 0.0; s.max = 0.0; return s; }
        s.in_pct = 100.0 * a_in / used; s.above_pct = 100.0 * up / used; s.below_pct = 100.0 * dn / used; s.rms = (sq / used).sqrt();
        abs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0)); let (mut run, mut half) = (0f64, false); for (d, a) in abs { run += a as f64; if !half && run >= used * 0.5 { s.median = d as f64; half = true; } if run >= used * 0.95 { s.p95 = d as f64; break; } } s
    }
}
#[derive(Default, Debug, Clone)]
pub struct Stats { pub points: usize, pub in_pct: f64, pub above_pct: f64, pub below_pct: f64, pub no_data_pct: f64, pub out_of_range_pct: f64, pub median: f64, pub p95: f64, pub rms: f64, pub min: f64, pub max: f64, pub max_no_data: f64, pub min_at: usize, pub max_at: usize }

pub type Rgb = [u8; 3];
#[derive(Clone, Debug)]
pub struct Scale { pub tol: f64, pub upper: f64, pub lower: f64, pub top: Rgb, pub middle: Rgb, pub bottom: Rgb, pub past_top: Rgb, pub past_bottom: Rgb, pub none: Rgb, pub separate_past: bool }
impl Default for Scale { fn default() -> Self { Scale { tol: 0.25, upper: 1.25, lower: -1.25, top: [240, 85, 95], middle: [85, 200, 100], bottom: [80, 130, 245], past_top: [115, 25, 50], past_bottom: [28, 32, 115], none: [255, 0, 170], separate_past: true } } }
impl Scale {
    pub fn in_range(&self, d: f64) -> bool { d <= self.upper && d >= self.lower }
    pub fn color(&self, d: f64) -> Rgb {
        if d.abs() <= self.tol { return self.middle; } if self.separate_past && !self.in_range(d) { return if d > 0.0 { self.past_top } else { self.past_bottom }; }
        if d > 0.0 { blend(self.middle, self.top, (d - self.tol) / (self.upper - self.tol).max(1e-12)) } else { blend(self.middle, self.bottom, (-d - self.tol) / (-self.lower - self.tol).max(1e-12)) }
    }
}
// Blend around the colour wheel, so green to red passes through yellow and orange instead of brown.
fn blend(p: Rgb, q: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0); let (mut a, mut b) = (hsv(p), hsv(q)); if a[1] < 0.08 { a[0] = b[0]; } if b[1] < 0.08 { b[0] = a[0]; }
    let mut dh = b[0] - a[0]; if dh > 180.0 { dh -= 360.0; } if dh < -180.0 { dh += 360.0; } let h = (a[0] + dh * t + 360.0) % 360.0; let s = a[1] + (b[1] - a[1]) * t; let v = (a[2] + (b[2] - a[2]) * t + 0.16 * (std::f64::consts::PI * t).sin() * a[1].min(b[1])).min(1.0);
    let c = v * s; let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs()); let m = v - c;
    let o = match (h / 60.0) as i32 { 0 => [c, x, 0.0], 1 => [x, c, 0.0], 2 => [0.0, c, x], 3 => [0.0, x, c], 4 => [x, 0.0, c], _ => [c, 0.0, x] }; o.map(|z| (255.0 * (z + m)).round_ties_even() as u8)
}
fn hsv(c: Rgb) -> [f64; 3] {
    let [r, g, b] = c.map(|x| x as f64 / 255.0); let mx = r.max(g).max(b); let d = mx - r.min(g).min(b); let mut h = 0.0; if d > 1e-9 { h = if mx == r { 60.0 * ((g - b) / d % 6.0) } else if mx == g { 60.0 * ((b - r) / d + 2.0) } else { 60.0 * ((r - g) / d + 4.0) }; } [(h + 360.0) % 360.0, if mx <= 0.0 { 0.0 } else { d / mx }, mx]
}

/// Bytes per point in a tile: position, colour, deviation, area, border. A point shared by tiles keeps its area in the first one only.
const POINT: usize = 24;

/// Cut a coloured mesh into neighbouring PLY files of at most `limit` bytes each.
pub fn tiles<E>(s: &Soup, c: &Comparison, k: &Scale, limit: usize, mut write: impl FnMut(usize, Vec<u8>) -> Result<(), E>) -> Result<usize, E> {
    if s.t.is_empty() { return Ok(0); } let (lo, hi) = s.bounds(); let size = ((0..3).map(|i| hi[i] - lo[i]).fold(0f32, f32::max) as f64 / 1023.0).max(1e-9);
    fn spread(mut x: u32) -> u32 { x &= 1023; x = (x | x << 16) & 0x030000FF; x = (x | x << 8) & 0x0300F00F; x = (x | x << 4) & 0x030C30C3; (x | x << 2) & 0x09249249 }
    let mut order: Vec<(u32, u32)> = s.t.iter().enumerate().map(|(i, t)| { let p = s.v[t[0] as usize]; let g = |q: usize| spread(((p[q] - lo[q]) as f64 / size) as u32); (g(0) | g(1) << 1 | g(2) << 2, i as u32) }).collect(); order.sort_unstable();
    let mut local = vec![NONE; s.v.len()]; let mut counted = vec![false; s.v.len()]; let mut used: Vec<u32> = vec![]; let mut tris: Vec<u8> = vec![]; let mut count = 0;
    let mut flush = |used: &mut Vec<u32>, tris: &mut Vec<u8>, local: &mut Vec<u32>| -> Result<(), E> {
        if tris.is_empty() { return Ok(()); }
        let mut o = format!("ply\nformat binary_little_endian 1.0\nelement vertex {}\nproperty float x\nproperty float y\nproperty float z\nproperty uchar red\nproperty uchar green\nproperty uchar blue\nproperty float deviation\nproperty float area\nproperty uchar border\nelement face {}\nproperty list uchar ushort vertex_indices\nend_header\n", used.len(), tris.len() / 7).into_bytes(); o.reserve(used.len() * POINT + tris.len());
        for &i in used.iter() { let i = i as usize; for x in s.v[i] { o.extend_from_slice(&x.to_le_bytes()); } o.extend_from_slice(&c.paint(i, k)); o.extend_from_slice(&c.d[i].to_le_bytes()); o.extend_from_slice(&if counted[i] { 0f32 } else { c.area[i] }.to_le_bytes()); counted[i] = true; o.push(c.border[i] as u8); local[i] = NONE; }
        o.append(tris); used.clear(); write(count, o)?; count += 1; Ok(())
    };
    for (_, i) in order {
        if 500 + POINT * (used.len() + 3) + tris.len() + 7 > limit || used.len() + 3 > 65535 { flush(&mut used, &mut tris, &mut local)?; } tris.push(3);
        for a in s.t[i as usize] { let l = &mut local[a as usize]; if *l == NONE { *l = used.len() as u32; used.push(a); } tris.extend_from_slice(&(*l as u16).to_le_bytes()); }
    }
    flush(&mut used, &mut tris, &mut local)?; Ok(count)
}

/// Where a tile's points start, and how many there are.
fn points(b: &[u8]) -> Option<(usize, usize)> {
    let end = b.windows(11).take(600).position(|w| w == b"end_header\n")? + 11; let head = std::str::from_utf8(&b[..end]).ok()?;
    let n = head.lines().find_map(|l| l.strip_prefix("element vertex "))?.parse().ok()?; (b.len() >= end + n * POINT).then_some((end, n))
}
impl Comparison {
    pub fn empty() -> Self { Comparison { d: vec![], border: vec![], area: vec![] } }
    fn paint(&self, i: usize, k: &Scale) -> Rgb { if self.no_data(i, k.tol) { k.none } else { k.color(self.d[i] as f64) } }
    /// Add a tile's measurements to this one and repaint the tile, without measuring again.
    pub fn repaint(&mut self, b: &mut [u8], k: &Scale) -> bool {
        let Some((at, n)) = points(b) else { return false };
        for p in b[at..at + n * POINT].chunks_exact_mut(POINT) {
            let f = |i: usize| f32::from_le_bytes([p[i], p[i + 1], p[i + 2], p[i + 3]]); let (d, a, e) = (f(15), f(19), p[23] != 0);
            self.d.push(d); self.area.push(a); self.border.push(e); let c = self.paint(self.d.len() - 1, k); p[12..15].copy_from_slice(&c);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn plate(z: f32, n: usize, size: f32) -> Soup {
        let mut s = Soup { facing: vec![0], ..Default::default() }; let w = n as u32 + 1;
        for y in 0..=n { for x in 0..=n { s.v.push([x as f32 * size / n as f32, y as f32 * size / n as f32, z]); s.n.push([0.0, 0.0, 1.0]); } }
        for y in 0..n as u32 { for x in 0..n as u32 { let a = y * w + x; s.t.push([a, a + 1, a + w + 1]); s.t.push([a, a + w + 1, a + w]); } } s.part = vec![0; s.t.len()]; s
    }
    #[test]
    fn plates_half_a_millimetre_apart() {
        let (r, t) = (plate(0.5, 40, 40.0), plate(0.0, 40, 40.0)); let k = Scale::default();
        let c = Comparison::run(&r, &Target::new(&t, 60.0), &t.facing, Side::Scan, |_| true).unwrap(); let s = c.stats(&k); assert!((s.max - 0.5).abs() < 1e-6 && (s.above_pct - 100.0).abs() < 1e-6);
        let c = Comparison::run(&t, &Target::new(&r, 60.0), &r.facing, Side::Model, |_| true).unwrap(); assert!((c.stats(&k).max - 0.5).abs() < 1e-6, "both directions share one sign");
    }
    #[test]
    fn test_item_past_the_reference_has_no_data() {
        let (r, t) = (plate(0.0, 20, 20.0), plate(0.0, 40, 40.0)); let c = Comparison::run(&t, &Target::new(&r, 60.0), &r.facing, Side::Model, |_| true).unwrap();
        let s = c.stats(&Scale::default()); assert!(s.no_data_pct > 70.0 && s.no_data_pct < 76.0, "{}", s.no_data_pct); assert!(s.max.abs() < 1e-6);
    }
    #[test]
    fn tree_finds_the_nearest_triangle() {
        let mut s = plate(0.0, 12, 10.0); for p in &mut s.v { p[2] = (p[0] * 1.3).sin() + (p[1] * 0.7).cos(); } let g = Target::new(&s, 20.0);
        for i in 0..200 { let f = i as f64; let p = [(f * 0.37) % 12.0 - 1.0, (f * 0.73) % 12.0 - 1.0, (f * 0.19) % 4.0 - 2.0]; let best = (0..g.tri_count() as u32).map(|t| g.one_triangle(t, p)).fold(f64::MAX, f64::min); assert!((g.closest(p, NONE).dist2 - best).abs() < 1e-12); }
    }
    #[test]
    fn repainting_gives_the_same_statistics_and_colours() {
        let mut r = plate(0.0, 60, 40.0); for p in &mut r.v { p[2] = p[0] * 0.05 - 1.0; } let t = plate(0.0, 60, 40.0); let k = Scale::default();
        let c = Comparison::run(&r, &Target::new(&t, 60.0), &t.facing, Side::Scan, |_| true).unwrap(); let mut files = vec![]; tiles(&r, &c, &k, 20_000, |_, b| { assert!(b.len() <= 20_000); files.push(b); Ok::<_, ()>(()) }).unwrap(); assert!(files.len() > 3);
        let k2 = Scale { tol: 0.1, top: [1, 2, 3], ..k.clone() }; let (a, mut all) = (c.stats(&k2), Comparison::empty()); for f in &mut files { assert!(all.repaint(f, &k2)); } let b = all.stats(&k2);
        assert!((a.in_pct - b.in_pct).abs() < 1e-3 && (a.rms - b.rms).abs() < 1e-5 && (a.p95 - b.p95).abs() < 0.05, "{a:?} {b:?}");
        let mut again = vec![]; tiles(&r, &c, &k2, 20_000, |_, b| { again.push(b); Ok::<_, ()>(()) }).unwrap(); assert!(files == again);
    }
    #[test]
    fn colours_meet_at_the_limits() { let k = Scale::default(); assert_eq!(k.color(0.2), k.middle); assert_eq!(k.color(1.25), k.top); assert_eq!(k.color(-1.25), k.bottom); assert_eq!(k.color(1.3), k.past_top); assert_eq!(k.color(-9.0), k.past_bottom); }
}
