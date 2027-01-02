//! **A cap that moves with a box is signed off the curved wall it closes**,
//! whichever kind of wall: a sphere's, a cone's or a torus's beside a plane, as
//! a pin's in `a_boxed_pins_caps_are_signed`. And a round body shells over a
//! box, as the shell's gate asks the same of its cavity.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use geom_core::sym::{ParamSymbol, SymBudget, SymRules, with_session_rules};
use geom_core::{Band, Decide, Interval, Point2, Real, Sym, Tol, WorkAllowance};
use sweep::Revolution;
use sweep::test_support::{finished, prism, revolved_about_y_at};
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EmbeddingReport, embedded};

type Boxed = Sym<Interval>;

/// What stands on a disc of radius `4/64` whose height is a box, each closed
/// by a curved wall, about `y`.
#[derive(Clone, Copy, Debug)]
enum Round {
    /// A cylinder, and a sphere's zone cut off by a disc.
    Pot,
    /// A cylinder and a sphere's cap.
    Dome,
    /// A cone cut off by a disc.
    Frustum,
    /// A cylinder, and a torus's outside cut off by a disc.
    Barrel,
}

fn round<T: Decide + topo::AtRestPolicy>(kind: Round, move_by: T) -> Body<T> {
    let zero = T::zero();
    let p = |x: f64, y: f64| Point2::new(x / 64.0, y / 64.0).map(T::from_f64);
    let base = |x: f64| Point2::new(T::from_f64(x / 64.0), move_by);
    let arc = |a, b, centre| profile::bulge_from_center(a, b, centre, profile::ArcSweep::Ccw);
    let (shoulder, rim) = (p(4.0, 1.0), p(3.0, 8.0));
    let mut meridian = vec![(base(0.0), zero), (base(4.0), zero)];
    match kind {
        Round::Pot | Round::Barrel => {
            let centre = match kind {
                Round::Pot => p(0.0, 4.0),
                _ => p(1.0, 4.0),
            };
            meridian.extend([
                (shoulder, arc(shoulder, rim, centre)),
                (rim, zero),
                (p(0.0, 8.0), zero),
            ]);
        }
        Round::Dome => {
            let pole = p(0.0, 3.0);
            meridian.extend([
                (shoulder, arc(shoulder, pole, p(0.0, -2.0))),
                (pole, zero),
            ]);
        }
        Round::Frustum => meridian.extend([(p(2.0, 8.0), zero), (p(0.0, 8.0), zero)]),
    }
    revolved_about_y_at(meridian, Revolution::Full, Tol::witness())
}

/// `ask` at the symbolic scalar, handed a number uniform over ±`half`.
fn over<R>(half: f64, ask: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let session = || {
        let name = ParamSymbol::new(test_utils::symbol_id("s"));
        let s = Interval::from_bounds(-half, half);
        ask(Sym::param_over(name, s, -half, half))
    };
    with_session_rules(budget, SymRules::shipped(), session).0
}

/// The embedding question of the whole of `body`, in at most 200 pairs.
fn asked<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(
    body: &Body<T>,
) -> EmbeddingReport {
    let tol = Tol::witness();
    let geometric = topo::geometric(body, tol).expect("tier 3's local battery passes");
    let faces = body.faces().map(|(face, _)| face).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 200,
    };
    embedded(&geometric, faces, Band::linear(tol).unwrap(), budgets)
}

/// **Over a box each costs what its member costs**: embedded, in as many
/// splits. Red where the rim is read by the wall's own value over the cap,
/// which is as wide as the box at every size of cell: the pairs run out.
#[test]
fn a_curved_wall_and_its_moving_cap_cost_what_a_members_do() {
    for kind in [Round::Pot, Round::Dome, Round::Frustum, Round::Barrel] {
        let member = asked(&round::<f64>(kind, 0.0));
        let boxed = over(30.0 * Tol::witness().eps(), |s| asked(&round(kind, s)));
        for told in [&member, &boxed] {
            assert!(
                matches!(told.verdict, Embedding::Embedded),
                "{kind:?}: {told:?}"
            );
        }
        assert_eq!(boxed.receipt.splits, member.receipt.splits, "{kind:?}");
    }
}

/// **A rod shells over a box on its wall's thickness, and its record is its
/// members'**: nothing is left open. The rod is asked first and its wall is
/// given in few pairs, since a red gate would spend 65,536 and gigabytes.
#[test]
fn a_rod_shells_over_a_box_on_its_wall_as_at_each_member() {
    fn rod<T: Decide + topo::AtRestPolicy>(height: T, radius: T) -> Body<T> {
        let (zero, one) = (T::zero(), T::one());
        let ends = [T::zero() - radius, radius].map(|x| (Point2::new(x, zero), one));
        prism(ends.to_vec(), height, Tol::witness())
    }
    fn shelled<T: Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy>(move_by: T) {
        let k = T::from_f64;
        let wall = k(0.05) + move_by;
        // The size of the cavity that the shell makes.
        let cavity = asked(&rod(k(0.9) - wall - wall, k(0.5) - wall));
        assert!(matches!(cavity.verdict, Embedding::Embedded), "{cavity:?}");
        let rod = finished("the rod", rod(k(0.9), k(0.5)), Tol::witness());
        topo::shell(&rod, wall, Tol::witness(), WorkAllowance::ONE).expect("the rod shells");
    }
    let record = |ask: &dyn Fn()| {
        let bracket = geom_core::k_stats::Bracket::open();
        ask();
        bracket.finish()
    };
    let half = 30.0 * Tol::witness().eps();
    let boxed = record(&|| over(half, shelled));
    assert!(boxed.escalations.is_empty(), "{:?}", boxed.escalations);
    for member in [-half, 0.0, half] {
        let at = record(&|| shelled::<f64>(member));
        assert_eq!(boxed.verdicts, at.verdicts, "at {member:e}");
    }
}
