//! Scratch: a closed torus face with a corner of a meridian and a wall image,
//! the truth of which is written down column by column.
#![allow(clippy::all, unused)]
use super::*;
use core::f64::consts::PI;
use std::collections::BTreeMap as Map2;

#[derive(Clone, Copy, Debug)]
struct T {
    big: f64,
    d: f64,
    u0: f64,
    sig: f64,
    mu: f64,
    v0: f64,
    /// V's v, the wall's way in v, its length; the meridian's way, its length
    v: f64,
    ww: f64,
    wl: f64,
    mw: f64,
    ml: f64,
    /// face side: opposite: +1 face at greater u. same: +1 wedge, -1 outside.
    side: f64,
    wide: f64,
    along: bool,
    pose: ([f64; 3], [f64; 3], [f64; 3], [f64; 3]),
}
const TR: f64 = 0.5;
impl T {
    fn a(&self, v: f64) -> f64 {
        let rho = self.big + TR * (v - self.v0).cos();
        let f = (rho * rho - self.d * self.d).sqrt();
        self.u0 + self.sig * self.mu * f.atan2(self.d)
    }
    fn at(&self) -> (f64, f64) {
        (self.a(self.v), self.v)
    }
    fn world(&self, p: [f64; 3]) -> [f64; 3] {
        let (o, x, y, z) = self.pose;
        core::array::from_fn(|i| o[i] + p[0] * x[i] + p[1] * y[i] + p[2] * z[i])
    }
    fn dir(&self, p: [f64; 3]) -> [f64; 3] {
        let (_, x, y, z) = self.pose;
        core::array::from_fn(|i| p[0] * x[i] + p[1] * y[i] + p[2] * z[i])
    }
    fn wp(&self, p: [f64; 3]) -> Point3<Interval> {
        let q = self.world(p);
        Point3::new(iv0(q[0]), iv0(q[1]), iv0(q[2]))
    }
    fn wv(&self, p: [f64; 3]) -> Vec3<Interval> {
        v3a(self.dir(p))
    }
    fn pt(&self, u: f64, v: f64) -> Point3<Interval> {
        let rho = self.big + TR * v.cos();
        self.wp([rho * u.cos(), rho * u.sin(), TR * v.sin()])
    }
    fn surface(&self) -> Surface<Interval> {
        Surface::Torus {
            frame: geom::Frame::new(self.wp([0.0; 3]), self.wv([0.0, 0.0, 1.0]), self.wv([1.0, 0.0, 0.0])),
            ring: geom::RingTorus::fixture(iv0(self.big), iv0(TR), Tol::witness()),
        }
    }
    fn same(&self) -> bool {
        self.ww == self.mw
    }
    /// loop's chart vertices, counterclockwise or not, and edge kinds
    fn build(&self) -> Boundary {
        let (cu, cv) = self.at();
        let we = cv + self.ww * self.wl;
        let me = cv + self.mw * self.ml;
        let wu = self.a(we);
        // vertices in loop order starting V -meridian-> M ... W -wall-> V
        // keys: V=1, M=2, W=3, others 4..
        let mut path: Vec<(u64, (f64, f64))> = vec![(1, (cu, cv)), (2, (cu, me))];
        if !self.same() {
            let far = cu + self.side * self.wide;
            path.push((4, (far, me)));
            path.push((5, (far, we)));
        } else if self.side < 0.0 {
            // outside: round the box; go from M away from the wedge
            let off = (wu - cu).signum();
            let (l, r) = (cu - off * self.wide, cu + off * self.wide);
            let back = cv - self.mw * self.wide.min(1.0);
            path.push((4, (l, me)));
            path.push((5, (l, back)));
            path.push((6, (r, back)));
            path.push((7, (r, we)));
        }
        path.push((3, (wu, we)));
        // signed area with the wall's bulge ignored except for the true wedge: sample
        let mut poly: Vec<(f64, f64)> = path.iter().map(|p| p.1).collect();
        for k in 1..64 {
            let v = we + (cv - we) * f64::from(k) / 64.0;
            poly.push((self.a(v), v));
        }
        let area: f64 = (0..poly.len())
            .map(|i| {
                let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
                (p.0 - cu) * (q.1 - cv) - (q.0 - cu) * (p.1 - cv)
            })
            .sum();
        // want the traversal ccw where `along`
        let fwd = (area > 0.0) == self.along;
        let n = path.len();
        let mut rims = Vec::new();
        for i in 0..n {
            let (a, b) = (path[i], path[(i + 1) % n]);
            let key = match i {
                0 => 1,
                _ if i == n - 1 => 2,
                _ => 10 + i as u64,
            };
            let mut r = if i == n - 1 {
                self.wall(key, (b.0, cv), (a.0, we))
            } else if a.1.0 == b.1.0 {
                self.mer(key, a.1.0, (a.0, a.1.1), (b.0, b.1.1))
            } else {
                self.par(key, a.1.1, (a.0, a.1.0), (b.0, b.1.0))
            };
            // traversal a -> b when fwd
            let from = if fwd { a.0 } else { b.0 };
            r.uses[0].plus = r.ends[0] == vertex(from);
            rims.push(r);
        }
        // meridian index 0, wall index 1
        let w = rims.pop().unwrap();
        rims.insert(1, w);
        let pts: Vec<(u64, Point3<Interval>)> = path.iter().map(|p| (p.0, self.pt(p.1.0, p.1.1))).collect();
        let mut b = walled(rims, &pts, geom_brep::FaceSense::of_same_sense(self.along));
        let e = |f: fn(f64, f64) -> f64, g: fn(&(f64, f64)) -> f64| poly.iter().map(g).fold(g(&poly[0]), f);
        b.extent = Some([(e(f64::min, |p| p.0), e(f64::max, |p| p.0)), (e(f64::min, |p| p.1), e(f64::max, |p| p.1))]);
        b
    }
    fn mer(&self, n: u64, u: f64, a: (u64, f64), b: (u64, f64)) -> Rim {
        let (a, b) = if a.1 < b.1 { (a, b) } else { (b, a) };
        let (s, c) = u.sin_cos();
        Rim {
            stated: None,
            key: edge(n),
            arc: Some(RunEdge::new(
                Curve3::circle(
                    self.wp([self.big * c, self.big * s, 0.0]),
                    self.wv([s, -c, 0.0]),
                    geom_core::Size::fixture(iv0(TR)),
                    self.wv([c, s, 0.0]),
                ),
                (iv0(a.1), iv0(b.1)),
            )),
            ends: [vertex(a.0), vertex(b.0)],
            uses: vec![Use {
                plus: true,
                image: Some([p2((u, a.1)), p2((u, b.1))]),
                iso: Some(Iso { held: Axis::U, at: iv0(u), full: false }),
                curve: None,
            }],
            ..Rim::bare()
        }
    }
    fn par(&self, n: u64, v: f64, a: (u64, f64), b: (u64, f64)) -> Rim {
        let (a, b) = if a.1 < b.1 { (a, b) } else { (b, a) };
        Rim {
            stated: None,
            key: edge(n),
            arc: Some(RunEdge::new(
                Curve3::circle(
                    self.wp([0.0, 0.0, TR * v.sin()]),
                    self.wv([0.0, 0.0, 1.0]),
                    geom_core::Size::fixture(iv0(self.big + TR * v.cos())),
                    self.wv([1.0, 0.0, 0.0]),
                ),
                (iv0(a.1), iv0(b.1)),
            )),
            ends: [vertex(a.0), vertex(b.0)],
            uses: vec![Use {
                plus: true,
                image: Some([p2((a.1, v)), p2((b.1, v))]),
                iso: Some(Iso { held: Axis::V, at: iv0(v), full: false }),
                curve: None,
            }],
            ..Rim::bare()
        }
    }
    fn wall(&self, n: u64, a: (u64, f64), b: (u64, f64)) -> Rim {
        // t = sig*(v-v0)
        let t = |v: f64| self.sig * (v - self.v0);
        let (a, b) = if t(a.1) < t(b.1) { (a, b) } else { (b, a) };
        let (s, c) = self.u0.sin_cos();
        let nn = [self.mu * c, self.mu * s, 0.0];
        let centre = if self.mu > 0.0 { [0.0; 3] } else { [-2.0 * self.d * nn[0], -2.0 * self.d * nn[1], 0.0] };
        let wall = Wall {
            u0: iv0(self.u0),
            v0: iv0(self.v0),
            sigma: self.sig,
            kappa: self.sig * self.mu,
            major: iv0(self.big),
            minor: iv0(TR),
            offset: iv0(self.d),
        };
        Rim {
            stated: None,
            key: edge(n),
            arc: Some(RunEdge::new(
                Curve3::Spiric {
                    frame: geom::Frame::new(self.wp(centre), self.wv([0.0, 0.0, self.sig]), self.wv(nn)),
                    ring: geom::RingTorus::fixture(iv0(self.big), iv0(TR), Tol::witness()),
                    offset: iv0(self.d),
                },
                (iv0(t(a.1)), iv0(t(b.1))),
            )),
            ends: [vertex(a.0), vertex(b.0)],
            uses: vec![Use {
                plus: true,
                image: Some([p2((self.a(a.1), a.1)), p2((self.a(b.1), b.1))]),
                iso: None,
                curve: Some(ChartCurve::wall_for_tests(wall)),
            }],
            ..Rim::bare()
        }
    }
    /// Signed: whether on the face.
    fn holds(&self, u: f64, v: f64, b: &Boundary) -> bool {
        let [eu, ev] = b.extent.unwrap();
        if !(eu.0 <= u && u <= eu.1 && ev.0 <= v && v <= ev.1) {
            return false;
        }
        let cu = self.at().0;
        let on_wall = (v - self.v) * self.ww > 0.0;
        if !self.same() {
            let (lo, hi) = {
                let far = cu + self.side * self.wide;
                (far.min(cu), far.max(cu))
            };
            let line = if on_wall { self.a(v) } else { cu };
            (u - line) * self.side > 0.0 && (u - (cu + self.side * self.wide)) * self.side < 0.0
        } else {
            let wedge = on_wall && (u - cu) * (u - self.a(v)) < 0.0;
            wedge == (self.side > 0.0)
        }
    }
    /// The face's angle at V in metres.
    fn angle(&self) -> f64 {
        let v = self.v;
        let rho = self.big + TR * (v - self.v0).cos();
        let f = (rho * rho - self.d * self.d).sqrt();
        let du = self.sig * self.mu * self.d * (-TR * (v - self.v0).sin()) / (rho * f) * -1.0;
        // atan2(f,d)' = (d f')/(rho^2)  with f' = rho rho'/f
        let du = self.sig * self.mu * self.d * (-TR * (v - self.v0).sin()) / (rho * f);
        let w = (du * self.ww * rho, self.ww * TR);
        // angle between wall dir and meridian dir
        let ang = (w.0).abs().atan2(w.1 * self.mw);
        if self.same() {
            if self.side > 0.0 { ang } else { TURN - ang }
        } else {
            // face side's: if wall leans to the face's side then < pi
            if w.0 * self.side > 0.0 { ang } else { TURN - ang }
        }
    }
}

fn unit(r: &mut test_utils::fuzz::Rng, wild: bool) -> ([f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    if !wild {
        return ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    }
    let q: Vec<f64> = (0..4).map(|_| r.range(-1.0, 1.0)).collect();
    let n = q.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-3);
    let (w, x, y, z) = (q[0] / n, q[1] / n, q[2] / n, q[3] / n);
    let far = 10f64.powf(r.range(-1.0, 3.0));
    (
        core::array::from_fn(|_| far * r.range(-1.0, 1.0)),
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    )
}

fn say(z: &Zero) -> &'static str {
    match z {
        Zero::None => "none",
        Zero::Side(..) => "side",
        Zero::Past(..) => "past",
        Zero::Corner(..) => "corner",
        Zero::Point(..) => "point",
        Zero::Through(..) => "through",
        Zero::Curve(Side::XLo | Side::XHi, c) => if c.run.is_some() { "run over v" } else { "curve over v" },
        Zero::Curve(_, c) => if c.run.is_some() { "run over u" } else { "curve over u" },
    }
}

/// `None` where the face's point is in the presented region.
fn out(t: &T, p: &Presented<'_>, (u, v): (f64, f64)) -> Option<f64> {
    let s = 1e-8;
    let (x, y) = match p.map {
        Map::Chart => (u, v),
        Map::Affine { .. } => {
            let e = p.past_affine((u, v), true);
            if e > s { return Some(e) }
            return None; // side unread in a frame
        }
    };
    let near = |x: f64, r: (f64, f64)| x - TURN * ((x - 0.5 * (r.0 + r.1)) / TURN).round();
    let (x, y) = (near(x, p.x), near(y, p.y));
    let e = [p.x.0 - x, x - p.x.1, p.y.0 - y, y - p.y.1].into_iter().fold(f64::MIN, f64::max);
    if e > s {
        return Some(e);
    }
    let cu = t.at().0;
    let Zero::Curve(side, c) = &p.zero else { return None };
    let on_wall = (v - t.v) * t.ww >= 0.0;
    match side {
        Side::XLo | Side::XHi => {
            let g = if !on_wall && c.run.is_some() { cu } else { t.a(v) };
            let e = if *side == Side::XLo { g - u } else { u - g };
            (e > s).then_some(e)
        }
        _ => {
            // the zero's own parameters: a graph over u
            let vs = [c.t.0, c.t.1].map(|q| t.v0 + t.sig * q);
            let (mut lo, mut hi) = (vs[0].min(vs[1]), vs[0].max(vs[1]));
            let up = t.a(hi) > t.a(lo);
            if up && u <= t.a(lo) || !up && u >= t.a(lo) { hi = lo }
            if up && u >= t.a(hi) || !up && u <= t.a(hi) { lo = hi }
            for _ in 0..80 {
                let m = 0.5 * (lo + hi);
                if (t.a(m) < u) == up { lo = m } else { hi = m }
            }
            let g = 0.5 * (lo + hi);
            let v = near(v, p.y);
            let g = near(g, p.y);
            let e = if *side == Side::YLo { g - v } else { v - g };
            // steep at a turn: ask it in v only past a square-root slack
            (e > 1e-5).then_some(e)
        }
    }
}

fn draw(r: &mut test_utils::fuzz::Rng, shape: usize) -> Option<(T, &'static str)> {
    let way = |x: f64| if x < 0.5 { 1.0 } else { -1.0 };
    let big = [2.0, 0.55, 0.501, 0.8, 5.0, 60.0][r.below(6)];
    let (inner, outer) = (big - TR, big + TR);
    let (d, class) = match shape {
        0 => (r.range(0.0, inner), "inside"),
        1 => (inner - 10f64.powf(r.range(-12.0, -1.0)) * inner, "just inside the hole"),
        2 => (inner, "figure of eight"),
        3 => (inner + 10f64.powf(r.range(-9.0, 0.0)) * (outer - inner), "past the inner equator"),
        _ => (outer - 10f64.powf(r.range(-9.0, -1.0)) * (outer - inner), "near the outer equator"),
    };
    let d = d * way(r.unit());
    // the oval's own reach in v
    let c = (d.abs() - big) / TR;
    let top = if c <= -1.0 { f64::INFINITY } else { c.min(1.0).acos() };
    let eq = if r.unit() < 0.5 || top.is_finite() { 0.0 } else { PI * way(r.unit()) };
    let v = if top.is_finite() {
        top * r.range(-0.99, 0.99) * if r.unit() < 0.2 { 1e-3 } else { 1.0 }
    } else {
        match r.below(4) {
            0 => r.range(-PI, PI),
            1 => eq,
            _ => eq + way(r.unit()) * 10f64.powf(r.range(-7.0, 0.3)),
        }
    };
    let v0 = [0.0, 0.0, TURN, -TURN][r.below(4)];
    let ww = way(r.unit());
    let mut wl = 10f64.powf(r.range(-3.0, 0.45));
    if top.is_finite() {
        wl = wl.min(top * 0.999 - ww * v);
        if wl <= 1e-7 { return None }
    }
    let mw = way(r.unit());
    let ml = if mw == ww { wl } else { 10f64.powf(r.range(-3.0, 0.45)) };
    if wl + ml > 6.0 && mw != ww { return None }
    let t = T {
        big, d, u0: r.range(-4.0, 4.0), sig: way(r.unit()), mu: way(r.unit()), v0, v: v + v0, ww, wl, mw, ml,
        side: way(r.unit()), wide: r.range(0.05, 2.5), along: r.unit() < 0.5, pose: { let w = r.unit() < 0.5; unit(r, w) },
    };
    // a wall that comes back over its own meridian bounds no face: it is even about each equator
    if t.same() {
        for k in -2..=2 {
            let ahead = (f64::from(k) * PI - v) * ww;
            if ahead > 0.0 && wl >= 2.0 * ahead * 0.999 { return None }
            if ahead.abs() < 1e-12 && k != 0 && v.abs() > 1.0 { return None }
        }
    }
    // the box holds the wall
    let cu = t.at().0;
    let mut sign = 0.0;
    for k in 1..=200 {
        let v = t.v + ww * wl * f64::from(k) / 200.0;
        let off = t.a(v) - cu;
        if !off.is_finite() || off.abs() > 0.9 * t.wide { return None }
        if t.same() {
            if off == 0.0 || (sign != 0.0 && off.signum() != sign) { return None }
            sign = off.signum();
        }
    }
    Some((t, class))
}

#[test]
fn r10686_the_face_is_held() {
    let mut r = test_utils::fuzz::start("r10686");
    let fp = FacePoses::default();
    let mut tally: Map2<String, u64> = Map2::new();
    let mut angles = [[f64::MAX, f64::MIN]; 2];
    let mut bad = 0;
    let mut held = 0u64;
    for case in 0..test_utils::fuzz::scaled(3000) {
        let Some((t, class)) = draw(&mut r, [0, 0, 1, 1, 2, 3, 4][case as usize % 7]) else { continue };
        let s = t.surface();
        let b = t.build();
        let at = t.at();
        let ang = t.angle();
        let [eu, ev] = b.extent.unwrap();
        for _ in 0..4 {
            let size = 10f64.powf(r.range(-5.0, 0.3));
            let long = 10f64.powf(r.range(-2.5, 2.5) * f64::from(u8::from(r.unit() < 0.4)));
            let mut span = |c: f64, e: (f64, f64), k: f64| {
                let a = c + size * k * r.range(-1.0, 0.4);
                let z = c + size * k * r.range(-0.4, 1.0);
                let (a, z) = (a.min(z), a.max(z));
                (a.max(e.0), z.min(e.1))
            };
            let cell = (span(at.0, eu, long), span(at.1, ev, 1.0));
            if !(cell.0.0 < cell.0.1 && cell.1.0 < cell.1.1) { continue }
            let ball = chart_ball(&s, cell.0, cell.1);
            let local = Local::of(&b, ball.clone(), band());
            let mut pts = Vec::new();
            let on = |x: (f64, f64), k: i32, n: i32| x.0 + (x.1 - x.0) * f64::from(k) / f64::from(n);
            for i in 0..=10 { for j in 0..=10 { pts.push((on(cell.0, i, 10), on(cell.1, j, 10))); } }
            for j in 0..=60 {
                let v = on(cell.1, j, 60);
                for h in [1e-7, 1e-5, 1e-3] { for g in [t.a(v), at.0] { pts.push((g + h, v)); pts.push((g - h, v)); } }
            }
            let inside = |p: &(f64, f64)| cell.0.0 <= p.0 && p.0 <= cell.0.1 && cell.1.0 <= p.1 && p.1 <= cell.1.1 && t.holds(p.0, p.1, &b);
            pts.retain(inside);
            for shared in [0usize, 1] {
                if !local.edges.contains(&shared) { continue }
                let far = b.edges[shared].ends.into_iter().find(|&v| v != vertex(1)).unwrap();
                let nv: Vec<VertexKey> = [vertex(1), far].into_iter().filter(|v| local.vertices.contains(v)).collect();
                let piece = Piece { toward: None, face: FaceKey::default(), surface: &s, whole: false, boundary: &b, u: cell.0, v: cell.1, local: &local, ball: ball.clone() };
                let poses = Poses::of(&fp);
                let got = present(&piece, &[shared], &nv, band(), &poses);
                let kind = if ang < PI { "convex" } else { "reflex" };
                let both = local.edges.contains(&(1 - shared)) && local.vertices.contains(&vertex(1));
                let name = ["meridian", "spiric"][shared];
                let label = match &got {
                    Ok(Presentation::Of(q)) => say(&q.zero).to_string(),
                    Ok(Presentation::Vacuous) => "vacuous".into(),
                    Ok(_) => "pieces".into(),
                    Err(Unpresented::Local(_)) => "Local".into(),
                    Err(Unpresented::Structural(_)) => "Structural".into(),
                    Err(_) => "Collapsed".into(),
                };
                *tally.entry(format!("{class:24} {kind} {name:9} corner in cell {both:5} {label}")).or_default() += 1;
                let cornered = matches!(&got, Ok(Presentation::Of(q)) if q.corner);
                if cornered && both {
                    angles[shared][0] = angles[shared][0].min(ang);
                    angles[shared][1] = angles[shared][1].max(ang);
                }
                let ps: Vec<Presented<'_>> = match got { Ok(p) => p.into_pieces(), Err(_) => continue };
                for &p in &pts {
                    held += 1;
                    let worst = ps.iter().map(|q| out(&t, q, p)).fold(Some(f64::MAX), |a, e| match (a, e) { (Some(a), Some(e)) => Some(a.min(e)), _ => None });
                    if let Some(e) = worst {
                        bad += 1;
                        if bad < 12 {
                            println!("BAD {t:?} class {class} angle {ang} shared {shared} cell {cell:?} point {p:?} out by {e:e} zero {:?} rect {:?}", ps.first().map(|q| say(&q.zero)), ps.first().map(|q| (q.x, q.y)));
                        }
                        break;
                    }
                }
            }
        }
    }
    for (k, n) in &tally { println!("{n:7} {k}"); }
    println!("angles {angles:?} points {held} bad {bad}");
    assert_eq!(bad, 0);
}

/// Every convex corner off the equators in the hole's planes is read, in some small cell.
#[test]
fn r10686_a_convex_corner_is_read_in_a_small_cell() {
    let mut r = test_utils::fuzz::start("r10686b");
    let fp = FacePoses::default();
    let mut n = 0; let mut miss = 0; let mut deep: Map2<(usize, i32), u32> = Map2::new();
    for _ in 0..test_utils::fuzz::scaled(600) {
        let k = r.below(2); let Some((t, _)) = draw(&mut r, k) else { continue };
        let ang = t.angle();
        if !(ang > 1e-6 && ang < PI - 1e-6) { continue }
        n += 1;
        let (s, b, at) = (t.surface(), t.build(), t.at());
        let [eu, ev] = b.extent.unwrap();
        for shared in [0usize, 1] {
            let mut got = None;
            let mut last = String::new();
            for k in 1..40 {
                let h = 0.5f64.powi(k);
                let cell = (((at.0 - h).max(eu.0), (at.0 + h).min(eu.1)), ((at.1 - h).max(ev.0), (at.1 + h).min(ev.1)));
                let ball = chart_ball(&s, cell.0, cell.1);
                let local = Local::of(&b, ball.clone(), band());
                let nv: Vec<VertexKey> = vec![vertex(1)];
                let piece = Piece { toward: None, face: FaceKey::default(), surface: &s, whole: false, boundary: &b, u: cell.0, v: cell.1, local: &local, ball: ball.clone() };
                let poses = Poses::of(&fp);
                match present(&piece, &[shared], &nv, band(), &poses) {
                    Ok(_) => { got = Some(k); break }
                    Err(e) => last = format!("{e:?}"),
                }
            }
            match got { Some(k) => *deep.entry((shared, k)).or_default() += 1, None => { miss += 1; if miss < 10 { println!("MISS {shared} angle {ang} {t:?}: {last}"); } } }
        }
    }
    println!("{n} corners, {miss} misses, first read at 2^-k: {deep:?}");
}

/// A wall that starts at an equator along the meridian's continuation: is it read, at order two?
#[test]
fn r10686_a_straight_angle_at_an_equator() {
    for (v, big, d) in [(0.0, 2.0, 1.2), (0.0, 2.0, -0.7), (PI, 2.0, 1.2), (0.0, 0.8, 0.2)] {
        for ww in [1.0, -1.0] { for side in [1.0, -1.0] {
            let t = T { big, d, u0: 0.4, sig: 1.0, mu: 1.0, v0: 0.0, v, ww, wl: 0.4, mw: -ww, ml: 0.4, side, wide: 1.0, along: true, pose: ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]) };
            let bends_on = (t.a(v + 0.1 * ww) - t.a(v)) * side > 0.0;
            let (s, b, at) = (t.surface(), t.build(), t.at());
            let c = &b.edges[1].uses[0].curve.clone().unwrap();
            println!("second rate {:?}", c.second_rate(Axis::U, Interval::from_bounds(0.0, 0.1)));
            for shared in [0usize, 1] {
                let mut line = String::new();
                for h in [1e-1, 1e-2, 1e-4, 1e-6, 1e-8] {
                    let cell = ((at.0 - h, at.0 + h), (at.1 - h, at.1 + h));
                    let ball = chart_ball(&s, cell.0, cell.1);
                    let local = Local::of(&b, ball.clone(), band());
                    let nv = vec![vertex(1)];
                    let piece = Piece { toward: None, face: FaceKey::default(), surface: &s, whole: false, boundary: &b, u: cell.0, v: cell.1, local: &local, ball: ball.clone() };
                    let fp = FacePoses::default(); let poses = Poses::of(&fp);
                    let got = present(&piece, &[shared], &nv, band(), &poses);
                    line += &match &got { Ok(Presentation::Of(q)) => format!(" {h:e}:{}", say(&q.zero)), Ok(_) => " other".into(), Err(e) => format!(" {h:e}:{}", if matches!(e, Unpresented::Local(_)) {"Local"} else {"Structural"}) };
                }
                println!("v {v} R {big} d {d} wall {ww} side {side} bends onto the face {bends_on} shared {}: {line}", ["meridian", "spiric"][shared]);
            }
        } }
    }
}

/// Which corners are refused at once, and which are left to every depth.
#[test]
fn r10686_refused_at_once_or_split() {
    for (what, big, d, v) in [("two ovals", 2.0, 1.2, 1.0), ("on the equator", 2.0, 1.2, 0.0), ("figure of eight", 2.0, 1.5, 1.0), ("one oval", 2.0, 1.7, 1.0), ("a tiny oval", 2.0, 2.49, 0.1)] {
        for (ww, mw, side) in [(1.0, -1.0, 1.0), (1.0, -1.0, -1.0), (-1.0, -1.0, 1.0)] {
            let t = T { big, d, u0: 0.4, sig: 1.0, mu: 1.0, v0: 0.0, v, ww, wl: 0.05, mw, ml: 0.05, side, wide: 1.0, along: true, pose: ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]) };
            let (s, b, at) = (t.surface(), t.build(), t.at());
            for shared in [0usize, 1] {
                let mut line = String::new();
                for k in [4, 8, 16, 24, 32, 40] {
                    let h = 0.5f64.powi(k);
                    let cell = ((at.0 - h, at.0 + h), (at.1 - h, at.1 + h));
                    let ball = chart_ball(&s, cell.0, cell.1);
                    let local = Local::of(&b, ball.clone(), band());
                    let nv = vec![vertex(1)];
                    let piece = Piece { toward: None, face: FaceKey::default(), surface: &s, whole: false, boundary: &b, u: cell.0, v: cell.1, local: &local, ball: ball.clone() };
                    let fp = FacePoses::default(); let poses = Poses::of(&fp);
                    line += &match present(&piece, &[shared], &nv, band(), &poses) { Ok(Presentation::Of(q)) => format!(" {}", say(&q.zero)), Ok(_) => " other".into(), Err(Unpresented::Local(_)) => " Local".into(), Err(_) => " Structural".into() };
                }
                println!("{what}: d {d} v {v} angle {:.4} shared {}: {line}", t.angle(), ["meridian", "spiric"][shared]);
            }
        }
    }
}

/// The outside of a horn at the inner equator, against its own cutting plane run on
/// past the vertex, in cells below the vertex: the two cross along the oval there.
#[test]
fn r10686_a_horns_outside_at_the_inner_equator() {
    for short in [0.0, 1e-12, 1e-9, 1e-7, 1e-6, 1e-5] {
        let t = T { big: 2.0, d: 1.2, u0: 0.4, sig: 1.0, mu: 1.0, v0: 0.0, v: PI - short, ww: 1.0, wl: 0.4, mw: 1.0, ml: 0.4, side: -1.0, wide: 1.0, along: true, pose: ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]) };
        let (s, b, at) = (t.surface(), t.build(), t.at());
        // how far the wall leans over its meridian before it comes back, in metres
        let over = (t.a(PI) - at.0).abs() * 1.5;
        let (sin, cos) = t.u0.sin_cos();
        let q = t.pt(at.0, at.1);
        let frame = geom::Frame::new(q, v3a([cos, sin, 0.0]), v3a([-sin, cos, 0.0]));
        let plane = Surface::Plane { frame };
        let mut arc = b.edges[1].clone();
        let from_v = arc.ends[0] == vertex(1);
        assert!(from_v);
        arc.uses = vec![Use { plus: true, image: None, iso: None, curve: None }];
        let into = [-(0.5f64.sqrt()), 0.5f64.sqrt()];
        let dir = [-sin * into[0], cos * into[0], into[1]];
        let chord = Rim {
            stated: None, key: edge(50),
            arc: Some(RunEdge::new(Curve3::line(frame.origin(), geom_core::UnitVec3::along(v3a(dir))), (iv0(0.0), iv0(0.3)))),
            ends: [vertex(1), vertex(40)],
            uses: vec![Use { plus: false, image: None, iso: None, curve: None }],
            ..Rim::bare()
        };
        let m = |x: Interval| 0.5 * (x.lo() + x.hi());
        let tip = Point3::new(iv0(m(q.x) + 0.3 * dir[0]), iv0(m(q.y) + 0.3 * dir[1]), iv0(m(q.z) + 0.3 * dir[2]));
        let w = b.vertices[&vertex(3)];
        let g = walled(vec![arc, chord], &[(1, q), (3, w), (40, tip)], geom_brep::FaceSense::ALONG);
        // the whole neighbourhood of the vertex, split until every pair is apart or certified
        {
            let h = 1e-2;
            let mut todo = vec![((at.0 - h, at.0 + h), (at.1 - h, at.1 + h), (-2.0 * h, 2.0 * h), (-0.5 * h, 0.5 * h), 0u32)];
            let (mut n, mut cert, mut apart, mut stuck, mut false_cert) = (0u32, 0u32, 0u32, None, Vec::new());
            while let Some((u, v, x, y, depth)) = todo.pop() {
                n += 1;
                if n > 60_000 { stuck = Some(("budget", u, v, x, y, depth)); break }
                let (bs, bp) = (s.rect_enclosure(u, v), plane.rect_enclosure(x, y));
                let off = |p: Interval, q: Interval| p.hi() < q.lo() || q.hi() < p.lo();
                if off(bs.x, bp.x) || off(bs.y, bp.y) || off(bs.z, bp.z) { apart += 1; continue }
                let (ba, bb) = (chart_ball(&s, u, v), chart_ball(&plane, x, y));
                let (la, lb) = (Local::of(&b, ba.clone(), band()), Local::of(&g, bb.clone(), band()));
                let near = Near {
                    edges: if la.edges.contains(&1) && lb.edges.contains(&0) { vec![(1, 0)] } else { vec![] },
                    vertices: if la.vertices.contains(&vertex(1)) && lb.vertices.contains(&vertex(1)) { vec![vertex(1)] } else { vec![] },
                };
                let px = Piece { toward: None, face: face(1), surface: &s, whole: false, boundary: &b, u, v, local: &la, ball: ba };
                let py = Piece { toward: None, face: face(2), surface: &plane, whole: false, boundary: &g, u: x, v: y, local: &lb, ball: bb };
                if !(near.edges.is_empty() && near.vertices.is_empty()) && matches!(certify_pair(&px, &py, &near, band()), Outcome::Certified { .. }) {
                    cert += 1;
                    // a true crossing in both cells: the oval past the vertex
                    for k in 1..40 {
                        let w = at.1 - h * f64::from(k) / 40.0;
                        let p = (t.a(w), w);
                        let c = t.pt(p.0, w);
                        let d = [0, 1, 2].map(|i| m([c.x, c.y, c.z][i]) - m([q.x, q.y, q.z][i]));
                        let r = (-sin * d[0] + cos * d[1], d[2]);
                        let inn = |z: f64, r: (f64, f64)| r.0 <= z && z <= r.1;
                        if inn(p.0, u) && inn(w, v) && inn(r.0, x) && inn(r.1, y) && t.holds(p.0, w, &b) { false_cert.push(w - at.1); break }
                    }
                    continue;
                }
                if depth >= 60 { stuck = Some(("depth", u, v, x, y, depth)); break }
                let cut = |r: (f64, f64)| { let c = 0.5 * (r.0 + r.1); [(r.0, c), (c, r.1)] };
                if depth % 2 == 0 { for u in cut(u) { for v in cut(v) { todo.push((u, v, x, y, depth + 1)) } } }
                else { for x in cut(x) { for y in cut(y) { todo.push((u, v, x, y, depth + 1)) } } }
            }
            println!("WHOLE short {short:e}: {n} pairs, {cert} certified, {apart} apart, over a true crossing {false_cert:?}, stuck {stuck:?} (vertex at {at:?})");
        }
        for (what, lo, hi) in [("below", -1.0, -0.1), ("up to it", -1.0, 0.0), ("over it", -1.0, 1.0), ("above", 0.0, 1.0)] {
            for shared in [1usize] {
                let mut line = String::new();
                for h in [1e-2, 1e-3, 1e-4, 1e-6] {
                    let cell = ((at.0 - h, at.0 + h), (at.1 + lo * h, at.1 + hi * h));
                    let ball = chart_ball(&s, cell.0, cell.1);
                    let local = Local::of(&b, ball.clone(), band());
                    let x = Piece { toward: None, face: face(1), surface: &s, whole: false, boundary: &b, u: cell.0, v: cell.1, local: &local, ball: ball.clone() };
                    // up the plane is up the tube's inside: v past PI goes down in z
                    let zs = [(cell.1.0.sin() - at.1.sin()) * TR, (cell.1.1.sin() - at.1.sin()) * TR];
                    let other = ((-3.0 * h, 3.0 * h), (zs[0].min(zs[1]), zs[0].max(zs[1])));
                    let pb = chart_ball(&plane, other.0, other.1);
                    let pl = Local::of(&g, pb.clone(), band());
                    let y = Piece { toward: None, face: face(2), surface: &plane, whole: false, boundary: &g, u: other.0, v: other.1, local: &pl, ball: pb.clone() };
                    let near = Near { edges: vec![(shared, 0)], vertices: vec![vertex(1)] };
                    let fp = FacePoses::default(); let poses = Poses::of(&fp);
                    let px = match present(&x, &[shared], &[vertex(1)], band(), &poses) { Ok(Presentation::Of(q)) => say(&q.zero).to_string(), Ok(_) => "other".into(), Err(e) => format!("{e:?}").chars().take(10).collect() };
                    let py = match present(&y, &[0], &[vertex(1)], band(), &poses) { Ok(Presentation::Of(q)) => say(&q.zero).to_string(), Ok(_) => "other".into(), Err(e) => format!("{e:?}").chars().take(10).collect() };
                    let got = certify_pair(&x, &y, &near, band());
                    line += &format!(" | {h:e}: torus {px}, plane {py}, certified {}", matches!(got, Outcome::Certified { .. }));
                }
                println!("short {short:e} (leans {over:.1e} m over), cell {what}:{line}");
            }
        }
    }
}
