//! **A pipe's bend united with a flare of its bore is cut through the
//! joint.** The two walls are tori tangent along the tube's circle, a
//! meridian of the bend's torus and a parallel of the flare's, so each
//! piece of that circle a cut leaves is certified on the bound of how fast
//! `κ_rel` can change along it (`crates/geom-brep/README.md`, "How far
//! `κ_rel` drifts along a circle"). Every op in both orders is checked at
//! tiers 2, 3 and 3′ and against a quadrature that shares nothing with the
//! kernel.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished, revolved_about_y};
use sweep::{PathLeg, Revolution, RevolveAxis, path_sweep};
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::{AtRestBody, Body};

use crate::common::differential::{Verdict, judged_within};
use crate::common::quadrature::gk15;

/// The tube's radius, the flare's fillet, the bend's ring radius and its
/// angle, at scale one.
const TUBE: f64 = 0.25;
const FILLET: f64 = 0.1;
const RING: f64 = 1.0;
const ANGLE: f64 = 1.0;

/// Where the cut tool stands, at scale one: the box `x × y × z`, or the
/// drill along `y` at `x` with a radius.
#[derive(Clone, Copy, Debug)]
enum Tool {
    Block([(f64, f64); 3]),
    Drill { x: f64, radius: f64 },
}

/// It stops short of the flare's far rim, where the wall runs into its cap
/// tangent.
const HALF_SPACE: Tool = Tool::Block([(0.037, 1.5), (-1.0, 1.0), (-0.083, 1.5)]);
const NOTCH: Tool = Tool::Block([(0.137, 1.5), (-1.0, 1.0), (-0.041, 0.053)]);
const CORNER: Tool = Tool::Block([(0.1, 0.43), (0.11, 0.6), (-0.041, 0.053)]);
const DRILL: Tool = Tool::Drill {
    x: 0.21,
    radius: 0.06,
};
const JOINT_PLANE: Tool = Tool::Block([(-1.0, 1.5), (-1.0, 1.0), (-0.5, 0.0)]);

/// `∫ f` over `[a, b]` in `panels` panels of `sin`, which takes the
/// square roots at a section's ends.
fn integral(f: impl Fn(f64) -> f64, a: f64, b: f64, panels: u32) -> f64 {
    if b <= a {
        return 0.0;
    }
    let (mid, half) = (0.5 * (a + b), 0.5 * (b - a));
    let g = |p: f64| f(mid + half * p.sin()) * half * p.cos();
    let at = |i: u32| PI * (f64::from(i) / f64::from(panels) - 0.5);
    (0..panels).map(|i| gk15(&g, at(i), at(i + 1)).0).sum()
}

/// The `x` where the pipe's section at height `z` has half-width `y`: a
/// disc of the flare below the joint, the tube's below its ring above it.
fn sides(z: f64, y: f64) -> Option<[f64; 2]> {
    if z < 0.0 {
        let rho = TUBE + FILLET - (FILLET * FILLET - z * z).max(0.0).sqrt();
        let x = (rho * rho - y * y).max(0.0).sqrt();
        (y < rho).then_some([-x, x])
    } else {
        let across = (TUBE * TUBE - y * y).max(0.0).sqrt();
        let x = |d: f64| RING - (d * d - z * z).sqrt();
        (y < TUBE).then(|| [x(RING + across), x(RING - across)])
    }
}

/// The pipe's half-width along `y` at `(x, z)`.
fn half_width(x: f64, z: f64) -> f64 {
    let square = if z < 0.0 {
        let rho = TUBE + FILLET - (FILLET * FILLET - z * z).max(0.0).sqrt();
        rho * rho - x * x
    } else {
        TUBE * TUBE - ((RING - x).hypot(z) - RING).powi(2)
    };
    square.max(0.0).sqrt()
}

/// The area the pipe shares with `x × y` at height `z`.
fn slice(x: (f64, f64), y: (f64, f64), z: f64) -> f64 {
    let mut cuts: Vec<f64> = [0.0, y.0.abs(), y.1.abs()]
        .into_iter()
        .filter_map(|y| sides(z, y))
        .flatten()
        .chain([x.0, x.1])
        .map(|at| at.clamp(x.0, x.1))
        .collect();
    cuts.sort_by(f64::total_cmp);
    let along = |x: f64| {
        let h = half_width(x, z);
        (h.min(y.1) - y.0.max(-h)).max(0.0)
    };
    cuts.windows(2)
        .map(|w| integral(along, w[0], w[1], 2))
        .sum()
}

/// The volume the pipe and `tool` share.
fn shared(tool: Tool) -> f64 {
    let over = |z: (f64, f64), area: &dyn Fn(f64) -> f64| {
        integral(area, z.0, z.1.min(0.0), 96) + integral(area, z.0.max(0.0), z.1, 96)
    };
    match tool {
        Tool::Block([x, y, (z0, z1)]) if z1 < 0.1 => {
            over((z0.max(-FILLET), z1), &|z| slice(x, y, z))
        }
        // The half-space alone reaches the bend's far end, so the bend is
        // read round its ring, `x = R − d·cos θ`.
        Tool::Block([x, y, (z0, _)]) => {
            let flare = over((z0.max(-FILLET), 0.0), &|z| slice(x, y, z));
            let ring = |theta: f64| {
                let far = ((RING - x.0) / theta.cos()).min(RING + TUBE);
                let ring = |d: f64| 2.0 * d * (TUBE * TUBE - (d - RING).powi(2)).max(0.0).sqrt();
                integral(ring, RING - TUBE, far, 4)
            };
            flare + integral(ring, 0.0, ANGLE, 96)
        }
        Tool::Drill { x, radius } => over((-radius, radius), &|z| {
            let half = (radius * radius - z * z).max(0.0).sqrt();
            slice((x - half, x + half), (-1.0, 1.0), z)
        }),
    }
}

/// The pipe's volume: the bend's by Pappus, the flare's closed form.
fn whole() -> f64 {
    let c = TUBE + FILLET;
    PI * TUBE * TUBE * RING * ANGLE
        + PI * FILLET * (c * c - c * FILLET * PI / 2.0 + 2.0 * FILLET * FILLET / 3.0)
}

fn placed(what: &str, body: &Body<f64>, pose: &Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let motion = geom_core::test_support::rigid(pose, tol);
    finished(what, topo::transform_rigid(body, &motion).unwrap(), tol)
}

/// The bend from the joint `z = 0` up and toward `+x`.
fn bend(s: f64, tol: Tol) -> Body<f64> {
    let p = |x: f64| (Point2::new(x * s, 0.0), 1.0);
    let disc = Profile::new(
        SketchPlane::xy(),
        vec![profile::test_support::bulge_loop(vec![p(TUBE), p(-TUBE)])],
    )
    .validate(tol)
    .expect("the section validates");
    let leg = PathLeg::Turn {
        axis: RevolveAxis {
            origin: Point2::new(RING * s, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        angle: ANGLE,
    };
    path_sweep(&disc, &[leg], tol)
        .expect("the bend sweeps")
        .body
        .into_body()
}

/// The flare from the joint down: a quarter fillet, revolved about `z`.
fn flare(s: f64, tol: Tol) -> Body<f64> {
    let p = |x: f64, y: f64, bulge: f64| (Point2::new(x * s, y * s), bulge);
    let body = revolved_about_y(
        vec![
            p(0.0, -FILLET, 0.0),
            p(TUBE + FILLET, -FILLET, -(PI / 8.0).tan()),
            p(TUBE, 0.0, 0.0),
            p(0.0, 0.0, 0.0),
        ],
        Revolution::Full,
        tol,
    );
    let upright = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0);
    placed("the flare", &body, &upright, tol).into_body()
}

fn tool(at: Tool, s: f64, tol: Tol) -> Body<f64> {
    match at {
        Tool::Block([x, y, z]) => {
            let by = |(a, b): (f64, f64)| (a * s, b * s);
            brick(by(x), by(y), by(z), tol)
        }
        Tool::Drill { x, radius } => {
            let p = |x: f64, y: f64| (Point2::new(x * s, y * s), 0.0);
            let rod = revolved_about_y(
                vec![p(0.0, -1.0), p(radius, -1.0), p(radius, 1.0), p(0.0, 1.0)],
                Revolution::Full,
                tol,
            );
            let to = Affine3::translation(Vec3::new(x * s, 0.0, 0.0));
            placed("the drill", &rod, &to, tol).into_body()
        }
    }
}

fn tool_volume(at: Tool) -> f64 {
    match at {
        Tool::Block(sides) => sides.iter().map(|(a, b)| b - a).product(),
        Tool::Drill { radius, .. } => 2.0 * PI * radius * radius,
    }
}

/// The pose the smaller pipe is cut in.
fn turned() -> Affine3<f64> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.2, -0.1, 0.3),
        Vec3::new(1.0, 2.0, -0.5).normalize(),
        0.7,
    );
    Affine3::translation(Vec3::new(0.3, -0.7, 1.1)) * turn
}

const EVERY: [&str; 4] = ["pipe − tool", "tool − pipe", "pipe ∩ tool", "tool ∩ pipe"];

/// The pipe and `at` at `scale`, both moved by `pose`, in the ops and
/// orders `asked`: each reads `verdict`, a refusal being the edge-in-face
/// reading's.
fn cut(at: Tool, scale: f64, pose: &Affine3<f64>, asked: &[&str], verdict: Verdict) {
    let tol = Tol::witness();
    let run = |op, a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
        boolean_op_with(op, a, b, SweepStrategy::Realized, tol)
    };
    let (bend, flare) = (
        placed("the bend", &bend(scale, tol), pose, tol),
        placed("the flare", &flare(scale, tol), pose, tol),
    );
    let pipe = run(BooleanOp::Union, &bend, &flare).expect("the pipe unites");
    let pipe = finished(
        "the pipe",
        pipe.body().unwrap().body.clone().into_body(),
        tol,
    );
    let cutter = placed("the tool", &tool(at, scale, tol), pose, tol);
    let common = shared(at);
    let (pipe_less, tool_less) = (whole() - common, tool_volume(at) - common);
    let mut wrong = Vec::new();
    for (what, op, a, b, want) in [
        (
            "pipe − tool",
            BooleanOp::Subtract,
            &pipe,
            &cutter,
            pipe_less,
        ),
        (
            "tool − pipe",
            BooleanOp::Subtract,
            &cutter,
            &pipe,
            tool_less,
        ),
        ("pipe ∩ tool", BooleanOp::Intersect, &pipe, &cutter, common),
        ("tool ∩ pipe", BooleanOp::Intersect, &cutter, &pipe, common),
    ] {
        if !asked.contains(&what) {
            continue;
        }
        // The measurement resolves a boundary displacement of 1024 ε.
        let budget = 1e-7_f64.max(2048.0 * tol.eps() * scale * scale);
        let got = judged_within(run(op, a, b), Some(want * scale.powi(3)), tol, budget);
        println!("{what}: {}", got.line);
        let unread = got.line.contains("EdgeInFace") && got.line.contains("CarrierUnread");
        if got.verdict != verdict || (verdict == Verdict::Refused && !unread) {
            wrong.push(format!("{what}: {}", got.line));
        }
    }
    assert!(wrong.is_empty(), "scale {scale}: {wrong:#?}");
}

#[test]
fn a_half_space_through_the_joint_builds() {
    cut(
        HALF_SPACE,
        1.0,
        &Affine3::identity(),
        &EVERY,
        Verdict::Sound,
    );
}

#[test]
fn a_notch_at_the_joint_builds() {
    cut(NOTCH, 1.0, &Affine3::identity(), &EVERY, Verdict::Sound);
}

#[test]
fn a_corner_at_the_joint_builds() {
    cut(CORNER, 1.0, &Affine3::identity(), &EVERY, Verdict::Sound);
}

#[test]
fn a_corner_at_the_joint_builds_turned_and_smaller() {
    cut(CORNER, 0.5, &turned(), &EVERY, Verdict::Sound);
}

#[test]
fn a_drill_through_the_joint_builds() {
    let asked = ["pipe − tool"];
    cut(DRILL, 1.0, &Affine3::identity(), &asked, Verdict::Sound);
}

/// The drill's section curve on one wall touches the other wall at both
/// its ends, on the joint, and no reading places a spline on a torus it
/// touches: where the drill's wall is kept there, the cut refuses. The
/// core in the other order and the drill less the pipe refuse alike.
#[test]
fn a_drills_core_at_the_joint_refuses_unread() {
    let asked = ["pipe ∩ tool"];
    cut(DRILL, 1.0, &Affine3::identity(), &asked, Verdict::Refused);
}

#[test]
fn the_plane_of_the_joint_builds() {
    cut(
        JOINT_PLANE,
        1.0,
        &Affine3::identity(),
        &EVERY,
        Verdict::Sound,
    );
}

#[test]
fn the_plane_of_the_joint_builds_turned_and_smaller() {
    cut(JOINT_PLANE, 0.1, &turned(), &EVERY, Verdict::Sound);
}
