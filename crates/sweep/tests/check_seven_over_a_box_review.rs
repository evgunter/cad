//! **Check 7 over a box holds every member's true volume, and certifies
//! no box with a member of zero volume**: review rows for check 7's read
//! of an enclosing scalar's own sum (`topo::props`' `Round::certify`,
//! `volume_sign`).
//!
//! `volume_premises_over_a_box.rs` holds the box's bracket against the
//! closed-form volumes of three members, each over a box the closed form
//! run again refuses. These rows hold it against 33 members' closed
//! forms, enclosed in interval arithmetic: a drum, a torus and a half
//! ball, each at the interval scalar and at the symbolic box scalar. And
//! they ask that a box one of whose members has no volume certifies no
//! role.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cell::Cell;

use geom_core::test_support::RawEnds as _;
use geom_core::{CertifiedBounds, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use sweep::Revolution;
use sweep::test_support::revolved_about_y_at;
use topo::test_support::{restate_geometry, seamless_drum, volume_role_reading};
use topo::{Body, CertifiedPolicy, ShellRole};

type Boxed = Sym<Interval>;

/// A drum's nominal radius and height, and a torus's and a half ball's
/// radius: dyadic, and equal to no other stored number of a fixture.
const R: f64 = 0.8125;
const H: f64 = 1.0625;
/// The half ball's centre along its axis.
const A: f64 = 3.0;

fn near<T: CertifiedBounds>(x: T, key: f64) -> bool {
    (x.lo() - key).abs() <= 1e-12 && (x.hi() - key).abs() <= 1e-12
}

/// `body` with each stored scalar reading a key restated, and how many.
fn restated<T: Real + CertifiedBounds>(mut body: Body<T>, table: &[(f64, T)]) -> (Body<T>, usize) {
    let hits = Cell::new(0usize);
    restate_geometry(&mut body, |_, x| {
        for &(key, to) in table {
            if near(x, key) {
                hits.set(hits.get() + 1);
                return to;
            }
        }
        x
    });
    (body, hits.get())
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// A drum of boxed radius.
    DrumRadius,
    /// A drum of boxed height.
    DrumHeight,
    /// A torus of boxed tube radius about a major radius of 2.
    Torus,
    /// A half ball of boxed radius.
    HalfBall,
    /// A half ball of boxed position along its axis, whose volume is one
    /// number over the box (`volume_premises_over_a_box`'s sphere).
    HalfBallAt,
}

/// The shape's body with its parameter at `p`.
fn body<T: CertifiedPolicy + CertifiedBounds>(shape: Shape, p: T, tol: Tol) -> Body<T> {
    let c = T::from_f64;
    let (body, hits) = match shape {
        Shape::DrumRadius => restated(seamless_drum::<T>(R, H, tol), &[(R, p), (-R, -p)]),
        Shape::DrumHeight => restated(seamless_drum::<T>(R, H, tol), &[(H, p)]),
        Shape::Torus => restated(
            revolved_about_y_at::<T>(
                vec![
                    (Point2::new(c(2.0 - R), c(0.0)), c(1.0)),
                    (Point2::new(c(2.0 + R), c(0.0)), c(1.0)),
                ],
                Revolution::Full,
                tol,
            ),
            &[
                (R, p),
                (-R, -p),
                (2.0 + R, c(2.0) + p),
                (2.0 - R, c(2.0) - p),
                (-2.0 - R, c(-2.0) - p),
                (-2.0 + R, c(-2.0) + p),
            ],
        ),
        Shape::HalfBall => restated(
            revolved_about_y_at::<T>(
                vec![
                    (Point2::new(c(0.0), c(A - R)), c(1.0)),
                    (Point2::new(c(0.0), c(A + R)), c(0.0)),
                ],
                Revolution::Partial(c(core::f64::consts::PI)),
                tol,
            ),
            &[(R, p), (A + R, c(A) + p), (A - R, c(A) - p)],
        ),
        Shape::HalfBallAt => restated(
            revolved_about_y_at::<T>(
                vec![
                    (Point2::new(c(0.0), c(A - R)), c(1.0)),
                    (Point2::new(c(0.0), c(A + R)), c(0.0)),
                ],
                Revolution::Partial(c(core::f64::consts::PI)),
                tol,
            ),
            &[(A, p), (A + R, p + c(R)), (A - R, p - c(R))],
        ),
    };
    assert!(hits > 0, "{shape:?}: the table restated nothing");
    body
}

/// The shape's nominal parameter.
fn nominal(shape: Shape) -> f64 {
    match shape {
        Shape::DrumHeight => H,
        Shape::HalfBallAt => A,
        _ => R,
    }
}

/// The volume of the member at `p`, in closed form, enclosed.
fn truth(shape: Shape, p: f64) -> Interval {
    let pi = Interval::pi();
    let p = Interval::from_f64(p);
    let r = Interval::from_f64(R);
    match shape {
        Shape::DrumRadius => pi * p * p * Interval::from_f64(H),
        Shape::DrumHeight => pi * r * r * p,
        Shape::Torus => Interval::from_f64(4.0) * pi * pi * p * p,
        Shape::HalfBall => Interval::from_f64(2.0) / Interval::from_f64(3.0) * pi * p * p * p,
        Shape::HalfBallAt => Interval::from_f64(2.0) / Interval::from_f64(3.0) * pi * r * r * r,
    }
}

fn boxed<Out>(read: impl FnOnce(&dyn Fn(f64, f64) -> Boxed) -> Out) -> Out {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        read(&|lo, hi| {
            Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("boxed")),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        })
    })
    .0
}

/// A volume role reading: the role and the volume's `(lo, hi)`, or the
/// walk's refusal as text.
type Reading = Result<(Option<ShellRole>, (f64, f64)), String>;

/// What the box reads at both enclosing scalars: `(scalar, reading)`.
fn readings(shape: Shape, lo: f64, hi: f64) -> Vec<(&'static str, Reading)> {
    let tol = Tol::witness();
    let at_interval = volume_role_reading(
        &body::<Interval>(shape, Interval::from_bounds(lo, hi), tol),
        tol,
    )
    .map_err(|e| format!("{e:?}"));
    let at_sym = boxed(|param| {
        volume_role_reading(&body::<Boxed>(shape, param(lo, hi), tol), tol)
            .map_err(|e| format!("{e:?}"))
    });
    vec![("Interval", at_interval), ("Sym<Interval>", at_sym)]
}

const SHAPES: [Shape; 5] = [
    Shape::DrumRadius,
    Shape::DrumHeight,
    Shape::Torus,
    Shape::HalfBall,
    Shape::HalfBallAt,
];

/// **The box's bracket holds every member's volume in closed form**: 33
/// members across each box, at three widths, at both enclosing scalars.
/// A bracket that misses one is a certificate of a body no member is.
/// Where both scalars refuse a box (most `Interval` rows refuse a
/// premise such as `geom_brep::RimRead::Fit` first) it is printed and passed;
/// the row asserts that at least eight boxes read a volume.
///
/// Red where check 7's own sum at an enclosing scalar stops enclosing
/// its members (a branch or a point read where a member differs).
#[test]
fn the_boxs_volume_holds_each_members_volume_in_closed_form() {
    let mut read_boxes = 0usize;
    for shape in SHAPES {
        let n = nominal(shape);
        for half in [1e-9, 1e-3, 0.05] {
            let (lo, hi) = (n - half, n + half);
            for (scalar, read) in readings(shape, lo, hi) {
                let Ok((role, (v_lo, v_hi))) = read else {
                    println!("{shape:?} ±{half} at {scalar}: refused {read:?}");
                    continue;
                };
                read_boxes += 1;
                println!("{shape:?} ±{half} at {scalar}: {role:?} [{v_lo}, {v_hi}]");
                for k in 0..=32 {
                    let p = lo + (hi - lo) * f64::from(k) / 32.0;
                    let t = truth(shape, p);
                    assert!(
                        v_lo <= t.hi() && t.lo() <= v_hi,
                        "{shape:?} ±{half} at {scalar}: the box reads [{v_lo}, {v_hi}], \
                         member {p} is [{}, {}]",
                        t.lo(),
                        t.hi()
                    );
                }
            }
        }
    }
    assert!(read_boxes >= 8, "only {read_boxes} boxes read a volume");
}

/// **A box one of whose members has no volume certifies no role**: a
/// drum whose height or radius box reaches zero, and a torus and a half
/// ball whose radius box does, at an end and across it.
///
/// Today every such box is refused by a premise before check 7 reads a
/// sign (`geom_brep::FaceRead::CircleAxisClass`, `geom_brep::FaceRead::Extent`,
/// `geom_brep::ChartLoopRead::AxisInside`, `geom_brep::SphereFaceRead::CircleFit`), so this row
/// holds the at-rest walk as a whole, not check 7 alone. Red where the
/// walk certifies a role over a box that holds a member of zero volume.
#[test]
fn a_box_holding_a_member_of_no_volume_certifies_no_role() {
    for shape in SHAPES.into_iter().filter(|s| *s != Shape::HalfBallAt) {
        for (lo, hi) in [(0.0, 0.1), (-0.05, 0.05)] {
            for (scalar, read) in readings(shape, lo, hi) {
                println!("{shape:?} [{lo}, {hi}] at {scalar}: {read:?}");
                if let Ok((role, (v_lo, v_hi))) = read {
                    assert!(
                        role.is_none(),
                        "{shape:?} [{lo}, {hi}] at {scalar}: certifies {role:?} reading \
                         [{v_lo}, {v_hi}]"
                    );
                }
            }
        }
    }
}

/// Check 7's reads of `body` under its certified name: a round that
/// leaves the sign open records an escalation, the round that decides
/// it a verdict.
fn certified_reads<T: CertifiedPolicy + CertifiedBounds>(body: &Body<T>) -> (usize, bool) {
    let bracket = geom_core::k_stats::Bracket::open();
    let gated = topo::validate_geometric_certificate(body, Tol::witness());
    let recorded = bracket.finish();
    let name = topo::AtRestRead::VolumeExact.erased();
    (
        recorded
            .verdicts
            .iter()
            .filter(|v| v.predicate == name)
            .count()
            + recorded
                .escalations
                .iter()
                .filter(|e| e.predicate() == name)
                .count(),
        gated.is_ok(),
    )
}

/// **A body at `f64` and its lift to `Interval` record check 7 alike**:
/// the same check, under the same name, the same number of times, on
/// the loft prism (`sweep::test_support::loft_prism_sections`), whose
/// rational walls are quadrature faces, so its sum at the interval
/// scalar carries a quadrature bracket (read as its hull, one value).
/// The witness/replay parity of the corpus rows (`editor-core`'s
/// `the_lanes_record_alike_at_the_nominal_interval`,
/// `witness_premises_rows`) is a slow set's; this is the kernel's half.
///
/// Red where an enclosing scalar records check 7 under the walk's names,
/// or reads a quadrature bracket end by end.
#[test]
fn a_body_and_its_interval_lift_record_check_seven_alike() {
    use sweep::test_support::{PRISM_Z, loft_prism_sections, stacked_at};
    let (sections, places) = (loft_prism_sections(), stacked_at(&PRISM_Z));
    let at_f64 = sweep::loft_body::<f64>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the prism lofts at f64")
    .body
    .into_body();
    let at_interval = sweep::loft_body::<Interval>(
        &sweep::test_support::lift_sections::<Interval>(&sections),
        &sweep::test_support::lift_places::<Interval>(&places, Tol::witness()),
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the prism lofts at Interval")
    .body
    .into_body();
    let (f, f_ok) = certified_reads(&at_f64);
    let (i, i_ok) = certified_reads(&at_interval);
    println!("prism: f64 {f} reads (admitted {f_ok}), Interval {i} (admitted {i_ok})");
    assert!(f_ok && i_ok, "the prism is admitted at both scalars");
    assert!(f > 0, "the f64 prism reads check 7");
    assert_eq!(f, i, "the two scalars record check 7 alike");
}
