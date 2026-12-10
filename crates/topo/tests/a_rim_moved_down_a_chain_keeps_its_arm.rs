//! **A bar's rim moved down a chain of joints over the whole study
//! keeps its arm** — the dihedral's arm gate (`"dihedral_arm"`,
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
//! enclosed apart and their distance is wider than the box moves it.
//!
//! The arm the gate levers at is the faces' reach (`topo::edge_wedge_reach`):
//! from the rim's middle to the farthest vertex of its two faces, here
//! along the bar, where the chain's enclosures are microns wide. So it
//! is decided at both box lanes. The rim's own chord, across the bar
//! where they are millimetres wide, reaches zero at both: an arm levered
//! at the chord straddles its band over a study on which its true value
//! is the bar's height everywhere. That straddle is dependency widening
//! and not a sign the margin reaches zero; the rows hold that the
//! reconstruction is that wide, so that the gate's decision is read
//! where the chord's would not be.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_brep::DihedralClass;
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
        .proven_edge(edge)
        .certified()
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

/// **At `f64` the arm is one number over the study.** Five angles a
/// joint, the box's ends among them, at three and four links: the rim's
/// chord is the bar's height and its reach the bar's diagonal from the
/// rim's middle at every one, to rounding, and every point of the rim
/// reads a corner.
#[test]
fn at_a_point_the_arm_is_the_same_at_every_angle() {
    let tol = Tol::witness();
    let edge = rim(tol);
    let grid = [-BOX, -BOX / 2.0, 0.0, BOX / 2.0, BOX];
    for links in [3, 4] {
        let mut read_at = 0;
        for cell in 0..grid.len().pow(links as u32) {
            let angles: Vec<f64> = (0..links)
                .map(|j| grid[cell / grid.len().pow(j as u32) % grid.len()])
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
        assert_eq!(read_at, grid.len().pow(links as u32), "{links} links");
    }
}

/// The rows over the whole study at one box lane.
fn over_the_study<T: Lane>(lane: &str, links: usize, angle: impl Fn(&str) -> T) {
    let tol = Tol::witness();
    let Read {
        chord,
        arm,
        classes,
    } = read(&joint(angle, links), rim(tol), tol);
    let at = format!("{lane}, {links} links over the whole study");
    // The reconstruction is as wide as the chain's: the chord the arm
    // was once levered at straddles zero, though it is the bar's height
    // at every point of the study.
    assert!(
        chord.0 <= 0.0 && CHORD <= chord.1,
        "{at}: the chord {chord:?} encloses the bar's height and reaches zero"
    );
    // The reach is read along the bar, where the chain moves a point by
    // microns: it encloses its one true value and stays far from zero.
    assert!(
        arm.0 <= reach() && reach() <= arm.1,
        "{at}: the arm {arm:?} encloses its true value {}",
        reach()
    );
    assert!(
        arm.0 >= 0.9 * reach(),
        "{at}: the arm {arm:?} is wider than the chain moves the bar's points along it"
    );
    assert!(
        classes.iter().all(|c| *c == Ok(DihedralClass::Transverse)),
        "{at}: the gate decides the arm and the rim is a corner, read {classes:?}"
    );
}

#[test]
fn at_interval_the_gate_decides_the_moved_rims_arm() {
    for links in [3, 4] {
        over_the_study("Interval", links, |_| Interval::from_bounds(-BOX, BOX));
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
            over_the_study("Sym<Interval>", links, |name| {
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

// TEMPORARY measurement row: removed before review.
#[test]
fn measure_tmp() {
    let tol = Tol::witness();
    let edge = rim(tol);
    let mut out = String::new();
    for links in [3, 4] {
        let r = read(
            &joint(|_| Interval::from_bounds(-BOX, BOX), links),
            edge,
            tol,
        );
        out += &format!(
            "Interval {links}: chord {:?} arm {:?} classes {:?}\n",
            r.chord, r.arm, r.classes
        );
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (r, _) = geom_core::sym::with_session(budget, || {
            read(
                &joint(
                    |n| {
                        Sym::param_over(
                            ParamSymbol::new(test_utils::symbol_id(n)),
                            Interval::from_bounds(-BOX, BOX),
                            -BOX,
                            BOX,
                        )
                    },
                    links,
                ),
                edge,
                tol,
            )
        });
        out += &format!(
            "Sym<Interval> {links}: chord {:?} arm {:?} classes {:?}\n",
            r.chord, r.arm, r.classes
        );
        let grid: Vec<f64> = (0..=12).map(|i| -BOX + BOX * f64::from(i) / 6.0).collect();
        let (mut clo, mut chi, mut alo, mut ahi) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for cell in 0..grid.len().pow(links as u32) {
            let angles: Vec<f64> = (0..links)
                .map(|j| grid[cell / grid.len().pow(j as u32) % grid.len()])
                .collect();
            let r = read(&angles, edge, tol);
            clo = clo.min(r.chord.0);
            chi = chi.max(r.chord.0);
            alo = alo.min(r.arm.0);
            ahi = ahi.max(r.arm.0);
        }
        out += &format!("f64 13^{links} grid: chord [{clo:e}, {chi:e}] arm [{alo:e}, {ahi:e}]\n");
    }
    panic!("MEASURE\n{out}");
}
