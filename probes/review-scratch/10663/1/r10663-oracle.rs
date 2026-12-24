use super::*;
use super::super::r10663 as mt;

type V = [f64; 3];
type Sector = (Surface<Interval>, Boundary);
const SHARED: [(usize, usize); 2] = [(1, 0), (0, 1)];
fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn mul(a: V, k: f64) -> V { [a[0] * k, a[1] * k, a[2] * k] }
fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V) -> f64 { dot(a, a).sqrt() }
fn rot(v: V, k: V, t: f64) -> V {
    let (s, c) = t.sin_cos();
    add(add(mul(v, c), mul(cross(k, v), s)), mul(k, dot(k, v) * (1.0 - c)))
}
struct R(u64);
impl R {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn l(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn s(&mut self) -> f64 { if self.f() < 0.5 { -1.0 } else { 1.0 } }
    fn u(&mut self) -> V {
        loop {
            let v = [self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)];
            let l = len(v);
            if l > 0.1 && l < 1.0 { return mul(v, 1.0 / l); }
        }
    }
}

/// A sector: o its vertex, n normal, d1 round to d2 ccw by `turn` rad. `pins` moves
/// each rim's line off its vertices in the plane (k1's, k2's).
struct Sec { o: V, n: V, d1: V, d2: V, turn: f64, s: Sector }
fn sector(o: V, n: V, d1: V, turn: f64, (k1, k2): (u64, u64), pins: [f64; 2]) -> Sec {
    let d2 = rot(d1, n, turn);
    let v3 = |[x, y, z]: V| Vec3::new(iv0(x), iv0(y), iv0(z));
    let p3 = |[x, y, z]: V| Point3::new(iv0(x), iv0(y), iv0(z));
    let rim = |key: u64, d: V, plus: bool, pin: f64| {
        let off = mul(cross(n, d), pin);
        Rim {
            stated: None,
            key: edge(key),
            arc: Some(run_edge(chord_segment(
                p3(add(o, off)),
                p3(add(add(o, off), mul(d, 4.0))),
            ))),
            ends: [vertex(1), vertex(key + 100)],
            uses: vec![Use { plus, image: None, iso: None, curve: None }],
            ..Rim::bare()
        }
    };
    let b = Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![rim(k2, d2, false, pins[1]), rim(k1, d1, true, pins[0])],
        vertices: BTreeMap::from([
            (vertex(1), p3(o)),
            (vertex(k1 + 100), p3(add(o, mul(d1, 4.0)))),
            (vertex(k2 + 100), p3(add(o, mul(d2, 4.0)))),
        ]),
        extent: None,
        walk: None,
        facts: None,
    }
    .with_runs()
    .with_vertex_runs(&[vertex(1)]);
    Sec {
        o, n, d1, d2, turn,
        s: (Surface::Plane { frame: geom::Frame::new(p3(o), v3(n), v3(d1)) }, b),
    }
}
impl Sec {
    fn chart(&self, p: V) -> [f64; 2] {
        let w = sub(p, self.o);
        [dot(w, self.d1), dot(w, cross(self.n, self.d1))]
    }
    fn at(&self, c: [f64; 2]) -> V {
        add(self.o, add(mul(self.d1, c[0]), mul(cross(self.n, self.d1), c[1])))
    }
    fn holds(&self, p: V) -> bool {
        let c = self.chart(p);
        c[1].atan2(c[0]).rem_euclid(core::f64::consts::TAU) <= self.turn
    }
    /// Distance to the nearer rim.
    fn deep(&self, p: V) -> f64 {
        let w = sub(p, self.o);
        [self.d1, self.d2]
            .iter()
            .map(|&d| len(sub(w, mul(d, dot(w, d).clamp(0.0, 4.0)))))
            .fold(f64::INFINITY, f64::min)
    }
    fn cell(&self, r: &mut R) -> ((f64, f64), (f64, f64)) {
        let (a, b) = (r.l(1e-4, 0.5), r.l(1e-4, 0.5));
        let h = a.min(b) + a.max(b) * 0.3;
        // about the vertex, by the vertex or off it near a rim.
        let c = match (r.f() * 3.0) as u32 {
            0 => [r.r(-a, a) * 0.95, r.r(-b, b) * 0.95],
            1 => [r.r(-2.0 * h, 2.0 * h), r.r(-2.0 * h, 2.0 * h)],
            _ => {
                let d = if r.f() < 0.5 { self.d1 } else { self.d2 };
                let c = self.chart(add(self.o, mul(d, r.r(0.0, 1.5) * h)));
                [c[0] + r.r(-a, a), c[1] + r.r(-b, b)]
            }
        };
        ((c[0] - a, c[0] + a), (c[1] - b, c[1] + b))
    }
    fn local(&self, (u, v): ((f64, f64), (f64, f64))) -> Local {
        let c = self.at([0.5 * (u.0 + u.1), 0.5 * (v.0 + v.1)]);
        let rad = 0.5 * (u.1 - u.0).hypot(v.1 - v.0) * 1.0001 + 1e-5;
        let w = sub(c, self.o);
        let to = |d: V| len(sub(w, mul(d, dot(w, d).clamp(0.0, 4.0))));
        Local {
            // rim 0 is d2's
            edges: [(0, self.d2), (1, self.d1)].iter().filter(|(_, d)| to(*d) <= rad).map(|(i, _)| *i).collect(),
            vertices: if len(w) <= rad { vec![vertex(1)] } else { vec![] },
        }
    }
}
fn inside(c: [f64; 2], (u, v): ((f64, f64), (f64, f64))) -> bool {
    u.0 <= c[0] && c[0] <= u.1 && v.0 <= c[1] && c[1] <= v.1
}

#[test]
#[ignore]
fn oracle() {
    let eps = Tol::witness().eps();
    let n: u64 = std::env::var("N").ok().and_then(|n| n.parse().ok()).unwrap_or(200_000);
    let mut r = R(std::env::var("SEED").ok().and_then(|n| n.parse().ok()).unwrap_or(1));
    // by class: [asked, certified, new, worst gap, worst deep in-plane, worst deep, > eps deep]
    let mut t: BTreeMap<String, [f64; 7]> = BTreeMap::new();
    let mut worst: BTreeMap<String, (f64, String)> = BTreeMap::new();
    for i in 0..n {
        let turn = r.r(3.0, 357.0).to_radians();
        let (n0, a0) = (r.u(), r.u());
        let d0 = { let c = cross(n0, a0); mul(c, 1.0 / len(c)) };
        let o = if r.f() < 0.5 { [0.0; 3] } else { mul(r.u(), r.r(0.0, 3.0)) };
        let pinned = r.f() < 0.25;
        let mut pin = || if pinned { r.s() * r.r(0.5, 0.95) * eps } else { 0.0 };
        let (pf, pg) = ([pin(), pin()], [pin(), pin()]);
        let kind = ["exact", "slide", "turn", "both", "lift", "tilt", "all"][(r.f() * 7.0) as usize];
        let mag = |r: &mut R| if r.f() < 0.5 { r.r(0.05, 1.2) * eps } else { r.l(0.5, 1e7) * eps };
        let (mut og, mut ng, mut dg) = (o, n0, d0);
        if matches!(kind, "slide" | "both" | "all") {
            let a = r.r(0.0, 7.0);
            og = add(og, mul(rot(d0, n0, a), mag(&mut r)));
        }
        if matches!(kind, "turn" | "both" | "all") {
            let a = r.s() * mag(&mut r) / 4.0;
            dg = rot(dg, n0, a);
        }
        if matches!(kind, "lift" | "all") { og = add(og, mul(n0, r.s() * mag(&mut r))); }
        if matches!(kind, "tilt" | "all") {
            let ax = match (r.f() * 3.0) as u32 { 0 => d0, 1 => rot(d0, n0, turn), _ => rot(d0, n0, r.r(0.0, 7.0)) };
            let a = r.s() * mag(&mut r) / 4.0;
            ng = rot(ng, ax, a); dg = rot(dg, ax, a);
        }
        // the filler's own angle a little off too, sometimes
        let tg = if matches!(kind, "turn" | "both") && r.f() < 0.5 { turn + r.s() * mag(&mut r) / 4.0 } else { turn };
        // f from turn round to the full turn (its complement), g fills [0, turn].
        let f = sector(o, n0, rot(d0, n0, turn), core::f64::consts::TAU - turn, (1, 2), pf);
        let g = sector(og, ng, dg, tg, (2, 1), pg);
        let (cf, cg) = (f.cell(&mut r), g.cell(&mut r));
        let (lf, lg) = (f.local(cf), g.local(cg));
        let near = Near::of(&Shared { edges: SHARED.to_vec(), vertices: vec![vertex(1), vertex(101), vertex(102)] }, &lf, &lg);
        if near.edges.len() < 2 { continue; }
        let (x, y) = (cell_keyed(1, &f.s, &lf, cf.0, cf.1), cell_keyed(2, &g.s, &lg, cg.0, cg.1));
        let none = FacePoses::default();
        let ask = |m: &'static str| {
            mt::set(m);
            matches!(departure(&x, &y, &near, band(), true, (&none, &none)), Outcome::Certified { .. })
        };
        let (on, off) = (ask(""), ask("off"));
        assert!(on || !off);
        let key = format!("{kind}{}{}", if pinned { "+pins" } else { "" }, if on && !off { " NEW" } else if on { " old" } else { " no" });
        let e = t.entry(key.clone()).or_default();
        e[0] += 1.0;
        if !on { continue; }
        e[1] += 1.0;
        let gap = [
            len(sub(f.o, g.o)),
            len(sub(add(f.o, mul(f.d2, 4.0)), add(g.o, mul(g.d1, 4.0)))),
            len(sub(add(f.o, mul(f.d1, 4.0)), add(g.o, mul(g.d2, 4.0)))),
        ].into_iter().fold(0.0, f64::max) / eps;
        e[3] = e[3].max(gap);
        // The true rims with pins: the pinned lines are what each face's rim is.
        let mut deep = 0.0_f64;
        let coplanar = matches!(kind, "exact" | "slide" | "turn" | "both");
        let both = |p: V| inside(f.chart(p), cf) && inside(g.chart(p), cg);
        if coplanar {
            for k in 0..=400 {
                let s = f64::from(k) / 400.0 * 1.6;
                for (a, b, pa) in [(&f, &g, pf), (&g, &f, pg)] {
                    for (d, q) in [(a.d1, pa[0]), (a.d2, pa[1])] {
                        // pins sign: rim moved along n x d; inward for d1, outward for d2
                        let p = add(add(a.o, mul(cross(a.n, d), q)), mul(d, s));
                        if both(p) && b.holds(p) {
                            // depth past b's own (pinned) rims
                            let w = sub(p, b.o);
                            let pb = if core::ptr::eq(b, &f) { pf } else { pg };
                            let dep = [(b.d1, pb[0], 1.0), (b.d2, pb[1], -1.0)].iter().filter(|(e, _, _)| dot(w, *e) >= 0.0)
                                .map(|&(e, q, sg)| sg * (dot(w, cross(b.n, e)) - q)).fold(len(w), f64::min);
                            deep = deep.max(dep);
                        }
                    }
                }
            }
        } else {
            let l = cross(f.n, g.n);
            if len(l) > 1e-15 {
                let l1 = mul(l, 1.0 / len(l));
                // a point on both planes nearest f.o
                let m = cross(l1, f.n);
                let k = dot(sub(g.o, f.o), g.n) / dot(m, g.n);
                let q = add(f.o, mul(m, k));
                for k in -800..=800 {
                    let p = add(q, mul(l1, f64::from(k) / 800.0 * 1.6));
                    if both(p) && f.holds(p) && g.holds(p) { deep = deep.max(f.deep(p).min(g.deep(p))); }
                }
            }
        }
        let deep = deep / eps;
        e[4] = e[4].max(deep);
        if deep > 1.0 { e[6] += 1.0; }
        let w = worst.entry(key).or_insert((0.0, String::new()));
        if deep > w.0 {
            *w = (deep, format!("case {i} turn {:.1} gap {gap:.3} cells {cf:?} {cg:?}", turn.to_degrees()));
        }
        if on && !off && gap > 1.0 + 1e-3 { println!("GAP {key_} {gap} deep {deep}", key_ = kind); }
    }
    println!("class: asked certified worst-vertex-gap/eps worst-depth/eps n(depth>eps)");
    for (k, e) in &t { println!("{k:16} {:8} {:8} {:8.3} {:10.3} {:6}", e[0], e[1], e[3], e[4], e[6]); }
    for (k, (d, w)) in &worst { if *d > 1.0 { println!("WORST {k}: {d:.3} {w}"); } }
}
