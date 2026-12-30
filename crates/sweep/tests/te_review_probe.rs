//! Review probe: which operations' answers the touch-end check would change.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    missing_docs,
    dead_code
)]
use core::f64::consts::PI;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{ball_poled, corners, extruded, revolved_about_y, sketch_from_axes};
use topo::te_probe::{self as te};
use topo::{AtRestBody, Body, BooleanResult, Built, FinishedBody};

pub type B = AtRestBody<f64>;
pub fn tol() -> Tol {
    Tol::witness()
}
pub fn done(b: Body<f64>) -> B {
    topo::finish(Built::of(b), tol()).unwrap()
}
pub fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
    done(sweep::test_support::brick::<f64>(x, y, z, tol()))
}
/// Cylinder along axis `ax` (0,1,2) from `s0` to `s1`, centre `c` in the two other coordinates (cyclic).
pub fn cyl(ax: usize, c: (f64, f64), r: f64, (s0, s1): (f64, f64), seam: f64) -> B {
    let e = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
    let o = Point3::origin() + e[ax] * s0;
    let plane = sketch_from_axes(o, e[(ax + 1) % 3], e[(ax + 2) % 3], tol());
    let (s, k) = seam.sin_cos();
    let at = |q: f64| Point2::new(c.0 + q * r * k, c.1 + q * r * s);
    done(extruded(
        plane,
        vec![bulge_loop(vec![(at(1.0), 1.0), (at(-1.0), 1.0)])],
        s1 - s0,
        tol(),
    ))
}
pub fn rot(b: &B, axis: Vec3<f64>, a: f64) -> B {
    let m = geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(Point3::origin(), axis.normalize(), a),
        tol(),
    );
    b.moved(&m, tol()).unwrap()
}
pub fn shift(b: &B, v: Vec3<f64>) -> B {
    b.moved(&geom_core::RigidMotion::translation(v).unwrap(), tol())
        .unwrap()
}
pub fn rev(v: Vec<(Point2<f64>, f64)>, r: Revolution<f64>) -> B {
    done(revolved_about_y(v, r, tol()))
}
pub fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}
/// Along y from 0 to h, radius r, hemispherical ends.
fn capsule(r: f64, h: f64) -> B {
    let q = (PI / 8.0).tan();
    rev(
        vec![
            (p(0.0, -r), q),
            (p(r, 0.0), 0.0),
            (p(r, h), q),
            (p(0.0, h + r), 0.0),
        ],
        Revolution::Full,
    )
}
fn pencil(r: f64, h: f64) -> B {
    rev(
        vec![
            (p(0.0, -r), 0.0),
            (p(r, 0.0), 0.0),
            (p(r, h), 0.0),
            (p(0.0, h + r), 0.0),
        ],
        Revolution::Full,
    )
}

#[derive(Default)]
struct Tally(BTreeMap<String, [usize; 6]>);
/// Run an operation with the check off, reporting where on it would have refused.
fn run<R>(
    t: &mut Tally,
    kind: &str,
    what: &str,
    f: impl FnOnce() -> Result<R, String>,
) -> Option<R> {
    te::set(te::OFF | te::OLDMETRE | te::LOGMETRE);
    te::take();
    let got = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("PANIC".into()));
    let l = te::take();
    te::set(0);
    let row = t.0.entry(kind.into()).or_default();
    row[0] += 1;
    if l.metre > 0 {
        println!("METRE {} {what}", got.is_ok());
        row[5] += 1;
    }
    match got {
        Ok(r) => {
            row[1] += 1;
            if l.asked > 0 {
                row[2] += 1;
            }
            if l.ran_out > 0 {
                row[3] += 1;
            }
            if !l.found.is_empty() {
                row[4] += 1;
                let mut f = l.found.clone();
                f.dedup();
                println!(
                    "NEWLY-REFUSED {kind} {what}: asked {} ends {}: {:.700}",
                    l.asked,
                    l.ends,
                    format!("{f:?}")
                );
            }
            Some(r)
        }
        Err(e) => {
            if std::env::var("TE_VERBOSE").is_ok() {
                println!("err {kind} {what}: {:.300}  | found {}", e, l.found.len());
            }
            None
        }
    }
}
pub fn body(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Result<B, String> {
    match r {
        Ok(BooleanResult::Body(b)) => Ok(b.body.clone()),
        Ok(_) => Err("empty".into()),
        Err(e) => Err(format!("{e:?}")),
    }
}
fn show(t: &Tally) {
    println!(
        "eps {:e}  kind: runs ok asked ranout NEWLYREFUSED metre",
        tol().eps()
    );
    for (k, v) in &t.0 {
        println!("  {k:28} {v:?}");
    }
}
fn op(t: &mut Tally, k: u32, what: &str, a: &B, b: &B) -> Option<B> {
    match k {
        0 => run(t, "union", what, || body(topo::union(a, b, tol()))),
        1 => run(t, "union rev", what, || body(topo::union(b, a, tol()))),
        2 => run(t, "subtract", what, || body(topo::subtract(a, b, tol()))),
        3 => run(t, "intersect", what, || body(topo::intersect(a, b, tol()))),
        _ => run(t, "subtract rev", what, || {
            body(topo::subtract(b, a, tol()))
        }),
    }
}
fn split(t: &mut Tally, what: &str, a: &B, o: Point3<f64>, n: Vec3<f64>) -> Vec<B> {
    let plane = topo::test_support::split_plane(o, n, tol());
    run(t, "split", what, || {
        let s = topo::split(a, &plane, tol()).map_err(|e| format!("{e:?}"))?;
        Ok([s.above.body().cloned(), s.below.body().cloned()]
            .into_iter()
            .flatten()
            .map(|b| b.clone())
            .collect::<Vec<_>>())
    })
    .unwrap_or_default()
}
/// Everything after: moves, mirror, splits, shells, blends, cutters.
fn after(t: &mut Tally, what: &str, u: &B) {
    for (i, (o, n)) in [
        ((0.05, 0.0, 0.0), (1.0, 0.0, 0.0)),
        ((0.0, 0.0, 0.0), (0.0, 1.0, 0.0)),
        ((0.0, 0.0, 0.1), (0.0, 0.0, 1.0)),
        ((0.0, 0.0, 0.0), (0.0, 0.0, 1.0)),
        ((0.1, 0.0, 0.0), (1.0, 0.7, 0.2)),
        ((0.0, 0.0, 0.05), (0.3, 0.2, 1.0)),
    ]
    .into_iter()
    .enumerate()
    {
        split(
            t,
            &format!("{what} split{i}"),
            u,
            Point3::new(o.0, o.1, o.2),
            Vec3::new(n.0, n.1, n.2),
        );
    }
    let m = rot(u, Vec3::new(1.0, 2.0, -0.7), 0.83);
    run(t, "refinish moved", what, || {
        topo::finish(
            Built::of(m.clone().into_body()).recording(m.records().clone()),
            tol(),
        )
        .map_err(|e| format!("{e:?}"))
    });
}

pub fn seed() -> u64 {
    std::env::var("TE_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
}
pub struct Rng(pub u64);
impl Rng {
    pub fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn of<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[(self.n() % xs.len() as u64) as usize]
    }
    fn span(&mut self, xs: &[f64]) -> (f64, f64) {
        loop {
            let (a, b) = (self.of(xs), self.of(xs));
            if a < b {
                return (a, b);
            }
        }
    }
}
const X: [f64; 9] = [-1.2, -1.0, -0.6, -0.2, 0.0, 0.2, 0.6, 1.0, 1.2];
const Y: [f64; 9] = [-0.8, -0.5, -0.25, -0.1, 0.0, 0.1, 0.25, 0.5, 0.8];
const Z: [f64; 8] = [-0.5, -0.3, -0.1, 0.0, 0.1, 0.25, 0.5, 0.7];
const SEAM: [f64; 6] = [0.7, -PI / 2.0, 0.0, PI / 2.0, PI, 2.1];

fn tool(r: &mut Rng) -> (String, B) {
    let seam = r.of(&SEAM);
    match r.n() % 40 {
        0..=23 => {
            let (x, y, z) = (r.span(&X), r.span(&Y), r.span(&Z));
            (format!("box{x:?}{y:?}{z:?}"), bx(x, y, z))
        }
        24..=35 => {
            let (y, x, z) = (r.of(&Y), r.span(&X), r.of(&[0.25, 0.25, 0.75]));
            (
                format!("rodx y{y} z{z} {x:?} seam{seam}"),
                cyl(0, (y, z), 0.25, x, seam),
            )
        }
        _ => {
            let (x, y, z) = (
                r.of(&X),
                r.of(&Y),
                r.of(&[(-0.5, 0.0), (-0.5, -0.1), (-0.3, 0.0)]),
            );
            let q = r.of(&[0.1, 0.2, 0.25]);
            (
                format!("post({x},{y}) r{q} {z:?} seam{seam}"),
                cyl(2, (x, y), q, z, seam),
            )
        }
    }
}

#[test]
#[ignore]
fn te_fuzz() {
    std::panic::set_hook(Box::new(|_| {}));
    let n: usize = std::env::var("TE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let mut t = Tally::default();
    let mut r = Rng(seed());
    for i in 0..n {
        let (x, y) = (r.span(&X), r.span(&Y));
        let mut cur = bx(x, y, (-0.3, 0.0));
        let mut trail = format!("#{i} plate{x:?}{y:?}");
        if i % 20 == 0 {
            println!("at {i}");
        }
        for step in 0..5 {
            if step == 0 || r.n() % 5 != 0 {
                let (name, b) = if step == 0 {
                    let (yy, xx, s) = (r.of(&Y), r.span(&X), r.of(&SEAM));
                    (
                        format!("rodx y{yy} {xx:?} seam{s}"),
                        cyl(0, (yy, 0.25), 0.25, xx, s),
                    )
                } else {
                    tool(&mut r)
                };
                let k = if step == 0 {
                    r.of(&[0, 1])
                } else {
                    r.of(&[0, 0, 1, 2, 2, 2, 3])
                };
                let next = format!("{trail} |{k} {name}");
                let Some(got) = op(&mut t, k, &next, &cur, &b) else {
                    continue;
                };
                trail = next;
                cur = got;
            } else {
                let ax = r.n() % 3;
                let (o, nn) = match ax {
                    0 => (Point3::new(r.of(&X), 0.0, 0.0), Vec3::unit_x()),
                    1 => (Point3::new(0.0, r.of(&Y), 0.0), Vec3::unit_y()),
                    _ => (Point3::new(0.0, 0.0, r.of(&Z)), Vec3::unit_z()),
                };
                let next = format!("{trail} |split{ax}@{o:?}");
                let got = split(&mut t, &next, &cur, o, nn);
                if let Some(g) = got.into_iter().next() {
                    trail = next;
                    cur = g;
                }
            }
        }
    }
    show(&t);
}

#[test]
#[ignore]
fn te_directed() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut t = Tally::default();
    let plate = bx((-1.0, 1.0), (-0.5, 0.5), (-0.3, 0.0));
    let small = bx((-0.1, 0.3), (-0.5, 0.5), (-0.3, 0.0));
    // Smooth ends of the line: capsules and pencils on a plate, on each other.
    let cap = shift(
        &rot(&capsule(0.25, 0.8), Vec3::unit_z(), -PI / 2.0),
        Vec3::new(-0.4, 0.0, 0.25),
    );
    let pen = shift(
        &rot(&pencil(0.25, 0.8), Vec3::unit_z(), -PI / 2.0),
        Vec3::new(-0.4, 0.0, 0.25),
    );
    let mut pairs: Vec<(String, B, B)> = vec![];
    for (n, a) in [("capsule", &cap), ("pencil", &pen)] {
        for turn in [0.0, 0.7, PI] {
            let a = shift(
                &rot(&shift(a, Vec3::new(0.0, 0.0, -0.25)), Vec3::unit_x(), turn),
                Vec3::new(0.0, 0.0, 0.25),
            );
            pairs.push((format!("{n} t{turn} on plate"), plate.clone(), a.clone()));
            pairs.push((
                format!("{n} t{turn} over small plate"),
                small.clone(),
                a.clone(),
            ));
            let other = shift(&rot(&cap, Vec3::unit_x(), 0.0), Vec3::new(0.1, 0.5, 0.0));
            pairs.push((format!("{n} t{turn} beside capsule"), a.clone(), other));
            pairs.push((
                format!("{n} t{turn} beside rod"),
                a,
                cyl(0, (0.5, 0.25), 0.25, (-0.2, 1.0), 0.7),
            ));
        }
    }
    // Balls in tubes by pole.
    let wall = |h0: f64, h1: f64| corners::<f64>(&[(0.2, h0), (0.5, h0), (0.5, h1), (0.2, h1)]);
    for (pn, pole) in [
        ("y", Vec3::unit_y()),
        ("x", Vec3::unit_x()),
        ("z", Vec3::unit_z()),
        ("skew", Vec3::new(1.0, 0.0, 0.7)),
        ("tilt", Vec3::new(0.3, 1.0, 0.2)),
    ] {
        for (rn, rv) in [
            ("full", Revolution::Full),
            ("half", Revolution::Partial(PI)),
            ("most", Revolution::Partial(2.0 * PI - 1e-3)),
            ("third", Revolution::Partial(2.0)),
        ] {
            let b = done(ball_poled(0.2, Vec3::zero(), pole, tol()));
            pairs.push((
                format!("ball pole {pn} in {rn} tube"),
                rev(wall(-1.0, 0.5), rv.clone()),
                b.clone(),
            ));
        }
    }
    // Tubes with cross holes (spline boundary) by the ball.
    let only = std::env::var("TE_ONLY").unwrap_or_default();
    let drilled = |c: f64, q: f64| {
        body(topo::subtract(
            &rev(wall(-1.0, 0.5), Revolution::Full),
            &cyl(0, (c, 0.0), q, (0.0, 1.0), 0.7),
            tol(),
        ))
    };
    for (c, q) in [(0.0, 0.1), (0.05, 0.1), (0.1, 0.1), (0.15, 0.1), (0.3, 0.1)] {
        if only != "drilled" {
            break;
        }
        match drilled(c, q) {
            Ok(d) => {
                for (pn, pole) in [("y", Vec3::unit_y()), ("z", Vec3::unit_z())] {
                    pairs.push((
                        format!("ball pole {pn} in tube drilled {c} {q}"),
                        d.clone(),
                        done(ball_poled(0.2, Vec3::zero(), pole, tol())),
                    ));
                }
            }
            Err(e) => println!("drilled {c} {q}: {:.200}", e),
        }
    }
    // Ring on floor / plug.
    let ring = |s: f64| {
        let (sn, c) = s.sin_cos();
        rev(
            vec![
                (p(0.6 + 0.1 * c, 0.1 + 0.1 * sn), 1.0),
                (p(0.6 - 0.1 * c, 0.1 - 0.1 * sn), 1.0),
            ],
            Revolution::Full,
        )
    };
    for s in [0.0, 0.7, PI / 2.0, 1.0] {
        let rg = rot(&ring(s), Vec3::unit_x(), PI / 2.0);
        pairs.push((
            format!("ring s{s} on floor"),
            bx((-1.0, 1.0), (-1.0, 1.0), (-0.3, 0.0)),
            rg.clone(),
        ));
        pairs.push((
            format!("ring s{s} over edge"),
            bx((-1.0, 0.3), (-1.0, 1.0), (-0.3, 0.0)),
            rg.clone(),
        ));
        pairs.push((
            format!("ring s{s} over corner"),
            bx((-1.0, 0.3), (-1.0, 0.2), (-0.3, 0.0)),
            rg.clone(),
        ));
        pairs.push((
            format!("ring s{s} over tangent edge"),
            bx((-1.0, 0.6), (-1.0, 1.0), (-0.3, 0.0)),
            rg,
        ));
    }
    // Rods with mitred, slotted and drilled ends; holes whose rim is tangent to the line.
    let rod = |x: (f64, f64)| cyl(0, (0.0, 0.25), 0.25, x, 0.7);
    for (nm, tl) in [
        ("round cut", cyl(1, (0.25, 0.7), 0.3, (-1.0, 1.0), 0.7)),
        (
            "round cut tangent",
            cyl(1, (0.25, 0.7), 0.25, (-1.0, 1.0), 0.7),
        ),
        ("post cut", cyl(2, (0.7, 0.05), 0.3, (-1.0, 1.0), 0.7)),
        (
            "post cut tangent",
            cyl(2, (0.2, 0.15), 0.15, (-1.0, 1.0), 0.7),
        ),
        ("post across", cyl(2, (0.2, 0.05), 0.1, (-1.0, 1.0), 0.7)),
        ("notch below", bx((-0.1, 0.1), (-1.0, 1.0), (-0.1, 0.1))),
        ("notch half", bx((-0.1, 0.1), (0.0, 1.0), (-0.1, 0.6))),
        ("slot along", bx((-0.1, 2.0), (-0.05, 1.0), (-0.1, 0.1))),
    ] {
        if (nm.contains("cut") || nm.contains("post")) != (only == "cut") {
            continue;
        }
        match body(topo::subtract(&rod((-0.6, 0.6)), &tl, tol())) {
            Ok(b) => {
                pairs.push((format!("rod {nm} on plate"), plate.clone(), b.clone()));
                pairs.push((
                    format!("rod {nm} beside rod"),
                    cyl(0, (0.5, 0.25), 0.25, (-0.4, 0.9), 0.7),
                    b,
                ));
            }
            Err(e) => println!("rod {nm}: {:.200}", e),
        }
    }
    let rb = body(topo::subtract(
        &rod((-0.6, 0.6)),
        &rot(
            &bx((0.3, 2.0), (-1.0, 1.0), (-1.0, 2.0)),
            Vec3::unit_y(),
            0.3,
        ),
        tol(),
    ));
    if let Ok(b) = rb {
        pairs.push(("rod mitred on plate".into(), plate.clone(), b));
    }
    for (nm, c, q) in [
        ("tangent", (0.0, 0.2), 0.2),
        ("near tangent in", (0.0, 0.199), 0.2),
        ("near tangent out", (0.0, 0.201), 0.2),
        ("hair in", (0.0, 0.2 - 1e-7), 0.2),
        ("hair out", (0.0, 0.2 + 1e-7), 0.2),
        ("tangent big", (0.2, 0.4), 0.4),
        ("across", (0.0, 0.03), 0.2),
        ("small", (0.0, 0.0), 0.01),
    ] {
        for seam in [0.0, 0.7, PI / 2.0, -PI / 2.0] {
            if let Ok(h) = body(topo::subtract(
                &plate,
                &cyl(2, c, q, (-1.0, 1.0), seam),
                tol(),
            )) {
                pairs.push((
                    format!("rod over {nm} hole seam {seam}"),
                    h,
                    rod((-0.6, 0.6)),
                ));
            }
        }
    }
    // Discs nested and in bores.
    let bored = body(topo::subtract(
        &bx((-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0)),
        &cyl(2, (0.0, 0.0), 0.6, (-1.0, 2.0), 0.7),
        tol(),
    ))
    .unwrap();
    for (z, s) in [
        ((0.2, 0.8), 0.7),
        ((0.0, 1.0), 0.7),
        ((-0.5, 1.5), 0.7),
        ((0.2, 1.0), 0.0),
        ((0.5, 1.5), PI),
    ] {
        pairs.push((
            format!("pin in bore {z:?} s{s}"),
            bored.clone(),
            cyl(2, (0.3, 0.0), 0.3, z, s),
        ));
    }
    // Two rods, tilted trims, thin gaps.
    let e = tol().eps();
    for d in [0.5 * e, 0.9 * e, 5.0 * e, 20.0 * e, 1e3 * e] {
        let holed = body(topo::subtract(
            &plate,
            &bx((0.0, 0.2), (-0.1, 0.1), (-1.0, 1.0)),
            tol(),
        ))
        .unwrap();
        pairs.push((
            format!("rod ends {d:e} before a hole"),
            holed.clone(),
            rod((-0.6, -d)),
        ));
        pairs.push((
            format!("rod ends {d:e} past a hole's start"),
            holed.clone(),
            rod((-0.6, d)),
        ));
        pairs.push((
            format!("rod ends {d:e} past a hole"),
            holed,
            rod((-0.6, 0.2 + d)),
        ));
        pairs.push((
            format!("rod {d:e} short of flush"),
            plate.clone(),
            rod((-0.6, 1.0 - d)),
        ));
    }
    let deep = std::env::var("TE_DEEP").is_ok();
    for (what, a, b) in &pairs {
        if !only.is_empty()
            && !what.contains(only.as_str())
            && !(only == "cut" && (what.contains("cut") || what.contains("post")))
        {
            continue;
        }
        let began = std::time::Instant::now();
        for tilt in [false, true] {
            let (a, b) = if tilt {
                (
                    rot(a, Vec3::new(1.0, 2.0, -0.7), 0.83),
                    rot(b, Vec3::new(1.0, 2.0, -0.7), 0.83),
                )
            } else {
                (a.clone(), b.clone())
            };
            let what = format!("{what} tilt={tilt}");
            let u = op(&mut t, 0, &what, &a, &b);
            op(&mut t, 1, &what, &a, &b);
            op(&mut t, 2, &what, &a, &b);
            op(&mut t, 4, &what, &a, &b);
            op(&mut t, 3, &what, &a, &b);
            if let (Some(u), false) = (u, tilt) {
                println!("BUILT {what}: {} records", u.records().rows().len());
                after(&mut t, &what, &u);
                if deep {
                    blends(&mut t, &what, &u);
                }
            }
        }
        println!("took {:?} {what}", began.elapsed());
    }
    show(&t);
}
fn blends(t: &mut Tally, what: &str, u: &B) {
    let edges: Vec<_> = u.edges().map(|(e, _)| e).collect();
    for (i, e) in edges.iter().enumerate() {
        run(t, "fillet", &format!("{what} e{i}"), || {
            sweep::blend::fillet_edges(u, &[*e], 0.02, tol())
                .map(|_| ())
                .map_err(|e| format!("{e:?}"))
        });
        run(t, "chamfer", &format!("{what} e{i}"), || {
            sweep::blend::chamfer_edges(u, &[*e], 0.02, tol())
                .map(|_| ())
                .map_err(|e| format!("{e:?}"))
        });
    }
    for th in [0.03, -0.03] {
        run(t, "shell", &format!("{what} {th}"), || {
            topo::shell(u, th, tol(), WorkAllowance::ONE)
                .map(|_| ())
                .map_err(|e| format!("{e:?}"))
        });
    }
}

pub fn prism(loops: Vec<Vec<(Point2<f64>, f64)>>) -> Option<B> {
    catch_unwind(AssertUnwindSafe(|| {
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -0.3));
        done(extruded(
            plane,
            loops.into_iter().map(bulge_loop).collect(),
            0.3,
            tol(),
        ))
    }))
    .ok()
}
/// Corners, edges and arcs of the plate a hair from the line the rod touches.
#[test]
#[ignore]
fn te_near() {
    std::panic::set_hook(Box::new(|_| {}));
    let n: usize = std::env::var("TE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let mut t = Tally::default();
    let mut r = Rng(seed());
    // The band's width off the line: y^2/2R = eps.
    let w = (0.5 * tol().eps()).sqrt();
    let mut bad = 0;
    for i in 0..n {
        let near = |r: &mut Rng| {
            let k = 10f64.powf((r.n() % 1000) as f64 / 1000.0 * 5.0 - 3.5);
            let s = r.of(&[1.0, -1.0, 1.0, -1.0, 0.0]);
            s * k * w
        };
        let far = |r: &mut Rng| r.of(&[0.05, 0.1, 0.2, 0.3]);
        let x = |r: &mut Rng, a: f64, b: f64| a + (b - a) * (r.n() % 1000) as f64 / 1000.0;
        let rim = corners::<f64>(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
        let form = r.n() % 6;
        // Where a rod ending is flush with a near corner.
        let mut flush: Vec<f64> = vec![];
        let (nm, loops) = match form {
            // A hole with one or two corners by the line.
            0 => {
                let (a, b) = (near(&mut r), near(&mut r));
                let h = far(&mut r);
                let (xa, xb) = (x(&mut r, -0.4, -0.05), x(&mut r, 0.0, 0.4));
                let c = vec![(xa, a), (xb, b), (xb, h), (xa, h)];
                flush = vec![xa, xb];
                (format!("hole{c:?}"), vec![rim, corners(&c)])
            }
            1 => {
                let a = near(&mut r);
                let (h, u, v) = (far(&mut r), far(&mut r), far(&mut r));
                let c = vec![(0.0, a), (u, h), (0.0, h + 0.1), (-v, h)];
                flush = vec![0.0];
                (format!("tip{c:?}"), vec![rim, corners(&c)])
            }
            // The plate's own corner.
            2 => {
                let a = near(&mut r);
                let (u, v) = (far(&mut r), x(&mut r, -0.4, 0.4));
                let c = vec![(-1.0, -0.5), (v, -0.5), (v + u, a), (v, 0.5), (-1.0, 0.5)];
                flush = vec![v + u];
                (format!("corner{c:?}"), vec![corners(&c)])
            }
            3 => {
                let a = near(&mut r);
                let u = far(&mut r);
                let c = vec![
                    (-1.0, -0.5),
                    (0.2, -0.5),
                    (0.2, a),
                    (0.2 + u, a + r.of(&[0.0, 1e-3, 0.05])),
                    (0.6, 0.5),
                    (-1.0, 0.5),
                ];
                flush = vec![0.2, 0.2 + u];
                (format!("step{c:?}"), vec![corners(&c)])
            }
            // A round hole a hair over the line, or with its seam there.
            4 => {
                let (a, q) = (near(&mut r), far(&mut r));
                let s = r.of(&[
                    -PI / 2.0,
                    0.0,
                    0.7,
                    -PI / 2.0 + 1e-5,
                    -PI / 2.0 + 3e-5,
                    -PI / 2.0 + 1e-3,
                ]);
                let (sn, c) = s.sin_cos();
                let at = |k: f64| (p(k * q * c, a + q + k * q * sn), 1.0);
                (
                    format!("round q{q} a{a:e} s{s}"),
                    vec![rim, vec![at(1.0), at(-1.0)]],
                )
            }
            // A plate ending on an arc.
            _ => {
                let (a, b) = (near(&mut r), near(&mut r));
                let g = r.of(&[0.2, -0.2, 0.01, -0.01, 1e-4, -1e-4]);
                let c = vec![
                    (p(-0.3, a), g),
                    (p(0.3, b), 0.0),
                    (p(0.3, 0.4), 0.0),
                    (p(-0.3, 0.4), 0.0),
                ];
                (format!("arc a{a:e} b{b:e} g{g}"), vec![rim, c])
            }
        };
        let Some(pl) = prism(loops) else {
            bad += 1;
            continue;
        };
        let (lo, hi) = (r.of(&[-0.6, -1.2, -0.15]), r.of(&[0.6, 1.2, 0.02]));
        let (mut lo, mut hi) = (lo, hi);
        if !flush.is_empty() && r.n() % 2 == 0 {
            if r.n() % 2 == 0 {
                hi = r.of(&flush);
                lo = -1.2;
            } else {
                lo = r.of(&flush);
                hi = 1.2;
            }
        }
        let seam = r.of(&[0.7, 2.1]);
        let rod = cyl(0, (0.0, 0.25), 0.25, (lo, hi), seam);
        let what = format!("#{i} {nm} rod({lo},{hi})");
        let k = r.of(&[0, 1]);
        if let Some(u) = op(&mut t, k, &what, &pl, &rod) {
            let cut = bx((r.of(&[-0.01, 0.0, 0.1]), 2.0), (-1.0, 1.0), (-1.0, 1.0));
            op(&mut t, 2, &format!("{what} less half"), &u, &cut);
            split(
                &mut t,
                &format!("{what} split"),
                &u,
                Point3::new(0.013, 0.0, 0.0),
                Vec3::new(1.0, 0.2, 0.0),
            );
        }
    }
    println!("bad plates {bad}");
    show(&t);
}

/// The ends the gate finds with the faces' record alone: rings over corners of holes.
#[test]
#[ignore]
fn te_ring_corner() {
    for deg in [0.0f64, 90.0, 180.0, 270.0, 37.0] {
        for (nm, r0, r1) in [
            ("corner out", 0.6, 0.8),
            ("corner in", 0.4, 0.6),
            ("across", 0.5, 0.7),
        ] {
            let a = deg.to_radians();
            let at = |r: f64, da: f64| (r * (a + da).cos(), r * (a + da).sin());
            let mid = 0.5 * (r0 + r1);
            let hole = corners::<f64>(
                &[at(r0, 0.0), at(mid, -0.15), at(r1, 0.0), at(mid, 0.15)].map(|q| q),
            )
            .into_iter()
            .rev()
            .collect::<Vec<_>>();
            let rim = corners::<f64>(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
            let hole2: Vec<_> = hole.into_iter().rev().collect();
            let Some(pl) = prism(vec![rim, hole2]) else {
                println!("no plate");
                continue;
            };
            for s in [0.7f64, 0.0] {
                let (sn, c) = s.sin_cos();
                let rg = rev(
                    vec![
                        (p(0.6 + 0.1 * c, 0.1 + 0.1 * sn), 1.0),
                        (p(0.6 - 0.1 * c, 0.1 - 0.1 * sn), 1.0),
                    ],
                    Revolution::Full,
                );
                let rg = rot(&rg, Vec3::unit_x(), PI / 2.0);
                // Grafted side by side, every torus face against every plane, the faces' record alone.
                let mut g: Body<f64> = pl.clone().into_body();
                topo::graft_disjoint(&mut g, &rg).unwrap();
                let of = |f: &dyn Fn(&geom::Surface<f64>) -> bool| {
                    g.faces()
                        .map(|(k, _)| k)
                        .filter(|&k| f(g.face_surface(k).unwrap()))
                        .collect::<Vec<_>>()
                };
                let (tori, planes) = (
                    of(&|s| matches!(s, geom::Surface::Torus { .. })),
                    of(&|s| matches!(s, geom::Surface::Plane { .. })),
                );
                for &a in &tori {
                    for &b in &planes {
                        let rec = topo::test_support::records(
                            &g,
                            [(topo::Cell::Face(a), topo::Cell::Face(b))],
                        );
                        let got = topo::finish(Built::of(g.clone()).recording(rec), tol());
                        let ends = match &got {
                            Ok(_) => {
                                println!("{nm} {deg} s{s}: finishes, no ends");
                                continue;
                            }
                            Err(e) => e
                                .as_slice()
                                .iter()
                                .map(|e| match e {
                                    topo::ValidationError::UnrecordedContact {
                                        contact: topo::CensusContact::FaceFaceTangentEnd { .. },
                                        witness,
                                        ..
                                    } => format!("{witness}"),
                                    e => format!("{:.90}", format!("{e:?}")),
                                })
                                .collect::<Vec<_>>(),
                        };
                        if !ends.iter().any(|e| e.contains("Stale")) {
                            println!("{nm} {deg} s{s}: {} findings {ends:?}", ends.len());
                        }
                    }
                }
            }
        }
    }
}

/// A plate's corner a hair off the line a rod touches its top along: the union as this branch
/// answers it, and with the touch-end check off.
#[test]
#[ignore]
fn te_corner_table() {
    std::panic::set_hook(Box::new(|_| {}));
    let e = tol().eps();
    let rod = cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.6), 0.7);
    for (nm, slope) in [("45 degrees", 1.0), ("steep", 0.2), ("shallow", 5.0)] {
        for k in [0.0, 0.5, 2.0, 4.0, 8.0, 20.0, 50.0, 200.0] {
            for hole in [false, true] {
                let d = k * e;
                let c = if hole {
                    vec![
                        vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)],
                        vec![
                            (-0.2, -d),
                            (-0.2 + 0.2 * slope, 0.2 - d),
                            (0.0, 0.4),
                            (-0.3, 0.2 - d),
                        ],
                    ]
                } else {
                    vec![vec![
                        (-1.0, -0.5),
                        (0.2 - 0.5 * slope, -0.5),
                        (0.2, -d),
                        (0.2 - 0.5 * slope, 0.5),
                        (-1.0, 0.5),
                    ]]
                };
                if !hole && 0.2 - 0.5 * slope <= -1.0 {
                    continue;
                }
                let Some(pl) = prism(c.iter().map(|l| corners(l)).collect()) else {
                    println!("no plate");
                    continue;
                };
                let mut line = format!("eps {e:e} {nm} hole={hole} off by {k} eps:");
                for (m, mode) in [("branch", 0), ("check off", te::OFF | te::OLDMETRE)] {
                    te::set(mode);
                    let got = body(topo::union(&pl, &rod, tol()));
                    te::set(0);
                    line += &match got {
                        Ok(b) => format!(
                            "  {m}: Ok {:?} {} records",
                            b.bar(),
                            b.records().rows().len()
                        ),
                        Err(x) => format!("  {m}: {:.160}", x),
                    };
                }
                println!("{line}");
            }
        }
    }
}

/// The rod's end flush with the plate's corner, the corner a hair off the line; and a split across
/// a touch beside a hole whose side runs a hair off the line.
#[test]
#[ignore]
fn te_flush_corner() {
    std::panic::set_hook(Box::new(|_| {}));
    let w = (0.5 * tol().eps()).sqrt();
    let both = |what: &str, f: &dyn Fn() -> Result<Vec<B>, String>| {
        for (m, mode) in [("branch", 0), ("check off", te::OFF | te::OLDMETRE)] {
            te::set(mode);
            let got = f();
            te::set(0);
            match got {
                Ok(bs) => {
                    println!("{what}  {m}: Ok {} bodies", bs.len());
                    if mode != 0 {
                        for b in &bs {
                            println!(
                                "    records {:?}",
                                b.records()
                                    .rows()
                                    .iter()
                                    .map(|r| format!("{:?}", r.kind()))
                                    .collect::<Vec<_>>()
                            );
                            let again = topo::finish(
                                Built::of(b.clone().into_body()).recording(b.records().clone()),
                                tol(),
                            );
                            println!(
                                "    finished again with the check: {:.400}",
                                format!("{:?}", again.map(|b| b.bar()))
                            );
                        }
                    }
                }
                Err(e) => println!("{what}  {m}: {:.420}", e),
            }
        }
    };
    for k in [0.0, 0.01, 0.1, 0.3, 0.9] {
        let d = k * w;
        for (nm, tip) in [
            (
                "tip",
                vec![(-1.0, -0.5), (0.0, -0.5), (0.2, d), (0.0, 0.5), (-1.0, 0.5)],
            ),
            ("diamond hole", vec![]),
        ] {
            let loops = if tip.is_empty() {
                vec![
                    vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)],
                    vec![(0.2, d), (0.4, 0.2), (0.6, 0.0), (0.4, -0.2)],
                ]
            } else {
                vec![tip]
            };
            let pl = prism(loops.iter().map(|l| corners(l)).collect()).unwrap();
            let rod = cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.2), 0.7);
            both(
                &format!("eps {:e} {nm} off by {d:e}, union", tol().eps()),
                &|| body(topo::union(&pl, &rod, tol())).map(|b| vec![b]),
            );
        }
        let rim = corners(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
        let Some(pl) = prism(vec![
            rim,
            corners(&[(-0.3, d), (0.05, 0.0), (0.05, 0.1), (-0.3, 0.1)]),
        ]) else {
            continue;
        };
        let long = cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.6), 0.7);
        te::set(te::OFF | te::OLDMETRE);
        let u = body(topo::union(&pl, &long, tol()));
        te::set(0);
        let Ok(u) = u else {
            println!("hole side: union {:.200}", u.unwrap_err());
            continue;
        };
        let plane =
            topo::test_support::split_plane(Point3::new(0.013, 0.0, 0.0), Vec3::unit_x(), tol());
        both(
            &format!(
                "eps {:e} hole's side off by {d:e} to 0, split square across",
                tol().eps()
            ),
            &|| {
                let s = topo::split(&u, &plane, tol()).map_err(|e| format!("{e:?}"))?;
                Ok([s.above.body().cloned(), s.below.body().cloned()]
                    .into_iter()
                    .flatten()
                    .collect())
            },
        );
    }
}

/// A ball in a whole tube, its poles on the circle it touches round: the faces' record alone.
#[test]
#[ignore]
fn te_pole_on_the_circle() {
    let wall = corners::<f64>(&[(0.2, -1.0), (0.5, -1.0), (0.5, 0.5), (0.2, 0.5)]);
    let tube = rev(wall, Revolution::Full);
    for (nm, pole) in [
        ("y", Vec3::unit_y()),
        ("x", Vec3::unit_x()),
        ("z", Vec3::unit_z()),
    ] {
        for spin in [0.0, 0.6] {
            let ball = rot(
                &done(ball_poled(0.2, Vec3::zero(), pole, tol())),
                pole,
                spin,
            );
            let mut g: Body<f64> = tube.clone().into_body();
            topo::graft_disjoint(&mut g, &ball).unwrap();
            let balls: Vec<_> = g
                .faces()
                .map(|(k, _)| k)
                .filter(|&k| matches!(g.face_surface(k).unwrap(), geom::Surface::Sphere { .. }))
                .collect();
            let bore = g.faces().map(|(k, _)| k).find(|&k| matches!(g.face_surface(k).unwrap(), geom::Surface::Cylinder { radius, .. } if radius.get() < 0.3)).unwrap();
            let rec = topo::test_support::records(
                &g,
                balls
                    .iter()
                    .map(|&b| (topo::Cell::Face(b), topo::Cell::Face(bore))),
            );
            for (m, mode) in [("branch", 0), ("check off", te::OFF | te::OLDMETRE)] {
                te::set(mode);
                let got = topo::finish(Built::of(g.clone()).recording(rec.clone()), tol());
                te::set(0);
                println!(
                    "pole {nm} spin {spin} {} ball faces  {m}: {:.700}",
                    balls.len(),
                    format!("{:?}", got.map(|b| b.bar()))
                );
            }
        }
    }
}
