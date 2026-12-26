//! **An edge along its spline wall's own column, cut inside it**: the
//! part left certifies over a box that moves the wall, as the whole edge
//! does. The cut's parameter is a root that a search found, so the symbolic
//! tier holds it as an unknown; a part that runs out of the wall is refused
//! as it is at `f64`.

test_utils::gated_to!["crates/geom-brep/src/pcurve_cache.rs"];

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::k_stats::Bracket;
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, ParamSymbol, Point3, Predicate, Sign, Sym, SymBudget, SymRules, UnitVec3,
};

use super::{ChartLine, Pcurve, PcurveCertifyError, run_iso_checks};
use crate::ssi::ChartAxis;

use Share::{Found, Moving, Own};

type Boxed = Sym<Interval>;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// How the edge is stored.
#[derive(Clone, Copy, Debug)]
enum Stored {
    /// As the wall's column, a spline on its parameter.
    Column,
    /// As the line it is, by its length.
    Line,
}

/// What the checks answer, the verdicts it leaves and how many readings it
/// leaves open.
type Outcome = (
    Result<(), PcurveCertifyError>,
    Vec<(Predicate, Sign)>,
    usize,
);

/// A share of the edge's height.
#[derive(Clone, Copy, Debug)]
enum Share {
    /// One of the edge's own ends.
    Own(f64),
    /// A root that a search found: an unknown to the symbolic tier.
    Found(f64),
    /// This share and as much as the wall's top has moved from 0.6.
    Moving(f64),
}

/// A part of the edge, from one share of its height to another.
type Part = (Share, Share);

/// A loft's wall from the side `[−1, 1]` of a square at height 0 to the side
/// `[−h, h]` at height 1, and its corner edge over the shares `[from, to]` of
/// its height: what the checks of the edge's row on the wall answer, without
/// the incidence read that a door takes to word a refusal of theirs.
fn cut<T: geom_core::Decide<Value = T>>(h: T, stored: Stored, (from, to): Part) -> Outcome {
    let (zero, one) = (T::zero(), T::one());
    let foot = |x: T| Point3::new(x, -one, zero);
    let top = |x: T| Point3::new(x, -h, one);
    let knots = || Knots::from(KnotVector::bezier(1, (0.0, 1.0)).unwrap()).fixture_at(T::from_f64);
    let (a, b) = (foot(one), top(h));
    let net = vec![foot(-one), top(-h), a, b];
    let wall = NurbsSurface::new(knots(), knots(), net, vec![one; 4]).unwrap();
    let share = |s: Share| match s {
        Share::Own(x) => T::from_f64(x),
        Share::Found(x) => T::from_computed(x),
        Share::Moving(x) => T::from_f64(x) + (h - T::from_f64(0.6)),
    };
    let (carrier, length) = match stored {
        Stored::Column => {
            let column = NurbsCurve3::new(knots(), vec![a, b], vec![one; 2]).unwrap();
            (Curve3::Nurbs(std::sync::Arc::new(column)), one)
        }
        Stored::Line => {
            let length = (b - a).norm();
            let along = UnitVec3::squared((b - a) / length);
            (Curve3::line(a, along), length)
        }
    };
    let image = Pcurve::IsoLine {
        line: ChartLine {
            axis: ChartAxis::U,
            value: one,
        },
        at0: zero,
        rate: one / length,
    };
    let bracket = Bracket::open();
    let certified = run_iso_checks(
        &image,
        share(from) * length,
        share(to) * length,
        &carrier,
        &Surface::Nurbs(std::sync::Arc::new(wall)),
        band(),
    );
    let log = bracket.finish();
    let verdicts = log.verdicts.iter().map(|v| (v.predicate, v.sign));
    (
        certified.map(drop),
        verdicts.collect(),
        log.escalations.len(),
    )
}

/// [`cut`] of the wall whose top is `0.6 ± w`.
fn over_a_box(w: f64, stored: Stored, part: Part) -> Outcome {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (0.6 - w, 0.6 + w);
    with_session_rules(budget, SymRules::shipped(), || {
        let h = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        cut::<Boxed>(h, stored, part)
    })
    .0
}

/// **A part of the edge certifies over a box, and records what it records
/// at one point**: from the foot, to the top, and between two cuts. Red where
/// the room past an end is added to the envelope as `max(gap, 0)`: the hull
/// is zero by its expression and that term by its value.
#[test]
fn a_part_of_a_moving_walls_column_certifies_over_a_box() {
    for stored in [Stored::Column, Stored::Line] {
        for part in [
            (Own(0.0), Own(1.0)),
            (Own(0.0), Found(0.4)),
            (Found(0.4), Own(1.0)),
            (Found(0.4), Found(0.7)),
        ] {
            let (at_a_point, record, _) = over_a_box(0.0, stored, part);
            assert!(at_a_point.is_ok(), "{stored:?} {part:?}: {at_a_point:?}");
            assert!(cut::<f64>(0.6, stored, part).0.is_ok(), "{part:?} at f64");
            for w in [1e-5, 1e-3, 5e-2] {
                let (read, over, open) = over_a_box(w, stored, part);
                assert!(read.is_ok(), "{stored:?} {part:?} ± {w:e}: {read:?}");
                assert_eq!(over, record, "{stored:?} {part:?} ± {w:e}: the record");
                assert_eq!(open, 0, "{stored:?} {part:?} ± {w:e}: left open");
            }
        }
    }
}

/// **A part that runs out of the wall is refused**, past the top and past the
/// foot, at `f64` and over a box alike.
#[test]
fn a_part_past_the_walls_end_is_refused_over_a_box() {
    for stored in [Stored::Column, Stored::Line] {
        for part in [(Own(0.0), Found(1.4)), (Found(-0.3), Found(0.4))] {
            let refused = |got: Result<(), PcurveCertifyError>| got.is_err();
            assert!(refused(cut::<f64>(0.6, stored, part).0), "{part:?} at f64");
            assert!(refused(over_a_box(1e-3, stored, part).0), "{part:?}");
        }
    }
}

/// **An end that the box leaves on neither side of the wall's own says
/// nothing against its members**: a root found exactly at the top, and an end
/// that the box carries across it. What the box records is what a member
/// records, as far as it goes, and what it does not answer it leaves open, so
/// a leaf is split and never parted from its witness.
#[test]
fn an_end_at_the_walls_own_leaves_no_other_record_over_a_box() {
    for stored in [Stored::Column, Stored::Line] {
        for part in [(Own(0.0), Found(1.0)), (Own(0.0), Moving(1.0))] {
            let (at_a_point, record, _) = over_a_box(0.0, stored, part);
            assert!(at_a_point.is_ok(), "{stored:?} {part:?}: {at_a_point:?}");
            for w in [1e-5, 1e-3] {
                let (read, over, open) = over_a_box(w, stored, part);
                let what = format!("{stored:?} {part:?} ± {w:e}");
                assert!(record.starts_with(&over), "{what}: {over:?}, {record:?}");
                assert!(read.is_ok() || open > 0, "{what}: refused, nothing open");
            }
        }
    }
}
