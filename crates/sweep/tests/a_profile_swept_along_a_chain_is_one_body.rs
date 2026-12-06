//! **A profile swept along a planar chain of legs is one body of extrude
//! and revolve walls** (`sweep::path_sweep`): one Euler construction from
//! ring to ring, its plane walls one face across the joints, its other
//! joints rows of both their walls, its volume Pappus's, slab by slab.
//!
//! The section lies in the profile's `xy` plane and the path starts along
//! its `+z`. A turn about the section line `x = c` parallel to `y` by a
//! quarter turn bends the path toward `+x` when `c > 0`, the axis then
//! the right-hand `+y` turned through `+π/2`; a section point at `x`
//! sits `c − x` from the axis.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_brep::{CurveSelector, EdgeDescription, Structural};
use geom_core::{Decide, Interval, Point2, Real, Sym, SymBudget, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::{PathLeg, PathSweepError, PathSwept, RevolveAxis, RevolveError, path_sweep};
use topo::Body;
use topo::readback::{EulerCounts, euler_counts};

fn tol() -> Tol {
    Tol::witness()
}

fn p<T: Real>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

fn validated<T: Decide>(loops: Vec<ProfileLoop<T>>) -> ValidatedProfile<T> {
    Profile::new(SketchPlane::<T>::xy(), loops)
        .validate(tol())
        .unwrap()
}

/// The axis `x = c`, along `+y`.
fn axis_at<T: Real>(c: f64) -> RevolveAxis<T> {
    RevolveAxis {
        origin: p(c, 0.0),
        dir: Vec2::new(T::zero(), T::one()),
    }
}

fn line<T: Real>(length: f64) -> PathLeg<T> {
    PathLeg::Line {
        length: T::from_f64(length),
    }
}

fn turn<T: Real>(c: f64, angle: f64) -> PathLeg<T> {
    PathLeg::Turn {
        axis: axis_at(c),
        angle: T::from_f64(angle),
    }
}

/// The square `[x0, x0 + 1] × [−½, ½]`.
fn square<T: Real>(x0: f64) -> ProfileLoop<T> {
    ProfileLoop::polygon([p(x0, -0.5), p(x0 + 1.0, -0.5), p(x0 + 1.0, 0.5), p(x0, 0.5)])
}

/// The D: the unit square about the origin with a half disc of radius
/// ½ on its `−x` side, its top edge running tangent into the arc.
/// Segments: 0 bottom, 1 right, 2 top (each a line, the bottom and top
/// perpendicular to `y`), 3 the arc.
fn d_section() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-0.5, -0.5), 0.0),
        (Point2::new(0.5, -0.5), 0.0),
        (Point2::new(0.5, 0.5), 0.0),
        (Point2::new(-0.5, 0.5), 1.0),
    ])
}

/// The D's area and first moment `∫x dA`.
fn d_moments() -> (f64, f64) {
    let half_disc = PI / 8.0;
    let centroid = -0.5 - 2.0 / (3.0 * PI);
    (1.0 + half_disc, half_disc * centroid)
}

fn counts(body: &Body<f64>) -> (i64, i64, i64) {
    let EulerCounts { v, e, f, .. } = euler_counts(body);
    (v, e, f)
}

fn description(body: &Body<f64>, edge: topo::EdgeKey) -> EdgeDescription<f64> {
    let curve = body.get_edge(edge).unwrap().curve;
    body.get_curve_geom(curve)
        .unwrap()
        .certified()
        .unwrap()
        .description()
        .clone()
}

/// The body's volume against `expected`, closed form: the measured
/// value within its own quadrature pad and a rounding allowance.
fn assert_volume(label: &str, t: &PathSwept<f64>, expected: f64) {
    let m = topo::mass_properties(&t.body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{label}: the body does not measure: {e:?}"))
        .enclosure;
    let off = (m.volume - expected).abs();
    assert!(
        off <= m.volume_pad + 1e-9 * expected,
        "{label}: volume {} (pad {}) is not Pappus's {expected}: off by {off}",
        m.volume,
        m.volume_pad
    );
}

/// Every joint ring edge between two slabs is the shared row of its two
/// walls, a slab's far rims are its next slab's walls' near edges, and a
/// run whose far rim is absent is one face with the next slab's.
fn assert_joints(label: &str, t: &PathSwept<f64>) {
    for (s, pair) in t.slabs.windows(2).enumerate() {
        let (slab, next) = (&pair[0], &pair[1]);
        for (li, rims) in slab.far_rims.iter().enumerate() {
            for (j, rim) in rims.iter().enumerate() {
                let (here, there) = (&slab.walls[li][j], &next.walls[li][j]);
                match rim {
                    None => assert_eq!(
                        here.face, there.face,
                        "{label}: slab {s} loop {li} run {j} runs on, one face"
                    ),
                    Some(edge) => {
                        assert_ne!(
                            here.face, there.face,
                            "{label}: slab {s} loop {li} run {j} ends at a joint"
                        );
                        assert_eq!(
                            topo::edge_faces(&t.body, *edge)
                                .into_iter()
                                .collect::<std::collections::BTreeSet<_>>(),
                            [here.face, there.face].into_iter().collect(),
                            "{label}: slab {s} loop {li} run {j}'s joint joins its two walls"
                        );
                        assert!(
                            matches!(
                                description(&t.body, *edge),
                                EdgeDescription::Intersection {
                                    selector: CurveSelector::Structural(Structural::SharedRow(_)),
                                    ..
                                }
                            ),
                            "{label}: slab {s} loop {li} run {j}'s joint is a shared row, not {:?}",
                            description(&t.body, *edge)
                        );
                    }
                }
            }
        }
    }
    let last = t.slabs.last().unwrap();
    assert!(
        last.far_rims.iter().flatten().all(Option::is_some),
        "{label}: every wall of the last slab ends at the end cap"
    );
}

/// **An L — line, quarter turn, line — of the D is one body**, Pappus's
/// volume: the top and bottom of the D run in planes parallel to the
/// path's, so each is one face across all three legs; the right side and
/// the arc are a wall per leg, joined by shared rows (plane to cylinder,
/// cylinder to torus along its meridian).
#[test]
fn an_l_of_a_d_is_one_body_of_pappus_volume() {
    let t = path_sweep(
        &validated(vec![d_section()]),
        &[line(2.0), turn(3.0, FRAC_PI_2), line(2.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the L builds: {e}"));
    assert_eq!(t.slabs.len(), 3, "three legs, three slabs");
    let runs = &t.slabs[0].walls[0];
    assert_eq!(runs.len(), 4, "the D has four runs");
    // Runs 0 (bottom) and 2 (top) run on; 1 (right) and 3 (arc) meet at
    // each joint.
    for slab in &t.slabs[..2] {
        let ends: Vec<bool> = slab.far_rims[0].iter().map(Option::is_some).collect();
        assert_eq!(ends, [false, true, false, true], "which runs meet a joint");
    }
    assert_joints("L", &t);
    // V: 4 per station; E: 4 per station ring less the 2·2 plane runs'
    // joints, plus 4 struts a slab; F: two caps, two planes, 2·3 walls.
    assert_eq!(counts(&t.body), (16, 16 - 4 + 12, 10));
    let (area, mx) = d_moments();
    let turned = FRAC_PI_2 * (3.0 * area - mx);
    assert_volume("L", &t, area * 4.0 + turned);
}

/// **An S of two quarter turns, one each way, of the square**: both
/// turns' walls of the top and bottom are plane annuli in one plane, one
/// face across the joint; the sides are cylinders about the two axes,
/// tangent across it. Pappus: `θ·A·(c − x̄) + θ·A·(c + x̄)`.
#[test]
fn an_s_of_two_turns_is_one_body_of_pappus_volume() {
    let t = path_sweep(
        &validated(vec![square(-0.5)]),
        &[turn(3.0, FRAC_PI_2), turn(-3.0, -FRAC_PI_2)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the S builds: {e}"));
    assert_eq!(t.slabs.len(), 2, "two turns about two axes, two slabs");
    assert_joints("S", &t);
    assert_eq!(counts(&t.body), (12, 12 - 2 + 8, 8));
    assert_volume("S", &t, 2.0 * FRAC_PI_2 * 3.0);
}

/// **Consecutive line legs are one slab, and so are consecutive turns
/// about one axis**: no joint between them, each wall one face.
#[test]
fn collinear_legs_and_one_axis_turns_are_one_slab() {
    let t = path_sweep(
        &validated(vec![square(-0.5)]),
        &[line(1.0), line(0.5), turn(3.0, 0.5), turn(3.0, 0.75)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the chain builds: {e}"));
    assert_eq!(t.slabs.len(), 2);
    assert_eq!(t.slabs[0].legs, [0, 1]);
    assert_eq!(t.slabs[1].legs, [2, 3]);
    assert_eq!(
        (t.slab_of(1), t.slab_of(3), t.slab_of(4)),
        (Some(0), Some(1), None)
    );
    assert_joints("collinear", &t);
    assert_volume("collinear", &t, 1.5 + 1.25 * 3.0);
}

/// **A corner pivots the section about the axis through the path**: with
/// the section wholly outside the bend it builds, the corner's walls
/// joining both lines' tangentially.
#[test]
fn a_corner_with_the_section_outside_the_bend_builds() {
    let t = path_sweep(
        &validated(vec![square(-1.25)]),
        &[line(1.0), turn(0.0, FRAC_PI_2), line(1.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("the corner builds: {e}"));
    assert_eq!(t.slabs.len(), 3);
    assert_joints("corner", &t);
    assert_volume("corner", &t, 2.0 + FRAC_PI_2 * 0.75);
}

/// **A corner refuses a section that reaches across its axis**, with the
/// revolve's own refusal labelled with the leg, and one wholly inside the
/// bend, which it would turn back over the path.
#[test]
fn a_corner_refuses_a_section_across_or_inside_its_axis() {
    let legs: [PathLeg<f64>; 3] = [line(1.0), turn(0.0, FRAC_PI_2), line(1.0)];
    match path_sweep(&validated(vec![square(-0.5)]), &legs, tol()) {
        Err(PathSweepError::Turn {
            leg: 1,
            source: RevolveError::VertexCrossesAxis { .. },
        }) => {}
        other => panic!("a centred section crosses the corner's axis: {other:?}"),
    }
    match path_sweep(&validated(vec![square(0.25)]), &legs, tol()) {
        Err(PathSweepError::TurnsBack { leg: 1 }) => {}
        other => panic!("a section inside the bend turns back: {other:?}"),
    }
}

/// **A body whose distant legs meet is refused at its finish**: three
/// quarters of a turn of radius 1 bring the path back across its own
/// first leg, and the last leg runs through it.
///
/// Pinned red at what main produces, a body that finishes: no tier reads
/// a solid crossing itself yet,
/// work/lathe/self-overlapping-spines-build-and-validate.md. The pin goes
/// red the day the finish refuses.
#[test]
fn a_chain_whose_legs_meet_refuses_at_its_finish() {
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::EVERY_ROW,
        "a chain whose legs meet",
        &["legs that meet do not finish: Ok(PathSwept"],
        || match path_sweep::<f64>(
            &validated(vec![square(-0.5)]),
            &[line(4.0), turn(1.0, 1.5 * PI), line(2.0)],
            tol(),
        ) {
            Err(PathSweepError::NotFinished { .. }) => {}
            other => panic!("legs that meet do not finish: {other:?}"),
        },
    );
}

const BUDGET: SymBudget = SymBudget {
    max_terms: 64,
    max_degree: 8,
};

/// The L of a square at a box scalar: it builds, tier 2 its leaf, the
/// same slabs and faces as at `f64`.
fn an_l_at<T: Decide + topo::AtRestPolicy>(label: &str)
where
    T::Leaf: core::ops::Deref<Target = Body<T>>,
{
    let t = path_sweep(
        &validated::<T>(vec![square(-0.5)]),
        &[line(2.0), turn(3.0, FRAC_PI_2), line(2.0)],
        tol(),
    )
    .unwrap_or_else(|e| panic!("{label}: the L builds: {e}"));
    assert_eq!(t.slabs.len(), 3, "{label}");
    let EulerCounts { v, e, f, .. } = euler_counts(&t.body);
    // The two walls of the square along y are plane on every leg (a line
    // leg, and an annulus ⊥ the turn's axis), each one face along the
    // whole path; the two along x are three faces each.
    assert_eq!((v, e, f), (16, 24, 2 + 2 + 2 * 3), "{label}");
}

#[test]
fn an_l_builds_at_interval() {
    an_l_at::<Interval>("Interval");
}

#[test]
fn an_l_builds_at_sym_interval() {
    geom_core::sym::with_session(BUDGET, || an_l_at::<Sym<Interval>>("Sym<Interval>"));
}
