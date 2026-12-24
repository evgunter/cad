//! Review probes of `topo::draft_faces`. Never merged.
#![allow(clippy::all, clippy::pedantic, dead_code, unused, warnings)]
use geom_core::{Angle, Band, Point2, Point3, Real, Tol, UnitVec3, Vec3};
use std::collections::BTreeMap;
use sweep::blend::build::fillet_edges;
use sweep::test_support::{corners, extruded, finished, sketch_at, sketch_from_axes};
use topo::{Body, Draft, DraftError, EdgeKey, FaceKey, NeutralPlane, VertexKey, draft_faces};
type D = <f64 as topo::AtRestPolicy>::Finished;
type P = Point3<f64>;
type V = Vec3<f64>;
const DEG: f64 = core::f64::consts::PI / 180.0;
fn tol() -> Tol {
    Tol::witness()
}
fn ring(p: &[(f64, f64)]) -> profile::ProfileLoop<f64> {
    profile::test_support::bulge_loop(corners::<f64>(p))
}
fn rect(x: (f64, f64), y: (f64, f64)) -> [(f64, f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}
fn slab(l: &[&[(f64, f64)]], z: (f64, f64)) -> Body<f64> {
    extruded(
        sketch_at(z.0),
        l.iter().map(|l| ring(l)).collect(),
        z.1 - z.0,
        tol(),
    )
}
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    slab(&[&rect(x, y)], z)
}
/// profile in (x,z), extruded over y.
fn side(p: &[(f64, f64)], y: (f64, f64)) -> Body<f64> {
    // normal = u x w = x × z = -y
    let o = Point3::new(0.0, y.1, 0.0);
    extruded(
        sketch_from_axes(o, Vec3::unit_x(), Vec3::unit_z(), tol()),
        vec![ring(p)],
        y.1 - y.0,
        tol(),
    )
}
fn rest(b: Body<f64>) -> D {
    finished("op", b, tol())
}
fn try_less(a: Body<f64>, b: Body<f64>) -> Option<Body<f64>> {
    let r = topo::subtract(&rest(a), &rest(b), tol()).ok()?;
    let x: &Body<f64> = &r.body()?.body;
    Some(x.clone())
}
fn less(a: Body<f64>, b: Body<f64>) -> Body<f64> {
    try_less(a, b).expect("cut")
}
fn try_plus(a: Body<f64>, b: Body<f64>) -> Option<Body<f64>> {
    let r = topo::union(&rest(a), &rest(b), tol()).ok()?;
    let x: &Body<f64> = &r.body()?.body;
    Some(x.clone())
}
fn plus(a: Body<f64>, b: Body<f64>) -> Body<f64> {
    try_plus(a, b).expect("union")
}
fn unit(v: V) -> UnitVec3<f64> {
    UnitVec3::new(v, "t", Band::linear(tol()).unwrap()).unwrap()
}
fn dr(pull: V, o: P, n: V, a: f64) -> Draft<f64> {
    Draft {
        pull: unit(pull),
        neutral: NeutralPlane {
            origin: o,
            normal: unit(n),
        },
        angle: Angle::radians(a),
    }
}
fn lvl(z: f64, a: f64) -> Draft<f64> {
    dr(Vec3::unit_z(), Point3::new(0., 0., z), Vec3::unit_z(), a)
}

#[derive(Clone)]
struct F {
    key: FaceKey,
    n: V,
    o: P,
    surf: String,
    loops: Vec<Vec<VertexKey>>,
}
#[derive(Clone)]
struct M {
    rev: bool,
    flips: Vec<String>,
    faces: Vec<F>,
    at: BTreeMap<VertexKey, P>,
    edges: Vec<(EdgeKey, VertexKey, VertexKey)>,
}
fn model(b: &Body<f64>) -> M {
    let mut faces = vec![];
    for (k, f) in b.faces() {
        let Some(p) = topo::face_normal::face_plane(b, k) else {
            continue;
        };
        let loops = topo::test_support::meeting::cycles_of(b, k)
            .into_iter()
            .map(|c| {
                c.into_iter()
                    .map(|h| b.get_half_edge(h).unwrap().start)
                    .collect()
            })
            .collect();
        faces.push(F {
            key: k,
            n: p.normal,
            o: p.origin,
            surf: format!("{:?}", f.surface),
            loops,
        });
    }
    let mut edges = vec![];
    for (e, r) in b.edges() {
        let h = r.he_plus;
        edges.push((
            e,
            b.get_half_edge(h).unwrap().start,
            b.half_edge_end(h).unwrap(),
        ));
    }
    M {
        rev: false,
        flips: vec![],
        faces,
        at: b.vertex_points().collect(),
        edges,
    }
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = self.0 ^ (self.0 >> 33);
        ((x.wrapping_mul(0xff51afd7ed558ccd) >> 11) as f64) / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, k: usize) -> usize {
        (self.u() * k as f64) as usize % k
    }
}
impl M {
    fn wind(&self, x: P, r: V) -> i32 {
        let mut t = 0i32;
        for f in &self.faces {
            let d = r.dot(f.n);
            let s = (f.o - x).dot(f.n) / d;
            if s <= 0.0 {
                continue;
            }
            let p = x + r * s;
            let u = if f.n.x.abs() < 0.6 {
                Vec3::unit_x()
            } else {
                Vec3::unit_y()
            };
            let a = f.n.cross(u);
            let a = a * (1.0 / a.norm());
            let b = f.n.cross(a);
            let mut w = 0i32;
            for l in &f.loops {
                for i in 0..l.len() {
                    let (p0, p1) = (self.at[&l[i]] - p, self.at[&l[(i + 1) % l.len()]] - p);
                    let (x0, y0, x1, y1) = (p0.dot(a), p0.dot(b), p1.dot(a), p1.dot(b));
                    if (y0 <= 0.0) != (y1 <= 0.0) {
                        let c = x0 * y1 - x1 * y0;
                        if y0 <= 0.0 {
                            if c > 0.0 {
                                w += 1
                            }
                        } else if c < 0.0 {
                            w -= 1
                        }
                    }
                }
            }
            t += w * if d > 0.0 { 1 } else { -1 };
        }
        t
    }
    /// a face whose loops wind other than 0 or 1 about a point of its plane.
    fn badface(&self, g: &mut Rng, n: usize) -> bool {
        for f in &self.faces {
            let u = if f.n.x.abs() < 0.6 {
                Vec3::unit_x()
            } else {
                Vec3::unit_y()
            };
            let a = f.n.cross(u);
            let a = a * (1.0 / a.norm());
            let b = f.n.cross(a);
            let q: Vec<(usize, usize, f64, f64)> = f
                .loops
                .iter()
                .enumerate()
                .flat_map(|(i, l)| {
                    l.iter()
                        .map(move |v| (i, v))
                        .enumerate()
                        .map(|(j, (i, v))| {
                            (i, j, (self.at[v] - f.o).dot(a), (self.at[v] - f.o).dot(b))
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            let sz = q
                .iter()
                .map(|x| (x.2 - q[0].2).hypot(x.3 - q[0].3))
                .fold(0.0, f64::max);
            for _ in 0..n {
                let s = sz * 10f64.powf(g.r(-4., 0.));
                let c = q[g.n(q.len())];
                let c2 = q[g.n(q.len())];
                let k = g.u();
                let p = (
                    c.2 * k + c2.2 * (1. - k) + g.r(-s, s),
                    c.3 * k + c2.3 * (1. - k) + g.r(-s, s),
                );
                let mut w = 0;
                for (i, l) in f.loops.iter().enumerate() {
                    let r: Vec<_> = q.iter().filter(|x| x.0 == i).collect();
                    for j in 0..l.len() {
                        let (p0, p1) = (r[j], r[(j + 1) % l.len()]);
                        let (x0, y0, x1, y1) = (p0.2 - p.0, p0.3 - p.1, p1.2 - p.0, p1.3 - p.1);
                        if (y0 <= 0.0) != (y1 <= 0.0) {
                            let c = x0 * y1 - x1 * y0;
                            if y0 <= 0.0 {
                                if c > 0.0 {
                                    w += 1
                                }
                            } else if c < 0.0 {
                                w -= 1
                            }
                        }
                    }
                }
                if w != 0 && w != 1 {
                    return true;
                }
            }
        }
        false
    }
    /// an edge through the inside of a face it shares no vertex with, or whose touch is no vertex.
    fn pierced(&self) -> Option<String> {
        for f in &self.faces {
            let u = if f.n.x.abs() < 0.6 {
                Vec3::unit_x()
            } else {
                Vec3::unit_y()
            };
            let a = f.n.cross(u);
            let a = a * (1.0 / a.norm());
            let b = f.n.cross(a);
            for (e, x, y) in &self.edges {
                if f.loops.iter().any(|l| l.contains(x) || l.contains(y)) {
                    continue;
                }
                let (p, q) = (self.at[x], self.at[y]);
                let (d0, d1) = ((p - f.o).dot(f.n), (q - f.o).dot(f.n));
                if d0 * d1 >= 0.0 {
                    continue;
                }
                let h = p + (q - p) * (d0 / (d0 - d1));
                let mut w = 0;
                for l in &f.loops {
                    for i in 0..l.len() {
                        let (p0, p1) = (self.at[&l[i]] - h, self.at[&l[(i + 1) % l.len()]] - h);
                        let (x0, y0, x1, y1) = (p0.dot(a), p0.dot(b), p1.dot(a), p1.dot(b));
                        if (y0 <= 0.0) != (y1 <= 0.0) {
                            let c = x0 * y1 - x1 * y0;
                            if y0 <= 0.0 {
                                if c > 0.0 {
                                    w += 1
                                }
                            } else if c < 0.0 {
                                w -= 1
                            }
                        }
                    }
                }
                if w != 0 {
                    if d0.abs().min(d1.abs()) > 1e-7 {
                        return Some(format!(
                            "pierce {e:?} {} d {:e}",
                            f.key,
                            d0.abs().min(d1.abs())
                        ));
                    }
                }
            }
            let ar: Vec<f64> = f
                .loops
                .iter()
                .map(|l| {
                    (0..l.len())
                        .map(|i| {
                            (self.at[&l[i]] - f.o)
                                .cross(self.at[&l[(i + 1) % l.len()]] - f.o)
                                .dot(f.n)
                        })
                        .sum::<f64>()
                })
                .collect();
            if ar.iter().filter(|x| **x > 0.0).count() != 1 {
                return Some(format!("inverted {} area {ar:?}", f.key));
            }
            // sides of the face crossing, exactly
            let s: Vec<(VertexKey, VertexKey)> = f
                .loops
                .iter()
                .flat_map(|l| (0..l.len()).map(move |i| (l[i], l[(i + 1) % l.len()])))
                .collect();
            let xy = |v: &VertexKey| ((self.at[v] - f.o).dot(a), (self.at[v] - f.o).dot(b));
            let t = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
                (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
            };
            for i in 0..s.len() {
                for j in 0..i {
                    let (p, q, r, v) = (s[i].0, s[i].1, s[j].0, s[j].1);
                    if p == r || p == v || q == r || q == v {
                        continue;
                    }
                    let (p, q, r, v) = (xy(&p), xy(&q), xy(&r), xy(&v));
                    let (l, m) = (
                        ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt(),
                        ((v.0 - r.0).powi(2) + (v.1 - r.1).powi(2)).sqrt(),
                    );
                    if t(p, q, r) * t(p, q, v) < 0.0 && t(r, v, p) * t(r, v, q) < 0.0 {
                        let d = (t(p, q, r) / l)
                            .abs()
                            .min((t(p, q, v) / l).abs())
                            .min((t(r, v, p) / m).abs())
                            .min((t(r, v, q) / m).abs());
                        if d > 1e-7 {
                            return Some(format!("sides {} depth {d:e}", f.key));
                        }
                    }
                }
            }
        }
        None
    }
    fn vol(&self) -> f64 {
        let c = self.at.values().next().copied().unwrap();
        self.faces
            .iter()
            .map(|f| {
                let mut a = Vec3::new(0., 0., 0.);
                for l in &f.loops {
                    let q = self.at[&l[0]];
                    for i in 1..l.len() - 1 {
                        a = a + (self.at[&l[i]] - q).cross(self.at[&l[i + 1]] - q);
                    }
                }
                0.5 * a.dot(f.n) * (f.o - c).dot(f.n)
            })
            .sum::<f64>()
            / 3.0
    }
    /// windings other than 0 and 1 found at sampled points.
    fn bad(&self, g: &mut Rng, n: usize) -> Option<(P, i32)> {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in self.at.values() {
            for (i, c) in [p.x, p.y, p.z].into_iter().enumerate() {
                lo[i] = lo[i].min(c);
                hi[i] = hi[i].max(c)
            }
        }
        let sz = (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max);
        let pts: Vec<P> = self.at.values().copied().collect();
        for k in 0..n {
            let x = match k % 3 {
                0 => Point3::new(g.r(lo[0], hi[0]), g.r(lo[1], hi[1]), g.r(lo[2], hi[2])),
                1 => {
                    let s = sz * 10f64.powf(g.r(-4.0, -1.0));
                    pts[g.n(pts.len())] + Vec3::new(g.r(-s, s), g.r(-s, s), g.r(-s, s))
                }
                _ => {
                    let f = &self.faces[g.n(self.faces.len())];
                    let l = &f.loops[g.n(f.loops.len())];
                    let s = sz * 10f64.powf(g.r(-4.0, -1.0));
                    let q = self.at[&l[g.n(l.len())]].mid(self.at[&l[g.n(l.len())]]);
                    q + Vec3::new(g.r(-s, s), g.r(-s, s), g.r(-s, s))
                }
            };
            let w = self.wind(x, Vec3::new(g.r(-1., 1.), g.r(-1., 1.), g.r(0.3, 1.)));
            if w != 0 && w != 1 {
                // confirm with two other rays
                let w2 = self.wind(x, Vec3::new(g.r(-1., 1.), g.r(0.3, 1.), g.r(-1., 1.)));
                let w3 = self.wind(x, Vec3::new(g.r(0.3, 1.), g.r(-1., 1.), g.r(-1., 1.)));
                if w2 == w && w3 == w {
                    return Some((x, w));
                }
            }
        }
        None
    }
    /// The independent draft. Err: why there is none.
    fn drafted(&self, walls: &[FaceKey], d: &Draft<f64>) -> Result<M, String> {
        let (p, m, o) = (d.pull.get(), d.neutral.normal.get(), d.neutral.origin);
        let a = d.angle.get();
        let mut out = self.clone();
        for f in &mut out.faces {
            if !walls.contains(&f.key) {
                continue;
            }
            let t = f.n.cross(m);
            if t.norm() < 1e-9 {
                return Err("parallel".into());
            }
            let t = t * (1.0 / t.norm());
            // pivot point: solve n.x=n.o, m.x=m.o, t.x=t.o
            let e = m - f.n * f.n.dot(m);
            let piv = f.o + e * ((o - f.o).dot(m) / e.dot(m));
            // scan by bisect: rotate n about t by phi so n'.p = sin a, nearest.
            let g = t.cross(f.n);
            // n(phi) = n cos + g sin ; n.p cos + g.p sin = sin a
            let (c, s) = (f.n.dot(p), g.dot(p));
            let r = c.hypot(s);
            if r < a.sin().abs() {
                return Err("steep".into());
            }
            let base = s.atan2(c);
            let q = (a.sin() / r).acos();
            let mut best = f64::MAX;
            for cand in [base + q, base - q] {
                let mut x = cand;
                while x > core::f64::consts::PI {
                    x -= 2.0 * core::f64::consts::PI
                }
                while x < -core::f64::consts::PI {
                    x += 2.0 * core::f64::consts::PI
                }
                if x.abs() < best.abs() {
                    best = x
                }
            }
            f.n = f.n * best.cos() + g * best.sin();
            f.o = piv;
        }
        for (v, at) in out.at.iter_mut() {
            let fs: Vec<&F> = out
                .faces
                .iter()
                .filter(|f| f.loops.iter().any(|l| l.contains(v)))
                .collect();
            if !fs.iter().any(|f| walls.contains(&f.key)) {
                continue;
            }
            let mut b: Option<(f64, P)> = None;
            for i in 0..fs.len() {
                for j in 0..i {
                    for k in 0..j {
                        let (a, bb, c) = (fs[i], fs[j], fs[k]);
                        let det = a.n.dot(bb.n.cross(c.n));
                        if det.abs() < 1e-7 || b.is_some_and(|x| x.0 >= det.abs()) {
                            continue;
                        }
                        let (da, db, dc) =
                            (a.n.dot(a.o - *at), bb.n.dot(bb.o - *at), c.n.dot(c.o - *at));
                        b = Some((
                            det.abs(),
                            *at + (bb.n.cross(c.n) * da
                                + c.n.cross(a.n) * db
                                + a.n.cross(bb.n) * dc)
                                * (1.0 / det),
                        ));
                    }
                }
            }
            let Some((_, q)) = b else {
                return Err("corner none".into());
            };
            for f in &fs {
                if (q - f.o).dot(f.n).abs() > 1e-7 {
                    return Err("corner splits".into());
                }
            }
            *at = q;
        }
        for &(e, a, b) in &self.edges {
            let old = self.at[&b] - self.at[&a];
            let now = out.at[&b] - out.at[&a];
            if now.norm() < 1e-7 {
                return Err(format!("edge {e:?} zero"));
            }
            // forward by face sides: tangent = na x nb keeps orientation
            let fs: Vec<usize> = (0..self.faces.len())
                .filter(|&i| {
                    self.faces[i].loops.iter().any(|l| {
                        (0..l.len()).any(|k| {
                            let (x, y) = (l[k], l[(k + 1) % l.len()]);
                            (x, y) == (a, b) || (x, y) == (b, a)
                        })
                    })
                })
                .collect();
            if fs.len() == 2 {
                let (t0, t1) = (
                    self.faces[fs[0]].n.cross(self.faces[fs[1]].n),
                    out.faces[fs[0]].n.cross(out.faces[fs[1]].n),
                );
                if (t0.dot(old) > 0.0) != (t1.dot(now) > 0.0) {
                    out.rev = true;
                    out.flips.push(format!(
                        "{e:?} faces {} {} chord cos {:.3} dihedral {:.4} -> {:.4}",
                        out.faces[fs[0]].key,
                        out.faces[fs[1]].key,
                        old.dot(now) / old.norm() / now.norm(),
                        t0.dot(old) / old.norm(),
                        t1.dot(now) / now.norm()
                    ));
                }
            }
        }
        Ok(out)
    }
}
fn tag(e: &DraftError<f64>) -> String {
    let s = format!("{e:?}");
    let c = s.find(|c: char| !c.is_alphanumeric()).unwrap_or(s.len());
    let mut t = s[..c].to_string();
    for k in [
        "Sweep",
        "Interference",
        "Pivot",
        "Corner",
        "NoPoint",
        "Splits",
    ] {
        if s[c..].contains(k) {
            t += "/";
            t += k;
        }
    }
    t
}
/// (door tag, oracle)
fn probe(
    name: &str,
    op: &D,
    walls: &[FaceKey],
    d: Draft<f64>,
    g: &mut Rng,
    say: bool,
) -> (String, String) {
    let m = model(op);
    assert!(m.bad(g, 600).is_none(), "{name}: operand");
    let want = m.drafted(walls, &d);
    let oracle = match &want {
        Err(e) => e.clone(),
        Ok(w) => {
            if let Some(x) = w.pierced() {
                x
            } else {
                match w.bad(g, 6000) {
                    None => {
                        if w.badface(g, 1500) {
                            "facewinding".into()
                        } else {
                            if w.rev {
                                format!("valid-rev {:?}", w.flips)
                            } else {
                                "valid".into()
                            }
                        }
                    }
                    Some((p, k)) => format!("winding {k} at {p:?}"),
                }
            }
        }
    };
    let got = draft_faces(op, walls, d, tol());
    let door = match &got {
        Err(e) => tag(e),
        Ok(out) => {
            let r = model(&out.body);
            let mut s = String::from("Ok");
            if let Some((p, k)) = r.bad(g, 6000) {
                s += &format!(" WRONG winding {k} at {p:?}");
            }
            if let Some(x) = r.pierced() {
                s += " WRONG ";
                s += &x;
            }
            if topo::FinishedBody::records(&out.body).len() == 0 {
                if let Err(e) = topo::validate_pseudomanifold(&out.body, &Default::default(), tol())
                {
                    s += &format!(" CENSUS {:.200}", format!("{e:?}"));
                }
            }
            if r.badface(g, 1500) {
                s += " WRONG face loops";
            }
            if let Ok(w) = &want {
                let off =
                    r.at.iter()
                        .map(|(k, p)| (*p - w.at[k]).norm())
                        .fold(0.0, f64::max);
                if off > 1e-6 {
                    s += &format!(" OFF {off}");
                }
            }
            let v = topo::mass_properties(
                &out.body,
                tol(),
                topo::test_support::pinned_resolution(tol()),
            )
            .map(|v| v.enclosure.volume);
            match v {
                Ok(v) => {
                    let q = r.vol();
                    let c = 0.5 * (v.lo() + v.hi());
                    if (c - q).abs() > 1e-6 * q.abs().max(1.0) {
                        s += &format!(" VOL {c} vs {q}")
                    }
                }
                Err(e) => s += &format!(" NOVOL {e:?}"),
            }
            for f in &r.faces {
                let w = m.faces.iter().find(|x| x.key == f.key).unwrap();
                if walls.contains(&f.key) {
                    if (f.n.dot(d.pull.get()) - d.angle.get().sin()).abs() > 1e-9 {
                        s += " ANGLE"
                    }
                } else if format!("{:?}{:?}", f.n, f.o) != format!("{:?}{:?}", w.n, w.o) {
                    s += " MOVED-UNSELECTED"
                }
            }
            s
        }
    };
    if std::env::var("DUMP").is_ok_and(|k| name.contains(&k)) {
        println!("DUMP {name} {d:?}");
        let out = got
            .as_ref()
            .ok()
            .map(|o| model(&o.body))
            .or(want.as_ref().ok().cloned());
        for f in &m.faces {
            println!(
                " face {} drafted={} n=({:.4},{:.4},{:.4}) surf {}",
                f.key,
                walls.contains(&f.key),
                f.n.x,
                f.n.y,
                f.n.z,
                f.surf
            );
            for l in &f.loops {
                println!("   loop");
                for v in l {
                    let p = m.at[v];
                    let q = out.as_ref().map_or(p, |o| o.at[v]);
                    println!(
                        "     {v} ({:.6},{:.6},{:.6}) -> ({:.6},{:.6},{:.6})",
                        p.x, p.y, p.z, q.x, q.y, q.z
                    );
                }
            }
        }
    }
    if say {
        println!("{name}: door={door} oracle={oracle}");
        if let Err(e) = &got {
            println!("    {}", e.render(geom_brep::recourse::Reading::Build));
        }
    }
    (door, oracle)
}
use geom_core::test_support::RawEnds as _;
fn sides(op: &Body<f64>) -> Vec<FaceKey> {
    model(op)
        .faces
        .iter()
        .filter(|f| f.n.z.abs() < 0.9)
        .map(|f| f.key)
        .collect()
}
fn at(op: &Body<f64>, n: [f64; 3], p: [f64; 3]) -> FaceKey {
    let (n, p) = (Vec3::new(n[0], n[1], n[2]), Point3::new(p[0], p[1], p[2]));
    let n = n * (1.0 / n.norm());
    model(op)
        .faces
        .iter()
        .find(|f| (f.n - n).norm() < 1e-6 && (p - f.o).dot(f.n).abs() < 1e-6)
        .expect("face")
        .key
}
include!("rdraft_poses.rs");
include!("rdraft_fuzz.rs");
include!("rdraft_curved.rs");
