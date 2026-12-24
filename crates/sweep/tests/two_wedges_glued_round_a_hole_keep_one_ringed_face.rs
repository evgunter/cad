//! **Two sphere wedges glued round a hole over their shared meridian
//! merge to one face with a ring, at every scalar** (`topo`'s output
//! merge, `curved_outline_ring`, through the ring door).
//!
//! The unit ball's wedges `u ∈ [0, 1]` and `u ∈ [−1, 0]`, each less one
//! brick over the meridian between them, are united in both orders. The
//! meridian is left in two pieces, so the glued face closes on a ring, and
//! the merge asks the ring door which of its two loops is the outline.
//! Every latitude and pole of the face is a rounded enclosure at a box
//! scalar.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::with_session;
use geom_core::{Interval, ParamSymbol, Point2, Point3, Real, RigidMotion, Sym, SymBudget, Tol};
use profile::SketchPlane;
use sweep::Revolution;
use sweep::test_support::{finished, prism_on, revolved_about_y_at};

/// The row at the scalar `$t`, the brick's height handed in.
macro_rules! row {
    ($name:ident, $t:ty) => {
        fn $name(what: &str, height: $t) {
            type T = $t;
            let tol = Tol::witness();
            let x = <T as Real>::from_f64;
            let corner = |a: T, b: T| (Point2::new(a, b), T::zero());
            let wedge = |turn: f64| -> topo::Body<T> {
                revolved_about_y_at(
                    vec![
                        (Point2::new(T::zero(), x(-1.0)), T::one()),
                        corner(T::zero(), x(1.0)),
                    ],
                    Revolution::Partial(x(turn)),
                    tol,
                )
            };
            let floor = Point3::new(x(0.0), x(0.0), x(-0.25));
            let brick: topo::Body<T> = prism_on(
                SketchPlane::from_frame(RigidMotion::axes_xy(floor)),
                vec![
                    corner(x(0.5), x(0.0)),
                    corner(x(2.0), x(0.0)),
                    corner(x(2.0), height),
                    corner(x(0.5), height),
                ],
                x(0.5),
                tol,
            );
            let brick = finished("the brick", brick, tol);
            let [a, b] = [1.0, -1.0].map(|turn| {
                let wedge = finished("the wedge", wedge(turn), tol);
                let cut = topo::subtract(&wedge, &brick, tol)
                    .unwrap_or_else(|e| panic!("{what}: the wedge {turn} is cut: {e:?}"));
                cut.body().expect("a body").body.clone()
            });
            for (order, p, q) in [("a ∪ b", &a, &b), ("b ∪ a", &b, &a)] {
                let bracket = geom_core::k_stats::Bracket::open();
                let out = topo::union(p, q, tol)
                    .unwrap_or_else(|e| panic!("{what}, {order}: builds: {e:?}"));
                let log = bracket.finish();
                let made = out.body().expect("a body");
                let rings: usize = made.body.faces().map(|(_, f)| f.rings.len()).sum();
                assert_eq!(
                    (
                        made.body.faces().count(),
                        rings,
                        made.naming.merge_skipped.len()
                    ),
                    (8, 1, 0),
                    "{what}, {order}: faces, rings, skipped merges ({:?})",
                    made.naming.merge_skipped
                );
                let asked = |name: Option<geom_core::Predicate>| {
                    name.and_then(<topo::RingPlaceRead as geom_core::decision::Decision>::of)
                        .is_some()
                };
                let mut held: Vec<_> = log
                    .verdicts
                    .iter()
                    .filter(|v| asked(Some(v.predicate)))
                    .map(|v| (v.predicate, v.sign == geom_core::Sign::Positive))
                    .collect();
                held.sort_unstable();
                assert_eq!(
                    held,
                    [
                        (topo::RingPlaceRead::Outline.erased(), false),
                        (topo::RingPlaceRead::Outline.erased(), true)
                    ],
                    "{what}, {order}: one answer per slot on the record, at every scalar"
                );
                assert_eq!(
                    log.escalations
                        .iter()
                        .filter(|e| asked(e.source.predicate))
                        .count(),
                    0,
                    "{what}, {order}: the ring door settled"
                );
            }
        }
    };
}
row!(at_f64, f64);
row!(at_interval, Interval);
row!(at_sym, Sym<Interval>);

#[test]
fn two_wedges_round_a_hole_merge_to_one_ringed_face_at_f64() {
    at_f64("f64", 0.25);
}

#[test]
fn two_wedges_round_a_hole_merge_to_one_ringed_face_at_interval() {
    at_interval("Interval, a point", Interval::from_bounds(0.25, 0.25));
}

/// The brick's height over a box: `10⁻¹²` wide, since past `10⁻¹⁰` the
/// cut of the wedge refuses its section at a box scalar, or a thousandth
/// of ε where that is less, since the wedges' cuts and unions enclose their
/// edges' residuals many widths across.
#[test]
fn two_wedges_round_a_boxed_hole_merge_to_one_ringed_face_at_interval() {
    let wide = (geom_core::Tol::witness().eps() / 1000.0).min(1e-12);
    at_interval("Interval, a box", Interval::from_bounds(0.25, 0.25 + wide));
}

/// Its time is the four booleans' (two cuts, two unions) in this
/// binary's opt-0 build: about 36 s of kernel at opt 1, the ring door a
/// sliver of it. A hole with three sides costs the same.
#[test]
fn two_wedges_round_a_hole_merge_to_one_ringed_face_at_sym() {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let ((), _) = with_session(budget, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("hole_height"));
        let height = Interval::from_bounds(0.25, 0.25);
        at_sym("Sym<Interval>", Sym::param_over(symbol, height, 0.25, 0.25));
    });
}
