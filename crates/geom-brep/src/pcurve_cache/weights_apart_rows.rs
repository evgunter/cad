//! What two rows of weights that are not numbers may differ by
//! ([`weight_rows_apart`], [`arc_places_apart`]), against members of them.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use super::{Pcurve, PcurveCache, arc_places_apart, weight_rows_apart};
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::scalar_map::Included as _;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, ParamSymbol, Point3, Real as _, Sym, SymBudget, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn lifted(knots: &KnotVector) -> Knots<Interval> {
    Knots::from(knots.clone()).map(Interval::from_f64).unwrap()
}

fn bracket((lo, hi): (f64, f64)) -> Interval {
    Interval::from_bounds(lo, hi)
}

/// Points in a plane, or the ends of brackets.
type Pairs<'a> = &'a [(f64, f64)];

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

/// The greatest distance at one parameter between two curves on `net` over
/// `knots`, their weights any two of `row`'s [`corners`].
fn reached(knots: &KnotVector, net: &[Point3<f64>], row: &[(f64, f64)]) -> f64 {
    let curves: Vec<_> = corners(row)
        .into_iter()
        .map(|w| NurbsCurve3::<f64>::new(knots.clone(), net.to_vec(), w).unwrap())
        .collect();
    let mut most = 0.0_f64;
    for (k, a) in curves.iter().enumerate() {
        for b in &curves[..k] {
            for t in (0..=40).map(|t| f64::from(t) / 40.0) {
                most = most.max(a.eval(t).distance(b.eval(t)));
            }
        }
    }
    most
}

fn quadratic() -> KnotVector {
    KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap()
}

/// **Two curves on one net, their weights any two members of one row of
/// brackets, stand no further apart than the charge**, wherever the net
/// lies: the charge reads the net from its own first point. On the polyline,
/// whose two far points lie either side of the first, members reach half of
/// it. *Breaks if* the bound is halved twice, or takes the net's distance
/// from the origin.
#[test]
fn two_members_of_one_weight_row_stand_within_its_charge() {
    let polyline = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let spread = [(1.0, 1.01), (0.7, 0.705), (0.9, 0.92), (1.0, 1.01)];
    let nets: [(_, Pairs<'_>, Pairs<'_>, f64); 2] = [
        (
            quadratic(),
            &[(0.0, 0.0), (1.0, 0.5), (1.5, 2.0), (0.0, 3.0)],
            &spread,
            15.0,
        ),
        (
            polyline,
            &[(0.0, 0.0), (-1.0, 0.0), (1.0, 0.0)],
            &[(1.0, 1.01); 3],
            2.05,
        ),
    ];
    for (knots, points, row, most) in nets {
        for far in [0.0, 1e6] {
            let net: Vec<_> = points
                .iter()
                .map(|&(x, y)| Point3::new(far + x, y, 0.0))
                .collect();
            let held: Vec<_> = row.iter().copied().map(bracket).collect();
            let at: Vec<_> = net.iter().map(|p| p.map(Interval::from_f64)).collect();
            let charge = weight_rows_apart(&held, &held, &at).hi();
            let reached = reached(&knots, &net, row);
            assert!(
                reached <= charge && charge <= most * reached,
                "a net {far} out: members stand {reached} apart, the charge is {charge}"
            );
        }
    }
}

/// **A seam's certificate holds any two members of its weights**: the wall's
/// column and the carrier hold one net and equal brackets, a twentieth of ε
/// wide, so the charge is all that parts them. The column is run forward and
/// back. *Breaks if* the certificate leaves the charge out, or pairs a
/// column run back with the carrier's weights unreversed.
#[test]
fn a_seams_certificate_holds_two_members_of_its_weights() {
    let wide = 0.05 * Tol::witness().eps();
    let row = [1.0, 0.7, 0.9, 1.3].map(|w| (w, w + wide));
    let net = [(0.0, 0.0), (1.0, 0.5), (1.5, 2.0), (0.0, 3.0)].map(|(x, y)| Point3::new(x, y, 0.0));
    let held = row.map(bracket);
    let at = |out: f64| net.map(|p| Point3::new(p.x, p.y, out).map(Interval::from_f64));
    let across = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let wall = NurbsSurface::new(
        lifted(&across),
        lifted(&quadratic()),
        [at(0.0), at(1.0)].concat(),
        [held, held].concat(),
    )
    .unwrap();
    let wall = Surface::Nurbs(Arc::new(wall));
    let along = NurbsCurve3::new(lifted(&quadratic()), at(0.0).to_vec(), held.to_vec()).unwrap();
    let apart = reached(&quadratic(), &net, &row);
    for back in [false, true] {
        let (carrier, ends) = if back {
            (along.reversed(), [1.0, 0.0])
        } else {
            (along.clone(), [0.0, 1.0])
        };
        let (t0, t1) = carrier.knot_values().domain();
        let [from, to] = ends.map(Interval::from_f64);
        let image = Pcurve::iso_column(Interval::from_f64(0.0), (from, to), (t0, t1));
        let carrier = Curve3::Nurbs(Arc::new(carrier));
        let got = PcurveCache::certify(image, t0, t1, &carrier, &wall, band())
            .unwrap_or_else(|e| panic!("run back {back}: {e:?}"));
        let envelope = got.certificate().envelope.hi();
        assert!(
            apart <= envelope && envelope <= 20.0 * apart,
            "run back {back}: members stand {apart:e} apart, the envelope is {envelope:e}"
        );
    }
}

/// **An arc rim's certificate holds every member of its image's end
/// weights**: the wall's are numbers, `1, 1, 2` for a quarter circle, and
/// the image states brackets a tenth of ε wide that hold them, so the
/// charge is all that parts the rim from the wall at the image's place. The
/// row is run forward and back. *Breaks if* the certificate leaves the
/// charge out, or pairs a row run back with the image's ends unreversed.
#[test]
fn an_arc_rims_certificate_holds_every_member_of_its_end_weights() {
    let wide = 0.1 * Tol::witness().eps();
    let angle = core::f64::consts::FRAC_PI_2;
    let breaks = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let arc = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control: Vec<_> = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .into_iter()
        .flat_map(|(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
        .collect();
    let weights = vec![1.0, 1.0, 1.0, 1.0, 2.0, 2.0];
    let wall = NurbsSurface::<f64>::new(arc, breaks.clone(), control, weights).unwrap();
    let chart = Surface::Nurbs(Arc::new(wall.clone())).included();
    for back in [false, true] {
        let (axis, from, g0, gd, ends) = if back {
            (-Vec3::unit_z(), Vec3::unit_y(), 1.0, -1.0, [2.0, 1.0])
        } else {
            (Vec3::unit_z(), Vec3::unit_x(), 0.0, 1.0, [1.0, 2.0])
        };
        let circle = geom::Circle::new(
            geom::Frame::new(Point3::origin(), axis, from),
            geom_core::Size::fixture(1.0),
        );
        let ends = ends.map(|e| (e, e + wide));
        let quarter = Interval::tau() / Interval::from_f64(4.0);
        let zero = Interval::from_f64(0.0);
        let image = Pcurve::IsoArc {
            line: crate::ChartLine::row(zero),
            g0: Interval::from_f64(g0),
            gd: Interval::from_f64(gd),
            t0: zero,
            angle: quarter,
            breaks: breaks.clone(),
            ends: ends.map(bracket).into(),
        };
        let carrier = Curve3::Circle(circle);
        let got = PcurveCache::certify(image, zero, quarter, &carrier.included(), &chart, band())
            .unwrap_or_else(|e| panic!("run back {back}: {e:?}"));
        let envelope = got.certificate().envelope.hi();
        let mut apart = 0.0_f64;
        for ends in corners(&ends) {
            let member = Pcurve::IsoArc {
                line: crate::ChartLine::row(0.0),
                g0,
                gd,
                t0: 0.0,
                angle,
                breaks: breaks.clone(),
                ends: ends.into(),
            };
            for t in (0..=40).map(|k| angle * f64::from(k) / 40.0) {
                let at = member.eval(t);
                apart = apart.max(wall.eval(at.x, at.y).distance(carrier.eval(t)));
            }
        }
        assert!(
            apart <= envelope && envelope <= 4.0 * apart,
            "run back {back}: a member stands {apart:e} off, the envelope is {envelope:e}"
        );
    }
}

/// **Two maps of one sub-arc, their end weights any two members of one
/// pair of brackets, place no parameter further apart than the charge**,
/// and the charge is what they reach but for its second order. *Breaks if*
/// the bound is halved.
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
        let at = net.map(|p| p.map(Sym::<Interval>::from_f64));
        [
            weight_rows_apart(&named, &named, &at),
            arc_places_apart(&named, &named),
        ]
        .map(|charge| !geom_core::is_exact_zero(charge))
    });
    assert_eq!(charged, [false, false]);
}
