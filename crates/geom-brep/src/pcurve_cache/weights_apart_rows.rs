//! What two rows of weights that are not numbers may differ by
//! ([`weight_rows_apart`], [`arc_places_apart`]), against members of them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{arc_places_apart, weight_rows_apart};
use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, ParamSymbol, Point3, Real as _, Sym, SymBudget};

fn bracket((lo, hi): (f64, f64)) -> Interval {
    Interval::from_bounds(lo, hi)
}

/// Every choice of one end of each bracket.
fn corners(row: &[(f64, f64)]) -> Vec<Vec<f64>> {
    (0..1_usize << row.len())
        .map(|bits| {
            let end = |(i, &(lo, hi)): (usize, &(f64, f64))| {
                if bits >> i & 1 == 0 { lo } else { hi }
            };
            row.iter().enumerate().map(end).collect()
        })
        .collect()
}

/// **Two curves on one net, their weights any two members of one row of
/// brackets, stand no further apart than the charge**, wherever the net
/// lies: the charge reads the net from its own first point. The charge is
/// no more than fifteen times what the members reach. *Breaks if* the seam's
/// charge is dropped, or takes the net's distance from the origin.
#[test]
fn two_members_of_one_weight_row_stand_within_its_charge() {
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
    let row = [(1.0, 1.01), (0.7, 0.705), (0.9, 0.92), (1.0, 1.01)];
    for far in [0.0, 1e6] {
        let net = [(0.0, 0.0), (1.0, 0.5), (1.5, 2.0), (0.0, 3.0)]
            .map(|(x, y)| Point3::new(far + x, y, 0.0));
        let held = row.map(bracket);
        let at = net.map(|p| p.map(Interval::from_f64));
        let charge = weight_rows_apart(&held, &held, &at).hi();
        let mut reached = 0.0_f64;
        for a in corners(&row) {
            for b in corners(&row) {
                let curve =
                    |w: &[f64]| NurbsCurve3::<f64>::new(knots(), net.to_vec(), w.to_vec()).unwrap();
                let (a, b) = (curve(&a), curve(&b));
                for k in 0..=20 {
                    let t = f64::from(k) / 20.0;
                    reached = reached.max(a.eval(t).distance(b.eval(t)));
                }
            }
        }
        assert!(
            reached <= charge && charge <= 15.0 * reached,
            "a net {far} out: members stand {reached} apart, the charge is {charge}"
        );
    }
}

/// **Two maps of one sub-arc, their end weights any two members of one
/// pair of brackets, place no parameter further apart than the charge**,
/// and the charge is what they reach but for its second order. *Breaks if*
/// the arc rim's charge is dropped or halved.
#[test]
fn two_members_of_an_arcs_end_weights_place_within_its_charge() {
    let row = [(1.0, 1.01), (1.0, 1.01)];
    let held = row.map(bracket);
    let charge = arc_places_apart(&held, &held).hi();
    let mut reached = 0.0_f64;
    for a in corners(&row) {
        for b in corners(&row) {
            let place = |e: &[f64], t: f64| {
                let l = (e[1] / e[0]).sqrt();
                l * t / (1.0 - t + l * t)
            };
            for k in 0..=100 {
                let t = f64::from(k) / 100.0;
                reached = reached.max((place(&a, t) - place(&b, t)).abs());
            }
        }
    }
    assert!(
        reached <= charge && charge <= 1.05 * reached,
        "members place {reached} apart, the charge is {charge}"
    );
}

/// **A row of numbers, or of one symbol each, is not charged against
/// itself**: its two readings are one value for every member. Two equal
/// brackets are charged.
#[test]
fn one_value_is_not_charged_against_itself() {
    let net = [0.0, 1.0].map(|x| Point3::new(x, 0.0, 0.0));
    let at = net.map(|p| p.map(Interval::from_f64));
    let numbers = [0.5, 0.7].map(Interval::from_f64);
    assert_eq!(weight_rows_apart(&numbers, &numbers, &at).hi(), 0.0);
    assert_eq!(arc_places_apart(&numbers, &numbers).hi(), 0.0);
    let equal = [(0.5, 0.6), (0.7, 0.7)].map(bracket);
    assert!(weight_rows_apart(&equal, &equal, &at).hi() > 0.0);
    assert!(arc_places_apart(&equal, &equal).hi() > 0.0);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (charged, _) = geom_core::sym::with_session(budget, || {
        let a = Sym::param_over(ParamSymbol::new(1), equal[0], 0.5, 0.6);
        let named = [a, a.sqrt()];
        let at = net.map(|p| p.map(|x| Sym::<Interval>::from_f64(x)));
        [
            weight_rows_apart(&named, &named, &at),
            arc_places_apart(&named, &named),
        ]
        .map(|charge| !geom_core::is_exact_zero(charge))
    });
    assert_eq!(charged, [false, false]);
}
