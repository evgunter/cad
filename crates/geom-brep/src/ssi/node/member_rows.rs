//! **A chain's end at a side of its wall, over a box and at its members**:
//! where no member can have a node there, `φ` is not asked and the records
//! are one; where only some can, the box is left open and its parts settle.

test_utils::gated_to!["crates/geom-brep/src/ssi/node.rs"];

use std::sync::Arc;

use geom::{Curve3, Frame, NurbsCurve3, NurbsSurface, Surface};
use geom_core::k_stats::{Bracket, Verdict};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point3, Predicate, Sign, Sym, SymBudget, SymRules, Tol,
    Vec3,
};

use super::node_end;
use crate::pair_section::spline_implicit::NurbsSectionRead;
use crate::ssi::enclose::NurbsBoxes;
use crate::ssi::residual::ImplicitForm;

type Boxed = Sym<Interval>;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("a band")
}

/// A run's verdicts whole, and what it left open.
#[derive(Clone, Debug, PartialEq)]
struct Record {
    verdicts: Vec<Verdict>,
    open: Vec<Predicate>,
}

impl Record {
    /// `run`'s answer and what it records.
    fn of<R>(run: impl FnOnce() -> R) -> (R, Self) {
        let bracket = Bracket::open();
        let out = run();
        let log = bracket.finish();
        let open = log.escalations.iter().map(|e| e.predicate()).collect();
        let verdicts = log.verdicts;
        (out, Self { verdicts, open })
    }

    /// The verdicts by name and sign.
    fn signs(&self) -> Vec<(Predicate, Sign)> {
        let sign = |v: &Verdict| (v.predicate, v.sign);
        self.verdicts.iter().map(sign).collect()
    }
}

/// A run over the parameter `[lo, hi]` at the symbolic scalar.
fn boxed<R>((lo, hi): (f64, f64), run: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let x = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        run(x)
    })
    .0
}

fn wall<T: Decide<Value = T>>(corners: [Point3<T>; 4]) -> NurbsSurface<T> {
    let knots = || Knots::from(KnotVector::bezier(1, (0.0, 1.0)).unwrap()).fixture_at(T::from_f64);
    NurbsSurface::new(knots(), knots(), corners.to_vec(), vec![T::one(); 4]).unwrap()
}

/// How fast [`leaning`]'s wall turns.
const TURN: f64 = 0.3;

/// Whether the corner `(0, 0)` of the wall `(x, y, y·(tilt + TURN·x))`
/// against `z = 0` is a node's, and the record: `φ`'s critical point stands
/// at `x = −tilt/TURN` on the row through the corner, and the step's floor is
/// half its distance.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a row's generic caller of node_end, at its
// bound; it reads no bracket
fn leaning<T: Decide<Value = T> + geom_core::CertifiedBounds>(tilt: T) -> (bool, Record) {
    let (zero, one) = (T::zero(), T::one());
    let wall = wall([
        Point3::new(zero, zero, zero),
        Point3::new(zero, one, tilt),
        Point3::new(one, zero, zero),
        Point3::new(one, one, tilt + T::from_f64(TURN)),
    ]);
    let level = Surface::Plane {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let form = ImplicitForm::of(&level).expect("a plane");
    let jets = NurbsBoxes::new(&wall);
    let end = ((0.0, 0.0), (1.0, 1.0), jets.domain());
    Record::of(|| node_end(&jets, &form, end, band()).is_some())
}

/// The tilt whose step's floor is `far`, in metres.
fn tilt(far: f64) -> f64 {
    2.0 * TURN * far
}

/// **Where every member's node stands apart from the end, the box and its
/// members read that alone**: `φ` is not asked. Red where it is asked first.
#[test]
fn an_end_apart_from_its_node_does_not_ask_the_critical_value() {
    let apart = vec![(NurbsSectionRead::NodeApart.erased(), Sign::Positive)];
    let eps = band().zero();
    for (lo, hi) in [(20.0 * eps, 40.0 * eps), (1.0 - 1e-3, 1.0 + 1e-3)] {
        let (lo, hi) = (tilt(lo), tilt(hi));
        let (node, over_box) = boxed((lo, hi), leaning);
        assert!(!node, "[{lo:e}, {hi:e}]");
        let left = (over_box.signs(), over_box.open.len());
        assert_eq!(left, (apart.clone(), 0), "[{lo:e}, {hi:e}]");
        for t in [lo, 0.5 * (lo + hi), hi] {
            assert_eq!(leaning(t), (false, over_box.clone()), "tilt {t:e}");
        }
    }
}

/// **An end at its node reads it, over a box and at its members alike.**
#[test]
fn an_end_at_its_node_asks_the_critical_value() {
    let w = tilt(0.1 * band().zero());
    let (node, over_box) = boxed((-w, w), leaning);
    assert!(node);
    let signs = [NurbsSectionRead::NodeApart, NurbsSectionRead::CriticalValue];
    assert_eq!(
        (over_box.signs(), over_box.open.len()),
        (signs.map(|d| (d.erased(), Sign::Zero)).to_vec(), 0)
    );
    for t in [-w, 0.0, w] {
        assert_eq!(leaning(t), (true, over_box.clone()), "tilt {t:e}");
    }
}

/// **A box in which some members ask and some do not is left open**, whatever
/// the critical value reads, and its two halves settle, each as its members
/// do. So is one in which only some members have the node at the end.
#[test]
fn an_end_that_only_some_members_have_apart_is_left_open() {
    let at = tilt(band().escalate());
    let open = vec![NurbsSectionRead::NodeApart.erased()];
    for (lo, hi) in [(0.5 * at, 1.5 * at), (0.0, 1.5 * at)] {
        let (node, over_box) = boxed((lo, hi), leaning);
        assert!(!node, "[{lo:e}, {hi:e}]");
        assert_eq!(over_box.open, open, "[{lo:e}, {hi:e}]");
        for (lo, hi) in [(lo, 0.99 * at), (1.01 * at, hi)] {
            let half = boxed((lo.max(0.5 * at), hi), leaning);
            assert!(half.1.open.is_empty(), "[{lo:e}, {hi:e}]: {half:?}");
            assert_eq!(leaning(hi), half, "[{lo:e}, {hi:e}]");
        }
    }
    // One wall within the band answers: the floor shows nothing apart, `φ` is
    // asked, and the step past ε is no node.
    let (node, one) = leaning(0.5 * at);
    assert!(!node && one.open.is_empty(), "{one:?}");
}

/// The upright edge at `(1, 0)` between a slab's face `y = 0` and the wall
/// beside it, which goes from the side of a unit square to the top whose far
/// corner stands at `(h, h)`: the certificate of its limbs.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a row's generic caller of plane_nurbs_limbs, at its
// bound; it reads no bracket
fn upright<T: Decide<Value = T> + geom_core::CertifiedBounds>(
    h: T,
) -> (Result<(), String>, Record) {
    let (zero, one) = (T::zero(), T::one());
    let [foot, top] = [zero, one].map(|z| Point3::new(one, zero, z));
    let far = [Point3::new(one, one, zero), Point3::new(h, h, one)];
    let wall = wall([far[0], far[1], foot, top]);
    let beside = Surface::Plane {
        frame: Frame::new(foot, Vec3::unit_y(), Vec3::unit_x()),
    };
    let knots = Knots::from(KnotVector::bezier(1, (0.0, 1.0)).unwrap()).fixture_at(T::from_f64);
    let edge = NurbsCurve3::new(knots, vec![foot, top], vec![one; 2]).unwrap();
    let edge = Curve3::Nurbs(Arc::new(edge));
    let extent = geom_core::test_support::fixture_lever(T::from_f64(4.0));
    Record::of(|| {
        crate::edge_nurbs::plane_nurbs_limbs(&edge, (zero, one), &beside, &wall, extent, band())
            .map(drop)
            .map_err(|e| format!("{e:?}"))
    })
}

/// **An edge at rest between a fixed plane and a wall whose far corner moves
/// certifies over a box, and records what it records at one member.** Over
/// the box the wall's points at the edge's top are wider than the band off
/// the plane they lie on, so a critical value asked there reads past it, and
/// at a member zero. Red against the mutant `node-end-value-first`.
#[test]
fn an_edge_of_a_wall_that_moves_records_as_at_its_member() {
    let (lo, hi) = (1.3 - 1e-7, 1.3 + 1e-7);
    let (certified, member) = upright(1.3);
    assert_eq!(certified, Ok(()));
    for over_box in [
        upright(Interval::from_bounds(lo, hi)),
        boxed((lo, hi), upright),
    ] {
        assert_eq!(over_box, (Ok(()), member.clone()));
    }
    let apart = NurbsSectionRead::NodeApart.erased();
    let ends = member.verdicts.iter().filter(|v| v.predicate == apart);
    assert_eq!(ends.count(), 2, "each end is asked how far a node stands");
}
