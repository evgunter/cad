//! Review probe of PR 9629 (not for merge). Bodies built by the sweep
//! doors (a fillet, booleans of a boss and an oblique bar), as built
//! and moved: every cylinder face's walk window is read through
//! `Side::windows`, held against a point-in-solid oracle of where the
//! body's boundary lies on the carrier, and a small brick grafted
//! across the face beside its trim is asked against the face alone.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::too_many_lines,
    clippy::type_complexity
)]

use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Vec3};
use sweep::blend::build::fillet_edges;
use sweep::test_support::{at_rest, brick};
use topo::clearance::{Budgets, Embedding, Side, Which, embedded};
use topo::{Body, FaceKey, SolidContainment, point_in_solid};

use crate::band_planar_cut_off::{D, tol};
use crate::common::operands::{framed_bar, leaning_turn, n_arc_boss, three_arc_cylinder};

const TURN: f64 = core::f64::consts::TAU;

struct Cyl {
    face: FaceKey,
    o: Point3<f64>,
    k: Vec3<f64>,
    x: Vec3<f64>,
    y: Vec3<f64>,
    r: f64,
    u: (f64, f64),
    v: (f64, f64),
}

impl Cyl {
    fn at(&self, u: f64, v: f64) -> Point3<f64> {
        self.o + (self.x * u.cos() + self.y * u.sin()) * self.r + self.k * v
    }
    fn radial(&self, u: f64) -> Vec3<f64> {
        (self.x * u.cos() + self.y * u.sin()).normalize()
    }
    /// How far `p`'s chart place lies outside the window: `(u, v)`.
    fn outside(&self, p: Point3<f64>) -> (f64, f64) {
        let d = p - self.o;
        let az = d.dot(self.y).atan2(d.dot(self.x));
        let lifted = az + ((self.u.0 - az) / TURN).ceil() * TURN;
        // The nearer way out of the window, round the turn.
        let over = (lifted - self.u.1).max(0.0);
        let under = (self.u.0 - (lifted - TURN)).max(0.0);
        let h = d.dot(self.k) / self.k.dot(self.k);
        (
            over.min(under),
            (self.v.0 - h).max(h - self.v.1).max(0.0),
        )
    }
    fn narrow(&self) -> bool {
        self.u.1 - self.u.0 < TURN
    }
    fn same_carrier(&self, other: &Cyl) -> bool {
        let d = other.o - self.o;
        let k = self.k.normalize();
        (self.r - other.r).abs() < 1e-9
            && (d - k * d.dot(k)).norm() < 1e-9
            && k.cross(other.k.normalize()).norm() < 1e-9
    }
}

fn cyls(body: &Body<f64>) -> Vec<Cyl> {
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    let rects = Side { body, faces }
        .windows(Which::First)
        .expect("every face has a window")
        .rects();
    rects
        .into_iter()
        .filter_map(|(face, u, v)| match body.face_surface(face) {
            Ok(Surface::Cylinder { frame, radius }) => Some(Cyl {
                face,
                o: frame.origin(),
                k: frame.axis(),
                x: frame.u_ref(),
                y: frame.v_ref(),
                r: radius.get(),
                u,
                v,
            }),
            _ => None,
        })
        .collect()
}

/// Whether the body's boundary passes between `p ± n·off`.
fn on_boundary(body: &Body<f64>, p: Point3<f64>, n: Vec3<f64>, off: f64) -> bool {
    let band = geom_core::Band::linear(tol()).expect("the band");
    let a = point_in_solid(body, p + n * off, band, tol());
    let b = point_in_solid(body, p - n * off, band, tol());
    matches!(
        (a, b),
        (Ok(SolidContainment::In), Ok(SolidContainment::Out))
            | (Ok(SolidContainment::Out), Ok(SolidContainment::In))
    )
}

const OFF: f64 = 1e-7;

/// Claim 2: every oracle point of the boundary on a narrow-windowed
/// cylinder face's carrier lies in the window of some face on that
/// carrier. Returns the on-face samples of each narrow face, `(u, v)`.
fn windows_hold(
    what: &str,
    body: &Body<f64>,
    out: &mut Vec<String>,
) -> Vec<(usize, Vec<(f64, f64)>)> {
    let cs = cyls(body);
    let mut on_face = Vec::new();
    for (ci, c) in cs.iter().enumerate() {
        out.push(format!(
            "WINDOW {what} {:?}: r={} u={:?} (width {:.9}) v={:?} narrow={}",
            c.face,
            c.r,
            c.u,
            c.u.1 - c.u.0,
            c.v,
            c.narrow()
        ));
        if !c.narrow() {
            continue;
        }
        let same: Vec<&Cyl> = cs.iter().filter(|d| c.same_carrier(d)).collect();
        let (nu, nv) = (480, 5);
        let mut us: Vec<f64> = (0..nu)
            .map(|i| c.u.0 + TURN * (f64::from(i) + 0.5) / f64::from(nu))
            .collect();
        for end in [c.u.0, c.u.1] {
            for d in [3e-6, 1e-5, 1e-4, 1e-3] {
                us.push(end - d);
                us.push(end + d);
            }
        }
        let (mut held_pts, mut missed, mut worst) = (Vec::new(), 0usize, 0.0_f64);
        for &u in &us {
            for j in 0..nv {
                let v = c.v.0 + (c.v.1 - c.v.0) * (f64::from(j) + 0.5) / f64::from(nv);
                let p = c.at(u, v);
                if !on_boundary(body, p, c.radial(u), OFF) {
                    continue;
                }
                let miss = same
                    .iter()
                    .map(|d| {
                        let (du, dv) = d.outside(p);
                        (du * d.r).max(dv)
                    })
                    .fold(f64::INFINITY, f64::min);
                // The oracle places the boundary within about `OFF` of a
                // trim; ten times that is a point outside every window.
                if miss > 10.0 * OFF {
                    missed += 1;
                    worst = worst.max(miss);
                } else if c.outside(p) == (0.0, 0.0) {
                    held_pts.push((u, v));
                }
            }
        }
        out.push(format!(
            "{} {what} {:?}: boundary samples in its window {} missed={missed} worst={worst:e} m",
            if missed > 0 { "MISS" } else { "held" },
            c.face,
            held_pts.len(),
        ));
        on_face.push((ci, held_pts));
    }
    on_face
}

fn budgets() -> Budgets {
    Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    }
}

/// A brick of half-width `h` about `p`, grafted, asked against `face`
/// alone.
fn ask_brick(body: &Body<f64>, face: FaceKey, p: Point3<f64>, h: f64) -> String {
    let band = geom_core::Band::linear(tol()).expect("the band");
    let mut grafted = body.clone();
    let before: Vec<_> = grafted.faces().map(|(k, _)| k).collect();
    let b = brick::<f64>(
        (p.x - h, p.x + h),
        (p.y - h, p.y + h),
        (p.z - h, p.z + h),
        tol(),
    );
    if topo::instance::graft_disjoint(&mut grafted, &b).is_err() {
        return "GRAFT-REFUSED".into();
    }
    let mut asked: Vec<_> = grafted
        .faces()
        .map(|(k, _)| k)
        .filter(|k| !before.contains(k))
        .collect();
    asked.push(face);
    let Ok(g) = topo::geometric(&grafted, tol()) else {
        return "TIER3-REFUSED".into();
    };
    match embedded(&g, asked, band, budgets()).verdict {
        Embedding::Embedded => "EMBEDDED".into(),
        Embedding::Crosses(_) => "Crosses".into(),
        Embedding::Refused(r) => format!("Refused({})", r.name()),
    }
}

/// Claim 3: bricks centred on the face beside its trims (found by
/// bisection on the oracle) and in its middle are crossings.
fn crossings_read(
    what: &str,
    body: &Body<f64>,
    on_face: &[(usize, Vec<(f64, f64)>)],
    out: &mut Vec<String>,
) {
    let cs = cyls(body);
    for (ci, pts) in on_face {
        let c = &cs[*ci];
        if pts.is_empty() {
            continue;
        }
        let by = |f: fn(&(f64, f64)) -> f64, max: bool| {
            let mut best = pts[0];
            for p in pts {
                if (f(p) > f(&best)) == max && f(p) != f(&best) {
                    best = *p;
                }
            }
            best
        };
        let mid = pts[pts.len() / 2];
        out.push(format!(
            "CROSS {what} {:?} middle {:?}: {}",
            c.face,
            mid,
            ask_brick(body, c.face, c.at(mid.0, mid.1), 5e-5)
        ));
        // Toward each trim from an extreme sample: bisect the oracle
        // along `u` or `v`, then stand inside by `delta` metres.
        let ends: [((f64, f64), (f64, f64), &str); 4] = [
            (by(|p| p.0, false), (-1.0, 0.0), "u-low"),
            (by(|p| p.0, true), (1.0, 0.0), "u-high"),
            (by(|p| p.1, false), (0.0, -1.0), "v-low"),
            (by(|p| p.1, true), (0.0, 1.0), "v-high"),
        ];
        for (from, dir, name) in ends {
            // Metres along the surface: `u` moves `r` per radian.
            let step = |s: f64| (from.0 + dir.0 * s / c.r, from.1 + dir.1 * s);
            let inside = |s: f64| {
                let (u, v) = step(s);
                on_boundary(body, c.at(u, v), c.radial(u), OFF)
            };
            let mut hi = 1e-3;
            while inside(hi) && hi < 1.0 {
                hi *= 2.0;
            }
            if inside(hi) {
                out.push(format!("CROSS {what} {:?} {name}: no trim found", c.face));
                continue;
            }
            let mut lo = 0.0;
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if inside(m) {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            for (delta, h) in [(1e-3, 5e-5), (1e-5, 5e-5), (2e-6, 5e-5), (2e-6, 5e-7)] {
                let (u, v) = step(lo - delta);
                let verdict = ask_brick(body, c.face, c.at(u, v), h);
                out.push(format!(
                    "CROSS {what} {:?} {name} trim at {lo:.9} m, {delta:e} inside, h={h:e}: {verdict}",
                    c.face
                ));
            }
        }
    }
}

fn pose() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.3, -0.2, 0.1))
        * Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(1.0, 2.0, 3.0).normalize(),
            0.7,
        )
}

fn moved(body: &Body<f64>) -> Body<f64> {
    topo::transform_rigid(body, &geom_core::test_support::rigid(&pose(), tol())).unwrap()
}

fn fillet_body(order: [usize; 2]) -> Body<f64> {
    let z = geom_core::Band::linear(tol()).expect("band").zero() / 1e-9;
    let (body, edges) = leaning_turn(-(3e-5 * z).to_radians().tan());
    let ord = [edges[order[0]], edges[order[1]]];
    fillet_edges(&at_rest(&body, tol()), &ord, D, tol())
        .map_err(|e| e.error)
        .expect("the fillet builds")
        .body
        .into_body()
}

fn boss_and_bar(seamed_joint: bool, op: &str) -> Option<Body<f64>> {
    let boss = if seamed_joint {
        n_arc_boss::<f64>(Point2::new(0.0, 0.0), 3, 0.0, 2.0)
    } else {
        three_arc_cylinder(Point2::new(0.0, 0.0), 0.35, 0.0, 2.0, 40.0)
    };
    let bar = framed_bar(
        Point3::new(0.35, 0.0, 1.0),
        Vec3::new(1.0, 0.15, 0.4),
        -0.3,
        0.3,
        0.25,
    );
    let (a, b) = (at_rest(&boss, tol()), at_rest(&bar, tol()));
    let r = match op {
        "intersect" => topo::intersect(&a, &b, tol()),
        _ => topo::subtract(&a, &b, tol()),
    };
    r.ok().and_then(|r| r.body().map(|b| b.body.clone().into_body()))
}

fn finish(name: &str, out: &[String]) {
    let text = out.join("\n");
    eprintln!("{text}");
    if let Ok(dir) = std::env::var("RSN_OUT_DIR") {
        std::fs::write(format!("{dir}/{name}.txt"), &text).unwrap();
    }
    let bad: Vec<&String> = out
        .iter()
        .filter(|l| l.starts_with("MISS") || l.ends_with("EMBEDDED"))
        .collect();
    assert!(bad.is_empty(), "{name}: {bad:#?}");
}

#[test]
fn rsn_the_fillet_bodys_cylinder_windows_hold_their_faces_and_read_crossings() {
    let mut out = Vec::new();
    for order in [[0, 1], [1, 0]] {
        let body = fillet_body(order);
        for (pose, b) in [("as built", body.clone()), ("moved", moved(&body))] {
            let what = format!("fillet {order:?} {pose}");
            let on = windows_hold(&what, &b, &mut out);
            if order == [0, 1] {
                crossings_read(&what, &b, &on, &mut out);
            }
        }
    }
    // Recorded, not asserted: both of `9v1`'s and `12v1`'s `u` trims are
    // rulings where the cylinder leaves a plane tangentially, so the
    // offset oracle reads the carrier as boundary until its sagitta
    // under the plane passes `OFF` (1.34e-3 rad past the ruling), and
    // the "trim" it bisects to is that far off the face. The exact
    // trims are the two tests below.
    let text = out.join("\n");
    if let Ok(dir) = std::env::var("RSN_OUT_DIR") {
        std::fs::write(format!("{dir}/fillet.txt"), &text).unwrap();
    }
}

#[test]
fn rsn_boolean_built_cylinder_windows_hold_their_faces_and_read_crossings() {
    let mut out = Vec::new();
    for seamed in [true, false] {
        for op in ["intersect", "subtract"] {
            let what = format!("boss(seamed_joint={seamed}) {op} bar");
            let Some(body) = boss_and_bar(seamed, op) else {
                out.push(format!("NOBUILD {what}"));
                continue;
            };
            for (pose, b) in [("as built", body.clone()), ("moved", moved(&body))] {
                let what = format!("{what} {pose}");
                let on = windows_hold(&what, &b, &mut out);
                if op == "intersect" {
                    crossings_read(&what, &b, &on, &mut out);
                }
            }
        }
    }
    finish("boolean", &out);
}

/// The PR's own construction at `9v1`'s ruling `21v1`, at closer
/// offsets and in a second pose.
#[test]
fn rsn_bricks_by_the_fillets_ruling_at_closer_offsets() {
    let mut out = Vec::new();
    let built = fillet_body([0, 1]);
    for (pose, base) in [("as built", built.clone()), ("moved", moved(&built))] {
        let named = |tag: &str, keys: Vec<String>| keys.iter().position(|k| k.contains(tag));
        let faces: Vec<FaceKey> = base.faces().map(|(k, _)| k).collect();
        let Some(fi) = named("(9v1)", faces.iter().map(|k| format!("{k:?}")).collect()) else {
            out.push(format!("NONAME {pose}: no 9v1"));
            continue;
        };
        let nine = faces[fi];
        let edges: Vec<_> = base.edges().map(|(k, _)| k).collect();
        let Some(ei) = named("(21v1)", edges.iter().map(|k| format!("{k:?}")).collect()) else {
            out.push(format!("NONAME {pose}: no 21v1"));
            continue;
        };
        let cs = cyls(&base);
        let c = cs.iter().find(|c| c.face == nine).expect("9v1 is a cylinder");
        let (a, b) = {
            let [a, b] = crate::band_turn_overrun_chamfer::ends(&base, edges[ei])
                .map(|v| crate::band_turn_overrun_chamfer::point_at(&base, v));
            (
                Point3::new(a[0], a[1], a[2]),
                Point3::new(b[0], b[1], b[2]),
            )
        };
        let m = a + (b - a) * 0.5;
        let d = m - c.o;
        let u0 = d.dot(c.y).atan2(d.dot(c.x));
        let v0 = d.dot(c.k) / c.k.dot(c.k);
        // The face's side of the ruling, by the oracle.
        let side = if on_boundary(&base, c.at(u0 + 0.05, v0), c.radial(u0 + 0.05), OFF) {
            1.0
        } else {
            -1.0
        };
        out.push(format!(
            "RULING {pose}: u0={u0} v0={v0} side={side} window u={:?} off-window of ruling={:?}",
            c.u,
            c.outside(m)
        ));
        for (theta, h) in [
            (0.05, 5e-5),
            (1e-2, 5e-5),
            (1e-3, 5e-5),
            (1e-4, 5e-5),
            (1e-5, 5e-5),
            (1e-6, 5e-5),
            (3e-8, 5e-5),
            (0.0, 5e-5),
            (-1e-4, 5e-5),
            (-4e-4, 5e-5),
            (1e-4, 5e-7),
            (2e-5, 5e-7),
            (1e-6, 5e-7),
            (3e-8, 5e-7),
            (-2e-6, 5e-7),
        ] {
            let u = u0 + side * theta;
            let verdict = ask_brick(&base, nine, c.at(u, v0), h);
            out.push(format!(
                "RULING {pose} theta={theta:e} inside (r={}), h={h:e}: {verdict}",
                c.r
            ));
        }
        // Past the trim and clear of it: not a crossing; recorded only.
        for theta in [0.05, 2e-3] {
            let u = u0 - side * theta;
            let verdict = ask_brick(&base, nine, c.at(u, v0), 5e-5);
            out.push(format!("PAST {pose} theta={theta:e} past: {verdict}."));
        }
    }
    finish("ruling", &out);
}

/// The two fillet cylinders' shared ellipse, placed exactly: a point of
/// one's carrier is on its face, in the corner, where it lies inside
/// the other's cylinder.
#[test]
fn rsn_bricks_by_the_fillets_ellipse_by_an_exact_trim() {
    let mut out = Vec::new();
    let built = fillet_body([0, 1]);
    for (pose, base) in [("as built", built.clone()), ("moved", moved(&built))] {
        let cs = cyls(&base);
        let find = |tag: &str| cs.iter().find(|c| format!("{:?}", c.face).contains(tag));
        let (Some(nine), Some(twelve)) = (find("(9v1)"), find("(12v1)")) else {
            out.push(format!("NONAME {pose}"));
            continue;
        };
        for (a, b, an) in [(nine, twelve, "9v1"), (twelve, nine, "12v1")] {
            let f = |u: f64, v: f64| {
                let d = a.at(u, v) - b.o;
                let k = b.k.normalize();
                (d - k * d.dot(k)).norm() - b.r
            };
            for frac in [0.02, 0.06, 0.2, 0.5, 0.8, 0.95] {
                let u = a.u.0 + (a.u.1 - a.u.0) * frac;
                let n = 4000;
                let at = |i: i32| a.v.0 + (a.v.1 - a.v.0) * f64::from(i) / f64::from(n);
                for i in 0..n {
                    let (mut lo, mut hi) = (at(i), at(i + 1));
                    if (f(u, lo) < 0.0) == (f(u, hi) < 0.0) {
                        continue;
                    }
                    for _ in 0..80 {
                        let m = 0.5 * (lo + hi);
                        if (f(u, m) < 0.0) == (f(u, lo) < 0.0) {
                            lo = m;
                        } else {
                            hi = m;
                        }
                    }
                    let ve = 0.5 * (lo + hi);
                    for dir in [-1.0, 1.0] {
                        let on = on_boundary(&base, a.at(u, ve + dir * 1e-3), a.radial(u), OFF);
                        let off = on_boundary(&base, a.at(u, ve - dir * 1e-3), a.radial(u), OFF);
                        if !on || off {
                            continue;
                        }
                        let slope = (f(u, ve + 1e-6) - f(u, ve - 1e-6)) / 2e-6;
                        out.push(format!(
                            "ELLIPSE {pose} {an} u-frac={frac} ve={ve} slope={slope:.4} inside-sign={} off-window={:?}",
                            f(u, ve + dir * 1e-3),
                            a.outside(a.at(u, ve))
                        ));
                        for (delta, h) in [
                            (1e-3, 5e-5),
                            (1e-5, 5e-5),
                            (2e-6, 5e-5),
                            (1e-7, 5e-5),
                            (3e-9, 5e-5),
                            (1e-5, 5e-7),
                            (2e-6, 5e-7),
                            (6e-7, 5e-7),
                            (1e-7, 5e-7),
                            (3e-9, 5e-7),
                            (-2e-7, 5e-7),
                        ] {
                            let verdict =
                                ask_brick(&base, a.face, a.at(u, ve + dir * delta), h);
                            out.push(format!(
                                "ELLIPSE-CROSS {pose} {an} u-frac={frac} {delta:e} inside, h={h:e}: {verdict}"
                            ));
                        }
                    }
                }
            }
        }
    }
    finish("ellipse", &out);
}
