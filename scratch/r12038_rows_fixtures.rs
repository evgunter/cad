use super::*;
use std::sync::atomic::Ordering::Relaxed;

type V3 = Vec3<f64>;
fn i3(v: V3) -> Vec3<Interval> {
    v.map(iv0)
}
const VX: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Other {
    RulingOnto,
    RulingOff,
    FlatOpposite,
    FlatSame,
    Arc,
}

/// v = c(cos u − 1) + b sin u (+ d at vertex)
#[derive(Clone, Copy, Debug)]
struct Wall2 {
    n: u64,
    c: f64,
    b: f64,
    to: f64,
    up: f64,
    other: Other,
    extra: Option<(f64, f64, f64, bool)>, // u0,u1,v,plus
    second: (f64, f64), // the other arc's (c, b), on the rim's far side
}
std::thread_local! { static NEAR: std::cell::Cell<(f64, u64)> = const { std::cell::Cell::new((0.0, 0)) }; }
impl Wall2 {
    fn g(&self, u: f64) -> f64 {
        // c(cos u-1) = -2c sin^2(u/2)
        self.b * u.sin() - 2.0 * self.c * (u / 2.0).sin().powi(2)
    }
    fn g2(&self, u: f64) -> f64 {
        self.second.1 * u.sin() - 2.0 * self.second.0 * (u / 2.0).sin().powi(2)
    }
    /// Distance to the nearer of the two half arcs, signed by the column's own.
    fn arcs(&self, u: f64, v: f64, r: f64) -> f64 {
        let half = |(c, b): (f64, f64), to: f64| {
            let g = |t: f64| b * t.sin() - 2.0 * c * (t / 2.0).sin().powi(2);
            let clamp = |t: f64| if t * to > 0.0 { t } else { 0.0 };
            let mut t = clamp(u);
            let mut best = (r * (t - u)).hypot(v - g(t));
            for _ in 0..60 {
                let sl = (b * t.cos() - c * t.sin()) / r;
                t = clamp(t + ((u - t) + (v - g(t)) / r * sl) / (1.0 + sl * sl));
                best = best.min((r * (t - u)).hypot(v - g(t)));
            }
            best
        };
        let near = half((self.c, self.b), self.to).min(half(self.second, -self.to));
        let h = if self.to * u >= 0.0 { v - self.g(u) } else { v - self.g2(u) };
        self.up * h.signum() * near
    }
    /// [`Self::margin`] as a distance: a height off the rim, over the rim's
    /// steepness there, and a chart angle times the radius.
    fn metres(&self, u: f64, v: f64, r: f64) -> f64 {
        if self.other == Other::Arc { return self.arcs(u, v, r); }
        let slope = (self.b * u.cos() - self.c * u.sin()) / r;
        // To the rim's nearest point, by Newton from the point's own column, or
        // the tangent line's distance where that is less deep.
        let h = v - self.g(u);
        let mut t = u;
        for _ in 0..60 {
            let sl = (self.b * t.cos() - self.c * t.sin()) / r;
            t += ((u - t) + (v - self.g(t)) / r * sl) / (1.0 + sl * sl);
        }
        let near = (r * (t - u)).hypot(v - self.g(t)).min(h.abs());
        let line = h.abs() / slope.hypot(1.0);
        NEAR.with(|n| { let (w, c) = n.get(); n.set((w.max((near - line).abs()), c + 1)); });
        let over = self.up * h.signum() * near.max(line);
        let t = self.to * u * r;
        match self.other {
            Other::RulingOnto => over.min(t),
            Other::RulingOff => (-t).max(over),
            Other::FlatOpposite => if t >= 0.0 { over } else { self.up * v },
            Other::FlatSame => over.min(-self.up * v).min(t),
            Other::Arc => unreachable!(),
        }
    }
    fn ruling_up(&self) -> f64 {
        if self.other == Other::RulingOff { -self.up } else { self.up }
    }
    /// margin inside the face, negative outside
    fn margin(&self, u: f64, v: f64) -> f64 {
        let over = self.up * (v - self.g(u));
        let t = self.to * u;
        match self.other {
            Other::RulingOnto => over.min(t),
            Other::RulingOff => {
                // complement of {t>=0, over<=0}
                (-t).max(over)
            }
            Other::FlatOpposite => {
                if t >= 0.0 { over } else { self.up * v }
            }
            Other::FlatSame => over.min(-self.up * v).min(t),
            Other::Arc => if t >= 0.0 { over } else { self.up * (v - self.g2(u)) },
        }
    }
    fn bound(&self) -> Boundary {
        let span = if self.to > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) };
        let far = |fwd: bool, key: u64| if fwd { [VX, key] } else { [key, VX] };
        let mut rim = harmonic_rim(
            self.n,
            far(self.to > 0.0, self.n),
            harmonic([0.0, -self.c], 1.0, (self.c, self.b, 0.0)),
            span,
        );
        rim.uses[0].plus = self.up > 0.0;
        let line = |key: u64, ends: [u64; 2], a: (f64, f64), b: (f64, f64), held: Axis, plus| Rim {
            key: edge(key),
            arc: Some(RunEdge::new(
                Curve3::line(origin(), geom_core::UnitVec3::exact_z()),
                (iv0(0.0), iv0(1.0)),
            )),
            ends: ends.map(vertex),
            uses: vec![Use {
                plus,
                image: Some([p2(a), p2(b)]),
                iso: Some(Iso {
                    held,
                    at: iv0(if held == Axis::U { a.0 } else { a.1 }),
                    full: false,
                }),
                curve: None,
            }],
            ..Rim::bare()
        };
        let k = self.n + 1;
        let o = match self.other {
            Other::RulingOnto | Other::RulingOff => {
                let up = self.ruling_up();
                let (lo, hi) = if up > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) };
                line(k, far(up > 0.0, k), (0.0, lo), (0.0, hi), Axis::U,
                    (self.to < 0.0) != (self.other == Other::RulingOff))
            }
            Other::FlatOpposite | Other::FlatSame => {
                let same = self.other == Other::FlatSame;
                let d = if same { self.to } else { -self.to };
                let (lo, hi) = if d > 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) };
                line(k, far(d > 0.0, k), (lo, 0.0), (hi, 0.0), Axis::V, (self.up > 0.0) != same)
            }
            Other::Arc => {
                let mut arc = harmonic_rim(k, far(self.to < 0.0, k),
                    harmonic([0.0, -self.second.0], 1.0, (self.second.0, self.second.1, 0.0)),
                    if self.to < 0.0 { (0.0, 1.0) } else { (-1.0, 0.0) });
                arc.uses[0].plus = self.up > 0.0;
                arc
            }
        };
        let mut edges = vec![rim, o];
        if let Some((u0, u1, v, plus)) = self.extra {
            let mut e = line(self.n + 2, [self.n + 3, self.n + 4], (u0, v), (u1, v), Axis::V, plus);
            e.arc = Some(RunEdge::new(
                Curve3::circle(on_cyl(0.0, v) - Vec3::new(iv0(1.0), iv0(0.0), iv0(0.0)), ez(),
                    geom_core::Size::fixture(iv0(1.0)), ex()),
                (iv0(u0), iv0(u1)),
            ));
            edges.push(e);
        }
        Boundary {
            sense: geom_brep::FaceSense::ALONG,
            edges,
            vertices: core::iter::once((vertex(VX), Point3::new(iv0(1.0), iv0(0.0), iv0(0.0))))
                .chain((self.other == Other::Arc).then(|| [
                    (vertex(self.n), on_cyl(self.to, self.g(self.to))),
                    (vertex(k), on_cyl(-self.to, self.g2(-self.to))),
                ]).into_iter().flatten())
                .chain(self.extra.into_iter().flat_map(|(a, b, v, _)| {
                    [(vertex(self.n + 3), on_cyl(a, v)), (vertex(self.n + 4), on_cyl(b, v))]
                }))
                .collect(),
            facts: Some(Facts::default()),
            ..Boundary::default()
        }
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
    fn s(&mut self) -> f64 {
        if self.f() < 0.5 { -1.0 } else { 1.0 }
    }
    fn small(&mut self) -> f64 {
        // zero, tiny, or order one, signed
        let k = self.f();
        if k < 0.3 { 0.0 } else if k < 0.6 { self.s() * self.log(1e-7, 1e-2) } else { self.r(-1.5, 1.5) }
    }
}

#[derive(Clone, Copy, Debug)]
struct Cyl {
    c: V3,
    a: V3,
    e: V3,
    b: V3,
    r: f64,
}
impl Cyl {
    fn surface(&self) -> Surface<Interval> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(iv0(self.c.x), iv0(self.c.y), iv0(self.c.z)),
                i3(self.a),
                i3(self.e),
            ),
            radius: geom::Radius::fixture(iv0(self.r), Tol::witness()),
        }
    }
}
const V0: V3 = Vec3::new(1.0, 0.0, 0.0);

struct Case {
    cx: Cyl,
    cy: Cyl,
    wx: Wall2,
    wy: Wall2,
    ray: V3,
    parting: V3,
}

/// rims: planes through the vertex, normals n1, n2 square to the ray
fn wall_on(cyl: &Cyl, n: V3, key: u64, ray: V3, up: f64, other: Other) -> (Wall2, V3) {
    let na = n.dot(cyl.a);
    let bb = -cyl.r * n.dot(cyl.b) / na;
    let c = -cyl.r * n.dot(cyl.e) / na;
    let d1 = cyl.b * cyl.r + cyl.a * bb;
    let d2 = cyl.e * -cyl.r - cyl.a * c;
    let t = d1 * (1.0 / d1.norm());
    let k = (d2 - t * d2.dot(t)) * (1.0 / d1.norm_squared());
    let to = if d1.dot(ray) > 0.0 { 1.0 } else { -1.0 };
    (Wall2 { n: key, c, b: bb, to, up, other, extra: None, second: (0.0, 0.0) }, k)
}

impl Case {
    fn certified(&self, s: f64, flip: bool) -> bool {
        let sf = [self.cx.surface(), self.cy.surface()];
        let b = [self.wx.bound(), self.wy.bound()].map(|w| {
            w.with_tie_between(vertex(VX), [edge(self.wx.n), edge(self.wy.n)], i3(self.ray), i3(self.parting))
        });
        let near = Near { edges: Vec::new(), vertices: vec![vertex(VX)] };
        let w = [&self.wx, &self.wy];
        let locals: Vec<Local> = (0..2).map(|i| {
            let (u, v) = cell(w[i], s / if i == 0 { 1.0 } else { self.cy.r }, s);
            let l = Local::of(&b[i], chart_ball(&sf[i], u, v), band());
            l
        }).collect();
        let p: Vec<Piece<'_>> = (0..2).map(|i| {
            let (u, v) = cell(w[i], s / if i == 0 { 1.0 } else { self.cy.r }, s);
            Piece { toward: None, face: face(1 + i as u64), surface: &sf[i], whole: false,
                boundary: &b[i], u, v, local: &locals[i], ball: chart_ball(&sf[i], u, v) }
        }).collect();
        let (x, y) = if flip { (&p[1], &p[0]) } else { (&p[0], &p[1]) };
        matches!(certify_pair(x, y, &near, band()), Outcome::Certified { .. })
    }
    /// the largest crossing seen: margin times sine
    fn crossing(&self, s: f64) -> (f64, [f64; 6]) {
        let mut worst = (0.0, [0.0; 6]);
        let sy = s / self.cy.r;
        for k in 0..=400 {
            // both linear and geometric spacing
            let u = if k <= 200 { s * (f64::from(k) / 100.0 - 1.0) } else {
                let j = f64::from(k - 200);
                (if k % 2 == 0 { 1.0 } else { -1.0 }) * s * (10f64).powf(-j / 40.0)
            };
            let q = Vec3::new(-2.0 * (u / 2.0).sin().powi(2), u.sin(), 0.0); // off V0
            // point q + v z off the vertex; distance to axis of y: axis through -r e
            let w = q + self.cy.e * self.cy.r;
            let z = Vec3::new(0.0, 0.0, 1.0);
            let perp = |p: V3| p - self.cy.a * p.dot(self.cy.a);
            let (w0, z0) = (perp(w), perp(z));
            // |w0|^2 - r^2 computed off q
            let pq = perp(q);
            let c0 = pq.norm_squared() + 2.0 * self.cy.r * pq.dot(self.cy.e);
            let (a, b, c) = (z0.norm_squared(), w0.dot(z0), c0);
            if a < 1e-14 { continue; }
            let disc = b * b - a * c;
            if disc < 0.0 { continue; }
            let qd = -(b + b.signum() * disc.sqrt());
            for v in [qd / a, c / qd] {
                if !(v.abs() <= s) { continue; }
                let p = q + z * v;
                let (pe, pb) = (p.dot(self.cy.e) + self.cy.r, p.dot(self.cy.b));
                let u2 = pb.atan2(pe);
                let v2 = p.dot(self.cy.a);
                if u2.abs() > sy || v2.abs() > s { continue; }
                let m = self.wx.metres(u, v, 1.0).min(self.wy.metres(u2, v2, self.cy.r));
                let n1 = Vec3::new(u.cos(), u.sin(), 0.0);
                let n2 = self.cy.e * u2.cos() + self.cy.b * u2.sin();
                let d = m * n1.cross(n2).norm();
                if d > worst.0 { worst = (d, [u, v, u2, v2, m, d / m]); }
            }
        }
        worst
    }
}
fn cell(w: &Wall2, su: f64, sv: f64) -> ((f64, f64), (f64, f64)) {
    let u = match w.other {
        Other::RulingOnto | Other::FlatSame => if w.to > 0.0 { (0.0, su) } else { (-su, 0.0) },
        _ => (-su, su),
    };
    (u, (-sv, sv))
}

fn random(g: &mut Rng) -> Case {
    let steep = g.f() < 0.15;
    let m1 = if steep { g.s() * g.log(5.0, 1e4) } else { g.small() };
    let k1 = g.small();
    let along = g.s();
    let r0 = Vec3::new(0.0, 1.0, m1).normalize();
    let x = Vec3::new(1.0, 0.0, 0.0);
    let t = r0.cross(x).normalize();
    let cx = Cyl { c: Vec3::new(0.0, 0.0, 0.0), a: Vec3::new(0.0, 0.0, 1.0), e: x, b: Vec3::new(0.0, 1.0, 0.0), r: 1.0 };
    let n1 = Vec3::new(-k1, -m1, 1.0).normalize();
    let phi = if g.f() < 0.5 { g.small() * 0.3 } else { g.r(-3.1, 3.1) };
    let sg = g.s();
    let e = (x * phi.cos() + t * phi.sin()) * sg;
    // n1's own cut, or turned about the ray
    let turn = if g.f() < 0.5 { 0.0 } else { g.small() };
    let n2 = n1 * turn.cos() + r0.cross(n1) * turn.sin();
    let tt = e.cross(r0).normalize();
    // near x's own axis, or any
    let skew = if g.f() < 0.4 {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let z = z - e * z.dot(e);
        z.dot(r0).atan2(z.dot(tt))
    } else { g.r(-1.3, 1.3) } + if g.f() < 0.5 { 0.0 } else { g.small() * 0.1 };
    let a = (tt * skew.cos() + r0 * skew.sin()).normalize();
    let r = g.log(0.1, 10.0);
    // a small tilt of the second about the vertex: its ray misses the first's
    let (e, a) = if g.f() < 0.3 {
        let w = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)) * g.log(1e-8, 1e-4);
        let e = (e + w.cross(e)).normalize();
        let a = a + w.cross(a);
        (e, (a - e * a.dot(e)).normalize())
    } else { (e, a) };
    let cy = Cyl { c: V0 - e * r, a, e, b: a.cross(e), r };
    // One of the two is a corner of two arcs, the other any.
    let kinds = [Other::RulingOnto, Other::RulingOnto, Other::FlatOpposite, Other::Arc, Other::Arc, Other::Arc, Other::RulingOff];
    let mut pick = || kinds[(g.f() * 7.0) as usize];
    let (mut ox, mut oy) = (pick(), pick());
    if ox != Other::Arc && oy != Other::Arc { if g.f() < 0.5 { ox = Other::Arc } else { oy = Other::Arc } }
    let ray = r0 * along;
    let (ux, uy) = (g.s(), g.s());
    let (mut wx, kx) = wall_on(&cx, n1, 10, ray, ux, ox);
    let (mut wy, ky) = wall_on(&cy, n2, 20, ray, uy, oy);
    for w in [&mut wx, &mut wy] {
        // A second arc near the rim's own slope, on it, or any.
        let k = g.f();
        let d = if k < 0.1 { 0.0 } else if k < 0.35 { g.s() * g.log(1e-9, 1e-2) } else { g.r(-2.0, 2.0) };
        w.second = (if g.f() < 0.3 { w.c } else { g.r(-3.0, 3.0) }, w.b + d);
    }
    let parting = ky - kx;
    Case { cx, cy, wx, wy, ray, parting }
}

#[test]
fn r12038_fuzz() {
    let n: u64 = std::env::var("R12038_N").ok().and_then(|x| x.parse().ok()).unwrap_or(3000);
    let seed: u64 = std::env::var("R12038_SEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let eps = band().zero();
    let mut bad = 0;
    let (mut cert, mut byrim, mut asked, mut crossing) = (0, 0, 0, 0);
    let mut ratios: Vec<f64> = vec![];
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i * 7919);
        let c = random(&mut g);
        if !(c.wx.b.is_finite() && c.wy.b.is_finite() && c.wy.b.abs() < 1e5 && c.wy.c.abs() < 1e5 && c.parting.norm() > 1e-9) { continue; }
        let s = g.log(1e-6, 0.2);
        let (a0, h0) = (R12038_ASKED.load(Relaxed), R12038_HITS.load(Relaxed));
        let ok = c.certified(s, i % 2 == 0);
        let hit = R12038_HITS.load(Relaxed) > h0;
        asked += usize::from(R12038_ASKED.load(Relaxed) > a0);
        cert += usize::from(ok);
        byrim += usize::from(ok && hit);
        let (d, at) = c.crossing(s);
        crossing += usize::from(d > 1.5 * eps);
        if ok && hit {
            *kinds.entry(format!("{:?}/{:?}", c.wx.other, c.wy.other)).or_default() += 1;
            ratios.push(d / eps);
        }
        if ok && d > 1.5 * eps {
            bad += 1;
            if bad < 12 {
                println!("BAD i {i} s {s:e} rim {hit} d/eps {:.3e} at {at:?}\n  {:?}\n  {:?}\n  cy {:?}", d / eps, c.wx, c.wy, c.cy);
            }
        }
    }
    ratios.sort_by(f64::total_cmp);
    println!("n {n} asked {asked} certified {cert} by rim {byrim} really crossing {crossing} bad {bad} top d/eps {:?}\n{kinds:?}", ratios.iter().rev().take(5).collect::<Vec<_>>());
    assert_eq!(bad, 0);
}

/// The region read: every other boundary point in it is on the face's side.
#[test]
fn r12038_region() {
    let eps = band().zero();
    let (mut some, mut none, mut bad) = (0, 0, 0);
    let mut by: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    for i in 0..20000u64 {
        let mut g = Rng(77 + i * 104_729);
        let mut c = random(&mut g);
        let s = g.log(1e-6, 0.5);
        let ex = g.f() < 0.5;
        if ex {
            let (a, b) = (g.r(-1.0, 1.0), g.r(-1.0, 1.0));
            let (mut a, b) = (a.min(b) * 3.0 * s, a.max(b) * 3.0 * s);
            if g.f() < 0.5 { a = -1.0; }
            c.wx.extra = Some((a, b, g.r(-1.2, 1.2) * s, g.f() < 0.5));
        }
        let sf = c.cx.surface();
        let b = c.wx.bound().with_tie_between(vertex(VX), [edge(10), edge(20)], i3(c.ray), i3(c.parting));
        let (u, v) = cell(&c.wx, s, s);
        let ball = chart_ball(&sf, u, v);
        let local = Local::of(&b, ball, band());
        let p = Piece { toward: None, face: face(1), surface: &sf, whole: false, boundary: &b, u, v, local: &local, ball };
        let tie = b.facts.as_ref().unwrap().ties[&vertex(VX)][0];
        let got = tied_rim(&p, vertex(VX), &tie, band());
        let e = by.entry(format!("{:?} extra {ex}", c.wx.other)).or_default();
        let Some(TiedRim(Presentation::Of(q))) = got else { none += 1; e[1] += 1; continue; };
        some += 1; e[0] += 1;
        let Zero::Curve(side, _) = &q.zero else { panic!() };
        e[2] += usize::from(c.wx.extra.is_some() && local.edges.contains(&2));
        let mut worst: f64 = 0.0;
        let mut see = |u: f64, v: f64| {
            if u < q.x.0 || u > q.x.1 || v < q.y.0 || v > q.y.1 { return; }
            worst = worst.max(-c.wx.up * (v - c.wx.g(u)) * if side.axis() == Axis::U { 1.0 / (1.0 + c.wx.b.abs()) } else { 1.0 });
        };
        for k in 0..=2000 {
            let t = f64::from(k) / 2000.0;
            for t in [t * s, t * t * t * s * 1e-1, t] {
                match c.wx.other {
                    Other::RulingOnto | Other::RulingOff => see(0.0, c.wx.ruling_up() * t),
                    Other::FlatOpposite => see(-c.wx.to * t, 0.0),
                    Other::FlatSame => see(c.wx.to * t, 0.0),
                    Other::Arc => see(-c.wx.to * t, c.wx.g2(-c.wx.to * t)),
                }
            }
            if let Some((a, b, v, _)) = c.wx.extra { see(a + (b - a) * t, v); }
        }
        if side.axis() == Axis::V && side.low() != (c.wx.up > 0.0) { worst = 1.0; }
        if !(q.x.0 <= u.0 && u.1 <= q.x.1 && q.y.0 <= v.0 && v.1 <= q.y.1) { worst = 2.0; }
        if worst > eps {
            bad += 1;
            if bad < 8 { println!("BAD {i} s {s:e} worst/eps {:.3e} {:?}", worst / eps, c.wx); }
        }
    }
    println!("some {some} none {none} bad {bad} {by:?}");
    assert_eq!(bad, 0);
}

/// Two concessions at once: the corner's flat edge stands `fa`·ε across the
/// ellipse run on past the vertex, and the rims cross to `fb`·ε.
fn both(fa: f64, fb: f64, m: f64, r: f64, s: f64, my: bool) -> (bool, bool, f64) {
    let eps = band().zero();
    let delta = (2.0 * m * fa * eps).sqrt();
    let kappa = 1.0 + 1.0 / r;
    let d2 = (2.0 * kappa * fb * eps).sqrt();
    // x: u < 0 on the ellipse, v = δ sin u − m(1 − cos u); flat past it
    let cx = Cyl { c: Vec3::new(0.0, 0.0, 0.0), a: Vec3::new(0.0, 0.0, 1.0), e: V0, b: Vec3::new(0.0, 1.0, 0.0), r: 1.0 };
    let n = Vec3::new(-m, -delta, 1.0).normalize();
    let ray = Vec3::new(0.0, -1.0, -delta).normalize();
    let (wx, kx) = wall_on(&cx, n, 10, ray, 1.0, Other::FlatOpposite);
    // y outside x, its axis turned by d2 about the ruling: the two cross at u > 0
    let e = Vec3::new(-d2.cos(), -d2.sin(), 0.0);
    let a = Vec3::new(0.0, 0.0, 1.0);
    let cy = Cyl { c: V0 - e * r, a, e, b: a.cross(e), r };
    let (wy, ky) = wall_on(&cy, n, 20, ray, -1.0, if my { Other::FlatOpposite } else { Other::RulingOnto });
    let _ = ky;
    let c = Case { cx, cy, wx, wy, ray, parting: Vec3::new(1.0, 0.0, m).normalize() * (ky - kx).norm() };
    let h0 = R12038_HITS.load(Relaxed);
    let ok = c.certified(s, false);
    let hit = R12038_HITS.load(Relaxed) > h0;
    // how far the flat really stands across, measured
    let across = (0..4000).map(|k| wx.g(f64::from(k) * 1e-7)).fold(0.0, f64::max);
    (ok, hit, across / eps)
}

#[test]
fn r12038_two_terms() {
    for my in [false, true] {
        for m in [0.3, 1.0, 4.0] {
            for s in [1e-2, 1e-3, 1e-4] {
                for (fa, fb) in [(0.0, 0.6), (0.6, 0.0), (0.6, 0.6), (0.9, 0.9), (1.1, 0.6), (0.6, 1.1), (0.9, 0.0), (0.0, 0.9)] {
                    let (ok, hit, across) = both(fa, fb, m, 1.0 / 3.0, s, my);
                    println!("my {my} m {m} s {s:e} corner {fa} depth {fb}: certified {ok} by rim {hit} flat across {across:.3} eps");
                }
            }
        }
    }
}
