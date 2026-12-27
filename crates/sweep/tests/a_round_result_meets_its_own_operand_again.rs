//! **The result of a plate and a round body, met with either of them again,
//! answers what the sets say**, where no vertex, edge midpoint or flat face's
//! point of the operand lies off the result's boundary
//! (`topo`'s `a_result_meets_its_own_operand_again` has the straight ones).
//!
//! - **A hole drilled through the plate**: only the rim of the hole, an arc in
//!   the plate's top, says that the plate's top leaves the drilled one's.
//! - **A disc across the plate's side**: the part of it in the plate has a
//!   round wall that rests on nothing of the plate, and its own edges say that
//!   it runs into the plate.
//! - **A disc about a point of the side**: the half of its wall in the plate
//!   and the result's wall outside it are on one cylinder, and share no area.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Point2, Sign, Sym, Tol};
use sweep::Revolution;
use sweep::test_support::{brick, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult};

// Gated to what reads the side, and to what the reduction hands it.
test_utils::gated_to![
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/boolean/join.rs",
    "crates/topo/src/boolean/mod.rs",
    "crates/topo/src/stands.rs",
];

const OPS: [BooleanOp; 3] = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract];

fn tol() -> Tol {
    Tol::witness()
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties_structural(body, tol())
        .unwrap()
        .volume
}

/// `op` of `a` and `b`, `None` where nothing is left.
fn built(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => Some(out.body),
        Ok(BooleanResult::Empty) => None,
        Err(e) => panic!("{op:?}: {e:?}"),
    }
}

/// The disc of radius `r` about `(x, y)`, its two arcs meeting level with the
/// centre, over the plate's height.
fn disc((x, y): (f64, f64), r: f64) -> AtRestBody<f64> {
    let ends = vec![(Point2::new(x - r, y), 1.0), (Point2::new(x + r, y), 1.0)];
    finished("the disc", prism_at(ends, 0.0, 1.0, tol()), tol())
}

/// Every result of the unit plate and `round`, met with each of the two again
/// in every operation, both ways round.
fn again(name: &str, round: &AtRestBody<f64>) {
    let unit = (0.0, 1.0);
    let plate = finished("the plate", brick::<f64>(unit, unit, unit, tol()), tol());
    let both = volume(&built(BooleanOp::Intersect, &plate, round).unwrap());
    let (va, vb) = (volume(&plate), volume(round));
    let shared = [[va, vb], [both, both], [va - both, 0.0]];
    for (first, shared) in OPS.into_iter().zip(shared) {
        let x = built(first, &plate, round).unwrap();
        let vx = volume(&x);
        for (y, both) in [&plate, round].into_iter().zip(shared) {
            for (a, b, va, vb) in [(&x, y, vx, volume(y)), (y, &x, volume(y), vx)] {
                for (op, want) in OPS.into_iter().zip([va + vb - both, both, va - both]) {
                    let got = built(op, a, b).map_or(0.0, |out| volume(&out));
                    let what = format!("{name}, {first:?} then {op:?}");
                    assert!((got - want).abs() < 1e-9, "{what}: {got} for {want}");
                }
            }
        }
    }
}

/// Red where the arcs of the result's faces are not asked.
#[test]
fn a_drilled_plate_meets_its_plate_and_its_drill_again() {
    again("a hole", &disc((0.75, 0.75), 0.125));
}

/// Red where the operand's own edges are not asked.
#[test]
fn a_plate_and_a_disc_across_its_side_meet_again() {
    again("across the side", &disc((0.0, 0.5), 0.25));
}

/// Red where a face settled on another's cylinder is taken to rest on it.
#[test]
fn a_plate_and_a_disc_about_a_point_of_its_side_meet_again() {
    again("about the side", &disc((0.25, 0.0), 0.125));
}

/// **A block and the cylinder inscribed in it**, which touches each side along
/// a line. No earlier result is needed: the cylinder's caps rest on the
/// block's, and its wall holds no point that is asked and is off the block's
/// boundary. The block less the cylinder is not here: it is four corners that
/// touch along those lines, and refuses that the wall is tangent to a side.
#[test]
fn a_block_and_its_inscribed_cylinder_build() {
    let unit = (0.0, 1.0);
    let block = finished("the block", brick::<f64>(unit, unit, unit, tol()), tol());
    let round = disc((0.5, 0.5), 0.5);
    let v = volume(&round);
    for (op, a, b, want) in [
        (BooleanOp::Union, &block, &round, 1.0),
        (BooleanOp::Union, &round, &block, 1.0),
        (BooleanOp::Intersect, &block, &round, v),
        (BooleanOp::Intersect, &round, &block, v),
        (BooleanOp::Subtract, &round, &block, 0.0),
    ] {
        let got = built(op, a, b).map_or(0.0, |out| volume(&out));
        assert!((got - want).abs() < 1e-9, "{op:?}: {got} for {want}");
    }
}

type Record = Vec<(geom_core::decision::Predicate, Sign, Role)>;

/// The plate and a drill through it, `t` along: each operation of their union
/// and of the drilled plate with either of the two, its record, and how many
/// readings it left open.
fn records<T>(t: T) -> Vec<(String, Record, usize)>
where
    T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let k = T::from_f64;
    let prism = |name, at: Vec<(Point2<T>, T)>| {
        let body = prism_at(at, T::zero(), T::one(), tol());
        topo::test_support::finished(name, body, tol())
    };
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let square = square.map(|(x, y)| (Point2::new(k(x), k(y)), T::zero()));
    let plate = prism("the plate", square.to_vec());
    let end = |x| (Point2::new(k(x) + t, k(0.75)), T::one());
    let drill = prism("the drill", vec![end(0.625), end(0.875)]);
    let mut out = Vec::new();
    for (name, x) in [
        ("union", topo::union(&plate, &drill, tol())),
        ("drilled", topo::subtract(&plate, &drill, tol())),
    ] {
        let x = x.unwrap();
        let x = &x.body().unwrap().body;
        for (other, y) in [("plate", &plate), ("drill", &drill)] {
            for op in OPS {
                let (built, run) = geom_core::k_stats::detached(|| {
                    topo::boolean_op_with(op, y, x, topo::SweepStrategy::Realized, tol())
                        .map(|_| ())
                });
                let what = format!("{op:?} of the {other} and the {name}");
                built.unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let recorded = run.recorded();
                let verdicts = recorded.verdicts.iter();
                let record = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
                out.push((what, record, recorded.escalations.len()));
            }
        }
    }
    out
}

/// **Over a box that moves the drill, each operation takes the record of its
/// members whole and leaves nothing open**, where an arc says the side.
#[test]
fn a_moving_drill_is_read_over_a_box_as_at_its_members() {
    let half = 1e-4;
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let rules = geom_core::SymRules::shipped();
    let (over, _) = geom_core::sym::with_session_rules(budget, rules, || {
        records(Sym::<Interval>::param_over(
            geom_core::ParamSymbol::new(1),
            Interval::from_bounds(-half, half),
            -half,
            half,
        ))
    });
    for t in [-half, -0.3 * half, 0.0, half] {
        for ((op, member, left), (_, over, open)) in records::<f64>(t).iter().zip(&over) {
            let part = member.iter().zip(over).position(|(a, b)| a != b);
            assert!(
                *open == 0 && *left == 0 && member == over,
                "{op} at {t:e}: {open} open over the box, {left} at the member; {} and {}, \
                 parting at {part:?}: {:?} against {:?}",
                member.len(),
                over.len(),
                part.map(|i| member[i]),
                part.map(|i| over[i])
            );
        }
    }
}

/// *Not yet*: **a turned plate and the plate with a groove whose rims are
/// rounded over.** The plate's top leaves the grooved one's at each rim along
/// the rounding's own tangent, so to first order it runs along the boundary,
/// and the union refuses typed
/// (`work/boxfinish/a-shell-that-leaves-the-other-boundary-tangent-to-it-refuses-coincident-shell.md`).
#[test]
fn a_plate_that_leaves_a_groove_by_a_rounded_rim_refuses_typed() {
    // A quarter turn's bulge.
    let quarter = core::f64::consts::FRAC_PI_8.tan();
    let turned = |name, profile: &[(f64, f64, f64)]| {
        let at = |&(x, y, bulge)| (Point2::new(x, y), bulge);
        let profile = profile.iter().map(at).collect();
        finished(
            name,
            revolved_about_y(profile, Revolution::Full, tol()),
            tol(),
        )
    };
    let plate = turned(
        "the plate",
        &[(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)],
    );
    let grooved = turned(
        "the grooved plate",
        &[
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (1.0, 1.0, 0.0),
            (0.7, 1.0, quarter),
            (0.6, 0.9, 0.0),
            (0.6, 0.8, 0.0),
            (0.4, 0.8, 0.0),
            (0.4, 0.9, quarter),
            (0.3, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
    );
    let out = topo::union(&plate, &grooved, tol());
    assert!(
        matches!(out, Err(BooleanError::CoincidentShell { .. })),
        "{out:?}"
    );
}
