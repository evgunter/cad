//! r10475 review oracle (scratch; not part of the PR).
#![allow(clippy::all, clippy::pedantic, dead_code, unused)]

use geom_core::spline::{KnotVector, Knots};
use geom_core::{Interval, Point3, Real as _, Vec3};

use super::super::margin_rows::{band, key};
use super::super::{
    Axis, Boundary, Curved, FaceKey, FacePoses, Local, Map, Near, Outcome, Piece, Presentation,
    Presented, Rim, Shared, Surface, Unpresented, Use, Zero, at, chart_ball, first_order, mid,
    present_plane, run_edge, vmid,
};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.f()
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.next() % xs.len() as u64) as usize]
    }
}

type V3 = [f64; 3];
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn pt(p: V3) -> Point3<Interval> {
    Point3::new(at(p[0]), at(p[1]), at(p[2]))
}
fn vc(p: V3) -> Vec3<Interval> {
    Vec3::new(at(p[0]), at(p[1]), at(p[2]))
}

fn uses(plus: bool) -> Vec<Use> {
    vec![Use {
        plus,
        image: None,
        iso: None,
        curve: None,
    }]
}

fn line(n: u64, ends: [u64; 2], p: V3, q: V3, plus: bool) -> Rim {
    let (l, len) = geom::Line::chord(pt(p), pt(q));
    Rim {
        key: key(n),
        arc: Some(run_edge((geom::Curve3::Line(l), (at(0.0), len)))),
        ends: ends.map(key),
        uses: uses(plus),
        ..Rim::bare()
    }
}

fn bezier(n: u64, ends: [u64; 2], ctrl: &[V3], plus: bool) -> Rim {
    let d = ctrl.len() - 1;
    let ks: Vec<f64> = core::iter::repeat_n(0.0, ctrl.len())
        .chain(core::iter::repeat_n(1.0, ctrl.len()))
        .collect();
    let knots = KnotVector::clamped(ks, d).unwrap();
    let c = geom::Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            Knots::from(knots).fixture_at(Interval::from_f64),
            ctrl.iter().map(|&p| pt(p)).collect(),
            vec![at(1.0); ctrl.len()],
        )
        .unwrap(),
    ));
    Rim {
        key: key(n),
        arc: Some(run_edge((c, (at(0.0), at(1.0))))),
        ends: ends.map(key),
        uses: uses(plus),
        ..Rim::bare()
    }
}

fn boundary(edges: Vec<Rim>, vs: &[(u64, V3)]) -> Boundary {
    Boundary {
        sense: geom_brep::FaceSense::ALONG,
        edges,
        vertices: vs.iter().map(|&(n, p)| (key(n), pt(p))).collect(),
        ..Boundary::default()
    }
    .with_tier_3_read()
}

/// One random corner case.
struct Case {
    s: f64,
    alpha: f64,
    p: V3,
    d_out: [f64; 2],
    // A's face polygon in world xy
    poly: Vec<[f64; 2]>,
    path: Vec<[f64; 2]>,
    a: Boundary,
    sa: Surface<Interval>,
    cell_a: ((f64, f64), (f64, f64)),
    l: f64,
    e_end: V3,
    two_splines: bool,
    hole: Option<[[f64; 2]; 3]>,
}

fn rot(d: [f64; 2], a: f64) -> [f64; 2] {
    let (s, c) = a.sin_cos();
    [d[0] * c - d[1] * s, d[0] * s + d[1] * c]
}

fn case(rng: &mut Rng, line_second: bool, alpha_deg: Option<f64>) -> Case {
    let s = 10f64.powf(rng.r(-3.0, 3.0));
    let far = rng.pick(&[0.0, 0.0, 3.0, 100.0, 1e4]) * s;
    let o = [rng.r(-1.0, 1.0) * far, rng.r(-1.0, 1.0) * far, 0.0];
    let turn = rng.r(0.0, core::f64::consts::TAU);
    let sa = Surface::Plane {
        frame: geom::Frame::new(
            pt(o),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            Vec3::new(at(turn.cos()), at(turn.sin()), at(0.0)),
        ),
    };
    let p = [
        o[0] + rng.r(-1.0, 1.0) * s * rng.pick(&[0.0, 1.0, 30.0]),
        o[1] + rng.r(-1.0, 1.0) * s * rng.pick(&[0.0, 1.0, 30.0]),
        0.0,
    ];
    let alpha = alpha_deg
        .unwrap_or_else(|| {
            let w = rng.f();
            if w < 0.2 {
                rng.pick(&[90.0, 180.0, 270.0, 181.0, 179.0, 359.0, 1.0, 269.9, 270.1])
                    + rng.r(-0.5, 0.5) * rng.pick(&[0.0, 1e-6, 1e-2])
            } else if w < 0.5 {
                270.0 + rng.r(-1.0, 1.0) * rng.pick(&[0.0, 1e-7, 1e-3, 1.0, 20.0])
            } else if w < 0.75 {
                rng.r(181.0, 357.0)
            } else {
                rng.r(3.0, 357.0)
            }
        })
        .to_radians();
    // d_out: adversarial about the chart axes.
    let base = turn + rng.pick(&[0.0, 0.5, 1.0, 1.5]) * core::f64::consts::PI;
    let off = if rng.f() < 0.7 {
        rng.r(-1.0, 1.0) * rng.pick(&[0.0, 1e-9, 1e-4, 0.05])
    } else {
        rng.r(0.0, core::f64::consts::TAU)
    };
    let d_out = [(base + off).cos(), (base + off).sin()];
    let l = s * rng.r(0.5, 2.0);
    let r = s * rng.r(0.5, 2.0);
    let back = rot(d_out, alpha);
    let m = r * rng.r(0.2, 0.6);
    let room = alpha.min(core::f64::consts::TAU - alpha);
    let kappa = rng.r(-1.0, 1.0) * rng.pick(&[0.0, 0.05, 0.4, 0.9]).min(0.7 * room);
    let far_dir = rot(d_out, alpha + kappa);
    let pm = [p[0] + back[0] * m, p[1] + back[1] * m, 0.0];
    let ps = [p[0] + far_dir[0] * r, p[1] + far_dir[1] * r, 0.0];
    let e_end = [p[0] + d_out[0] * l, p[1] + d_out[1] * l, 0.0];
    let two_splines = !line_second;
    let mut edges = vec![bezier(1, [2, 1], &[ps, pm, p], true)];
    let mut path: Vec<[f64; 2]> = (0..=400)
        .map(|i| {
            let t = i as f64 / 400.0;
            let w = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
            [
                w[0] * ps[0] + w[1] * pm[0] + w[2] * p[0],
                w[0] * ps[1] + w[1] * pm[1] + w[2] * p[1],
            ]
        })
        .collect();
    let mut e_far = e_end;
    if line_second {
        edges.push(line(2, [1, 3], p, e_end, true));
        path.push([e_end[0], e_end[1]]);
    } else {
        // a second quadratic leaving p along d_out, bending.
        let k2 = rng.r(-1.0, 1.0) * rng.pick(&[0.0, 0.05, 0.4]).min(0.25 * room);
        let fd = rot(d_out, k2);
        let qm = [p[0] + d_out[0] * l * 0.4, p[1] + d_out[1] * l * 0.4, 0.0];
        let qe = [p[0] + fd[0] * l, p[1] + fd[1] * l, 0.0];
        edges.push(bezier(2, [1, 3], &[p, qm, qe], true));
        for i in 1..=400 {
            let t = i as f64 / 400.0;
            let w = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
            path.push([
                w[0] * p[0] + w[1] * qm[0] + w[2] * qe[0],
                w[0] * p[1] + w[1] * qm[1] + w[2] * qe[1],
            ]);
        }
        e_far = qe;
    }
    let a = boundary(edges, &[(2, ps), (1, p), (3, e_far)]);
    // close on the left by a far arc about p
    let mut poly = path.clone();
    let a0 = (e_far[1] - p[1]).atan2(e_far[0] - p[0]);
    let mut a1 = (ps[1] - p[1]).atan2(ps[0] - p[0]);
    while a1 <= a0 {
        a1 += core::f64::consts::TAU;
    }
    let big = 20.0 * s;
    for i in 0..=64 {
        let t = a0 + (a1 - a0) * i as f64 / 64.0;
        poly.push([p[0] + big * t.cos(), p[1] + big * t.sin()]);
    }
    // cell in A's chart about p
    let Surface::Plane { frame } = &sa else {
        unreachable!()
    };
    let (uu, vv) = (vmid(frame.u_ref()), vmid(frame.v_ref()));
    let rel = sub(p, o);
    let pc = [
        rel[0] * uu.x + rel[1] * uu.y,
        rel[0] * vv.x + rel[1] * vv.y,
    ];
    let h = s * 10f64.powf(rng.r(-3.0, -0.9));
    let mut side = |rng: &mut Rng| h * rng.pick(&[1.0, 1.0, 0.5, 0.1, 1e-3]);
    let cell_a = (
        (pc[0] - side(rng), pc[0] + side(rng)),
        (pc[1] - side(rng), pc[1] + side(rng)),
    );
    Case {
        s,
        alpha,
        p,
        d_out,
        poly,
        path,
        a,
        sa,
        cell_a,
        l,
        e_end,
        two_splines,
        hole: None,
    }
}

/// `c` with a triangular hole in its face near the corner, where one fits.
fn with_hole(rng: &mut Rng, mut c: Case) -> Case {
    let h = (c.cell_a.0.1 - c.cell_a.0.0).max(c.cell_a.1.1 - c.cell_a.1.0);
    let ang = c.d_out[1].atan2(c.d_out[0]) + rng.r(0.05, 0.95) * c.alpha;
    let dist = h * rng.r(0.2, 2.5);
    let rho = dist * rng.r(0.02, 0.3);
    let centre = [c.p[0] + dist * ang.cos(), c.p[1] + dist * ang.sin()];
    let spin = rng.r(0.0, 6.0);
    // clockwise: the face on the left of the walk.
    let tri = [0.0f64, -2.1, -4.2].map(|a| [centre[0] + rho * (spin + a).cos(), centre[1] + rho * (spin + a).sin()]);
    if !tri.iter().all(|&q| c.on_face(q) == Some(true)) || c.on_face(centre) != Some(true) {
        return c;
    }
    let w = |q: [f64; 2]| [q[0], q[1], 0.0];
    for k in 0..3 {
        let (a, b) = (tri[k], tri[(k + 1) % 3]);
        c.a.edges.push(line(10 + k as u64, [10 + k as u64, 10 + ((k as u64 + 1) % 3)], w(a), w(b), true));
        c.a.vertices.insert(key(10 + k as u64), pt(w(a)));
    }
    c.hole = Some(tri);
    c
}

impl Case {
    fn on_face(&self, q: [f64; 2]) -> Option<bool> {
        if let Some(t) = self.hole {
            let sg = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]);
            let d = [sg(t[0], t[1]), sg(t[1], t[2]), sg(t[2], t[0])];
            let scale = 1e-5 * self.s;
            let len = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
            let n = [d[0] / len(t[0], t[1]), d[1] / len(t[1], t[2]), d[2] / len(t[2], t[0])];
            // clockwise: inside is right of each side.
            if n.iter().all(|&x| x < -scale) {
                return Some(false);
            }
            if n.iter().all(|&x| x < scale) {
                return None;
            }
        }
        // distance to the path
        let mut dmin = f64::INFINITY;
        for w in self.path.windows(2) {
            let (a, b) = (w[0], w[1]);
            let ab = [b[0] - a[0], b[1] - a[1]];
            let aq = [q[0] - a[0], q[1] - a[1]];
            let n2 = ab[0] * ab[0] + ab[1] * ab[1];
            let t = if n2 > 0.0 {
                ((aq[0] * ab[0] + aq[1] * ab[1]) / n2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = (aq[0] - t * ab[0]).hypot(aq[1] - t * ab[1]);
            dmin = dmin.min(d);
        }
        if dmin < 1e-5 * self.s {
            return None;
        }
        let mut inside = false;
        let n = self.poly.len();
        for i in 0..n {
            let (a, b) = (self.poly[i], self.poly[(i + 1) % n]);
            if (a[1] > q[1]) != (b[1] > q[1]) {
                let x = a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
                if x > q[0] {
                    inside = !inside;
                }
            }
        }
        Some(inside)
    }

    fn world(&self, [u, v]: [f64; 2]) -> [f64; 2] {
        let Surface::Plane { frame } = &self.sa else {
            unreachable!()
        };
        let (uu, vv) = (vmid(frame.u_ref()), vmid(frame.v_ref()));
        let o = frame.origin();
        [
            mid(o.x) + u * uu.x + v * vv.x,
            mid(o.y) + u * uu.y + v * vv.y,
        ]
    }
}

/// p's presentation coordinates of chart point w, f64.
fn inverse(p: &Presented<'_>, w: [f64; 2]) -> [f64; 2] {
    match p.map {
        Map::Chart => w,
        Map::Affine { o, a, b } => {
            let (o, a, b) = (o.map(mid), a.map(mid), b.map(mid));
            let det = a[0] * b[1] - a[1] * b[0];
            let d = [w[0] - o[0], w[1] - o[1]];
            [
                (d[0] * b[1] - d[1] * b[0]) / det,
                (a[0] * d[1] - a[1] * d[0]) / det,
            ]
        }
    }
}
fn forward(p: &Presented<'_>, [x, y]: [f64; 2]) -> [f64; 2] {
    match p.map {
        Map::Chart => [x, y],
        Map::Affine { o, a, b } => {
            let (o, a, b) = (o.map(mid), a.map(mid), b.map(mid));
            [o[0] + a[0] * x + b[0] * y, o[1] + a[1] * x + b[1] * y]
        }
    }
}

fn holds(p: &Presented<'_>, w: [f64; 2], slack: f64) -> bool {
    let [x, y] = inverse(p, w);
    p.x.0 - slack <= x && x <= p.x.1 + slack && p.y.0 - slack <= y && y <= p.y.1 + slack
}

/// (presented, turned, violations)
fn check_presentation(c: &Case, shared: usize, what: &str, bad: &mut Vec<String>) -> (bool, bool) {
    let (u, v) = c.cell_a;
    let ball = chart_ball(&c.sa, u, v);
    let local = Local::of(&c.a, ball, band());
    let piece = Piece {
        toward: None,
        face: FaceKey::default(),
        surface: &c.sa,
        whole: false,
        boundary: &c.a,
        u,
        v,
        local: &local,
        ball,
    };
    let near_v: Vec<_> = if local.vertices.contains(&key(1)) {
        vec![key(1)]
    } else {
        vec![]
    };
    let before = super::TURNED_READ.get();
    let read = present_plane(&piece, &[shared], &near_v, band());
    let turned = super::TURNED_READ.get() > before;
    let Ok(read) = read else {
        return (false, false);
    };
    let pieces = read.pieces();
    const N: u32 = 40;
    let share = |(lo, hi): (f64, f64), k: u32| lo + (hi - lo) * f64::from(k) / f64::from(N);
    let slack = 1e-9 * c.s;
    for i in 0..=N {
        for j in 0..=N {
            let w = [share(u, i), share(v, j)];
            if c.on_face(c.world(w)) == Some(true) && !pieces.iter().any(|p| holds(p, w, slack)) {
                bad.push(format!("{what}: face point {w:?} left out (turned {turned})"));
                return (true, turned);
            }
        }
    }
    // the side: one change along each column from the zero's side.
    for p in &pieces {
        let Zero::Curve(side, cv) = &p.zero else {
            continue;
        };
        if !turned || cv.run.is_none() {
            continue;
        }
        let into: f64 = (*side).into();
        for i in 0..=N {
            let mut was = false;
            for j in 0..=N {
                let j = if into > 0.0 { j } else { N - j };
                let xy = match side.axis() {
                    Axis::U => [share(p.x, j), share(p.y, i)],
                    Axis::V => [share(p.x, i), share(p.y, j)],
                };
                let Some(now) = c.on_face(c.world(forward(p, xy))) else {
                    continue;
                };
                if !now && was {
                    bad.push(format!(
                        "{what}: off the face again at {xy:?} (turned {turned}, map {:?})",
                        matches!(p.map, Map::Chart)
                    ));
                    return (true, turned);
                }
                was = now;
            }
        }
    }
    (true, turned)
}

fn seeds() -> (u64, u32) {
    let seed = std::env::var("R10475_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let n = std::env::var("R10475_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(300);
    (seed, n)
}

#[test]
fn r10475_presented_corners_hold_the_face() {
    let (seed, n) = seeds();
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (seed.wrapping_mul(0xD1B5_4A32_D192_ED03)));
    let (mut read, mut turned, mut bad, mut holes) = (0, 0, Vec::new(), 0);
    for k in 0..n {
        let line_second = rng.f() < 0.6;
        let c = case(&mut rng, line_second, None);
        let c = if rng.f() < 0.35 { with_hole(&mut rng, c) } else { c };
        holes += usize::from(c.hole.is_some());
        for shared in [0, 1] {
            let what = format!(
                "case {k} shared {shared} alpha {:.4} s {:.3e} two_splines {} hole {}",
                c.alpha.to_degrees(),
                c.s,
                c.two_splines,
                c.hole.is_some()
            );
            let (r, t) = check_presentation(&c, shared, &what, &mut bad);
            read += usize::from(r);
            turned += usize::from(t);
        }
    }
    println!("eps {:e}: {read} read, {turned} turned, {holes} with a hole, {} bad", band().zero(), bad.len());
    for b in &bad {
        println!("BAD {b}");
    }
    assert!(bad.is_empty());
}

/// The pair oracle: A's corner against a two-line corner B on a plane through A's line edge.
#[test]
fn r10475_no_crossing_pair_is_certified() {
    let (seed, n) = seeds();
    let mut rng = Rng(0xA076_1D64_78BD_642F ^ (seed.wrapping_mul(0xE703_7ED1_A0B4_28DB)));
    let (mut certified, mut crossing, mut turned, mut bad) = (0, 0, 0, Vec::new());
    let mut outcomes = std::collections::BTreeMap::<String, usize>::new();
    for k in 0..n {
        let c = case(&mut rng, true, None);
        let theta_deg: f64 = match rng.next() % 6 {
            0 => 0.0,
            1 => 180.0,
            2 => rng.r(-1.0, 1.0) * rng.pick(&[1e-10, 1e-7, 1e-4]),
            _ => rng.r(5.0, 175.0) * rng.pick(&[1.0, -1.0]),
        };
        let theta = theta_deg.to_radians();
        let delta_deg: f64 = if rng.f() < 0.3 {
            rng.pick(&[90.0, 179.0, 181.0, 270.0, 359.0])
        } else {
            rng.r(5.0, 355.0)
        };
        let delta = delta_deg.to_radians();
        let xb = [c.d_out[0], c.d_out[1], 0.0];
        let ya0 = cross([0.0, 0.0, 1.0], xb);
        // nB = z turned about xb by theta
        let nb = add(mul([0.0, 0.0, 1.0], theta.cos()), mul(cross(xb, [0.0, 0.0, 1.0]), theta.sin()));
        let nb = if theta_deg == 0.0 { [0.0, 0.0, 1.0] } else if theta_deg == 180.0 { [0.0, 0.0, -1.0] } else { nb };
        let yb = cross(nb, xb);
        let g = add(mul(xb, delta.cos()), mul(yb, -delta.sin()));
        let lb = c.s * rng.r(0.5, 2.0);
        let q = add(c.p, mul(g, lb));
        // B walks the shared line backward to p, then out along g.
        let b = boundary(
            vec![line(2, [1, 3], c.p, c.e_end, false), line(5, [1, 6], c.p, q, true)],
            &[(1, c.p), (3, c.e_end), (6, q)],
        );
        let ob = add(c.p, add(mul(xb, rng.r(-1.0, 1.0) * c.s), mul(yb, rng.r(-1.0, 1.0) * c.s)));
        let bturn = rng.r(0.0, core::f64::consts::TAU);
        let ub = add(mul(xb, bturn.cos()), mul(yb, bturn.sin()));
        let sb = Surface::Plane {
            frame: geom::Frame::new(pt(ob), vc(nb), vc(ub)),
        };
        let Surface::Plane { frame: fb } = &sb else { unreachable!() };
        let (uu, vv) = (vmid(fb.u_ref()), vmid(fb.v_ref()));
        let rel = sub(c.p, ob);
        let pc = [rel[0] * uu.x + rel[1] * uu.y + rel[2] * uu.z, rel[0] * vv.x + rel[1] * vv.y + rel[2] * vv.z];
        let h = c.s * 10f64.powf(rng.r(-3.0, -0.9));
        let cell_b = ((pc[0] - h, pc[0] + h * rng.r(0.3, 1.0)), (pc[1] - h * rng.r(0.3, 1.0), pc[1] + h));
        let (ball_a, ball_b) = (chart_ball(&c.sa, c.cell_a.0, c.cell_a.1), chart_ball(&sb, cell_b.0, cell_b.1));
        let (la, lb_) = (Local::of(&c.a, ball_a, band()), Local::of(&b, ball_b, band()));
        let pa = Piece { toward: None, face: key(1), surface: &c.sa, whole: false, boundary: &c.a, u: c.cell_a.0, v: c.cell_a.1, local: &la, ball: ball_a };
        let pb = Piece { toward: None, face: key(2), surface: &sb, whole: false, boundary: &b, u: cell_b.0, v: cell_b.1, local: &lb_, ball: ball_b };
        let a_deg = c.alpha.to_degrees();
        let truth = if theta_deg == 180.0 {
            true
        } else if theta_deg == 0.0 {
            a_deg + delta_deg > 362.0
        } else {
            a_deg > 181.0 && delta_deg > 181.0
        };
        // is A read over a turned axis here?
        let near_a = Near::of(&Shared::of(&c.a, &b, false), &la, &lb_);
        let near_b = Near::of(&Shared::of(&b, &c.a, false), &lb_, &la);
        let before = super::TURNED_READ.get();
        let _ = present_plane(&pa, &near_a.side(false), &near_a.vertices, band());
        let t = super::TURNED_READ.get() > before;
        turned += usize::from(t);
        crossing += usize::from(truth);
        let none = (FacePoses::default(), FacePoses::default());
        for (order, got) in [
            ("ab", first_order(&pa, &pb, &near_a, band(), true, (&none.0, &none.1), None)),
            ("ba", first_order(&pb, &pa, &near_b, band(), true, (&none.0, &none.1), None)),
        ] {
            let tag = match &got {
                Outcome::Certified { .. } => "certified",
                Outcome::Split { .. } => "split",
                Outcome::Crosses(_) => "crosses",
                Outcome::Refuse(_) => "refuse",
                _ => "other",
            };
            *outcomes.entry(format!("{} turned={t} truth={truth}", tag)).or_default() += 1;
            if matches!(got, Outcome::Certified { .. }) {
                certified += 1;
                if truth {
                    bad.push(format!("case {k} {order}: alpha {a_deg:.3} delta {delta_deg:.3} theta {theta_deg:e} s {:.3e} turned {t}: {got:?}", c.s));
                }
            }
        }
    }
    println!("eps {:e}: {certified} certified, {crossing} crossing cases, {turned} turned; {outcomes:#?}", band().zero());
    for b in &bad {
        println!("BAD {b}");
    }
    assert!(bad.is_empty());
}

/// An arc of radius `r` along direction `d` from the origin, bending to `sgn`; `arrives`: its
/// parameter ends at the origin.
fn arc_from(n: u64, ends: [u64; 2], d: [f64; 2], r: f64, sgn: f64, phi: f64, arrives: bool) -> (Rim, V3) {
    let c = [-d[1] * sgn * r, d[0] * sgn * r, 0.0];
    let a = [d[1] * sgn, -d[0] * sgn];
    let b = d;
    let far = [c[0] + r * (phi.cos() * a[0] + phi.sin() * b[0]), c[1] + r * (phi.cos() * a[1] + phi.sin() * b[1]), 0.0];
    let (axis, uref) = if arrives {
        (-sgn, [phi.cos() * a[0] + phi.sin() * b[0], phi.cos() * a[1] + phi.sin() * b[1]])
    } else {
        (sgn, a)
    };
    let circle = geom::Curve3::circle(
        pt(c),
        Vec3::new(at(0.0), at(0.0), at(axis)),
        geom_core::Size::fixture(at(r)),
        Vec3::new(at(uref[0]), at(uref[1]), at(0.0)),
    );
    (
        Rim {
            key: key(n),
            arc: Some(run_edge((circle, (at(0.0), at(phi))))),
            ends: ends.map(key),
            uses: uses(true),
            ..Rim::bare()
        },
        far,
    )
}

fn tag(r: &Result<Presentation<'_>, Unpresented>) -> String {
    match r {
        Ok(p) => {
            let ps = p.pieces();
            if ps.iter().any(|p| matches!(p.map, Map::Affine { .. }) && !p.corner) { "T".into() } else { "R".into() }
        }
        Err(Unpresented::Structural(_)) => "S".into(),
        Err(Unpresented::Local(_)) => "L".into(),
        Err(_) => "C".into(),
    }
}

/// A hair from a horn: what each depth says, by the stored chart alone and with the turned one.
#[test]
fn r10475_near_horn_table() {
    use super::super::{Sheet, curved_walls, in_reach};
    let surface = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::new(at(0.0), at(0.0), at(1.0)), Vec3::new(at(1.0), at(0.0), at(0.0))),
    };
    for (r1, r2, s1, s2) in [(1.0, 1.0, 1.0, -1.0), (1.0, 1e3, 1.0, 1.0), (1.0, 1.0, -1.0, 1.0), (1e4, 1e4, 1.0, -1.0)] {
        for mid_deg in [37.0f64] {
            for delta in [1.0f64, 0.5, 0.2, 0.1, 0.03, 1e-2f64, 1e-4, 1e-8, 3e-9, 1e-9, 0.0] {
                for reflex in [false, true] {
                    let (ae, af) = if reflex { (mid_deg.to_radians() - delta / 2.0, mid_deg.to_radians() + delta / 2.0) } else { (mid_deg.to_radians() + delta / 2.0, mid_deg.to_radians() - delta / 2.0) };
                    let (e1, far1) = arc_from(1, [2, 1], [ae.cos(), ae.sin()], r1, s1, 0.5, true);
                    let (e2, far2) = arc_from(2, [1, 3], [af.cos(), af.sin()], r2, s2, 0.5 / r2.max(1.0) * 1.0, false);
                    let b = boundary(vec![e1, e2], &[(2, far1), (1, [0.0; 3]), (3, far2)]);
                    let mut row = String::new();
                    let mut row0 = String::new();
                    let mut why = String::new();
                    for k in 0..36 {
                        let h = 0.05 * 0.5f64.powi(k);
                        let (u, v) = ((-h, h * 0.9), (-h * 0.8, h));
                        let ball = chart_ball(&surface, u, v);
                        let local = Local::of(&b, ball, band());
                        let piece = Piece { toward: None, face: FaceKey::default(), surface: &surface, whole: false, boundary: &b, u, v, local: &local, ball };
                        let walls = in_reach(&piece);
                        let stored = curved_walls(&piece, &walls, [Sheet::Free; 2], &[0], &[key(1)], band());
                        row0 += &stored.map(|r| tag(&r)).unwrap_or("-".into());
                        row += &tag(&present_plane(&piece, &[0], &[key(1)], band()));
                        why += &super::TURNED_WHY.with(|w| w.take());
                    }
                    println!("r=({r1},{r2}) s=({s1},{s2}) mid {mid_deg} delta {delta:e} reflex {reflex}\n  stored {row0}\n  with   {row}\n  turned {why}");
                }
            }
        }
    }
}
