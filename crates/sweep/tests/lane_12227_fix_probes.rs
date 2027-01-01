//! Lane probes for PR 12227's fix pass. Not for merge.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    non_snake_case
)]

use crate::common::solid_truth::{self, Op, Solid};
use crate::revolve_common::{axis_y, validated};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _};
use sweep::test_support::finished;
use sweep::{Revolution, revolve};
use topo::{AtRestBody, BooleanResult};

const APEX_Y: f64 = 2.0;
fn frustum_radius(y: f64) -> f64 {
    (APEX_Y - y) / 2.0
}

fn turned() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.3, -0.2, 0.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, -2.0, 0.5).normalize(), 0.7)
}

fn poses() -> [(&'static str, Affine3<f64>); 2] {
    [("on the axes", Affine3::identity()), ("turned", turned())]
}

fn posed(body: topo::Body<f64>, pose: &Affine3<f64>, what: &str) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        what,
        topo::transform_rigid(&body, &geom_core::test_support::rigid(pose, tol)).unwrap(),
        tol,
    )
}

fn body_of(meridian: &[(f64, f64)]) -> topo::Body<f64> {
    let tol = Tol::witness();
    let m = ProfileLoop::polygon(meridian.iter().map(|&(r, y)| Point2::new(r, y)));
    let mut body = revolve(&validated(vec![m]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    body
}

fn message(p: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<String>() {
        return s.clone();
    }
    if let Some(s) = p.downcast_ref::<&str>() {
        return (*s).to_owned();
    }
    "a panic".to_owned()
}

fn short(s: String) -> String {
    s.chars().take(700).collect()
}

struct Case<'a> {
    label: String,
    f: &'a AtRestBody<f64>,
    sf: &'a dyn Fn(Point3<f64>) -> f64,
    o: &'a AtRestBody<f64>,
    so: &'a dyn Fn(Point3<f64>) -> f64,
    vf: f64,
    vo: f64,
    vi: (f64, f64),
    lo: Point3<f64>,
    hi: Point3<f64>,
    pose: Affine3<f64>,
}

fn run(c: &Case<'_>) -> Vec<String> {
    let tol = Tol::witness();
    let pose = c.pose;
    let (vi, slack) = c.vi;
    let points: Vec<Point3<f64>> = solid_truth::grid(
        Point3::new(c.lo.x - 0.1, c.lo.y - 0.05, c.lo.z - 0.1),
        Point3::new(c.hi.x + 0.1, c.hi.y + 0.1, c.hi.z + 0.1),
        7,
    )
    .into_iter()
    .map(|q| pose.transform_point(q))
    .collect();
    let ops: [(&str, Op, bool, f64); 6] = [
        ("F ∪ P", Op::Union, true, c.vf + c.vo - vi),
        ("P ∪ F", Op::Union, false, c.vf + c.vo - vi),
        ("F ∩ P", Op::Intersect, true, vi),
        ("P ∩ F", Op::Intersect, false, vi),
        ("F ∖ P", Op::Subtract, true, c.vf - vi),
        ("P ∖ F", Op::Subtract, false, c.vo - vi),
    ];
    let mut lines = vec![format!("{}: vi {vi:.8} slack {slack:.1e}", c.label)];
    for (name, op, first, want) in ops {
        let (a, b) = if first { (c.f, c.o) } else { (c.o, c.f) };
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
            Op::Union => topo::union(a, b, tol),
            Op::Intersect => topo::intersect(a, b, tol),
            Op::Subtract => topo::subtract(a, b, tol),
        }));
        let truth = |q: Point3<f64>| {
            let (df, dn) = ((c.sf)(q), (c.so)(q));
            let (x, y) = if first { (df, dn) } else { (dn, df) };
            match op {
                Op::Union => x.max(y),
                Op::Intersect => x.min(y),
                Op::Subtract => x.min(-y),
            }
        };
        let line = match got {
            Err(p) => format!("PANICKED {}", short(message(p))),
            Ok(Err(e)) => format!("REFUSED {}", short(format!("{e:?}"))),
            Ok(Ok(BooleanResult::Empty)) => "EMPTY".to_owned(),
            Ok(Ok(BooleanResult::Body(bb))) => {
                let label = format!("{} {name}", c.label);
                let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    solid_truth::assert_body_is(
                        &label,
                        &bb.body,
                        (want, 1e-9 * want.max(1.0) + slack),
                        &truth,
                        &[],
                        &points,
                    )
                }));
                match checked {
                    Ok(v) => format!("OK v={v:.10} want {want:.8}"),
                    Err(p) => format!("WRONG {}", short(message(p))),
                }
            }
        };
        lines.push(format!("  {name}: {line}"));
    }
    lines
}

fn disc_between(r: f64, a: f64, b: f64) -> f64 {
    let below = |x: f64| {
        if x <= -r {
            0.0
        } else if x >= r {
            PI * r * r
        } else {
            x * (r * r - x * x).sqrt() + r * r * (x / r).asin() + PI * r * r / 2.0
        }
    };
    (below(b) - below(a)).max(0.0)
}

/// `|solid of revolution about y of radius r(y) ∩ rod along z of radius ρ
/// about (x0, y0), over z ∈ [z0, z1]|` where the rod's z-range covers the
/// solid's: by the rod's angle, splits at `cuts`.
fn rod_in(
    rho: f64,
    (x0, y0): (f64, f64),
    r: &dyn Fn(f64) -> f64,
    cuts: &[f64],
    n: u32,
) -> (f64, f64) {
    let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
    let rule = |n: u32| {
        let mut total = 0.0;
        for w in cuts.windows(2) {
            let (lo, hi) = (clamp(w[0]), clamp(w[1]));
            let step = (hi - lo) / f64::from(n);
            total += (0..n)
                .map(|i| {
                    let theta = lo + (f64::from(i) + 0.5) * step;
                    let (s, c) = theta.sin_cos();
                    let (y, w) = (y0 + rho * s, rho * c);
                    disc_between(r(y), x0 - w, x0 + w) * rho * c
                })
                .sum::<f64>()
                * step;
        }
        total
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

fn rod_body(
    (x0, y0): (f64, f64),
    (z0, z1): (f64, f64),
    pose: &Affine3<f64>,
) -> (AtRestBody<f64>, Solid, f64) {
    let rho = x0.hypot(y0 - APEX_Y);
    let body = posed(
        crate::common::cavity::rod(Point2::new(x0, y0), rho, z0, z1),
        pose,
        "the rod",
    );
    let mid = pose.transform_point(Point3::new(x0, y0, 0.5 * (z0 + z1)));
    let solid = [PI / 2.0, -PI / 2.0]
        .into_iter()
        .map(|a| {
            Solid::Revolved {
                y0: z0,
                y1: z1,
                r0: rho,
                k: 0.0,
                window: None,
            }
            .posed(
                *pose
                    * Affine3::translation(Vec3::new(x0, y0, 0.0))
                    * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), a),
            )
        })
        .find(|s| s.depth(mid) > 0.0)
        .expect("one quarter turn about x stands the rod's truth on z");
    (body, solid, PI * rho * rho * (z1 - z0))
}

fn rod_xy(node: bool) -> (f64, f64) {
    if node { (1.0, 1.7) } else { (0.53, 1.4) }
}
fn stance(node: bool) -> &'static str {
    if node { "node" } else { "touch" }
}

thread_local! {
    static OUT: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn print(name: &str, lines: Vec<String>) {
    eprintln!("LANE-PROBE {name}\n{}", lines.join("\n"));
    OUT.with(|o| {
        o.borrow_mut()
            .push(format!("LANE-PROBE {name}\n{}", lines.join("\n")))
    });
}

/// Fails, so the runner shows what the probe read.
fn report() {
    let all = OUT.with(|o| o.borrow().join("\n"));
    panic!("LANE-REPORT\n{all}");
}

/// r2's pose: the full cone of F's carrier against a rod whose wall runs
/// through the apex, cut to z ∈ [0.05, 1.5].
fn lp_halfrod() {
    let cone = [(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)];
    for node in [true, false] {
        let (x0, y0) = rod_xy(node);
        let rho = x0.hypot(y0 - APEX_Y);
        // z ∈ [0.05, 1.5] of the rod: the rod's slice inside the cone at
        // height y is the strip |x − x0| ≤ w crossed with z ∈ [0.05, 1.5]; by
        // the rod's angle, integrate the disc's area over that strip and z.
        let vi = {
            let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
            let rule = |n: u32| {
                let (lo, hi) = (clamp(0.0), clamp(2.0));
                let step = (hi - lo) / f64::from(n);
                (0..n)
                    .map(|i| {
                        let theta = lo + (f64::from(i) + 0.5) * step;
                        let (s, c) = theta.sin_cos();
                        let (y, w) = (y0 + rho * s, rho * c);
                        let r = frustum_radius(y);
                        // the disc of radius r in (x, z), x ∈ [x0 − w, x0 + w], z ≥ 0.05
                        let m = 400;
                        let (a, b) = ((x0 - w).max(-r), (x0 + w).min(r));
                        if b <= a {
                            return 0.0;
                        }
                        let h = (b - a) / f64::from(m);
                        let area: f64 = (0..m)
                            .map(|j| {
                                let x = a + (f64::from(j) + 0.5) * h;
                                let top = (r * r - x * x).max(0.0).sqrt().min(1.5);
                                (top - 0.05).max(0.0)
                            })
                            .sum::<f64>()
                            * h;
                        area * rho * c
                    })
                    .sum::<f64>()
                    * step
            };
            let (c, f) = (rule(4000), rule(8000));
            (f, 10.0 * (f - c).abs() + 1e-6)
        };
        let mut out = Vec::new();
        for (where_, pose) in poses() {
            let f = posed(body_of(&cone), &pose, "the cone");
            let sf = Solid::Revolved {
                y0: 0.0,
                y1: 2.0,
                r0: 1.0,
                k: -0.5,
                window: None,
            }
            .posed(pose);
            let (o, so, vo) = rod_body((x0, y0), (0.05, 1.5), &pose);
            out.extend(run(&Case {
                label: format!("full cone x half rod ({}), {where_}", stance(node)),
                f: &f,
                sf: &|q| sf.depth(q),
                o: &o,
                so: &|q| so.depth(q),
                vf: 2.0 * PI / 3.0,
                vo,
                vi,
                lo: Point3::new(-1.0, 0.0, -1.0),
                hi: Point3::new(1.0, 2.0, 1.0),
                pose,
            }));
        }
        print(&format!("halfrod {}", stance(node)), out);
    }
}

const GROOVED: [(f64, f64); 7] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (0.55, 0.9),
    (0.45, 0.9),
    (0.35, 1.1),
    (0.45, 1.1),
    (0.0, 2.0),
];

fn grooved_radius(y: f64) -> f64 {
    if (0.9..1.1).contains(&y) {
        frustum_radius(y) - 0.1
    } else {
        frustum_radius(y)
    }
}

fn meridian_depth(poly: &[(f64, f64)], p: Point3<f64>) -> f64 {
    let (r, y) = (p.x.hypot(p.z), p.y);
    let n = poly.len();
    let mut best = f64::INFINITY;
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        if (a.1 > y) != (b.1 > y) {
            let x = a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0);
            if r < x {
                inside = !inside;
            }
        }
        if a.0 == 0.0 && b.0 == 0.0 {
            continue;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((r - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        best = best.min((r - a.0 - t * dx).hypot(y - a.1 - t * dy));
    }
    if inside { best } else { -best }
}

/// r1's finding 1: the grooved cone against a rod through its apex.
fn lp_grooved_rod() {
    let (x0, y0) = (1.0, 1.7);
    let rho = f64::hypot(x0, y0 - APEX_Y);
    let (vi, err) = rod_in(
        rho,
        (x0, y0),
        &grooved_radius,
        &[0.0, 0.9, 1.1, 2.0],
        20_000,
    );
    let mut out = Vec::new();
    for (where_, pose) in poses() {
        let g = posed(body_of(&GROOVED), &pose, "the grooved cone");
        let inv = pose.inverse();
        let (o, so, vo) = rod_body((x0, y0), (-1.5, 1.5), &pose);
        out.extend(run(&Case {
            label: format!("grooved x rod (node), {where_}"),
            f: &g,
            sf: &move |q| meridian_depth(&GROOVED, inv.transform_point(q)),
            o: &o,
            so: &|q| so.depth(q),
            vf: 2.0 * PI / 3.0 - 0.018 * PI,
            vo,
            vi: (vi, 10.0 * err + 1e-7),
            lo: Point3::new(-1.0, 0.0, -1.0),
            hi: Point3::new(1.0, 2.0, 1.0),
            pose,
        }));
    }
    print("grooved rod", out);
}

/// r1's F_δ: F cut δ short of its apex against the rods.
fn lp_near_frustum() {
    for delta in [1e-3, 1e-6] {
        let top = APEX_Y - delta;
        let mer = [
            (0.0, 0.0),
            (1.0, 0.0),
            (frustum_radius(top), top),
            (0.0, top),
        ];
        for node in [true, false] {
            let (x0, y0) = rod_xy(node);
            let rho = f64::hypot(x0, y0 - APEX_Y);
            let (vi, err) = rod_in(rho, (x0, y0), &frustum_radius, &[0.0, top], 20_000);
            let (r0, r1) = (1.0, frustum_radius(top));
            let vf = PI * top * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0;
            let mut out = Vec::new();
            for (where_, pose) in poses() {
                let f = posed(body_of(&mer), &pose, "the near frustum");
                let sf = Solid::Revolved {
                    y0: 0.0,
                    y1: top,
                    r0: 1.0,
                    k: -0.5,
                    window: None,
                }
                .posed(pose);
                let (o, so, vo) = rod_body((x0, y0), (-1.5, 1.5), &pose);
                out.extend(run(&Case {
                    label: format!("F short by {delta:e} x rod ({}), {where_}", stance(node)),
                    f: &f,
                    sf: &|q| sf.depth(q),
                    o: &o,
                    so: &|q| so.depth(q),
                    vf,
                    vo,
                    vi: (vi, 10.0 * err + 1e-7),
                    lo: Point3::new(-1.0, 0.0, -1.0),
                    hi: Point3::new(1.0, 2.0, 1.0),
                    pose,
                }));
            }
            print(&format!("near {delta:e} {}", stance(node)), out);
        }
    }
}

/// Plane × cone in finding 1's class: the full cone against a box whose
/// face x = 0 holds the cone's axis (two generators crossing at the apex)
/// but stops short of the apex, at z ≥ 0.05.
fn lp_plane_beside_apex() {
    let z0 = 0.05;
    let seg = |r: f64| {
        if r <= z0 {
            0.0
        } else {
            r * r * PI / 4.0 - (z0 / 2.0 * (r * r - z0 * z0).sqrt() + r * r / 2.0 * (z0 / r).asin())
        }
    };
    let rule = |n: u32| {
        let h = 2.0 / f64::from(n);
        (0..n)
            .map(|i| seg(frustum_radius((f64::from(i) + 0.5) * h)))
            .sum::<f64>()
            * h
    };
    let (c, fine) = (rule(20_000), rule(40_000));
    let vi = (fine, 10.0 * (fine - c).abs() + 1e-9);
    let mut out = Vec::new();
    for (where_, pose) in poses() {
        let f = posed(
            body_of(&[(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)]),
            &pose,
            "the cone",
        );
        let sf = Solid::Revolved {
            y0: 0.0,
            y1: 2.0,
            r0: 1.0,
            k: -0.5,
            window: None,
        }
        .posed(pose);
        let (lo, hi) = (Point3::new(-1.0, -0.5, z0), Point3::new(0.0, 2.5, 1.5));
        let bx = posed(
            sweep::test_support::brick((lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z), Tol::witness()),
            &pose,
            "the box",
        );
        let inv = pose.inverse();
        let sb = move |q: Point3<f64>| {
            let p = inv.transform_point(q);
            (p.x - lo.x)
                .min(hi.x - p.x)
                .min(p.y - lo.y)
                .min(hi.y - p.y)
                .min(p.z - lo.z)
                .min(hi.z - p.z)
        };
        out.extend(run(&Case {
            label: format!("full cone x box beside its apex, {where_}"),
            f: &f,
            sf: &|q| sf.depth(q),
            o: &bx,
            so: &sb,
            vf: 2.0 * PI / 3.0,
            vo: 3.0 * 1.45,
            vi,
            lo: Point3::new(-1.0, 0.0, -1.0),
            hi: Point3::new(1.0, 2.0, 1.0),
            pose,
        }));
    }
    print("plane beside apex", out);
}

fn mutant(names: &str) {
    // nextest runs each test in its own process.
    geom_brep::set_lane_mutant(names);
}

#[test]
fn lpr_halfrod() {
    lp_halfrod();
    report();
}
#[test]
fn lpr_grooved_rod() {
    lp_grooved_rod();
    report();
}
#[test]
fn lpr_near_frustum() {
    lp_near_frustum();
    report();
}
#[test]
fn lpr_plane_beside_apex() {
    lp_plane_beside_apex();
    report();
}
#[test]
fn lpr_near_frustum__near_halved() {
    mutant("near-halved");
    lp_near_frustum();
    report();
}
#[test]
fn lpr_grooved_rod__trace() {
    mutant("trace-exit");
    lp_grooved_rod();
    report();
}
#[test]
fn lpr_halfrod__stance_by_nearest() {
    mutant("stance-by-nearest");
    lp_halfrod();
    report();
}
