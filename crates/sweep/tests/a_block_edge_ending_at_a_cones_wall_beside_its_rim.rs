//! **A block whose edge ends within the zero band of a cone's wall, at or
//! past the wall's rim, is read against it.** The frustum is 1 m in radius
//! at `y = 0`, a metre tall, its wall leaning in, and the block's edge,
//! 0.4 m long, comes down the wall to the bottom rim. The edge's line
//! crosses the wall's cone near that end, so the crossing is the end's by
//! its run (C5's end rule), and the run is read against the face's
//! boundary on the cone.
//!
//! **The oracle reads no kernel code**: the overlap is the block's chords
//! along the edge clipped by the frustum, which is convex, by a midpoint
//! rule over the block's section.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The block's section and its edge's length.
const SIDE: f64 = 0.3;
const LENGTH: f64 = 0.4;

/// The frustum's radius at height `y`, its wall leaning in by `lean`.
fn radius(lean: f64, y: f64) -> f64 {
    1.0 - y * lean.tan()
}

/// How the block stands to a wall leaning in by `lean` radians: its edge
/// comes down the wall at `sine` to it, `yaw` round from the ruling, and
/// ends `over` zero bands outside the wall, `past` the rim by that many
/// times its run from the crossing; `turn` quarter turns about the edge.
#[derive(Clone, Copy, Debug)]
struct Stand {
    lean: f64,
    past: f64,
    sine: f64,
    yaw: f64,
    over: f64,
    turn: u8,
}

/// The block's frame: its section's axes, its edge's direction and the
/// edge's end.
fn placed(at: Stand) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>, Point3<f64>) {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    let (sin, cos) = at.lean.sin_cos();
    let (down, out) = (Vec3::new(sin, -cos, 0.0), Vec3::new(cos, sin, 0.0));
    let run = 0.5 * zero / at.sine;
    let end = Point3::new(1.0, 0.0, 0.0) + down * (at.past * run) + out * (at.over * zero);
    let along = (down * at.yaw.cos() + Vec3::unit_z() * at.yaw.sin()).normalize();
    let d = (along + out * (at.sine * at.over.signum())).normalize();
    let y = d.cross(out).normalize();
    let x = y.cross(d);
    let turn = f64::from(at.turn) * core::f64::consts::FRAC_PI_2 + 0.4;
    let u = x * turn.cos() + y * turn.sin();
    (u, d.cross(u), d, end)
}

fn operands(at: Stand, tol: Tol) -> [AtRestBody<f64>; 2] {
    let corners = |of: &[(f64, f64)]| {
        of.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect::<Vec<_>>()
    };
    let moved = |body, by: Affine3<f64>| {
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&by, tol)).unwrap()
    };
    let wall = corners(&[
        (0.0, 0.0),
        (1.0, 0.0),
        (radius(at.lean, 1.0), 1.0),
        (0.0, 1.0),
    ]);
    // The wall's seam stands clear of the block.
    let seam = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.9);
    let section = corners(&[(0.0, 0.0), (SIDE, 0.0), (SIDE, SIDE), (0.0, SIDE)]);
    let (u, v, d, end) = placed(at);
    let stand = Affine3 {
        linear: Mat3::from_cols(u, v, d),
        translation: end - Point3::origin(),
    };
    [
        finished(
            "the frustum",
            moved(revolved_about_y(wall, Revolution::Full, tol), seam),
            tol,
        ),
        finished(
            "the block",
            moved(prism_at(section, -LENGTH, LENGTH, tol), stand),
            tol,
        ),
    ]
}

/// `|frustum ∩ block|`, by the block's chords along its edge.
fn overlap(at: Stand) -> f64 {
    const N: u32 = 60;
    let (u, v, d, end) = placed(at);
    // How far a point is outside the frustum: convex along a chord.
    let outside = |p: Point3<f64>| {
        (p.x.hypot(p.z) - radius(at.lean, p.y))
            .max(-p.y)
            .max(p.y - 1.0)
    };
    let mid = |i: u32| SIDE * (f64::from(i) + 0.5) / f64::from(N);
    let mut sum = 0.0;
    for (i, j) in (0..N).flat_map(|i| (0..N).map(move |j| (i, j))) {
        let from = end + u * mid(i) + v * mid(j);
        let f = |t: f64| outside(from + d * t);
        let (mut a, mut b) = (-LENGTH, 0.0);
        for _ in 0..60 {
            let third = (b - a) / 3.0;
            if f(a + third) < f(b - third) {
                b -= third;
            } else {
                a += third;
            }
        }
        let least = 0.5 * (a + b);
        if f(least) >= 0.0 {
            continue;
        }
        let edge = |far: f64| {
            let (mut inside, mut out) = (least, far);
            if f(far) <= 0.0 {
                return far;
            }
            for _ in 0..50 {
                let half = 0.5 * (inside + out);
                if f(half) <= 0.0 {
                    inside = half;
                } else {
                    out = half;
                }
            }
            inside
        };
        sum += edge(0.0) - edge(-LENGTH);
    }
    sum * (SIDE / f64::from(N)).powi(2)
}

/// `A ∪ B`, `A ∖ B`, `B ∖ A` and `A ∩ B`, each its volume or the refusal.
fn volumes(at: Stand, tol: Tol) -> [Result<f64, BooleanError>; 4] {
    let [a, b] = operands(at, tol);
    let volume = |got: Result<BooleanResult<f64>, BooleanError>| {
        got.map(|got| match got {
            BooleanResult::Body(got) => {
                topo::mass_properties(&got.body, tol, topo::test_support::resolution(1e-6))
                    .unwrap()
                    .met()
                    .unwrap()
                    .volume
            }
            BooleanResult::Empty => 0.0,
        })
    };
    [
        topo::union(&a, &b, tol),
        topo::subtract(&a, &b, tol),
        topo::subtract(&b, &a, tol),
        topo::intersect(&a, &b, tol),
    ]
    .map(volume)
}

/// What the four operations hold.
fn owed(at: Stand) -> [f64; 4] {
    let (r, overlap) = (radius(at.lean, 1.0), overlap(at));
    let (a, b) = (
        core::f64::consts::PI / 3.0 * (1.0 + r + r * r),
        SIDE * SIDE * LENGTH,
    );
    [a + b - overlap, a - overlap, b - overlap, overlap]
}

/// The four operations each build, and hold what they owe.
fn assert_all_four_build(at: Stand, tol: Tol) {
    for (got, owed) in volumes(at, tol).into_iter().zip(owed(at)) {
        let got = got.unwrap_or_else(|why| panic!("{at:?}: {why:?}"));
        assert!((got - owed).abs() < 1e-6, "{at:?}: {got}, not {owed}");
    }
}

/// **The edge's end on the rim's own circle, within the zero band**: the
/// four operations build, the edge coming down the ruling and turned 0.3 rad
/// from it, from inside the wall and from outside.
///
/// Red where a cone gives a run no foot or no reach.
#[test]
fn a_block_whose_edge_ends_on_the_rim_builds_in_every_operation() {
    let (tol, lean, past, sine) = (Tol::witness(), 0.2, 0.0, 0.1);
    for (yaw, over, turn) in [(0.0, 0.5, 1), (0.3, 0.5, 1), (0.3, -0.5, 2)] {
        assert_all_four_build(
            Stand {
                lean,
                past,
                sine,
                yaw,
                over,
                turn,
            },
            tol,
        );
    }
}

/// **An edge that runs past the rim before its line crosses the wall, clear
/// of the frustum**: the four operations build and hold what they owe. At ε
/// 1e-6 the wall's depth over the run lands between the band's edges (the
/// run is ε over the sine, a millimetre), and the four refuse at the
/// crossing, typed.
#[test]
fn a_block_whose_edge_passes_the_rim_beside_its_crossing_builds_clear_of_it() {
    let tol = Tol::witness();
    let at = Stand {
        lean: 0.2,
        past: 1.0,
        sine: 1e-3,
        yaw: 0.3,
        over: -0.5,
        turn: 3,
    };
    if test_utils::eps_row(Band::linear(tol).unwrap().zero()) != "1e-6" {
        assert_all_four_build(at, tol);
        return;
    }
    for got in volumes(at, tol) {
        assert!(
            matches!(
                got,
                Err(BooleanError::CurvedPierceUnsupported { .. }
                    | BooleanError::CurvedPierceEscalated { .. })
            ),
            "{got:?}"
        );
    }
}

/// **An edge that passes the rim on the run between its end and its line's
/// crossing of the wall meets the rim there**: the end half a zero band
/// outside the wall or inside it, and as far past the rim as it runs from the
/// crossing. At ε 1e-9 the four operations build and hold what they owe, on a
/// cone and, the wall leaning by nothing, on a cylinder. At any other ε the
/// pose's own readings differ, and an operation holds what it owes or refuses
/// typed.
///
/// Red (`B ∖ A`) where a run with the rim on it refuses as unbuilt. It does
/// not show the edge split at the rim: the operations build as well where no
/// joined run is read, the rim's own reading of the block bringing the event.
#[test]
fn a_rim_between_the_crossing_and_the_edges_end_is_met() {
    let tol = Tol::witness();
    let settled = test_utils::eps_row(Band::linear(tol).unwrap().zero()) == "1e-9";
    for (lean, sine) in [
        (0.0, 1e-2),
        (0.0, 1e-3),
        (0.2, 1e-3),
        (0.7, 1e-2),
        (0.7, 1e-3),
    ] {
        for (over, turn) in [(0.5, 1), (-0.5, 3)] {
            let at = Stand {
                lean,
                past: 1.0,
                sine,
                yaw: 0.0,
                over,
                turn,
            };
            if settled {
                assert_all_four_build(at, tol);
                continue;
            }
            for (got, owed) in volumes(at, tol).into_iter().zip(owed(at)) {
                match got {
                    Ok(got) => assert!((got - owed).abs() < 1e-6, "{at:?}: {got}, not {owed}"),
                    Err(why) => assert!(
                        matches!(
                            why,
                            BooleanError::CurvedPierceUnsupported { .. }
                                | BooleanError::CurvedPierceEscalated { .. }
                                | BooleanError::CurvedSectorSideUnsupported { .. }
                                | BooleanError::Escalated(..)
                        ),
                        "{at:?}: {why:?}"
                    ),
                }
            }
        }
    }
}
