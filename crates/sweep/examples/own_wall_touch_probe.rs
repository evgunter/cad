//! **Ops at a line where a solid touches its own wall, at random.** A
//! review probe for PR 11429 (`topo`'s `recl::BesideFace` and
//! `recl::edges_survive`).
//!
//! A body is a wall, whose face holds the line `x = y = 0`, with wedges added
//! to it or cut from it by an edge on that line, whose ends lie inside the
//! wall or on its rim. A tool with an edge on the same line meets it in the
//! three ops, both ways round. Every piece is convex, and a result's volume
//! is counted from the pieces' half-spaces alone (inclusion and exclusion
//! over their intersections), so no reading of the kernel's enters it.
//!
//! `own_wall_touch_probe <family> <first seed> <seeds> [threads]` prints one
//! line for each op, sorted, so two builds' outputs diff. The families:
//!
//! - `line`: flat prisms and tetrahedra, at rest or turned;
//! - `near`: the same, a piece shifted by 0.3 to 1000 ε;
//! - `graft`: the body's added pieces as separate solids of one body, grafted;
//! - `rest`: as `graft`, a piece in two resting on the wall by a face;
//! - `tilt`: as `line`, a piece turned by 0.3 to 1000 ε about a point of the
//!   line;
//! - `both`: as `line`, the tool too a wall with two or three wedges;
//! - `lap`: a body of grafted solids, two of them overlapping at the line. What
//!   two of its solids hold may be in a result once or with each, and `LAPPED`
//!   says that a volume is one of those;
//! - `step`: the wall and the wedge stand on a block, the line's end at its top;
//! - `row`: the tracker row's sweep, seeds 0 to 287;
//! - `curved`: the wall a cylinder, the line one of its rulings.
//!
//! `CAD_TOLERANCE_EPS` picks the ε. With `RECORD` set, a grafted body records
//! its own solids' touches where the census can. Each result's records are
//! checked against its cells' points: none names two cells that lie apart, and
//! none is there twice.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::disallowed_methods,
    missing_docs
)]

use geom_core::{Point2, Tol};
use std::panic::{AssertUnwindSafe, catch_unwind};
use topo::test_support::meeting::{Pose, posed_pyramid};
use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

type P3 = [f64; 3];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn of<X: Copy>(&mut self, xs: &[X]) -> X {
        xs[(self.next() % xs.len() as u64) as usize]
    }
    fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }
}

#[derive(Clone, Debug)]
enum Piece {
    /// A convex polygon (counterclockwise) swept along `n` from `z.0` to
    /// `z.1` in the right-handed frame `[o, u, v, n]`.
    Prism([P3; 4], Vec<(f64, f64)>, (f64, f64)),
    Tet([P3; 4]),
    /// The cylinder about `(x, y)`, its seams at the bearing, over `z`.
    Disk((f64, f64), f64, f64, (f64, f64)),
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P3) -> P3 {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}
const WORLD: [P3; 4] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
];
fn lift(f: &[P3; 4], x: f64, y: f64, z: f64) -> P3 {
    [0, 1, 2].map(|i| f[0][i] + x * f[1][i] + y * f[2][i] + z * f[3][i])
}

impl Piece {
    fn shifted(&self, d: P3) -> Self {
        let add = |p: P3| [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
        match self {
            Self::Prism(f, p, z) => Self::Prism([add(f[0]), f[1], f[2], f[3]], p.clone(), *z),
            Self::Tet(t) => Self::Tet(t.map(add)),
            Self::Disk(..) => self.clone(),
        }
    }

    /// Turned by the small `w` about `at`, to first order, its frame unit.
    fn leaned(&self, w: P3, at: P3) -> Self {
        let turn = |v: P3| {
            let d = cross(w, v);
            [v[0] + d[0], v[1] + d[1], v[2] + d[2]]
        };
        let about = |p: P3| {
            let q = turn(sub(p, at));
            [q[0] + at[0], q[1] + at[1], q[2] + at[2]]
        };
        match self {
            Self::Prism(f, p, z) => {
                let n = unit(turn(f[3]));
                let u = turn(f[1]);
                let v = unit(cross(n, u));
                Self::Prism([about(f[0]), cross(v, n), v, n], p.clone(), *z)
            }
            Self::Tet(t) => Self::Tet(t.map(about)),
            Self::Disk(..) => self.clone(),
        }
    }

    fn body(&self, pose: &Pose, tol: Tol) -> AtRestBody<f64> {
        match self {
            Self::Prism(f, poly, z) => {
                let mut body = Body::<f64>::new();
                prism_ops(
                    &mut body,
                    poly,
                    *z,
                    |x, y, z| pose.at(lift(f, x, y, z)),
                    FaceGeometry::Certified,
                    tol,
                );
                describe_as_intersections(&mut body, tol);
                topo::finish(topo::Built::of(body), tol).unwrap()
            }
            Self::Tet([a, b, c, d]) => {
                let n = cross(sub(*b, *a), sub(*c, *a));
                let base = if dot(n, sub(*d, *a)) > 0.0 {
                    [*a, *b, *c]
                } else {
                    [*a, *c, *b]
                };
                posed_pyramid(&base, *d, pose, tol)
            }
            Self::Disk((x, y), r, at, z) => {
                let (s, c) = at.sin_cos();
                let ends = [(x + r * c, y + r * s), (x - r * c, y - r * s)];
                let outline = ends.map(|(x, y)| (Point2::new(x, y), 1.0)).to_vec();
                let body = sweep::test_support::prism_at(outline, z.0, z.1 - z.0, tol);
                topo::finish(topo::Built::of(body), tol).unwrap()
            }
        }
    }

    /// `n · x ≤ d`, each face's.
    fn half_spaces(&self) -> Vec<(P3, f64)> {
        match self {
            Self::Prism(f, poly, z) => {
                let mut out = vec![
                    (f[3], dot(f[3], f[0]) + z.1),
                    (f[3].map(|x| -x), -dot(f[3], f[0]) - z.0),
                ];
                for i in 0..poly.len() {
                    let ((x0, y0), (x1, y1)) = (poly[i], poly[(i + 1) % poly.len()]);
                    let (p, q) = (lift(f, x0, y0, 0.0), lift(f, x1, y1, 0.0));
                    let n = unit(cross(sub(q, p), f[3]));
                    out.push((n, dot(n, p)));
                }
                out
            }
            Self::Tet(t) => (0..4)
                .map(|k| {
                    let o = [0, 1, 2, 3].into_iter().filter(|&i| i != k);
                    let o: Vec<P3> = o.map(|i| t[i]).collect();
                    let n = unit(cross(sub(o[1], o[0]), sub(o[2], o[0])));
                    let n = if dot(n, sub(t[k], o[0])) > 0.0 {
                        n.map(|x| -x)
                    } else {
                        n
                    };
                    (n, dot(n, o[0]))
                })
                .collect(),
            Self::Disk((x, y), r, _, z) => {
                let mut out = vec![([0.0, 0.0, 1.0], z.1), ([0.0, 0.0, -1.0], -z.0)];
                // Sides whose polygon has the circle's area.
                let k = 720;
                let t = std::f64::consts::PI / f64::from(k);
                let apothem = r * (t / t.tan()).sqrt();
                for i in 0..k {
                    let (s, c) = (2.0 * t * f64::from(i)).sin_cos();
                    out.push(([c, s, 0.0], c * x + s * y + apothem));
                }
                out
            }
        }
    }
}

/// The volume where every half-space holds.
fn volume(planes: &[(P3, f64)]) -> f64 {
    let mut own: Vec<(P3, f64)> = Vec::new();
    for &(n, d) in planes {
        if let Some(o) = own
            .iter_mut()
            .find(|o| dot(sub(o.0, n), sub(o.0, n)) < 1e-22)
        {
            o.1 = o.1.min(d);
        } else {
            own.push((n, d));
        }
    }
    let mut six = 0.0;
    for (i, &(n, d)) in own.iter().enumerate() {
        let a = if n[0].abs() < 0.6 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = unit(cross(n, a));
        let v = cross(n, u);
        let mut poly: Vec<P3> = [(-9.0, -9.0), (9.0, -9.0), (9.0, 9.0), (-9.0, 9.0)]
            .map(|(x, y)| [0, 1, 2].map(|k| d * n[k] + x * u[k] + y * v[k]))
            .to_vec();
        for (j, &(m, e)) in own.iter().enumerate() {
            if i == j || poly.is_empty() {
                continue;
            }
            let mut out = Vec::with_capacity(poly.len() + 1);
            for k in 0..poly.len() {
                let (p, q) = (poly[k], poly[(k + 1) % poly.len()]);
                let (sp, sq) = (dot(m, p) - e, dot(m, q) - e);
                if sp <= 0.0 {
                    out.push(p);
                }
                if (sp < 0.0 && sq > 0.0) || (sp > 0.0 && sq < 0.0) {
                    let t = sp / (sp - sq);
                    out.push([0, 1, 2].map(|c| p[c] + t * (q[c] - p[c])));
                }
            }
            poly = out;
        }
        for k in 1..poly.len().saturating_sub(1) {
            let c = cross(sub(poly[k], poly[0]), sub(poly[k + 1], poly[0]));
            six += dot(c, n) * d;
        }
    }
    six / 6.0
}

/// The volume of the points whose set of holding pieces `keep` takes.
fn count(pieces: &[Piece], keep: impl Fn(usize) -> bool) -> f64 {
    let n = pieces.len();
    let hs: Vec<_> = pieces.iter().map(Piece::half_spaces).collect();
    // The volume inside every piece of `s`, then inside exactly those.
    let mut vol: Vec<f64> = (0..1usize << n)
        .map(|s| {
            if s == 0 {
                return 0.0;
            }
            let all = (0..n).filter(|i| s >> i & 1 == 1);
            volume(&all.flat_map(|i| hs[i].clone()).collect::<Vec<_>>())
        })
        .collect();
    for i in 0..n {
        for s in 0..1usize << n {
            if s >> i & 1 == 0 {
                vol[s] -= vol[s | 1 << i];
            }
        }
    }
    (1..1usize << n).filter(|&s| keep(s)).map(|s| vol[s]).sum()
}

fn dir(a: f64) -> (f64, f64) {
    let (s, c) = a.to_radians().sin_cos();
    (c, s)
}

fn angle(r: &mut Rng, a: f64, b: f64) -> f64 {
    if r.chance(0.25) {
        15.0 * (r.within(a, b) / 15.0).round()
    } else {
        r.within(a, b)
    }
}

/// A wedge about the line over bearings `a0` to `a1` and heights `z`.
fn wedge(r: &mut Rng, a0: f64, a1: f64, z: (f64, f64), flat: bool) -> Piece {
    let (p, q) = (dir(a0), dir(a1));
    let (l, m) = (r.within(0.4, 0.9), r.within(0.4, 0.9));
    if flat || r.chance(0.65) {
        return Piece::Prism(
            WORLD,
            vec![(0.0, 0.0), (l * p.0, l * p.1), (m * q.0, m * q.1)],
            z,
        );
    }
    let h = [r.within(-0.2, 1.2), r.within(-0.2, 1.2)];
    Piece::Tet([
        [0.0, 0.0, z.0],
        [0.0, 0.0, z.1],
        [l * p.0, l * p.1, h[0]],
        [m * q.0, m * q.1, h[1]],
    ])
}

struct Scene {
    /// Each piece, and whether it is added or cut.
    body: Vec<(Piece, bool)>,
    tool: Vec<(Piece, bool)>,
    pose: Pose,
}

/// One wedge's bearings within `(from, to)`, at least 8° wide.
fn bearings(r: &mut Rng, from: f64, to: f64) -> (f64, f64) {
    loop {
        let (a, b) = (angle(r, from, to), angle(r, from, to));
        let (a, b) = (a.min(b), a.max(b));
        if (8.0..172.0).contains(&(b - a)) && a >= from && b <= to {
            return (a, b);
        }
    }
}

fn scene(family: &str, seed: u64, eps: f64) -> Scene {
    let mut r = Rng(seed.wrapping_mul(0x5851_F42D_4C95_7F2D) ^ 0x11429);
    let r = &mut r;
    let curved = family == "curved";
    // The wall's material is at bearings `turn + 180` to `turn + 360`.
    let turn = if curved {
        0.0
    } else {
        r.of(&[0.0, 0.0, 30.0, 97.3])
    };
    let rim = r.of(&[(0.0, 1.0), (0.0, 1.0), (0.2, 1.0), (-0.5, 1.5), (0.0, 0.6)]);
    let wall = if curved {
        Piece::Disk((0.0, -1.2), 1.2, r.within(0.3, 1.2), rim)
    } else {
        let (c, s) = dir(turn);
        // The wall seen along its normal: its rim runs across the line at a
        // slope, at `rim`.
        let slope = |r: &mut Rng| {
            if r.chance(0.5) {
                0.0
            } else {
                r.within(-0.12, 0.12)
            }
        };
        let (low, high) = (slope(r), slope(r));
        let f = [[0.0; 3], [-c, -s, 0.0], [0.0, 0.0, 1.0], [-s, c, 0.0]];
        let at = |u: f64, z: f64, m: f64| (u, z + m * u);
        Piece::Prism(
            f,
            vec![
                at(-1.4, rim.0, low),
                at(1.6, rim.0, low),
                at(1.6, rim.1, high),
                at(-1.4, rim.1, high),
            ],
            (-1.7, 0.0),
        )
    };
    let mut body = vec![(wall, true)];
    let heights = |r: &mut Rng| loop {
        let (a, b) = (
            r.of(&[0.0, 0.0, 0.2, 0.4, rim.0]),
            r.of(&[1.0, 1.0, 0.6, 0.8, rim.1]),
        );
        if b - a > 0.15 {
            return (a, b);
        }
    };
    let k = r.of(&[1, 1, 1, 2]);
    for _ in 0..k {
        let z = heights(r);
        if !curved && r.chance(0.3) {
            let (a, b) = bearings(r, turn + 181.0, turn + 359.0);
            body.push((wedge(r, a, b, z, curved), false));
        } else {
            let (a, b) = bearings(r, turn + 1.0, turn + 179.0);
            // A solid that rests on the wall by a face, and has an edge on
            // the line.
            let a = if family == "rest" && r.chance(0.5) {
                turn
            } else {
                a
            };
            body.push((wedge(r, a, b, z, curved), true));
        }
    }
    let k = r.of(&[1, 1, 1, 2]);
    let mut tool = Vec::new();
    for _ in 0..k {
        let z = heights(r);
        let from = r.within(0.0, 360.0).floor();
        let (a, b) = bearings(r, from, from + 180.0);
        tool.push((wedge(r, a, b, z, curved), true));
    }
    if family == "tilt" {
        let k = r.of(&[0.3, 0.9, 1.5, 3.0, 10.0, 1000.0]) * eps;
        let a = r.within(0.0, std::f64::consts::TAU);
        let w = [k * a.cos(), k * a.sin(), 0.0];
        let at = [0.0, 0.0, r.of(&[0.0, 0.5, 1.0])];
        if r.chance(0.5) {
            let last = body.len() - 1;
            body[last].0 = body[last].0.leaned(w, at);
        } else {
            tool[0].0 = tool[0].0.leaned(w, at);
        }
    }
    if family == "both" {
        // The tool's own wall, its face on the line too, and its wedges.
        let side = r.within(0.0, 360.0);
        let (c, s) = dir(side);
        let at = |x: f64, y: f64| (x * c - y * s, x * s + y * c);
        let z = heights(r);
        let own = vec![at(-0.7, -0.6), at(0.8, -0.6), at(0.8, 0.0), at(-0.7, 0.0)];
        tool = vec![(Piece::Prism(WORLD, own, z), true)];
        for _ in 0..r.of(&[1, 2, 2]) {
            let z = heights(r);
            let (a, b) = bearings(r, side + 1.0, side + 179.0);
            tool.push((wedge(r, a, b, z, false), true));
        }
        let z = heights(r);
        let (a, b) = bearings(r, turn + 1.0, turn + 179.0);
        body.push((wedge(r, a, b, z, false), true));
    }
    if family == "lap" {
        let z = heights(r);
        let (from, to) = if r.chance(0.5) {
            (1.0, 179.0)
        } else {
            (150.0, 320.0)
        };
        let (a, b) = bearings(r, turn + from, turn + to);
        body.push((wedge(r, a, b, z, false), true));
    }
    if family == "step" {
        let base = vec![(-2.0, -2.1), (2.2, -2.1), (2.2, 1.9), (-2.0, 1.9)];
        let top = rim.0;
        body.insert(0, (Piece::Prism(WORLD, base, (top - 1.0, top)), true));
        // The wall stands level on the block, and so does the last wedge.
        let (c, s) = dir(turn);
        let f = [[0.0; 3], [-c, -s, 0.0], [0.0, 0.0, 1.0], [-s, c, 0.0]];
        let side = vec![(-1.4, top), (1.6, top), (1.6, rim.1), (-1.4, rim.1)];
        body[1].0 = Piece::Prism(f, side, (-1.7, 0.0));
        let (a, b) = bearings(r, turn + 1.0, turn + 179.0);
        let high = r.of(&[rim.1, rim.1 + 0.2, rim.1 - 0.1]);
        body.truncate(2);
        body.push((wedge(r, a, b, (top, high), true), true));
        let (a, b) = bearings(r, 0.0, 360.0);
        let low = r.of(&[top, top, top + 0.1, top - 0.3]);
        let high = r.of(&[rim.1, rim.1, rim.1 + 0.2]);
        tool = vec![(wedge(r, a, b, (low, high), true), true)];
    }
    if family == "row" {
        let flat = |c: &[(f64, f64)], z| (Piece::Prism(WORLD, c.to_vec(), z), true);
        let full = (0.0, 1.0);
        let (k, width) = (seed % 24, [30.0, 45.0, 90.0][(seed / 24 % 3) as usize]);
        let z = [(0.0, 1.0), (0.4, 1.0), (0.0, 0.6), (0.3, 0.7)][(seed / 72 % 4) as usize];
        let (p, q) = (dir(15.0 * k as f64), dir(15.0 * k as f64 + width));
        return Scene {
            body: vec![
                flat(&[(-3.0, 0.0), (3.0, 0.0), (3.0, 3.0), (-3.0, 3.0)], full),
                flat(&[(0.0, 0.0), (-0.5, -2.0), (0.5, -2.0)], full),
                flat(
                    &[(-1.0, -3.0), (4.0, -3.0), (4.0, -2.0), (-1.0, -2.0)],
                    full,
                ),
                flat(&[(2.5, -2.0), (4.0, -2.0), (4.0, 1.0), (2.5, 1.0)], full),
            ],
            tool: vec![flat(
                &[(0.0, 0.0), (0.9 * p.0, 0.9 * p.1), (0.9 * q.0, 0.9 * q.1)],
                z,
            )],
            pose: Pose::rest(),
        };
    }
    if family == "near" {
        let k = r.of(&[0.3, 0.9, 1.5, 3.0, 10.0, 1000.0]) * eps;
        let a = r.within(0.0, std::f64::consts::TAU);
        let d = [
            k * a.cos(),
            k * a.sin(),
            if r.chance(0.3) { k } else { 0.0 },
        ];
        if r.chance(0.5) {
            let last = body.len() - 1;
            body[last].0 = body[last].0.shifted(d);
        } else {
            tool[0].0 = tool[0].0.shifted(d);
        }
    }
    let pose = if !curved && r.chance(0.4) {
        let axis = [r.within(-1.0, 1.0), r.within(-1.0, 1.0), r.within(0.2, 1.0)];
        Pose::turn("", axis, r.within(0.1, 3.0), [0.3, -0.2, 0.5])
    } else {
        Pose::rest()
    };
    Scene { body, tool, pose }
}

/// A refusal's text, its keys' digits taken out.
fn short(e: &impl core::fmt::Debug) -> String {
    let mut out = String::new();
    for c in format!("{e:?}").chars() {
        if c.is_ascii_digit() && out.ends_with('#') {
            continue;
        }
        out.push(if c.is_ascii_digit() { '#' } else { c });
    }
    out.truncate(150);
    out
}

/// `body` holding the records of its own solids' touches, or as it is where the
/// census leaves one unread.
fn recorded(body: AtRestBody<f64>, tol: Tol) -> AtRestBody<f64> {
    let groups: std::collections::BTreeMap<_, u32> =
        body.solids().map(|(s, _)| s).zip(0..).collect();
    let got = topo::record_at_rest(
        &body,
        &topo::ContactRecords::default(),
        |records| {
            topo::validate_pseudomanifold(&body, records, tol)
                .err()
                .unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
        geom_core::Band::linear(tol).unwrap(),
    );
    if !got.findings.is_empty() {
        return body;
    }
    topo::finish(
        topo::Built::of(body.clone().into_body()).recording(got.records),
        tol,
    )
    .unwrap_or(body)
}

/// The records that name two cells lying apart, or that are there twice: each
/// vertex against a vertex, a straight edge or a plane, each pair of straight
/// edges for a stretch in common or a crossing.
fn bad_records(body: &Body<f64>, records: &topo::ContactRecords, eps: f64) -> Vec<String> {
    use topo::ContactKind as K;
    let at = |v| {
        let p = topo::readback::vertex_point(body, v).unwrap();
        [p.x, p.y, p.z]
    };
    let ends = |e| {
        let (v, w) = body.edge_vertices(e).unwrap();
        [at(v), at(w)]
    };
    let len = |v: P3| dot(v, v).sqrt();
    // How far `p` lies from the segment.
    let off = |p: P3, [a, b]: [P3; 2]| {
        let d = sub(b, a);
        let t = (dot(sub(p, a), d) / dot(d, d)).clamp(0.0, 1.0);
        len(sub(p, [0, 1, 2].map(|i| a[i] + t * d[i])))
    };
    let near = 1e-13 + 20.0 * eps;
    let mut seen: Vec<String> = Vec::new();
    let mut bad = Vec::new();
    for kind in records.kinds() {
        let name = match kind {
            K::EdgeEdge(a, b) => {
                let mut both = [format!("{a:?}"), format!("{b:?}")];
                both.sort();
                both.join(" ")
            }
            K::VertexVertex(a, b) => {
                let mut both = [format!("{a:?}"), format!("{b:?}")];
                both.sort();
                both.join(" ")
            }
            other => format!("{other:?}"),
        };
        if seen.contains(&name) {
            bad.push("twice".to_owned());
        }
        seen.push(name);
        match kind {
            K::VertexVertex(a, b) if len(sub(at(a), at(b))) > near => bad.push("VV".into()),
            K::VertexEdge(v, e) if off(at(v), ends(e)) > near => bad.push("VE".into()),
            K::EdgeEdge(a, b) => {
                let (p, q) = (ends(a), ends(b));
                // On one line, they share a stretch: two ends of the four on
                // the other edge, apart from each other.
                let on: Vec<P3> = p
                    .iter()
                    .filter(|x| off(**x, q) <= near)
                    .chain(q.iter().filter(|x| off(**x, p) <= near))
                    .copied()
                    .collect();
                let stretch = on
                    .iter()
                    .any(|x| on.iter().any(|y| len(sub(*x, *y)) > near));
                let (d, e) = (sub(p[1], p[0]), sub(q[1], q[0]));
                let n = cross(d, e);
                let crosses = len(n) > 1e-4 && (dot(sub(q[0], p[0]), n) / len(n)).abs() <= near;
                if !stretch && !crosses {
                    bad.push("EE".into());
                }
            }
            _ => {}
        }
    }
    bad
}

/// The kinds of finding the census named, each once, an unrecorded contact
/// by its cells.
fn kinds(findings: &[topo::ValidationError]) -> String {
    let word = |s: &str| -> String { s.chars().take_while(char::is_ascii_alphanumeric).collect() };
    let mut out: Vec<String> = findings
        .iter()
        .map(|f| {
            let text = format!("{f:?}");
            match text.split_once("UnrecordedContact { contact: ") {
                Some((_, cells)) => format!("Unrecorded{}", word(cells)),
                None => word(&text),
            }
        })
        .collect();
    out.sort();
    out.dedup();
    out.join("+")
}

/// `got` in one word or few, and its body.
fn verdict(
    got: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
    slack: f64,
    tol: Tol,
) -> (String, Option<AtRestBody<f64>>) {
    let built = match got {
        Err(e) => return (format!("REFUSED {}", short(&e)), None),
        Ok(BooleanResult::Empty) if want.abs() <= slack => return ("ok, empty".into(), None),
        Ok(BooleanResult::Empty) => return (format!("WRONG empty, want {want}"), None),
        Ok(BooleanResult::Body(b)) => b,
    };
    let volume = topo::test_support::pinned_volume("a result", &built.body, tol).volume;
    let mut say = if (volume - want).abs() <= slack {
        "ok".to_owned()
    } else {
        format!("WRONG volume {volume}, want {want}")
    };
    if let Err(e) = topo::validate_pseudomanifold(&built.body, built.contacts(), tol) {
        say = format!("{say}, CENSUS {}", kinds(&e));
    }
    for bad in bad_records(&built.body, built.contacts(), tol.eps()) {
        say = format!("{say}, BADRECORD {bad}");
    }
    (say, Some(built.body.clone()))
}

fn run(family: &str, seed: u64) -> Vec<String> {
    let tol = Tol::witness();
    let eps = tol.eps();
    let curved = family == "curved";
    let record = std::env::var_os("RECORD").is_some();
    let slack = if curved { 2e-4 } else { 1e-8 + 100.0 * eps };
    let s = scene(family, seed, eps);
    let mut lines = Vec::new();
    let mut made = Vec::new();
    for (name, pieces) in [("body", &s.body), ("tool", &s.tool)] {
        let all: Vec<Piece> = pieces.iter().map(|p| p.0.clone()).collect();
        let mut body: Option<AtRestBody<f64>> = None;
        for (i, (piece, add)) in pieces.iter().enumerate() {
            let p = piece.body(&s.pose, tol);
            let Some(b) = &body else {
                body = Some(p);
                continue;
            };
            if matches!(family, "graft" | "rest" | "lap") && *add {
                let mut both = b.clone().into_body();
                topo::instance::graft_disjoint(&mut both, &p.into_body()).unwrap();
                match topo::finish(topo::Built::of(both), tol) {
                    Ok(b) => body = Some(if record { recorded(b, tol) } else { b }),
                    Err(e) => {
                        lines.push(format!("{seed:06} {name} {i}: REFUSED graft {}", short(&e)));
                        return lines;
                    }
                }
                continue;
            }
            let held = |set: usize| {
                (0..=i).fold(
                    false,
                    |h, j| {
                        if set >> j & 1 == 0 { h } else { pieces[j].1 }
                    },
                )
            };
            let want = count(&all[..=i], held);
            let got = if *add {
                topo::union(b, &p, tol)
            } else {
                topo::subtract(b, &p, tol)
            };
            let (say, next) = verdict(got, want, slack, tol);
            lines.push(format!("{seed:06} {name} {i}: {say}"));
            // A step that is wrong ends the scene: its ops say nothing new.
            // On a curved wall the census reads few bodies whole, so there
            // only a record left out does.
            let unread = say.contains("CENSUS") && !curved || say.contains("Unrecorded");
            if next.is_none() || !say.starts_with("ok") || unread {
                return lines;
            }
            body = next;
        }
        made.push(body.unwrap());
    }
    let (b, t) = (&made[0], &made[1]);
    let n = s.body.len();
    let all: Vec<Piece> = s.body.iter().chain(&s.tool).map(|p| p.0.clone()).collect();
    let held = |list: &[(Piece, bool)], set: usize| {
        list.iter()
            .enumerate()
            .fold(false, |h, (j, p)| if set >> j & 1 == 0 { h } else { p.1 })
    };
    let want = |f: &dyn Fn(bool, bool) -> bool| {
        count(&all, |set| f(held(&s.body, set), held(&s.tool, set >> n)))
    };
    let (u, bt, tb, m) = (
        want(&|b, t| b || t),
        want(&|b, t| b && !t),
        want(&|b, t| t && !b),
        want(&|b, t| b && t),
    );
    type Op =
        fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;
    for (tag, op, x, y, want) in [
        ("B+T", topo::union as Op, b, t, u),
        ("T+B", topo::union as Op, t, b, u),
        ("B-T", topo::subtract as Op, b, t, bt),
        ("T-B", topo::subtract as Op, t, b, tb),
        ("B&T", topo::intersect as Op, b, t, m),
        ("T&B", topo::intersect as Op, t, b, m),
    ] {
        let say = catch_unwind(AssertUnwindSafe(|| {
            verdict(op(x, y, tol), want, slack, tol).0
        }));
        let mut say = say.unwrap_or_else(|_| "PANIC".into());
        if family == "lap" && say.starts_with("WRONG volume ") {
            // The solids of the body that hold a point: one more for each
            // piece grafted, none past a cut.
            let solids = |set: usize| {
                s.body
                    .iter()
                    .enumerate()
                    .fold(0_usize, |h, (j, p)| match (set >> j & 1, p.1) {
                        (0, _) => h,
                        (_, true) => h + 1,
                        (_, false) => 0,
                    })
            };
            let more = |f: &dyn Fn(bool) -> bool| {
                (2..=3)
                    .map(|m| count(&all, |set| solids(set) >= m && f(held(&s.tool, set >> n))))
                    .sum::<f64>()
            };
            let got: f64 = say[13..].split(',').next().unwrap().parse().unwrap();
            let within: &[f64] = &match tag {
                "B+T" | "T+B" => [want + more(&|_| true), want + more(&|t| !t)],
                "B-T" => [want + more(&|t| !t); 2],
                "T-B" => [want; 2],
                _ => [want + more(&|t| t); 2],
            };
            if within.iter().any(|w| (w - got).abs() <= slack) {
                say = say.replacen("WRONG", "LAPPED", 1);
            }
        }
        lines.push(format!("{seed:06} {tag}: {say}"));
    }
    lines
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let family = args[0].as_str();
    let (first, seeds): (u64, u64) = (args[1].parse().unwrap(), args[2].parse().unwrap());
    let threads: u64 = args.get(3).map_or(1, |a| a.parse().unwrap());
    if std::env::var_os("SHOW").is_some() {
        let s = scene(family, first, Tol::witness().eps());
        println!("body {:#?}\ntool {:#?}", s.body, s.tool);
    }
    println!("# {family}, eps {:e}", Tol::witness().eps());
    let next = std::sync::atomic::AtomicU64::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= seeds {
                        break;
                    }
                    let seed = first + i;
                    let lines = catch_unwind(|| run(family, seed))
                        .unwrap_or_else(|_| vec![format!("{seed:06} scene: PANIC")]);
                    out.lock().unwrap().push((seed, lines));
                }
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort();
    for line in out.into_iter().flat_map(|(_, l)| l) {
        println!("{line}");
    }
}
