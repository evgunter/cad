//! **A bar's rim moved down a chain of joints over the whole study
//! keeps its arm** — the dihedral's arm gate (`geom_brep::WedgeRead::Arm`,
//! `geom_brep::classify_dihedral`) on the image of a bar's cap-to-side
//! rim under a chain of three and of four joints, each spun about `z`
//! anywhere in `±3σ`, `σ = 0.01` rad: the chain demo's study
//! (`demos/tour/src/chain.rs`), read on its last bar.
//!
//! The arm a rigid motion moves is a distance among the bar's own points
//! (and, folded in, the faces' radii of curvature, `+∞` on a plane), so
//! it is the same number at every joint angle: its true range over the
//! study is one point. The rows read it three ways — at `f64` over a grid
//! of the study, where it is that point to rounding, and over the whole
//! study at `Interval` and at `Sym<Interval>`, where the moved points are
//! enclosed apart and, read operation by operation, their distance is
//! wider than the box moves it.
//!
//! The arm the gate levers at is the faces' reach (`topo::edge_wedge_reach`):
//! from the rim's middle to the farthest vertex of its two faces, along
//! the bar, four times the rim's length. Its enclosure stays well clear
//! of zero, so the gate decides it at both box lanes. The rim's own
//! chord, a lever the gate once read, reaches zero at `Interval`: an arm
//! levered at it straddles its band over a study on which its true value
//! is the bar's height everywhere. That straddle is dependency widening,
//! not a margin that reaches zero, and the row there holds that the
//! reconstruction is that wide, so the gate's decision is read where the
//! chord's would not be. At `Sym<Interval>` the chord's ends are its
//! expression's (ERROR-DESIGN E12) and stay within the chain's
//! second-order terms of the height ([`second_order`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_brep::DihedralClass;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Band, Bounds, Decide, Interval, ParamSymbol, Point3, Real, RigidMotion, Sym, SymBudget, Tol,
    UnitVec3, Vec3,
};
use topo::{AtRestPolicy, Body, EdgeKey};

/// The chain's bar: its length along `x`, half its height across, its
/// thickness along `z` (`demos/tour/src/chain.rs`).
const LENGTH: f64 = 12.0e-3;
const HALF_HEIGHT: f64 = 1.5e-3;
const THICKNESS: f64 = 2.0e-3;

/// The analyzed box of every joint: `±3σ`, `σ = 0.01` rad.
const BOX: f64 = 3.0e-2;

/// The rim's chord: the bar's height.
const CHORD: f64 = 2.0 * HALF_HEIGHT;

/// The rim's reach: from its middle `(LENGTH, 0, 0)` to the farthest
/// vertex of its two faces, `(0, ±HALF_HEIGHT, 0)` on the bottom cap.
fn reach() -> f64 {
    LENGTH.hypot(HALF_HEIGHT)
}

/// A scalar the rows build the bar at and read the enclosure of.
trait Lane: Decide + AtRestPolicy + Bounds {}

impl<T: Decide + AtRestPolicy + Bounds> Lane for T {}

/// The bracket `x` carries.
fn bounds<T: Bounds>(x: T) -> (f64, f64) {
    (x.lo(), x.hi())
}

fn bar<T: Lane>(tol: Tol) -> Body<T> {
    common::brick::<T>(
        (0.0, LENGTH),
        (-HALF_HEIGHT, HALF_HEIGHT),
        (0.0, THICKNESS),
        tol,
    )
}

/// The rim between the bottom cap and the far end face: the edge from
/// `(LENGTH, −HALF_HEIGHT, 0)` to `(LENGTH, HALF_HEIGHT, 0)`, found on
/// the `f64` bar. Every lane's bar is one Euler sequence, so the key is
/// every lane's.
fn rim(tol: Tol) -> EdgeKey {
    let body = bar::<f64>(tol);
    let at: std::collections::HashMap<_, _> = body.vertex_points().collect();
    let is = |p: Point3<f64>, y: f64| (p.x - LENGTH).abs() + (p.y - y).abs() + p.z.abs() < 1.0e-12;
    let mut found = body.edges().filter_map(|(e, _)| {
        let (a, b) = body.edge_vertices(e)?;
        let (pa, pb) = (at[&a], at[&b]);
        let spans = (is(pa, -HALF_HEIGHT) && is(pb, HALF_HEIGHT))
            || (is(pb, -HALF_HEIGHT) && is(pa, HALF_HEIGHT));
        spans.then_some(e)
    });
    let edge = found.next().expect("the bar has the rim");
    assert!(found.next().is_none(), "the bar has one rim there");
    edge
}

/// **What a first-order reading leaves of a chain of `links` joints on
/// the rim's chord.** Joint `k`'s bar turns through at most `k·BOX`, and
/// `1 − cos` and `θ − sin θ` of that turn stand past first order by at
/// most half its square. Each end of the rim carries that on every
/// upstream bar's length, remainders the difference of the two ends does
/// not cancel, and the chord carries it on itself, once in each of its
/// two coordinates.
fn second_order(links: usize) -> f64 {
    let half_square = |k: usize| (k as f64 * BOX).powi(2) / 2.0;
    2.0 * LENGTH * (1..links).map(half_square).sum::<f64>() + 2.0 * CHORD * half_square(links)
}

/// The last bar's placement at `angles`, base joint first: each joint
/// spins what lies downstream of it about `z` and steps one bar's length
/// along its parent, `R(θ₁) ∘ T ∘ R(θ₂) ∘ … ∘ T ∘ R(θₙ)`.
fn placement<T: Real>(angles: &[T]) -> RigidMotion<T> {
    let spin = |a: T| RigidMotion::rotation(UnitVec3::exact_z(), a).expect("a finite angle");
    let step = RigidMotion::translation(Vec3::new(T::from_f64(LENGTH), T::zero(), T::zero()))
        .expect("a finite step");
    let (last, upstream) = angles.split_last().expect("a chain has a joint");
    upstream.iter().rev().fold(spin(*last), |inner, &a| {
        spin(a)
            .compose(step.compose(inner).expect("composes"))
            .expect("composes")
    })
}

/// What the rows read on the moved rim.
struct Read {
    /// The rim's chord, `|end − start|`.
    chord: (f64, f64),
    /// The gate's arm: the faces' reach from below.
    arm: (f64, f64),
    /// The dihedral's class at three interior points of the rim, or the
    /// gate's escalation.
    classes: Vec<Result<DihedralClass, geom_brep::WedgeEscalation>>,
}

fn read<T: Lane>(angles: &[T], edge: EdgeKey, tol: Tol) -> Read {
    let band = Band::linear(tol).expect("the run's band");
    let moved = topo::transform_rigid(&bar::<T>(tol), &placement(angles)).expect("the bar moves");
    let curve = moved
        .stored_curve(edge)
        .expect("the moved rim carries its curve");
    let (carrier, (t0, t1)) = (curve.carrier(), curve.params());
    let [f1, f2] = topo::edge_faces(&moved, edge);
    let surface = |f| moved.face_surface(f).expect("a planar face");
    let reach = topo::edge_wedge_reach(&moved, edge, band).expect("a certified rim");
    let classes = [1.0, 2.0, 3.0]
        .into_iter()
        .map(|k| {
            let t = t0 + (t1 - t0) * T::from_f64(k / 4.0);
            geom_brep::classify_dihedral(
                surface(f1),
                surface(f2),
                carrier.eval(t),
                reach.bounds(),
                band,
            )
            .map(|d| d.class())
        })
        .collect();
    Read {
        chord: bounds((carrier.eval(t1) - carrier.eval(t0)).norm()),
        arm: bounds(
            topo::test_support::reach_below(&moved, edge, band)
                .expect("a certified rim")
                .length(),
        ),
        classes,
    }
}

fn joint<T: Real>(lane: impl Fn(&str) -> T, links: usize) -> Vec<T> {
    (1..=links).map(|k| lane(&format!("joint_{k}"))).collect()
}

/// **At `f64` the arm is one number over the study.** The box's
/// corners and centre, at three and four links: the rim's chord is the
/// bar's height and its reach the bar's diagonal from the rim's middle
/// at every one, to rounding, and every point of the rim reads a corner.
#[test]
fn at_a_point_the_arm_is_the_same_at_every_angle() {
    let tol = Tol::witness();
    let edge = rim(tol);
    let grid = [-BOX, 0.0, BOX];
    for links in [3_u32, 4] {
        let mut read_at = 0;
        for cell in 0..grid.len().pow(links) {
            let angles: Vec<f64> = (0..links)
                .map(|j| grid[cell / grid.len().pow(j) % grid.len()])
                .collect();
            let Read {
                chord,
                arm,
                classes,
            } = read(&angles, edge, tol);
            assert!(
                (chord.0 - CHORD).abs() <= 1.0e-12 * CHORD,
                "{links} links at {angles:?}: the chord {chord:?} is the bar's height"
            );
            assert!(
                (arm.0 - reach()).abs() <= 1.0e-12 * reach(),
                "{links} links at {angles:?}: the arm {arm:?} is the bar's diagonal {}",
                reach()
            );
            assert!(
                classes.iter().all(|c| *c == Ok(DihedralClass::Transverse)),
                "{links} links at {angles:?}: the rim is a corner, read {classes:?}"
            );
            read_at += 1;
        }
        assert_eq!(read_at, grid.len().pow(links), "{links} links");
    }
}

/// The rows over the whole study at one box lane, whose reading of the
/// rim's chord is held by `chord_is`.
fn over_the_study<T: Lane>(
    lane: &str,
    links: usize,
    chord_is: impl Fn((f64, f64)) -> bool,
    angle: impl Fn(&str) -> T,
) {
    let tol = Tol::witness();
    let Read {
        chord,
        arm,
        classes,
    } = read(&joint(angle, links), rim(tol), tol);
    let at = format!("{lane}, {links} links over the whole study");
    // The chord is the bar's height at every point of the study.
    assert!(
        chord.0 <= CHORD && CHORD <= chord.1 && chord_is(chord),
        "{at}: the chord {chord:?} encloses the bar's height, as this lane reads it"
    );
    // The reach encloses its one true value and stays far from zero.
    assert!(
        arm.0 <= reach() && reach() <= arm.1,
        "{at}: the arm {arm:?} encloses its true value {}",
        reach()
    );
    assert!(
        arm.0 >= 0.5 * reach(),
        "{at}: the arm {arm:?} keeps more than half its true value"
    );
    assert!(
        classes.iter().all(|c| *c == Ok(DihedralClass::Transverse)),
        "{at}: the gate decides the arm and the rim is a corner, read {classes:?}"
    );
}

#[test]
fn at_interval_the_gate_decides_the_moved_rims_arm() {
    for links in [3, 4] {
        // The reconstruction is as wide as the chain's: the chord the
        // arm was once levered at reaches zero.
        let wide = |chord: (f64, f64)| chord.0 <= 0.0;
        over_the_study("Interval", links, wide, |_| {
            Interval::from_bounds(-BOX, BOX)
        });
    }
}

#[test]
fn at_sym_interval_the_gate_decides_the_moved_rims_arm() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for links in [3, 4] {
        geom_core::sym::with_session(budget, || {
            // Red where a moving value's ends are its own number's,
            // which reach zero as the interval lane's do.
            let slack = second_order(links);
            let near = |chord: (f64, f64)| CHORD - slack <= chord.0 && chord.1 <= CHORD + slack;
            over_the_study("Sym<Interval>", links, near, |name| {
                Sym::param_over(
                    ParamSymbol::new(test_utils::symbol_id(name)),
                    Interval::from_bounds(-BOX, BOX),
                    -BOX,
                    BOX,
                )
            });
        });
    }
}
