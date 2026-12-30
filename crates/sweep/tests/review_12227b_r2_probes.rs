//! REVIEW PROBES for PR 12227 (reviewer b, round 2). Never merged.
//!
//! A cone body about `+y` of half-angle `atan ½`, base radius `1` at
//! `y = 0`, apex (real or virtual) at `(0, 2, 0)`, against a partner whose
//! surface runs through or beside that apex. Each run's outcome is
//! recorded (built to the oracle, refused, wrong or panicked) and the
//! table printed; a test is green only where every run built to its
//! oracle. Each test commits its own ε first.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use crate::common::solid_truth::{self, Op, Solid, Want};
use crate::revolve_common::{axis_y, validated};
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Tolerance, Vec3};
use profile::{ProfileLoop, RawLoop};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::lens::ball_in_revolved;
use sweep::test_support::{ball_poled_z, finished};
use sweep::{Revolution, revolve};
use topo::AtRestBody;

const APEX_Y: f64 = 2.0;
const LEAST: f64 = 1.37e-12;

fn radius_at(y: f64) -> f64 {
    (APEX_Y - y) / 2.0
}

/// Commits the process ε (each nextest test is its own process).
fn at_eps(eps: Option<f64>) -> Tol {
    if let Some(eps) = eps {
        Tolerance::init_document_eps(eps).expect("the process ε was not committed before");
    }
    let tol = Tol::witness();
    eprintln!("REVIEW eps = {:e}", tol.eps());
    if let Some(eps) = eps {
        assert!(
            (tol.eps() - eps).abs() <= 1e-3 * eps,
            "ε {} asked {eps}",
            tol.eps()
        );
    }
    tol
}

fn mutant(m: u8) {
    geom_brep::REVIEW_MUTANT.store(m, core::sync::atomic::Ordering::Relaxed);
}

fn turned() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.3, -0.2, 0.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, -2.0, 0.5).normalize(), 0.7)
}

fn posed(body: topo::Body<f64>, pose: &Affine3<f64>, what: &str) -> AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        what,
        topo::transform_rigid(&body, &geom_core::test_support::rigid(pose, tol)).unwrap(),
        tol,
    )
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    /// A frustum whose top stands this far below the apex.
    Frustum(f64),
    /// The whole cone, its apex held.
    Cone,
    /// The whole cone, its meridian with a vertex at `y = 1`: two faces.
    Split,
}

impl Shape {
    fn top(self) -> f64 {
        match self {
            Self::Frustum(t) => APEX_Y - t,
            Self::Cone | Self::Split => APEX_Y,
        }
    }
}

/// The cone body, its truth and its volume.
fn cone_body(shape: Shape, pose: &Affine3<f64>) -> (AtRestBody<f64>, Solid, f64) {
    let tol = Tol::witness();
    let top = shape.top();
    let points = match shape {
        Shape::Frustum(_) => vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(radius_at(top), top),
            Point2::new(0.0, top),
        ],
        Shape::Cone => vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(0.0, APEX_Y),
        ],
        Shape::Split => vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(0.5, 1.0),
            Point2::new(0.0, APEX_Y),
        ],
    };
    let meridian = ProfileLoop::polygon(points);
    let mut body = revolve(&validated(vec![meridian]), axis_y(), Revolution::Full, tol)
        .expect("the meridian revolves")
        .body
        .into_body();
    body.merge_coplanar_faces(tol).unwrap();
    let r = radius_at(top);
    (
        posed(body, pose, "the cone body"),
        Solid::Revolved {
            y0: 0.0,
            y1: top,
            r0: 1.0,
            k: -0.5,
            window: None,
        }
        .posed(*pose),
        PI * (1.0 + r + r * r) * top / 3.0,
    )
}

#[derive(Clone, Copy, Debug)]
enum Partner {
    /// A rod along `z` about `(x0, y0)` of radius `rho`.
    Rod { x0: f64, y0: f64, rho: f64 },
    /// A ball.
    Ball { c: (f64, f64, f64), r: f64 },
    /// A cone about the line along `z` through `(x0, y0)`, its apex at
    /// `z = za`, its base at `z = −1.5`, radius `(za − z)·slope`.
    Cone {
        x0: f64,
        y0: f64,
        za: f64,
        slope: f64,
    },
}

const BASE_Z: f64 = -1.5;

/// The area of the disc of radius `r` about the origin between the lines
/// `x = a` and `x = b`, `a ≤ b`.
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

/// The body ∩ the rod, sliced across `y` (the PR's own oracle, with the
/// body's top a parameter).
fn rod_in_body(rho: f64, (x0, y0): (f64, f64), top: f64, n: u32) -> (f64, f64) {
    let clamp = |y: f64| ((y - y0) / rho).clamp(-1.0, 1.0).asin();
    let (lo, hi) = (clamp(0.0), clamp(top));
    let rule = |n: u32| {
        let step = (hi - lo) / f64::from(n);
        (0..n)
            .map(|i| {
                let theta = lo + (f64::from(i) + 0.5) * step;
                let (s, c) = theta.sin_cos();
                let (y, w) = (y0 + rho * s, rho * c);
                disc_between(radius_at(y), x0 - w, x0 + w) * rho * c
            })
            .sum::<f64>()
            * step
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

/// The body ∩ the partner cone: over `(x, y)`, the length along `z` the
/// two chords share, `x = R(y)·sin τ`.
fn cone_in_body((x0, y0, za, slope): (f64, f64, f64, f64), top: f64, n: u32) -> (f64, f64) {
    let rule = |n: u32| {
        let hy = top / f64::from(n);
        let ht = PI / f64::from(n);
        let mut sum = 0.0;
        for i in 0..n {
            let y = (f64::from(i) + 0.5) * hy;
            let r = radius_at(y);
            for j in 0..n {
                let tau = -PI / 2.0 + (f64::from(j) + 0.5) * ht;
                let (s, c) = tau.sin_cos();
                let x = r * s;
                let half = r * c;
                let d = (x - x0).hypot(y - y0);
                let upper = (za - d / slope).min(half);
                let lower = (-half).max(BASE_Z);
                sum += (upper - lower).max(0.0) * r * c;
            }
        }
        sum * hy * ht
    };
    let (coarse, fine) = (rule(n), rule(2 * n));
    (fine, (fine - coarse).abs())
}

struct Built {
    body: AtRestBody<f64>,
    depth: Box<dyn Fn(Point3<f64>) -> f64>,
    volume: f64,
    /// `|cone body ∩ partner|` and its error estimate.
    shared: (f64, f64),
}

fn partner(p: Partner, top: f64, pose: &Affine3<f64>) -> Built {
    let tol = Tol::witness();
    let onto_z = |x0: f64, y0: f64| {
        *pose
            * Affine3::translation(Vec3::new(x0, y0, 0.0))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0)
    };
    match p {
        Partner::Rod { x0, y0, rho } => {
            let body = posed(
                crate::common::cavity::rod(Point2::new(x0, y0), rho, BASE_Z, -BASE_Z),
                pose,
                "the rod",
            );
            let truth = Solid::Revolved {
                y0: BASE_Z,
                y1: -BASE_Z,
                r0: rho,
                k: 0.0,
                window: None,
            }
            .posed(onto_z(x0, y0));
            Built {
                body,
                depth: Box::new(move |q| truth.depth(q)),
                volume: PI * rho * rho * 2.0 * -BASE_Z,
                shared: rod_in_body(rho, (x0, y0), top, 20_000),
            }
        }
        Partner::Ball { c, r } => {
            let centre = Vec3::new(c.0, c.1, c.2);
            let body = posed(ball_poled_z(r, centre, tol), pose, "the ball");
            let at = pose.transform_point(Point3::origin() + centre);
            let annulus = move |z: f64| (0.0..=top).contains(&z).then(|| (0.0, radius_at(z)));
            Built {
                body,
                depth: Box::new(move |q| r - (q - at).norm()),
                volume: 4.0 * PI * r.powi(3) / 3.0,
                shared: ball_in_revolved(r, (c.0.hypot(c.2), c.1), (annulus, &[0.0, top]), 20_000),
            }
        }
        Partner::Cone { x0, y0, za, slope } => {
            let r0 = (za - BASE_Z) * slope;
            let tri = ProfileLoop::polygon([
                Point2::new(0.0, BASE_Z),
                Point2::new(r0, BASE_Z),
                Point2::new(0.0, za),
            ]);
            let raw = revolve(&validated(vec![tri]), axis_y(), Revolution::Full, tol)
                .expect("the partner cone revolves")
                .body
                .into_body();
            let map = onto_z(x0, y0);
            let body = posed(raw, &map, "the partner cone");
            let truth = Solid::Revolved {
                y0: BASE_Z,
                y1: za,
                r0,
                k: -slope,
                window: None,
            }
            .posed(map);
            Built {
                body,
                depth: Box::new(move |q| truth.depth(q)),
                volume: PI * r0 * r0 * (za - BASE_Z) / 3.0,
                shared: cone_in_body((x0, y0, za, slope), top, 1000),
            }
        }
    }
}

fn message(payload: &(dyn std::any::Any + Send)) -> String {
    let text = payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .unwrap_or_else(|| "a panic with no message".to_owned());
    text.chars().take(420).collect()
}

/// One case: every op in both orders. Returns its lines and whether every
/// run built to its oracle.
fn run_case(label: &str, shape: Shape, p: Partner, turn: bool) -> (Vec<String>, bool) {
    let tol = Tol::witness();
    let pose = if turn { turned() } else { Affine3::identity() };
    let (f, sf, vf) = cone_body(shape, &pose);
    let other = partner(p, shape.top(), &pose);
    let (o, vo, (vi, err)) = (&other.body, other.volume, other.shared);
    let points: Vec<_> = solid_truth::grid(
        Point3::new(-1.1, -0.05, -1.1),
        Point3::new(1.1, 2.1, 1.1),
        7,
    )
    .into_iter()
    .map(|q| pose.transform_point(q))
    .collect();
    let f_depth = |q: Point3<f64>| sf.depth(q);
    let o_depth = |q: Point3<f64>| (other.depth)(q);
    let mut lines = Vec::new();
    let mut clean = true;
    for (k, name) in ["F ∪ P", "P ∪ F", "F ∩ P", "P ∩ F", "F ∖ P", "P ∖ F"]
        .into_iter()
        .enumerate()
    {
        let first = k % 2 == 0;
        let (op, v) = match k {
            0 | 1 => (Op::Union, vf + vo - vi),
            2 | 3 => (Op::Intersect, vi),
            4 => (Op::Subtract, vf - vi),
            _ => (Op::Subtract, vo - vi),
        };
        let depth = |q: Point3<f64>| {
            let (a, b) = if first {
                (f_depth(q), o_depth(q))
            } else {
                (o_depth(q), f_depth(q))
            };
            match op {
                Op::Union => a.max(b),
                Op::Intersect => a.min(b),
                Op::Subtract => a.min(-b),
            }
        };
        let ran = catch_unwind(AssertUnwindSafe(|| {
            let got = match k {
                0 => topo::union(&f, o, tol),
                1 => topo::union(o, &f, tol),
                2 => topo::intersect(&f, o, tol),
                3 => topo::intersect(o, &f, tol),
                4 => topo::subtract(&f, o, tol),
                _ => topo::subtract(o, &f, tol),
            };
            if let Err(e) = &got {
                let e: String = format!("{e:?}").chars().take(420).collect();
                return Err(e);
            }
            let slack = 1e-9 * v.max(1.0) + 10.0 * err;
            Ok(solid_truth::assert_is(
                &format!("{label}, {name}"),
                &got,
                Want::Body(v, slack),
                &depth,
                &[],
                &points,
            ))
        }));
        let line = match ran {
            Ok(Ok(got)) => format!("BUILT   {label}, {name}: {got} against {v} (err {err:e})"),
            Ok(Err(e)) => {
                clean = false;
                format!("REFUSED {label}, {name}: {e}")
            }
            Err(payload) => {
                clean = false;
                format!("WRONG/PANIC {label}, {name}: {}", message(&*payload))
            }
        };
        eprintln!("REVIEW {line}");
        lines.push(line);
    }
    (lines, clean)
}

/// The partner of kind `kind` whose surface stands `delta` outside the
/// apex `(0, 2, 0)` (through it at `0`).
fn through(kind: &str, delta: f64) -> Partner {
    match kind {
        "rod-touch" => Partner::Rod {
            x0: 0.53,
            y0: 1.4,
            rho: 0.53_f64.hypot(0.6) + delta,
        },
        "rod-node" => Partner::Rod {
            x0: 1.0,
            y0: 1.7,
            rho: 1.0_f64.hypot(0.3) + delta,
        },
        "ball" => Partner::Ball {
            c: (0.6, 1.5, 0.2),
            r: (0.6_f64 * 0.6 + 0.25 + 0.04).sqrt() + delta,
        },
        "cone" => Partner::Cone {
            x0: 0.6,
            y0: 1.5,
            za: (0.6_f64.hypot(0.5) + delta) / 0.4,
            slope: 0.4,
        },
        other => panic!("no partner {other}"),
    }
}

fn probe(kind: &str, eps: Option<f64>) {
    let _tol = at_eps(eps);
    let mut cases: Vec<(String, Shape, Partner, bool)> = Vec::new();
    for (t, turns) in [
        (1.0, &[false][..]),
        (1e-2, &[false, true][..]),
        (1e-4, &[false, true][..]),
        (1e-6, &[false][..]),
    ] {
        for &turn in turns {
            cases.push((
                format!("{kind}, top {t:e} below the apex, turned {turn}"),
                Shape::Frustum(t),
                through(kind, 0.0),
                turn,
            ));
        }
    }
    for delta in [1e-7, -1e-7, 3e-5] {
        cases.push((
            format!("{kind}, frustum, surface {delta:e} off the virtual apex"),
            Shape::Frustum(1.0),
            through(kind, delta),
            false,
        ));
    }
    for delta in [0.0, 1e-7] {
        cases.push((
            format!("{kind}, whole cone, surface {delta:e} off the held apex"),
            Shape::Cone,
            through(kind, delta),
            false,
        ));
    }
    cases.push((
        format!("{kind}, two faces on one cone, through the held apex"),
        Shape::Split,
        through(kind, 0.0),
        false,
    ));
    if kind == "ball" {
        for gap in [1e-3, 1e-5, 1e-7] {
            cases.push((
                format!("ball of 0.2 beside the held apex, {gap:e} clear of it"),
                Shape::Cone,
                Partner::Ball {
                    c: (0.2 + gap, APEX_Y, 0.0),
                    r: 0.2,
                },
                false,
            ));
        }
    }
    let mut table = Vec::new();
    let mut clean = true;
    for (label, shape, p, turn) in cases {
        match catch_unwind(AssertUnwindSafe(|| run_case(&label, shape, p, turn))) {
            Ok((lines, ok)) => {
                clean &= ok;
                table.extend(lines);
            }
            Err(payload) => {
                clean = false;
                let line = format!("FIXTURE {label}: {}", message(&*payload));
                eprintln!("REVIEW {line}");
                table.push(line);
            }
        }
    }
    assert!(clean, "REVIEW TABLE\n{}", table.join("\n"));
}

macro_rules! probes {
    ($($name:ident: $kind:literal, $eps:expr;)*) => {$(
        #[test]
        fn $name() {
            probe($kind, $eps);
        }
    )*};
}

probes! {
    rod_touch_default: "rod-touch", None;
    rod_touch_1e6: "rod-touch", Some(1e-6);
    rod_touch_least: "rod-touch", Some(LEAST);
    rod_node_default: "rod-node", None;
    rod_node_1e6: "rod-node", Some(1e-6);
    rod_node_least: "rod-node", Some(LEAST);
    ball_default: "ball", None;
    ball_1e6: "ball", Some(1e-6);
    ball_least: "ball", Some(LEAST);
    cone_default: "cone", None;
    cone_1e6: "cone", Some(1e-6);
    cone_least: "cone", Some(LEAST);
}

// The mutants, each over the rows the PR body names for it, at the
// default ε: a wrapper that is RED says the mutant turned its row red.
macro_rules! mutants {
    ($($name:ident: $m:literal, $row:path;)*) => {$(
        #[test]
        fn $name() {
            let _tol = at_eps(None);
            mutant($m);
            $row();
        }
    )*};
}

use crate::a_closed_conic_in_the_partners_face as conic;
use crate::a_cone_apex_on_a_plane_through_it as touch;
use crate::a_cone_with_a_ball_or_a_cone_in_every_order as order;
use crate::a_partner_through_a_frustums_virtual_apex as frustum;
use crate::a_rod_crossing_a_cones_side_at_a_tangency as crossing;
use crate::the_two_implicit_faces_asked_first as asked;

mutants! {
    m0_control_rod_row: 0, frustum::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    m0_control_ball_row: 0, frustum::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    m0_control_beside_row: 0, asked::a_ball_at_a_cones_apex_builds_over_it_and_beside_it;
    m1_operation_rod_row: 1, frustum::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    m2_sphere_ball_ball_row: 2, frustum::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    m2_sphere_ball_beside_row: 2, asked::a_ball_at_a_cones_apex_builds_over_it_and_beside_it;
    m3_cover_as_ball_touch_row: 3, touch::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall;
    m3_cover_as_ball_turned_touch_row: 3, touch::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall;
    m3_cover_as_ball_ball_row: 3, frustum::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    m3_cover_as_ball_conic_row_stays_green: 3, conic::a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op;
    m4_apex_regardless_ball_row: 4, frustum::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    m5_no_window_touch_row: 5, touch::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall;
    m5_no_window_turned_touch_row: 5, touch::a_cylinder_resting_on_a_turned_cone_apex_refuses_its_curved_wall;
    m5_no_window_ball_row: 5, frustum::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    m5_no_window_beside_row: 5, asked::a_ball_at_a_cones_apex_builds_over_it_and_beside_it;
    m6_march_no_window_rod_row: 6, frustum::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    m6_march_no_window_ball_row: 6, frustum::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    m7_coverage_no_window_rod_row: 7, frustum::a_rod_through_a_frustums_virtual_apex_builds_every_op;
    m7_coverage_no_window_ball_row: 7, frustum::a_ball_through_a_frustums_virtual_apex_builds_every_op;
    m7_coverage_no_window_two_cones_row: 7, order::two_cones_in_general_pose_build_in_every_order;
    m8_node_keeps_window_ball_row: 8, order::a_ball_through_the_cones_apex_builds_in_every_order;
    m8_node_keeps_window_moved_ball_row: 8, order::a_ball_through_the_moved_cones_apex_builds_in_every_order;
    m8_node_keeps_window_rod_or_cone_row: 8, order::a_rod_or_a_cone_through_the_cones_apex_builds_in_every_order;
    m9_window_both_ends_base_rim_row: 9, crossing::a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band;
}
