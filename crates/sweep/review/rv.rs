//! Review probes: a ruled edge in another solid's face, against an oracle.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]
#[path = "../tests/common/mod.rs"]
mod common;
#[path = "../tests/line_contact_support.rs"]
mod line_contact_support;
#[path = "../tests/mate2_common/mod.rs"]
mod mate2_common;
#[path = "../tests/a_recorded_line_in_a_face_is_confirmed_with_its_sides.rs"]
mod recorded;
#[path = "../tests/a_ruled_edge_in_another_solids_face.rs"]
mod ruled;
use core::f64::consts::PI;
use geom_core::{Band, CertifiedBounds, Decide, Interval, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{corners, extruded, prism_on, revolved_about_y_at, sketch_from_axes};
use topo::{
    AtRestPolicy, Body, Built, Cell, CensusContact, CertifiedPolicy, ContactRecords,
    ValidationError,
};

type P2 = (f64, f64);
/// A closed section: vertex and the bulge of the segment leaving it.
type Sec = Vec<(f64, f64, f64)>;

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
    fn b(&mut self) -> bool {
        self.u() < 0.5
    }
}

struct Arc {
    c: P2,
    r: f64,
    mid: P2,
    half: f64,
}
fn arc(a: P2, b: P2, bulge: f64) -> Arc {
    let th = 4.0 * bulge.atan();
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let ch = dx.hypot(dy);
    let r = (ch / (2.0 * (th / 2.0).sin())).abs();
    let h = (ch / 2.0) / (th / 2.0).tan();
    let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let c = (mx - dy / ch * h, my + dx / ch * h);
    // direction of the arc's middle from the centre
    let s = if bulge > 0.0 { 1.0 } else { -1.0 };
    Arc {
        c,
        r,
        mid: (s * dy / ch, -s * dx / ch),
        half: th.abs() / 2.0,
    }
}
impl Arc {
    fn has(&self, q: P2) -> bool {
        let (x, y) = (q.0 - self.c.0, q.1 - self.c.1);
        (x * self.mid.0 + y * self.mid.1) >= x.hypot(y) * self.half.cos()
    }
}
/// Signed depth of `q` in the section: positive inside, by the distance to
/// its boundary.
fn depth(s: &Sec, q: P2) -> f64 {
    let n = s.len();
    let mut d = f64::MAX;
    let mut cross = 0;
    let (dc, ds) = (0.7312_f64.cos(), 0.7312_f64.sin());
    for i in 0..n {
        let (x0, y0, b) = s[i];
        let (x1, y1, _) = s[(i + 1) % n];
        if b == 0.0 {
            let (ex, ey) = (x1 - x0, y1 - y0);
            let t = (((q.0 - x0) * ex + (q.1 - y0) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
            d = d.min((q.0 - x0 - t * ex).hypot(q.1 - y0 - t * ey));
            let den = dc * ey - ds * ex;
            let u = ((x0 - q.0) * ey - (y0 - q.1) * ex) / den;
            let v = ((x0 - q.0) * ds - (y0 - q.1) * dc) / den;
            if u > 0.0 && (0.0..1.0).contains(&v) {
                cross += 1;
            }
        } else {
            let a = arc((x0, y0), (x1, y1), b);
            let (x, y) = (q.0 - a.c.0, q.1 - a.c.1);
            let rr = x.hypot(y);
            d = d.min(if a.has(q) {
                (rr - a.r).abs()
            } else {
                (q.0 - x0).hypot(q.1 - y0).min((q.0 - x1).hypot(q.1 - y1))
            });
            let bq = x * dc + y * ds;
            let disc = bq * bq - (rr - a.r) * (rr + a.r);
            if disc > 0.0 {
                for u in [-bq - disc.sqrt(), -bq + disc.sqrt()] {
                    if u > 0.0 && a.has((q.0 + u * dc, q.1 + u * ds)) {
                        cross += 1;
                    }
                }
            }
        }
    }
    if cross % 2 == 1 { d } else { -d }
}

fn verts<T: Decide>(s: &Sec) -> Vec<(Point2<T>, T)> {
    s.iter()
        .map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b)))
        .collect()
}
fn tol() -> Tol {
    Tol::witness()
}
fn graft<T: AtRestPolicy + Decide>(a: &Body<T>, b: &Body<T>) -> Body<T> {
    let mut m = a.clone();
    topo::graft_disjoint(&mut m, b).unwrap();
    m
}
fn found<T: Decide + CertifiedPolicy + CertifiedBounds>(m: &Body<T>) -> Vec<ValidationError> {
    topo::validate_pseudomanifold(m, &ContactRecords::default(), tol())
        .err()
        .unwrap_or_default()
}
fn caught<R>(f: impl FnOnce() -> R) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}

/// The deepest that some sampled point stands in both, over points within
/// `within` of the origin: a polar grid, and the middles between the walls
/// and the line `y = 0`.
fn overlap(a: &dyn Fn(P2) -> f64, b: &dyn Fn(P2) -> f64, walls: &[Vec<P2>], within: f64) -> f64 {
    let mut best = f64::MIN;
    let mut at = |q: P2| {
        if q.0.hypot(q.1) <= within {
            best = best.max(a(q).min(b(q)));
        }
    };
    for w in walls {
        for &q in w {
            for f in [0.02, 0.1, 0.3, 0.5, 0.7, 0.9, 0.98] {
                at((q.0, q.1 * f));
            }
            // a deep wall over a thin plate
            for k in 0..28 {
                at((q.0, -(10f64.powf(-9.5 + 0.35 * k as f64))));
            }
        }
    }
    for i in 0..96 {
        let (s, c) = (PI * 2.0 * i as f64 / 96.0 + 0.001).sin_cos();
        for k in 0..60 {
            let r = 10f64.powf(-9.0 + 0.16 * k as f64);
            at((r * c, r * s));
        }
    }
    best
}

/// How far the origin stands from the section's sides that do not end there.
fn rest_of(s: &Sec) -> f64 {
    (1..s.len() - 1)
        .map(|i| {
            let ((x, y, _), (u, v, _)) = (s[i], s[i + 1]);
            let (ex, ey) = (u - x, v - y);
            let t = (-(x * ex + y * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
            (x + t * ex).hypot(y + t * ey)
        })
        .fold(f64::MAX, f64::min)
}

/// The points of the section's arc leaving vertex `i` near the origin.
fn along(p: P2, q: P2, b: f64, from_p: bool) -> Vec<P2> {
    if b == 0.0 {
        let (o, e) = if from_p { (p, q) } else { (q, p) };
        return (0..200)
            .map(|k| {
                let f = 10f64.powf(-9.0 * (1.0 - k as f64 / 199.0));
                (o.0 + (e.0 - o.0) * f, o.1 + (e.1 - o.1) * f)
            })
            .collect();
    }
    let a = arc(p, q, b);
    let s = if b > 0.0 { 1.0 } else { -1.0 };
    let o = if from_p { p } else { q };
    let s = if from_p { s } else { -s };
    let base = (o.1 - a.c.1).atan2(o.0 - a.c.0);
    let tot = 2.0 * a.half;
    (0..400)
        .map(|k| {
            let f = tot * 10f64.powf(-9.0 * (1.0 - k as f64 / 399.0));
            // off `o`, not the centre
            let t = s * f;
            let (sn, cs) = base.sin_cos();
            let (rx, ry) = (a.r * cs, a.r * sn);
            let v = 2.0 * (t / 2.0).sin().powi(2);
            (o.0 - rx * v - ry * t.sin(), o.1 - ry * v + rx * t.sin())
        })
        .collect()
}

/// How far behind the top (`y = 0`, from `-w1` to `w2`) a wall stands before
/// it first leaves the top's footprint: the wall goes in through the top by
/// that much, however thin the block is there.
fn goes_in(walls: &[Vec<P2>], w1: f64, w2: f64) -> f64 {
    walls
        .iter()
        .flat_map(|w| w.iter().take_while(|q| -w1 < q.0 && q.0 < w2))
        .map(|q| -q.1)
        .fold(f64::MIN, f64::max)
}

struct Tally {
    rest: u32,
    cross: u32,
    unread: u32,
    bad: u32,
    missed: u32,
}

/// A section with one or two arcs leaving the origin.
fn section(g: &mut Rng) -> Sec {
    // The wall(s): leaving the origin at an angle, bending either way.
    let lean = |g: &mut Rng| {
        let small = if g.u() < 0.6 {
            g.log(1e-7, 0.3) * if g.b() { 1.0 } else { -1.0 }
        } else if g.u() < 0.3 {
            0.0
        } else {
            g.r(-PI, PI)
        };
        if g.b() { small } else { PI - small }
    };
    let (t1, t2) = (
        lean(&mut *g),
        if g.b() { lean(&mut *g) } else { g.r(-PI, PI) },
    );
    let wall = |g: &mut Rng, t: f64, line: bool| -> (P2, f64) {
        let rho = g.log(0.03, 5.0);
        let phi = if g.b() {
            g.r(0.05, 3.6)
        } else {
            g.log(0.02, 3.6)
        };
        let phi = phi.min(2.0 / rho).max(0.02);
        if line {
            let l = g.log(0.01, 1.0);
            return ((l * t.cos(), l * t.sin()), 0.0);
        }
        let s = if g.b() { 1.0 } else { -1.0 };
        let ch = 2.0 * rho * (phi / 2.0).sin();
        let d = t + s * phi / 2.0;
        ((ch * d.cos(), ch * d.sin()), s * (phi / 4.0).tan())
    };
    let (p1, b1) = wall(&mut *g, t1, false);
    let line = g.b();
    let (p2, b2) = wall(&mut *g, t2, line);
    // Counter-clockwise: from the origin along wall 1, over, back by 2.
    let mut a: Sec = vec![(0.0, 0.0, b1), (p1.0, p1.1, 0.0)];
    if g.b() {
        let r = g.log(0.1, 2.0);
        let m = (t1 + t2) / 2.0 + if g.b() { PI } else { 0.0 };
        a.push((r * m.cos(), r * m.sin(), 0.0));
    }
    a.push((p2.0, p2.1, -b2));
    let area: f64 = {
        // sampled
        let mut pts = Vec::new();
        for i in 0..a.len() {
            let (x, y, b) = a[i];
            let (u, v, _) = a[(i + 1) % a.len()];
            pts.push((x, y));
            if b != 0.0 {
                let ar = arc((x, y), (u, v), b);
                let base = (y - ar.c.1).atan2(x - ar.c.0);
                for k in 1..60 {
                    let th = base + b.signum() * 2.0 * ar.half * k as f64 / 60.0;
                    pts.push((ar.c.0 + ar.r * th.cos(), ar.c.1 + ar.r * th.sin()));
                }
            }
        }
        (0..pts.len())
            .map(|i| {
                let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
                p.0 * q.1 - p.1 * q.0
            })
            .sum()
    };
    if area < 0.0 {
        // reversed walk
        let n = a.len();
        let r: Sec = (0..n)
            .map(|k| {
                let i = (n - k) % n;
                let j = (i + n - 1) % n;
                (a[i].0, a[i].1, -a[j].2)
            })
            .collect();
        a = r;
    }
    a
}

/// Arc-walled prisms on polygonal prisms.
fn cylinders<T: Decide + CertifiedPolicy + CertifiedBounds>(seed: u64, n: usize, gate: bool) {
    cylinders_from::<T>(seed, n, gate, false)
}

/// How far out a wall leaving at `th` up and bending down by `rho` stands
/// `z` under the plane, times a factor about one.
fn back(g: &mut Rng, rho: f64, th: f64, z: f64) -> f64 {
    let c = rho * th.sin();
    let k = if g.b() {
        g.r(0.3, 1.5)
    } else {
        g.log(0.1, 30.0)
    };
    k * (c + (c * c + 2.0 * rho * z).sqrt())
}

/// Walls that leave the top level or upward and bend back down past its end
/// or near it, on a block cut in under its top.
fn returning(g: &mut Rng, z: f64) -> (Sec, Sec) {
    let wall = |g: &mut Rng| {
        let th = if g.u() < 0.25 { 0.0 } else { g.log(1e-7, 0.6) };
        let rho = g.log(0.03, 5.0);
        let phi = g.log(0.02, 2.0).max(3.0 * th).min(th + 1.4).min(2.0 / rho);
        let ch = 2.0 * rho * (phi / 2.0).sin();
        let d = th - phi / 2.0;
        let w = back(g, rho, th, z);
        ((ch * d.cos(), ch * d.sin()), (phi / 4.0).tan(), w)
    };
    let h = g.log(0.4, 2.0) + 0.6;
    let (e, b, w2) = wall(&mut *g);
    let mut a: Sec = vec![(0.0, 0.0, -b), (e.0, e.1, 0.0), (e.0, h, 0.0)];
    let w1 = match (g.u() * 3.0) as u32 {
        0 => {
            a.push((0.0, h, 0.0));
            g.log(1e-4, 1.0)
        }
        1 => {
            let x = g.log(0.01, 1.0);
            a.extend([(-x, h, 0.0), (-x, x * g.log(1e-3, 1.0), 0.0)]);
            g.log(1e-4, 1.0)
        }
        _ => {
            let (e, b, w) = wall(&mut *g);
            a.extend([(-e.0, h, 0.0), (-e.0, e.1, -b)]);
            w
        }
    };
    let d = g.log(1e-6, 1.0);
    let cut = |g: &mut Rng| {
        if g.b() {
            0.0
        } else {
            g.r(0.0, 0.45) * (w1 + w2)
        }
    };
    let b: Sec = vec![
        (-w1, 0.0, 0.0),
        (-w1 + cut(&mut *g), -d, 0.0),
        (w2 - cut(&mut *g), -d, 0.0),
        (w2, 0.0, 0.0),
    ];
    if g.b() {
        return (a, b);
    }
    let flip = |s: &Sec| -> Sec {
        let n = s.len();
        (0..n)
            .map(|k| {
                let i = (n - k) % n;
                (-s[i].0, s[i].1, s[(i + n - 1) % n].2)
            })
            .collect()
    };
    (flip(&a), flip(&b))
}

fn cylinders_from<T: Decide + CertifiedPolicy + CertifiedBounds>(
    seed: u64,
    n: usize,
    gate: bool,
    directed: bool,
) {
    let z = Band::linear(tol()).unwrap().zero();
    let kz = Band::linear(tol()).unwrap().escalate();
    let mut g = Rng(seed);
    let mut t = Tally {
        rest: 0,
        cross: 0,
        unread: 0,
        bad: 0,
        missed: 0,
    };
    let (mut tries, mut built, mut smallest) = (0, 0, f64::MAX);
    let mut recorded = (0, 0);
    let mut feathers = 0;
    let mut one_wall = 0;
    std::panic::set_hook(Box::new(|_| {}));
    while tries < n {
        tries += 1;
        let a = section(&mut g);
        // The block.
        let (w1, w2) = (g.log(1e-4, 1.0), g.log(1e-4, 1.0));
        let d = g.log(0.01, 1.0);
        let (s1, s2) = (g.r(-1.5, 0.95), g.r(-1.5, 0.95));
        let bot = (w1 + w2) * 0.49;
        let (l, r) = (-w1 + (s1 * d).min(bot), w2 - (s2 * d).min(bot));
        let mut b: Sec = vec![(-w1, 0.0, 0.0), (l, -d, 0.0), (r, -d, 0.0), (w2, 0.0, 0.0)];
        if g.u() < 0.25 {
            // a wall up at one end: a concave edge of the face
            let h = g.log(0.05, 1.0);
            let x = r.max(w2) + 0.3;
            b = vec![
                (-w1, 0.0, 0.0),
                (l, -d, 0.0),
                (x, -d, 0.0),
                (x, h, 0.0),
                (w2 + g.r(0.0, 0.2), h, 0.0),
                (w2, 0.0, 0.0),
            ];
        }
        let (a, b, w1, w2) = if directed {
            let (a, b) = returning(&mut g, z);
            let (w1, w2) = (-b[0].0, b[b.len() - 1].0);
            // A mirrored block starts at its own first corner.
            let (lo, hi) = b
                .iter()
                .filter(|v| v.1 == 0.0)
                .fold((0.0f64, 0.0f64), |x, v| (x.0.min(v.0), x.1.max(v.0)));
            let _ = (w1, w2);
            // A block whose other side is within the band of the seam holds
            // it in two faces: `an_edge_in_both_faces_of_a_feather`.
            let under = (0..b.len())
                .map(|i| (b[i], b[(i + 1) % b.len()]))
                .filter(|(p, q)| p.1 != 0.0 || q.1 != 0.0)
                .map(|(p, q)| {
                    let (ex, ey) = (q.0 - p.0, q.1 - p.1);
                    let t = (-(p.0 * ex + p.1 * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
                    (p.0 + t * ex).hypot(p.1 + t * ey)
                })
                .fold(f64::MAX, f64::min);
            if under < 2.0 * kz {
                continue;
            }
            (a, b, -lo, hi)
        } else {
            (a, b, w1, w2)
        };
        let plane = |z0: f64| {
            sketch_from_axes(
                Point3::new(T::zero(), T::zero(), T::from_f64(z0)),
                Vec3::new(T::one(), T::zero(), T::zero()),
                Vec3::new(T::zero(), T::one(), T::zero()),
                tol(),
            )
        };
        let (z0, h) = if g.b() { (-0.5, 2.0) } else { (0.25, 0.5) };
        let Some((ba, bb)) = caught(|| {
            (
                prism_on(plane(0.0), verts::<T>(&a), T::one(), tol()),
                prism_on(plane(z0), verts::<T>(&b), T::from_f64(h), tol()),
            )
        }) else {
            continue;
        };
        if caught(|| {
            topo::validate_pseudomanifold(&ba, &ContactRecords::default(), tol()).is_ok()
                && topo::validate_pseudomanifold(&bb, &ContactRecords::default(), tol()).is_ok()
        }) != Some(true)
        {
            continue;
        }
        built += 1;
        let m = if g.b() {
            graft(&bb, &ba)
        } else {
            graft(&ba, &bb)
        };
        // The oracle.
        let mut walls = vec![];
        let n = a.len();
        walls.push(along((0.0, 0.0), (a[1].0, a[1].1), a[0].2, true));
        walls.push(along(
            (a[n - 1].0, a[n - 1].1),
            (0.0, 0.0),
            a[n - 1].2,
            false,
        ));
        let (da, db) = (|q| depth(&a, q), |q| depth(&b, q));
        let mut own = f64::MAX;
        for (i, e) in [(0usize, 1usize), (n - 1, n - 1)] {
            if a[i].2 != 0.0 {
                let ar = arc(
                    (a[i].0, a[i].1),
                    (a[(i + 1) % n].0, a[(i + 1) % n].1),
                    a[i].2,
                );
                own = own.min(0.5 * ar.r.min(a[e].0.hypot(a[e].1)).min(0.25));
            }
        }
        let whole = overlap(&da, &db, &walls, f64::MAX);
        let near = overlap(
            &da,
            &db,
            &walls,
            0.98 * own.min(w1).min(w2).min(rest_of(&a)),
        );
        for (p, v, each) in topo::test_support::review_touches(&m, tol()) {
            let _ = p;
            if v.starts_with("Rest") {
                t.rest += 1;
                if near > z {
                    t.bad += 1;
                    if t.bad < 6 {
                        println!(
                            "BAD REST near {near:e} whole {whole:e} own {own} a {a:?} b {b:?} {each:?}"
                        );
                    }
                }
            } else if v == "Crossing" {
                t.cross += 1;
                let through = goes_in(&walls, w1, w2);
                feathers += u32::from(whole < z && through >= z);
                smallest = smallest.min(whole.max(through));
                if whole.max(through) < z {
                    t.bad += 1;
                    if t.bad < 6 {
                        println!(
                            "BAD CROSSING whole {whole:e} through {through:e} own {own} a {a:?} b {b:?} {each:?}"
                        );
                    }
                }
            } else {
                t.unread += 1;
                // One arc's own point, at the crossing's reach, decidedly
                // behind the top.
                let own_point =
                    [(0usize, 1usize, 0usize), (n - 1, n - 1, 1)]
                        .iter()
                        .any(|&(i, e, w)| {
                            if a[i].2 == 0.0 {
                                return false;
                            }
                            let ar = arc(
                                (a[i].0, a[i].1),
                                (a[(i + 1) % n].0, a[(i + 1) % n].1),
                                a[i].2,
                            );
                            let l = 0.5 * ar.r.min(a[e].0.hypot(a[e].1)).min(0.25).min(w1).min(w2);
                            walls[w]
                                .iter()
                                .rfind(|q| q.0.hypot(q.1) <= 0.98 * l)
                                .is_some_and(|q| q.1 < -2.0 * kz)
                        });
                one_wall += u32::from(own_point);
                if own_point && one_wall <= 3 {
                    println!("ONE WALL {v} {each:?} a {a:?} b {b:?}");
                }
                if near > 30.0 * kz {
                    t.missed += 1;
                    if t.missed <= 4 {
                        println!("missed near {near:e} {v} {each:?} own {own} a {a:?} b {b:?}");
                    }
                }
            }
        }
        if gate {
            let f = found(&m);
            if f.is_empty() && whole > z {
                println!("GATE PASSED AN OVERLAP {whole:e} a {a:?} b {b:?}");
                t.bad += 1;
            }
            let mut only = true;
            let pairs: Vec<_> = f
                .iter()
                .filter_map(|e| match e {
                    ValidationError::UnrecordedContact { contact, .. } => match *contact {
                        CensusContact::EdgeFaceOverlap { edge, face } => {
                            Some((Cell::Edge(edge), Cell::Face(face)))
                        }
                        CensusContact::VertexOnFace { vertex, face } => {
                            Some((Cell::Vertex(vertex), Cell::Face(face)))
                        }
                        _ => {
                            only = false;
                            None
                        }
                    },
                    _ => None,
                })
                .collect();
            if only && !pairs.is_empty() {
                let records = topo::test_support::records(&m, pairs);
                if topo::validate_pseudomanifold(&m, &records, tol()).is_ok() {
                    recorded.0 += 1;
                    if whole > 10.0 * kz {
                        recorded.1 += 1;
                        if recorded.1 < 4 {
                            println!(
                                "RECORDED PASSES near {near:e} whole {whole:e} own {own} a {a:?} b {b:?}"
                            );
                        }
                    }
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    println!(
        "recorded: finished, of which overlapping {recorded:?}; crossings in a feather thinner than the band {feathers}; unread though one arc's point is decidedly behind {one_wall}"
    );
    println!(
        "built {built}/{tries} rest {} cross {} unread {} bad {} missed {} smallest crossing {smallest:e} (z {z:e} Kz {kz:e})",
        t.rest, t.cross, t.unread, t.bad, t.missed
    );
    assert_eq!(t.bad, 0);
    assert!(t.rest > 0 && t.cross > 0);
}

#[test]
fn fuzz_cylinders() {
    let s = std::env::var("RV_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    cylinders::<f64>(s, count(6000), false)
}
fn seed(d: u64) -> u64 {
    std::env::var("RV_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
#[test]
fn directed_cylinders() {
    cylinders_from::<f64>(seed(1), count(6000), false, true)
}
#[test]
fn directed_cylinders_interval() {
    cylinders_from::<Interval>(seed(2), count(2000), false, true)
}
#[test]
fn directed_cones() {
    cones_from::<f64>(seed(3), count(3000), true)
}
#[test]
fn directed_cones_interval() {
    cones_from::<Interval>(seed(4), count(600), true)
}
#[test]
fn directed_plans() {
    plans_from(seed(5), count(4000), true)
}
#[test]
fn fuzz_cylinders_gate() {
    cylinders::<f64>(77, 4000, true)
}
#[test]
fn fuzz_cylinders_interval() {
    cylinders::<Interval>(5, 4000, false)
}

/// Cones and cylinders revolved, whole or part, on polygonal prisms.
fn cones<T: Decide + CertifiedPolicy + CertifiedBounds>(seed: u64, n: usize) {
    cones_from::<T>(seed, n, false)
}
fn cones_from<T: Decide + CertifiedPolicy + CertifiedBounds>(seed: u64, n: usize, directed: bool) {
    let z = Band::linear(tol()).unwrap().zero();
    let kz = Band::linear(tol()).unwrap().escalate();
    let mut g = Rng(seed);
    let mut t = Tally {
        rest: 0,
        cross: 0,
        unread: 0,
        bad: 0,
        missed: 0,
    };
    let (mut built, mut smallest) = (0, f64::MAX);
    std::panic::set_hook(Box::new(|_| {}));
    for _ in 0..n {
        let lo = g.log(0.02, 2.0);
        let hi = match (g.u() * 4.0) as u32 {
            0 => 0.0,
            1 => g.log(1e-4, 0.1),
            2 => lo,
            _ => g.log(0.02, 2.0),
        };
        let flip = g.b();
        let (lo, hi) = if flip { (hi, lo) } else { (lo, hi) };
        let bore = directed || g.b();
        let out = lo.max(hi) + g.log(0.01, 1.0);
        let sec: Vec<P2> = if bore {
            vec![(lo, 0.0), (out, 0.0), (out, 1.0), (hi, 1.0)]
        } else {
            let mut v = vec![(0.0, 0.0)];
            if lo > 0.0 {
                v.push((lo, 0.0))
            }
            if hi > 0.0 {
                v.push((hi, 1.0))
            }
            v.push((0.0, 1.0));
            v
        };
        if bore && (lo == 0.0 || hi == 0.0) { /* the wall meets the axis */ }
        let part = if directed {
            Some(g.r(0.2, 3.0))
        } else if g.u() < 0.5 {
            Some(g.r(0.2, 6.0))
        } else {
            None
        };
        let rev = || part.map_or(Revolution::Full, |x| Revolution::Partial(T::from_f64(x)));
        let sec2: Sec = if bore {
            sec.iter().map(|&(x, y)| (x, y, 0.0)).collect()
        } else {
            vec![
                (-lo, 0.0, 0.0),
                (lo, 0.0, 0.0),
                (hi, 1.0, 0.0),
                (-hi, 1.0, 0.0),
            ]
        };
        let small = if g.u() < 0.7 {
            g.log(1e-7, 0.3) * if g.b() { 1.0 } else { -1.0 }
        } else if g.b() {
            0.0
        } else {
            g.r(-PI, PI)
        };
        let turn = if g.b() { small } else { PI - small };
        let (w1, w2) = (g.log(1e-4, 1.0), g.log(1e-4, 1.0));
        let d = g.log(0.01, 1.0);
        let bot = (w1 + w2) * 0.49;
        let (s1, s2) = (g.r(-1.5, 0.95), g.r(-1.5, 0.95));
        let b2: Sec = vec![
            (-w1, 0.0, 0.0),
            (-w1 + (s1 * d).min(bot), -d, 0.0),
            (w2 - (s2 * d).min(bot), -d, 0.0),
            (w2, 0.0, 0.0),
        ];
        let run = if g.b() {
            [-0.5, 1.5]
        } else {
            let x = g.r(0.05, 0.9);
            [x, x + g.r(0.02, 0.95 - x + 0.04)]
        };
        // Directed: the bore's wall leaves the top level or upward and comes
        // back down near the top's end; the run is often close by the apex.
        let (mut turn, mut b2, mut run) = (turn, b2, run);
        if directed {
            if g.b() {
                let x = g.log(1e-4, 0.3);
                let y = (x * g.log(1.1, 30.0)).min(1.0 - 1e-3);
                run = if hi < lo { [1.0 - y, 1.0 - x] } else { [x, y] };
                if run[1] <= run[0] {
                    continue;
                }
            }
            let th = if g.u() < 0.25 { 0.0 } else { g.log(1e-7, 0.6) };
            turn = PI + if g.b() { th } else { -th };
            let rho = lo + (hi - lo) * (run[0] + run[1]) / 2.0;
            let mut w = || {
                if g.u() < 0.7 {
                    back(&mut g, rho, th, z)
                } else {
                    g.log(1e-4, 1.0)
                }
            };
            let (w1, w2) = (w(), w());
            let d = g.log(1e-6, 1.0);
            b2 = vec![
                (-w1, 0.0, 0.0),
                (-w1, -d, 0.0),
                (w2, -d, 0.0),
                (w2, 0.0, 0.0),
            ];
        }
        let (w1, w2) = (-b2[0].0, b2[3].0);
        // The frame of the block's top.
        let radial = Vec3::new(1.0, 0.0, 0.0);
        let round = Vec3::new(0.0, 0.0, -1.0);
        let [pa, pb] =
            run.map(|t| Point3::origin() + radial * (lo + (hi - lo) * t) + Vec3::new(0.0, t, 0.0));
        let al = (pb - pa).normalize();
        let len = (pb - pa).norm();
        let ou = (radial - al * al.dot(radial)).normalize();
        let up = round * turn.sin() - ou * turn.cos();
        let la = up.cross(al);
        let c = T::from_f64;
        let lift = |v: Vec3<f64>| Vec3::new(c(v.x), c(v.y), c(v.z));
        let Some((ba, bb)) = caught(|| {
            (
                revolved_about_y_at(corners::<T>(&sec), rev(), tol()),
                prism_on(
                    sketch_from_axes(
                        Point3::new(c(pa.x), c(pa.y), c(pa.z)),
                        lift(la),
                        lift(up),
                        tol(),
                    ),
                    verts::<T>(&b2),
                    c(len),
                    tol(),
                ),
            )
        }) else {
            continue;
        };
        if caught(|| {
            topo::validate_pseudomanifold(&ba, &ContactRecords::default(), tol()).is_ok()
                && topo::validate_pseudomanifold(&bb, &ContactRecords::default(), tol()).is_ok()
        }) != Some(true)
        {
            continue;
        }
        built += 1;
        let m = if g.b() {
            graft(&bb, &ba)
        } else {
            graft(&ba, &bb)
        };
        let da = |q: Point3<f64>| {
            let r = q.x.hypot(q.z);
            let mut d = depth(&sec2, (r, q.y));
            if let Some(th) = part {
                let az = (-q.z).atan2(q.x);
                let az = if az < 0.0 { az + 2.0 * PI } else { az };
                let to = |x: f64| {
                    let x = x.abs();
                    let x = x.min(2.0 * PI - x);
                    if x < PI / 2.0 { r * x.sin() } else { r }
                };
                let e = to(az).min(to(az - th));
                d = d.min(if az < th { e } else { -e });
            }
            d
        };
        let db = |q: Point3<f64>| {
            let v = q - pa;
            let s = v.dot(al);
            depth(&b2, (v.dot(la), v.dot(up))).min(s).min(len - s)
        };
        for (p, v, each) in topo::test_support::review_touches(&m, tol()) {
            let p = Point3::new(mid(p.x), mid(p.y), mid(p.z));
            let (mut near, mut whole) = (f64::MIN, f64::MIN);
            let rho = p.x.hypot(p.z);
            let to_end = p.y.min(1.0 - p.y);
            // A part's other edge of the wall is nearer.
            let other = part.map_or(f64::MAX, |th| {
                2.0 * rho * (th.min(2.0 * PI - th) / 2.0).sin()
            }) * al.y;
            let own = 0.5 * rho.min(to_end).min(other);
            let mut at = |q: Point3<f64>| {
                let x = da(q).min(db(q));
                whole = whole.max(x);
                if (q - p).norm() < 0.9 * own.min(w1).min(w2) {
                    near = near.max(x);
                }
            };
            let slope = hi - lo;
            for j in 0..17 {
                let y = if j == 0 {
                    p.y
                } else if j > 12 {
                    run[0] + (run[1] - run[0]) * [0.02, 0.25, 0.75, 0.98][j - 13]
                } else {
                    let o = [1e-3, 1e-2, 0.05, 0.1, 0.2, 0.4][(j - 1) / 2];
                    p.y + if j % 2 == 0 { o } else { -o }
                };
                if !(0.0..=1.0).contains(&y) {
                    continue;
                }
                let r = lo + slope * y;
                for k in 0..120 {
                    for sg in [-1.0, 1.0] {
                        let az = sg * PI * 10f64.powf(-8.0 * (1.0 - k as f64 / 119.0));
                        let hav = 2.0 * (az / 2.0).sin().powi(2);
                        let w = Point3::new(r - r * hav, y, -r * az.sin());
                        let v = (w - pa).dot(up);
                        for f in [0.02, 0.1, 0.5, 0.9, 0.98] {
                            at(w - up * (v * (1.0 - f)));
                        }
                        for k2 in 1..20 {
                            let d2 = 10f64.powf(-9.5 + 0.5 * k2 as f64);
                            at(w - up * d2);
                            at(w + up * d2);
                        }
                    }
                }
            }
            // The flat caps of a part, near the edge.
            if let Some(th) = part {
                for az in [0.0, th] {
                    for k in 0..200 {
                        let q = 10f64.powf(-8.0 * (1.0 - k as f64 / 199.0));
                        for sg in [-1.0, 1.0] {
                            let r = rho + sg * q;
                            if r <= 0.0 {
                                continue;
                            }
                            let w = Point3::new(r * f64::cos(az), p.y, -r * f64::sin(az));
                            let v = (w - pa).dot(up);
                            for f in [0.02, 0.1, 0.5, 0.9, 0.98] {
                                at(w - up * (v * (1.0 - f)));
                            }
                        }
                    }
                }
            }
            if v.starts_with("Rest") {
                t.rest += 1;
                if near > z {
                    t.bad += 1;
                    if t.bad < 6 {
                        println!(
                            "BAD REST near {near:e} whole {whole:e} own {own} p {p:?} sec {sec:?} part {part:?} turn {turn} b {b2:?} run {run:?} {each:?}"
                        );
                    }
                }
            } else if v == "Crossing" {
                t.cross += 1;
                smallest = smallest.min(whole);
                if whole < z {
                    t.bad += 1;
                    if t.bad < 6 {
                        println!(
                            "BAD CROSSING whole {whole:e} own {own} p {p:?} sec {sec:?} part {part:?} turn {turn} b {b2:?} run {run:?} {each:?}"
                        );
                    }
                }
            } else {
                t.unread += 1;
                if near > 30.0 * kz {
                    t.missed += 1;
                    if t.missed <= 4 {
                        println!(
                            "missed near {near:e} {v} {each:?} p {p:?} sec {sec:?} part {part:?} turn {turn} b {b2:?} run {run:?}"
                        );
                    }
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    println!(
        "cones built {built}/{n} rest {} cross {} unread {} bad {} missed {} smallest crossing {smallest:e} (z {z:e} Kz {kz:e})",
        t.rest, t.cross, t.unread, t.bad, t.missed
    );
    assert_eq!(t.bad, 0);
    assert!(t.rest > 0 && t.cross > 0);
}
fn mid<T: Decide>(x: T) -> f64 {
    let s = format!("{x:?}");
    num(&s)
}
/// The middle of a scalar's debug form.
fn num(s: &str) -> f64 {
    let v: Vec<f64> = s
        .split(|c: char| !(c.is_ascii_digit() || "+-.e".contains(c)))
        .filter_map(|w| w.parse().ok())
        .collect();
    if v.len() >= 2 {
        (v[0] + v[1]) / 2.0
    } else {
        v[0]
    }
}
#[test]
fn fuzz_cones() {
    let s = std::env::var("RV_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    cones::<f64>(s, count(3000))
}
#[test]
fn fuzz_cones_interval() {
    cones::<Interval>(9, 600)
}

/// Arc-walled prisms on plates of a non-convex outline, holed or not.
fn plans(seed: u64, n: usize) {
    plans_from(seed, n, false)
}
fn plans_from(seed: u64, n: usize, directed: bool) {
    let z = Band::linear(tol()).unwrap().zero();
    let mut g = Rng(seed);
    let (mut rest, mut cross, mut unread, mut bad, mut built) = (0, 0, 0, 0, 0);
    let mut smallest = f64::MAX;
    std::panic::set_hook(Box::new(|_| {}));
    for _ in 0..n {
        let a = section(&mut g);
        // The outline, in (x, w), w = -z: star-shaped about a point near the line.
        let c = (g.r(-0.05, 0.05), g.r(-0.9, -0.1));
        let k = 5 + (g.u() * 8.0) as usize;
        let plan: Sec = (0..k)
            .map(|i| {
                let th = 2.0 * PI * (i as f64 + g.r(0.0, 0.8)) / k as f64;
                let r = g.log(0.02, 1.5);
                (c.0 + r * th.cos(), c.1 + r * th.sin(), 0.0)
            })
            .collect();
        let hole: Option<Sec> = if g.b() {
            let (h, o) = (g.log(1e-3, 0.05), (g.r(-0.1, 0.1), c.1 + g.r(-0.2, 0.2)));
            Some(if g.b() {
                vec![
                    (o.0 - h, o.1 - h, 0.0),
                    (o.0 - h, o.1 + h, 0.0),
                    (o.0 + h, o.1 + h, 0.0),
                    (o.0 + h, o.1 - h, 0.0),
                ]
            } else {
                vec![(o.0 - h, o.1, -1.0), (o.0 + h, o.1, -1.0)]
            })
        } else {
            None
        };
        let d = g.log(0.01, 1.0);
        // Directed: a slot in a wide top, where the wall comes back down.
        let (a, plan, hole, d) = if directed {
            let (a, b) = returning(&mut g, z);
            let (lo, hi) = b
                .iter()
                .filter(|v| v.1 == 0.0)
                .fold((0.0f64, 0.0f64), |x, v| (x.0.min(v.0), x.1.max(v.0)));
            let far = a.iter().map(|v| v.0.abs()).fold(0.0, f64::max);
            let end = |g: &mut Rng, w: f64| if g.b() { far + 0.1 } else { w * g.r(1.05, 4.0) };
            let right = g.b();
            let (x0, x1) = if right {
                (hi, end(&mut g, hi))
            } else {
                (-end(&mut g, -lo), lo)
            };
            let (o0, o1) = if right {
                (lo, x1.max(far) + 0.5)
            } else {
                (x0.min(-far) - 0.5, hi)
            };
            let (y0, y1) = if g.b() {
                (-1.2, 0.2)
            } else {
                (-g.r(0.55, 0.9), -g.r(0.1, 0.45))
            };
            (
                a,
                vec![
                    (o0, -1.5, 0.0),
                    (o1, -1.5, 0.0),
                    (o1, 0.5, 0.0),
                    (o0, 0.5, 0.0),
                ],
                Some(vec![
                    (x0, y0, 0.0),
                    (x0, y1, 0.0),
                    (x1, y1, 0.0),
                    (x1, y0, 0.0),
                ]),
                g.log(1e-5, 1.0),
            )
        } else {
            (a, plan, hole, d)
        };
        let plane = sketch_from_axes(
            Point3::new(0.0, -d, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            tol(),
        );
        let flat = sketch_from_axes(
            Point3::origin(),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            tol(),
        );
        let Some((ba, bb)) = caught(|| {
            let mut loops = vec![bulge_loop(verts::<f64>(&plan))];
            loops.extend(hole.iter().map(|h| bulge_loop(verts::<f64>(h))));
            (
                prism_on(flat, verts::<f64>(&a), 1.0, tol()),
                extruded(plane, loops, d, tol()),
            )
        }) else {
            continue;
        };
        if caught(|| {
            topo::validate_pseudomanifold(&ba, &ContactRecords::default(), tol()).is_ok()
                && topo::validate_pseudomanifold(&bb, &ContactRecords::default(), tol()).is_ok()
        }) != Some(true)
        {
            continue;
        }
        built += 1;
        let m = if g.b() {
            graft(&bb, &ba)
        } else {
            graft(&ba, &bb)
        };
        let m0 = a.len();
        let mut walls = vec![];
        walls.push(along((0.0, 0.0), (a[1].0, a[1].1), a[0].2, true));
        walls.push(along(
            (a[m0 - 1].0, a[m0 - 1].1),
            (0.0, 0.0),
            a[m0 - 1].2,
            false,
        ));
        for (p, v, each) in topo::test_support::review_touches(&m, tol()) {
            let da = |q: P2| depth(&a, q).min(p.z).min(1.0 - p.z);
            let db = |q: P2| {
                let w = (q.0, -p.z);
                let mut d2 = depth(&plan, w);
                if let Some(h) = &hole {
                    d2 = d2.min(-depth(h, w));
                }
                d2.min(-q.1).min(q.1 + d)
            };
            let mut own = 0.5 * p.z.min(1.0 - p.z);
            for (i, e) in [(0usize, 1usize), (m0 - 1, m0 - 1)] {
                if a[i].2 != 0.0 {
                    let ar = arc(
                        (a[i].0, a[i].1),
                        (a[(i + 1) % m0].0, a[(i + 1) % m0].1),
                        a[i].2,
                    );
                    own = own.min(0.5 * ar.r.min(a[e].0.hypot(a[e].1)));
                }
            }
            let whole = overlap(&da, &db, &walls, f64::MAX);
            let w = (0.0, -p.z);
            let fill = depth(&plan, w).min(hole.as_ref().map_or(f64::MAX, |h| -depth(h, w)));
            let near = overlap(&da, &db, &walls, 0.98 * own.min(fill).min(rest_of(&a)));
            let wrong = if v.starts_with("Rest") {
                rest += 1;
                near > z
            } else if v == "Crossing" {
                cross += 1;
                smallest = smallest.min(whole);
                whole < z
            } else {
                unread += 1;
                false
            };
            if wrong {
                bad += 1;
                if bad < 6 {
                    println!(
                        "BAD {v} near {near:e} whole {whole:e} own {own} p {p:?} a {a:?} plan {plan:?} hole {hole:?} d {d} {each:?}"
                    );
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    println!(
        "plans built {built}/{n} rest {rest} cross {cross} unread {unread} bad {bad} smallest {smallest:e}"
    );
    assert_eq!(bad, 0);
    assert!(rest > 0 && cross > 0);
}
#[test]
fn fuzz_plans() {
    plans(3, count(4000))
}

/// The seam's place, off centre on the top: what the census says of the pair
/// with the seam in the top, and off it.
#[test]
fn off_centre_seams() {
    let kz = Band::linear(tol()).unwrap().escalate();
    let rod = revolved_about_y_at(
        corners::<f64>(&[(0.0, 0.0), (0.2, 0.0), (0.2, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    for run in [[-0.5, 1.5], [0.25, 0.75]] {
        for turn in [PI, 2.0, 0.3, 1e-2] {
            for w1 in [1.0, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5] {
                let mut said = vec![];
                for at in [0.0f64, 1.0] {
                    let (sin, cos) = at.sin_cos();
                    let radial = Vec3::new(cos, 0.0, -sin);
                    let round = Vec3::new(-sin, 0.0, -cos);
                    let o = Point3::origin() + radial * 0.2 + Vec3::new(0.0, run[0], 0.0);
                    let up = round * f64::sin(turn) - radial * f64::cos(turn);
                    let al = Vec3::new(0.0, 1.0, 0.0);
                    let b = prism_on(
                        sketch_from_axes(o, up.cross(al), up, tol()),
                        corners::<f64>(&[(-w1, -0.5), (1.0, -0.5), (1.0, 0.0), (-w1, 0.0)]),
                        run[1] - run[0],
                        tol(),
                    );
                    let f = found(&graft(&b, &rod));
                    let g = found(&graft(&rod, &b));
                    let k = |f: &Vec<ValidationError>| {
                        let hit = f.iter().any(|e| {
                            matches!(
                                e,
                                ValidationError::TouchInterference { .. }
                                    | ValidationError::InstanceInterference { .. }
                                    | ValidationError::UnrecordedContact {
                                        contact: CensusContact::EdgeFacePierce { .. },
                                        ..
                                    }
                            )
                        });
                        if hit {
                            "overlap"
                        } else if f.is_empty() {
                            "CLEAR"
                        } else {
                            "undecided"
                        }
                    };
                    assert_eq!(k(&f), k(&g), "operand order");
                    said.push(k(&f));
                }
                println!(
                    "run {run:?} turn {turn} w1 {w1:e}: seam in top {}, off it {} (Kz {kz:e})",
                    said[0], said[1]
                );
            }
        }
    }
}

/// A plate thinner than the chord's point is deep: the point stands past the
/// plate, not in it.
#[test]
fn a_thin_plate() {
    let rod = revolved_about_y_at(
        corners::<f64>(&[(0.0, 0.0), (0.2, 0.0), (0.2, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    for d in [1e-2, 1e-4, 1e-6] {
        let b = prism_on(
            sketch_from_axes(
                Point3::new(0.2, 0.25, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                tol(),
            ),
            corners::<f64>(&[(-1.0, 0.0), (1.0, 0.0), (1.0, d), (-1.0, d)]),
            0.5,
            tol(),
        );
        let _ = b;
        // the top turned a quarter: the wall leaves the top square to it
        let b = prism_on(
            sketch_from_axes(
                Point3::new(0.2, 0.25, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
                tol(),
            ),
            corners::<f64>(&[(-1.0, -d), (1.0, -d), (1.0, 0.0), (-1.0, 0.0)]),
            0.5,
            tol(),
        );
        println!(
            "thin {d:e}: {:?}",
            topo::test_support::review_touches(&graft(&b, &rod), tol())
        );
    }
}

/// A rod all but wholly inside a block, its seam in the top, turned a little
/// off the pose whose wall is tangent to the top.
#[test]
fn a_rod_inside_a_block_turned_a_little() {
    let kz = Band::linear(tol()).unwrap().escalate();
    let rod = revolved_about_y_at(
        corners::<f64>(&[(0.0, 0.0), (0.2, 0.0), (0.2, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    for run in [[-0.5, 1.5], [0.25, 0.75]] {
        for off in [
            0.0, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 3e-3, 1e-2, 3e-2, 1e-1, 0.3,
        ] {
            let turn = PI - off;
            let mut said = vec![];
            for at in [0.0f64, 1.0] {
                let (sin, cos) = at.sin_cos();
                let radial = Vec3::new(cos, 0.0, -sin);
                let round = Vec3::new(-sin, 0.0, -cos);
                let o = Point3::origin() + radial * 0.2 + Vec3::new(0.0, run[0], 0.0);
                let up = round * f64::sin(turn) - radial * f64::cos(turn);
                let al = Vec3::new(0.0, 1.0, 0.0);
                let b = prism_on(
                    sketch_from_axes(o, up.cross(al), up, tol()),
                    corners::<f64>(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.0), (-1.0, 0.0)]),
                    run[1] - run[0],
                    tol(),
                );
                let m = graft(&b, &rod);
                let f = found(&m);
                let hit = f.iter().any(|e| {
                    matches!(
                        e,
                        ValidationError::TouchInterference { .. }
                            | ValidationError::InstanceInterference { .. }
                            | ValidationError::UnrecordedContact {
                                contact: CensusContact::EdgeFacePierce { .. },
                                ..
                            }
                    )
                });
                let r = topo::test_support::review_touches(&m, tol())
                    .into_iter()
                    .next()
                    .map(|t| (t.1, t.2));
                said.push((if hit { "overlap" } else { "undecided" }, r));
            }
            println!(
                "run {run:?} pi - {off:e}: seam in top {:?}; off it {} (Kz {kz:e})",
                said[0], said[1].0
            );
        }
    }
}

fn count(n: usize) -> usize {
    std::env::var("RV_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(n)
}

/// A wall that rises from the top at `0.05` and comes back through it `0.02`
/// out, over a top `0.03` wide: it dips into the block there. A rest read no
/// farther out than a crossing is would call it one (`RV_MUT=5`).
#[test]
fn a_wall_that_comes_back_within_the_top_is_no_rest() {
    let (rho, th, phi) = (0.2, 0.05, 1.0);
    // Leaving along +x tilted up by th and bending down, turning clockwise.
    let ch = 2.0 * rho * f64::sin(phi / 2.0);
    let d = th - phi / 2.0;
    let end = (ch * d.cos(), ch * d.sin());
    // Material above the arc.
    let a: Sec = vec![
        (0.0, 0.0, -(phi / 4.0f64).tan()),
        (end.0, end.1, 0.0),
        (end.0, 0.5, 0.0),
        (0.0, 0.5, 0.0),
    ];
    let b: Sec = vec![
        (-0.03, 0.0, 0.0),
        (-0.03, -0.5, 0.0),
        (0.03, -0.5, 0.0),
        (0.03, 0.0, 0.0),
    ];
    let plane = |z: f64| {
        sketch_from_axes(
            Point3::new(0.0, 0.0, z),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            tol(),
        )
    };
    let m = graft(
        &prism_on(plane(0.25), verts::<f64>(&b), 0.5, tol()),
        &prism_on(plane(0.0), verts::<f64>(&a), 1.0, tol()),
    );
    let read = topo::test_support::review_touches(&m, tol());
    println!(
        "overlap {:e}: {read:?}\n{:?}",
        overlap(
            &|q| depth(&a, q),
            &|q| depth(&b, q),
            &[along((0.0, 0.0), end, a[0].2, true)],
            0.03
        ),
        found(&m)
            .iter()
            .map(|e| format!("{e:?}").chars().take(150).collect::<String>())
            .collect::<Vec<_>>()
    );
    assert!(read.iter().all(|r| !r.1.starts_with("Rest")));
}

/// A round wall resting along its edge on a block's step, and deep in the
/// step's riser: with the touch's own records, does the gate finish it?
#[test]
fn a_recorded_rest_beside_a_riser() {
    let round: Sec = vec![
        (0.0, 0.0, 1.2124673914317583),
        (-0.0606461807919662, 0.30659863620071487, 0.0),
        (
            -0.0054436506299163625,
            0.00174438746698527,
            -0.006983290862646808,
        ),
    ];
    let half: Sec = vec![(0.0, 0.0, 1.0), (0.0, 0.3, 0.0)];
    let step: Sec = vec![
        (-0.05541353591114487, 0.0, 0.0),
        (-0.02786551217703295, -0.07104988115991219, 0.0),
        (0.35405146228531814, -0.07104988115991219, 0.0),
        (0.35405146228531814, 0.6734903329939059, 0.0),
        (0.019735065244867577, 0.6734903329939059, 0.0),
        (0.0008069206890835328, 0.0, 0.0),
    ];
    let upright: Sec = vec![
        (-0.1, 0.0, 0.0),
        (-0.1, -0.1, 0.0),
        (0.4, -0.1, 0.0),
        (0.4, 0.6, 0.0),
        (0.05, 0.6, 0.0),
        (0.05, 0.0, 0.0),
    ];
    let plane = |z: f64| {
        sketch_from_axes(
            Point3::new(0.0, 0.0, z),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            tol(),
        )
    };
    for (what, a, b) in [
        ("found", &round, &step),
        ("a half round", &half, &upright),
        ("a half round, leaning riser", &half, &step),
        ("round, upright", &round, &upright),
    ] {
        for (z0, h) in [(-0.5, 2.0), (0.25, 0.5)] {
            let m = graft(
                &prism_on(plane(z0), verts::<f64>(b), h, tol()),
                &prism_on(plane(0.0), verts::<f64>(a), 1.0, tol()),
            );
            let f = found(&m);
            let mut skipped = 0;
            let pairs: Vec<_> = f
                .iter()
                .filter_map(|e| match e {
                    ValidationError::UnrecordedContact { contact, .. } => match *contact {
                        CensusContact::EdgeFaceOverlap { edge, face } => {
                            Some((Cell::Edge(edge), Cell::Face(face)))
                        }
                        CensusContact::VertexOnFace { vertex, face } => {
                            Some((Cell::Vertex(vertex), Cell::Face(face)))
                        }
                        _ => {
                            skipped += 1;
                            None
                        }
                    },
                    _ => None,
                })
                .collect();
            println!(
                "{what} z0 {z0}: overlap {:e}",
                overlap(&|q| depth(a, q), &|q| depth(b, q), &[], 1.0)
            );
            for e in &f {
                println!(
                    "   {}",
                    format!("{e:?}").chars().take(230).collect::<String>()
                );
            }
            let n = pairs.len();
            let records = topo::test_support::records(&m, pairs);
            println!(
                "   the census with them: {:?}",
                topo::validate_pseudomanifold(&m, &records, tol())
                    .err()
                    .map(|v| v.len())
            );
            match topo::finish(Built::of(m).recording(records), tol()) {
                Ok(_) => println!("   with {n} records ({skipped} not taken): FINISHED"),
                Err(e) => println!(
                    "   with {n} records ({skipped} not taken): {}",
                    format!("{e:?}").chars().take(600).collect::<String>()
                ),
            }
        }
    }
}

/// Poses the census finishes with the touch's records though the two overlap
/// past the band.
#[test]
fn recorded_overlaps_that_pass() {
    let rows: [(Sec, Sec); 3] = [
        (
            vec![
                (0.0, 0.0, 0.0),
                (-0.005481702755766581, 0.01890988466250788, -0.0),
                (-1.6630930583063055, 0.9430468350931784, 0.2647744967338014),
            ],
            vec![
                (-0.05989068668566425, 0.0, 0.0),
                (-0.052979726328140284, -0.02150992211606963, 0.0),
                (0.30721192486883814, -0.02150992211606963, 0.0),
                (0.30721192486883814, 0.06790539426136624, 0.0),
                (0.05957219682032908, 0.06790539426136624, 0.0),
                (0.000458912319711936, 0.0, 0.0),
            ],
        ),
        (
            vec![
                (0.0, 0.0, 0.06045583664629101),
                (0.06699197342147839, 0.09537497405920692, -0.0),
                (
                    -0.027759417726279975,
                    0.0008610102476207405,
                    0.016307218878286695,
                ),
            ],
            vec![
                (-0.1563068775446596, 0.0, 0.0),
                (-0.1798744584883863, -0.8264555419111551, 0.0),
                (-0.04724342648940792, -0.8264555419111551, 0.0),
                (0.057543026485245646, 0.0, 0.0),
            ],
        ),
        (
            vec![
                (0.0, 0.0, 0.0),
                (-0.013473793949367274, 0.13105927467339804, -0.0),
                (
                    -0.07883428203269344,
                    0.0014922402997720194,
                    0.009974592784591757,
                ),
            ],
            vec![
                (-0.07212576294768253, 0.0, 0.0),
                (-0.06460107524086688, -0.03418707000394932, 0.0),
                (0.3316002526495987, -0.03418707000394932, 0.0),
                (0.2981322124994566, 0.0, 0.0),
            ],
        ),
    ];
    let plane = |z: f64| {
        sketch_from_axes(
            Point3::new(0.0, 0.0, z),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            tol(),
        )
    };
    for (a, b) in &rows {
        for (z0, h) in [(-0.5, 2.0), (0.25, 0.5)] {
            let n = a.len();
            let walls = [
                along((0.0, 0.0), (a[1].0, a[1].1), a[0].2, true),
                along((a[n - 1].0, a[n - 1].1), (0.0, 0.0), a[n - 1].2, false),
            ];
            let deep = walls
                .iter()
                .flatten()
                .filter(|q| depth(b, **q) > 0.0)
                .map(|q| (depth(b, *q), q.0))
                .fold((0.0, 0.0), |x: P2, y| if y.0 > x.0 { y } else { x });
            let m = graft(
                &prism_on(plane(z0), verts::<f64>(b), h, tol()),
                &prism_on(plane(0.0), verts::<f64>(a), 1.0, tol()),
            );
            let read = topo::test_support::review_touches(&m, tol());
            let f = found(&m);
            let pairs: Vec<_> = f
                .iter()
                .filter_map(|e| match e {
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeFaceOverlap { edge, face },
                        ..
                    } => Some((Cell::Edge(*edge), Cell::Face(*face))),
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::VertexOnFace { vertex, face },
                        ..
                    } => Some((Cell::Vertex(*vertex), Cell::Face(*face))),
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeEdgeCross { a, b, .. },
                        ..
                    } => Some((Cell::Edge(*a), Cell::Edge(*b))),
                    _ => None,
                })
                .collect();
            let k = pairs.len();
            let records = topo::test_support::records(&m, pairs);
            let v = topo::validate_pseudomanifold(&m, &records, tol());
            println!(
                "z0 {z0} the wall's deepest in the block {:e} at x {:e}; {:?}; {} findings bare; with {k} records {:?}",
                deep.0,
                deep.1,
                read.iter().map(|r| (&r.1, &r.2)).collect::<Vec<_>>(),
                f.len(),
                v.map_err(|e| e
                    .iter()
                    .map(|x| format!("{x:?}").chars().take(200).collect::<String>())
                    .collect::<Vec<_>>())
            );
        }
    }
}

/// A rod sunk in a longer block by its seam, the touch recorded: the census
/// over the records, and the gate.
#[test]
fn a_recorded_sunk_rod() {
    let rod = revolved_about_y_at(
        corners::<f64>(&[(0.0, 0.0), (0.2, 0.0), (0.2, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    for turn in [0.0, 1e-2, 0.3, PI / 2.0, PI] {
        let radial = Vec3::new(1.0, 0.0, 0.0);
        let round = Vec3::new(0.0, 0.0, -1.0);
        let up = round * f64::sin(turn) - radial * f64::cos(turn);
        let b = prism_on(
            sketch_from_axes(
                Point3::new(0.2, -0.5, 0.0),
                up.cross(Vec3::new(0.0, 1.0, 0.0)),
                up,
                tol(),
            ),
            corners::<f64>(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.0), (-1.0, 0.0)]),
            2.0,
            tol(),
        );
        let m = graft(&b, &rod);
        let bare = found(&m);
        let pairs: Vec<_> = bare
            .iter()
            .filter_map(|e| match e {
                ValidationError::UnrecordedContact {
                    contact: CensusContact::EdgeFaceOverlap { edge, face },
                    ..
                } => Some((Cell::Edge(*edge), Cell::Face(*face))),
                ValidationError::UnrecordedContact {
                    contact: CensusContact::VertexOnFace { vertex, face },
                    ..
                } => Some((Cell::Vertex(*vertex), Cell::Face(*face))),
                _ => None,
            })
            .collect();
        let k = pairs.len();
        let records = topo::test_support::records(&m, pairs);
        let say = |v: Vec<ValidationError>| {
            v.iter()
                .map(|x| format!("{x:?}").chars().take(170).collect::<String>())
                .collect::<Vec<_>>()
        };
        let v = topo::validate_pseudomanifold(&m, &records, tol()).map_err(say);
        println!(
            "turn {turn}: bare {:?}\n  census with {k} records {v:?}\n  gate {}",
            say(bare).last(),
            topo::finish(Built::of(m).recording(records), tol()).map_or_else(
                |e| format!("{e:?}").chars().take(200).collect::<String>(),
                |_| "FINISHED".into()
            )
        );
    }
}

/// The same poses at both scalars read alike.
#[test]
fn both_scalars_read_alike() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut g = Rng(99);
    let (mut n, mut apart) = (0, vec![]);
    for _ in 0..count(700) {
        let a = section(&mut g);
        let (w1, w2) = (g.log(1e-4, 1.0), g.log(1e-4, 1.0));
        let b: Sec = vec![
            (-w1, 0.0, 0.0),
            (-w1, -0.5, 0.0),
            (w2, -0.5, 0.0),
            (w2, 0.0, 0.0),
        ];
        fn read<T: Decide + AtRestPolicy>(a: &Sec, b: &Sec) -> Option<Vec<(String, Vec<String>)>> {
            caught(|| {
                let plane = |z0: f64| {
                    sketch_from_axes(
                        Point3::new(T::zero(), T::zero(), T::from_f64(z0)),
                        Vec3::new(T::one(), T::zero(), T::zero()),
                        Vec3::new(T::zero(), T::one(), T::zero()),
                        tol(),
                    )
                };
                let m = graft(
                    &prism_on(plane(0.25), verts::<T>(b), T::from_f64(0.5), tol()),
                    &prism_on(plane(0.0), verts::<T>(a), T::one(), tol()),
                );
                topo::test_support::review_touches(&m, tol())
                    .into_iter()
                    .map(|t| (t.1, t.2))
                    .collect()
            })
        }
        let (f, i) = (read::<f64>(&a, &b), read::<Interval>(&a, &b));
        if let (Some(f), Some(i)) = (f, i) {
            n += 1;
            if f != i {
                apart.push(format!("{f:?} at f64, {i:?} at Interval"));
            }
        }
    }
    let _ = std::panic::take_hook();
    println!("{n} poses, {} read apart", apart.len());
    for a in apart.iter().take(8) {
        println!("  {a}");
    }
}

/// The seam within the band of both faces of a block's thin edge: what the
/// census says with the wall an arc, and with it a plane.
#[test]
fn an_edge_in_both_faces_of_a_feather() {
    let h = 2.5;
    for bulge in [-0.18419906201360933, 0.0] {
        let a: Sec = vec![
            (0.0, 0.0, bulge),
            if bulge == 0.0 {
                (1.0, 0.06, 0.0)
            } else {
                (1.056108427638367, -0.33303787228311993, 0.0)
            },
            (1.056108427638367, h, 0.0),
            (-0.6891589109944495, h, 0.0),
            (-0.6891589109944495, 0.2, 0.0),
        ];
        let b: Sec = vec![
            (-0.00040869491497301443, 0.0, 0.0),
            (0.03784771810951551, -2.518880339383188e-5, 0.0),
            (0.08147055705220205, -2.518880339383188e-5, 0.0),
            (0.11105861481829835, 0.0, 0.0),
        ];
        let plane = |z: f64| {
            sketch_from_axes(
                Point3::new(0.0, 0.0, z),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                tol(),
            )
        };
        let m = graft(
            &prism_on(plane(-0.5), verts::<f64>(&b), 2.0, tol()),
            &prism_on(plane(0.0), verts::<f64>(&a), 1.0, tol()),
        );
        println!(
            "bulge {bulge}: {:?}",
            topo::test_support::review_touches(&m, tol())
        );
        for e in found(&m) {
            println!(
                "   {}",
                format!("{e:?}").chars().take(220).collect::<String>()
            );
        }
    }
}

/// How wide a top has to be on the near side of the seam for a sunk rod to be
/// read: the widest that is undecided, by the rod's radius and turn.
#[test]
fn near_side_reach() {
    let kz = Band::linear(tol()).unwrap().escalate();
    for rho in [0.02, 0.2, 2.0] {
        let rod = revolved_about_y_at(
            corners::<f64>(&[(0.0, 0.0), (rho, 0.0), (rho, 1.0), (0.0, 1.0)]),
            Revolution::Full,
            tol(),
        );
        for off in [0.0, 1e-3, 1e-2, 0.1, 0.5, 1.0] {
            for side in [1.0, -1.0] {
                let mut worst = 0.0f64;
                for k in 0..40 {
                    let w = 10f64.powf(-5.0 + 0.125 * k as f64);
                    let turn: f64 = PI - off;
                    let (radial, round) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
                    let o = Point3::origin() + radial * rho + Vec3::new(0.0, 0.25, 0.0);
                    let up = round * turn.sin() - radial * turn.cos();
                    let al = Vec3::new(0.0, 1.0, 0.0);
                    let (l, r) = if side > 0.0 {
                        (w, 3.0 * rho)
                    } else {
                        (3.0 * rho, w)
                    };
                    let Some(b) = caught(|| {
                        prism_on(
                            sketch_from_axes(o, up.cross(al), up, tol()),
                            corners::<f64>(&[
                                (-l, -3.0 * rho),
                                (r, -3.0 * rho),
                                (r, 0.0),
                                (-l, 0.0),
                            ]),
                            0.5,
                            tol(),
                        )
                    }) else {
                        continue;
                    };
                    let m = graft(&b, &rod);
                    let hit = found(&m).iter().any(|e| {
                        matches!(
                            e,
                            ValidationError::TouchInterference { .. }
                                | ValidationError::InstanceInterference { .. }
                                | ValidationError::UnrecordedContact {
                                    contact: CensusContact::EdgeFacePierce { .. },
                                    ..
                                }
                        )
                    });
                    if !hit {
                        worst = worst.max(w);
                    }
                }
                println!(
                    "rho {rho} pi - {off} near side {side}: undecided up to {worst:e} (Kz {kz:e})"
                );
            }
        }
    }
}

/// A sunk rod turned well off the tangent, its seam near the top's end: what
/// each reach says, and what the census does.
#[test]
fn a_turned_rod_near_the_end() {
    let rho = 0.2;
    let rod = revolved_about_y_at(
        corners::<f64>(&[(0.0, 0.0), (rho, 0.0), (rho, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    for turn in [PI, PI - 0.1, PI - 1.0, PI / 2.0, 1.0, 0.3] {
        for w in [1e-2, 5e-3, 3e-3, 1e-3, 1e-4] {
            for (l, r) in [(w, 0.6), (0.6, w)] {
                let turn: f64 = turn;
                let (radial, round) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
                let o = Point3::origin() + radial * rho + Vec3::new(0.0, 0.25, 0.0);
                let up = round * turn.sin() - radial * turn.cos();
                let al = Vec3::new(0.0, 1.0, 0.0);
                let b = prism_on(
                    sketch_from_axes(o, up.cross(al), up, tol()),
                    corners::<f64>(&[(-l, -0.6), (r, -0.6), (r, 0.0), (-l, 0.0)]),
                    0.5,
                    tol(),
                );
                let m = graft(&b, &rod);
                let hits: Vec<_> = found(&m)
                    .iter()
                    .filter(|e| {
                        matches!(
                            e,
                            ValidationError::TouchInterference { .. }
                                | ValidationError::InstanceInterference { .. }
                                | ValidationError::UnrecordedContact {
                                    contact: CensusContact::EdgeFacePierce { .. },
                                    ..
                                }
                        )
                    })
                    .map(|e| format!("{e:?}").chars().take(24).collect::<String>())
                    .collect();
                println!(
                    "turn {turn:.3} left {l:e} right {r:e}: {:?}; census {}",
                    topo::test_support::review_touches(&m, tol())
                        .into_iter()
                        .map(|t| (t.1, t.2))
                        .collect::<Vec<_>>(),
                    if hits.is_empty() {
                        "UNDECIDED".into()
                    } else {
                        format!("{hits:?}")
                    }
                );
            }
        }
    }
}

/// A rod sunk through a thin plate, its seam in the middle of the plate's
/// wide-enough edge face: the face is short along the seam alone.
#[test]
fn a_sunk_rod_in_a_thin_plate() {
    let rho = 0.2;
    let rod = revolved_about_y_at(
        corners::<f64>(&[(0.0, 0.0), (rho, 0.0), (rho, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    for turn in [PI, PI - 0.1, PI / 2.0, 0.3] {
        for w in [2e-2, 1e-2, 7e-3, 5e-3, 2e-3, 1e-3, 1e-4] {
            for (l, r) in [(0.6, 0.6)] {
                let turn: f64 = turn;
                let (radial, round) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
                let o = Point3::origin() + radial * rho + Vec3::new(0.0, 0.25, 0.0);
                let up = round * turn.sin() - radial * turn.cos();
                let al = Vec3::new(0.0, 1.0, 0.0);
                let b = prism_on(
                    sketch_from_axes(o, up.cross(al), up, tol()),
                    corners::<f64>(&[(-l, -0.6), (r, -0.6), (r, 0.0), (-l, 0.0)]),
                    w,
                    tol(),
                );
                let m = graft(&b, &rod);
                let hits: Vec<_> = found(&m)
                    .iter()
                    .filter(|e| {
                        matches!(
                            e,
                            ValidationError::TouchInterference { .. }
                                | ValidationError::InstanceInterference { .. }
                                | ValidationError::UnrecordedContact {
                                    contact: CensusContact::EdgeFacePierce { .. },
                                    ..
                                }
                        )
                    })
                    .map(|e| format!("{e:?}").chars().take(24).collect::<String>())
                    .collect();
                println!(
                    "turn {turn:.3} plate {w:e} thick: {:?}; census {}",
                    topo::test_support::review_touches(&m, tol())
                        .into_iter()
                        .map(|t| (t.1, t.2))
                        .collect::<Vec<_>>(),
                    if hits.is_empty() {
                        "UNDECIDED".into()
                    } else {
                        format!("{hits:?}")
                    }
                );
            }
        }
    }
}
