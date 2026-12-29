//! **Two coplanar corners' overlap, a box of it against its members**
//! ([`super::sector_overlap`]), and the crescents it asks for where bounds
//! tie ([`super::crescent`]): corners of `z = 0` whose bounds stand about
//! the axes, some of them leaving on an arc.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    BoolSector, BoundCarriers, BoundCurve, BoundSupport, BoundsOverlap, Corner, Shared,
    bounds_overlap, crescent, sector_overlap,
};
use crate::boolean::overlap::ladder_question_rows::sector;
use crate::boolean::{Operand, ReductionContacts};
use geom_brep::ConicBend;
use geom_core::test_support::members::{self, Draw, Tally, trial};
use geom_core::{Decide, Interval, Point3, Tol, Vec3};

/// A bound: the quarter it leaves toward, its angle's `c + k p` off that,
/// and its bend's, an arc's, where it has one.
type Bound = (usize, (f64, f64), Option<(f64, f64)>);

fn corner<T: Decide>(p: T, [start, end]: [Bound; 2]) -> BoolSector<T> {
    let at = |(c, k): (f64, f64)| T::from_f64(c) + T::from_f64(k) * p;
    let lay = |turn: usize, along: T, over: T| match turn % 4 {
        0 => Vec3::new(along, over, T::zero()),
        1 => Vec3::new(-over, along, T::zero()),
        2 => Vec3::new(-along, -over, T::zero()),
        _ => Vec3::new(over, -along, T::zero()),
    };
    let way = |b: Bound| lay(b.0, T::one(), at(b.1)).normalize();
    let mut s = sector(way(start), way(end), Vec3::unit_z().map(T::from_f64));
    let bent = |b: Bound| {
        b.2.map(|bend| {
            let one = geom_core::test_support::fixture_lever(T::one());
            BoundSupport::Conic {
                extent: one,
                reach: geom_brep::LeverBounds::Exact(one),
                bend: ConicBend {
                    curvature: lay(b.0, T::zero(), at(bend)),
                    bounds: geom_brep::BendBounds::Planar {
                        least: T::one(),
                        reach: T::from_f64(core::f64::consts::FRAC_PI_2),
                        rise: T::one(),
                        arc: T::one(),
                        lifts_to: T::from_f64(core::f64::consts::PI),
                    },
                },
                arc: None,
            }
        })
    };
    if let Some(reach) = bent(start) {
        s.start_reach = reach;
    }
    if let Some(reach) = bent(end) {
        s.end_reach = reach;
    }
    s
}

fn read<T: crate::props::AtRestPolicy>(p: T, [a, b]: [[Bound; 2]; 2]) -> Option<bool> {
    let body = crate::Body::<T>::new();
    let (a, b) = (corner(p, a), corner(p, b));
    let of = |sector| Corner {
        body: &body,
        sectors: core::slice::from_ref(sector),
        sector,
    };
    let band = members::band(Tol::witness());
    sector_overlap(of(&a), of(&b), &ReductionContacts::default(), None, band).ok()
}

#[test]
fn a_corner_overlap_records_what_every_member_records() {
    let mut draw = Draw(0x1050_3001);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..12_000 {
        let pose = [(); 2].map(|()| {
            let first = draw.pick(&[0usize, 1, 2, 3]);
            [first, first + 1].map(|turn| {
                let off = (draw.near(Tol::witness()), draw.pick(&[0.0, 0.0, 1.0, -1.0]));
                (turn, off, None)
            })
        });
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| {
                let got = read(p, pose);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read(p, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("sector_overlap: {said:?} {tally:?}");
    tally.holds("sector_overlap", 1000);
}

/// [`crescent`] over every pair of the corners' bounds. The overlap asks it
/// of the pairs that tied, which these corners, carrying no curves, never
/// hand it. Each stands at an edge of `body` with no sectors about it, so
/// no pair runs on together from the site.
fn opens<T: geom_brep::ScalarLanes>(
    p: T,
    body: &crate::Body<T>,
    [a, b]: [[Bound; 2]; 2],
) -> Option<bool> {
    let (he, _) = body.half_edges().next().unwrap();
    let [a, b] = [a, b].map(|pose| BoolSector {
        he,
        ..corner(p, pose)
    });
    let of = |sector| Corner {
        body,
        sectors: &[],
        sector,
    };
    let tied = [(true, true), (true, false), (false, true), (false, false)];
    let contacts = ReductionContacts::default();
    let band = members::band(Tol::witness());
    crescent(of(&a), of(&b), &tied, &contacts, band).ok()
}

fn body<T: Decide + crate::props::AtRestPolicy>() -> crate::Body<T> {
    let unit = (0.0, 1.0);
    crate::test_support_fixtures::brick(unit, unit, unit, Tol::witness())
}

/// The first quarter against a corner under `+x`: the fourth quarter, or a
/// sliver both of whose bounds tie with `+x`, so that two pairs are read.
fn under(sliver: bool, bends: [(f64, f64); 2]) -> [[Bound; 2]; 2] {
    let inside = if sliver {
        -0.3 * Tol::witness().eps()
    } else {
        0.0
    };
    let from = if sliver { 4 } else { 3 };
    let [one, two] = bends;
    [
        [(0, (0.0, 0.0), Some((0.0, 0.0))), (1, (0.0, 0.0), None)],
        [
            (from, (inside, 0.0), Some(one)),
            (4, (inside, 0.0), Some(two)),
        ],
    ]
}

#[test]
fn a_crescent_records_what_every_member_records() {
    let (f, i) = (body::<f64>(), body::<Interval>());
    let mut draw = Draw(0x1050_3002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..12_000 {
        let bends = [(); 2].map(|()| {
            let bend = draw.pick(&[0.0, 0.0, 1.0, -1.0]) + 2.0 * draw.near(Tol::witness());
            (bend, draw.pick(&[0.0, 0.0, 2.0, -2.0]))
        });
        let pose = under(draw.pick(&[true, false]), bends);
        let half = draw.half(Tol::witness());
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| {
                let got = opens(p, &i, pose);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| opens(p, &f, pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("crescent: {said:?} {tally:?}");
    tally.holds("crescent", 1000);
}

/// **A crescent is an overlap where it opens, none where it closes**, and
/// one in band refuses only where no other opens: answers that no box
/// against its members can tell apart, since a misreading moves them alike.
#[test]
fn a_crescent_opens_past_one_in_band() {
    let in_band = 10.0 * Tol::witness().eps();
    let body = body::<f64>();
    let at = |sliver, one, two| opens(0.0, &body, under(sliver, [(one, 0.0), (two, 0.0)]));
    for (bend, said) in [
        (1.0, Some(true)),
        (-1.0, Some(false)),
        (0.0, Some(false)),
        (in_band, None),
    ] {
        assert_eq!(at(false, 0.0, bend), said, "{bend}");
        assert_eq!(at(true, -1.0, bend), said, "{bend}");
        assert_eq!(at(true, bend, -1.0), said, "{bend}");
        assert_eq!(at(true, bend, 1.0), Some(true), "{bend}");
        assert_eq!(at(true, 1.0, bend), Some(true), "{bend}");
    }
}

/// **Two corners whose bounds tie overlap by the crescent between them**:
/// the first quarter over an ellipse's arc along `+x` and the fourth under
/// another's, neither of which has a wall to read the other by, overlap
/// where the fourth's bends the tighter and only touch where it does not.
#[test]
fn a_tie_of_two_ellipses_overlaps_where_its_crescent_opens() {
    // An arc from the origin along `+x`, bent toward `+y` by `bend`.
    let arc = |bend: f64| BoundCurve {
        edge: None,
        carrier: geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, bend, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, -1.0, 0.0),
            ),
            geom_core::Size::fixture(bend),
            geom_core::Size::fixture(1.0),
        )),
        params: (0.0, core::f64::consts::FRAC_PI_2),
        from: geom_brep::curve_pair::SpanEnd::Start,
        recorded: Vec::new(),
        rims: Vec::new(),
    };
    let carried = |start, end| {
        Some(std::sync::Arc::new(BoundCarriers {
            clear: [false; 2],
            start,
            end,
            face: None,
            at: Point3::new(0.0, 0.0, 0.0),
            arm: None,
            who: (Operand::B, crate::FaceKey::default()),
        }))
    };
    let body = body::<f64>();
    let (he, _) = body.half_edges().next().unwrap();
    let band = members::band(Tol::witness());
    let overlap = |over: f64, below: f64| {
        let line = (0.0, 0.0);
        let bent = |bend: f64| Some((bend, 0.0));
        let first = BoolSector {
            he,
            carried: carried(Some(arc(over)), None),
            ..corner(0.0, [(0, line, bent(over)), (1, line, None)])
        };
        let fourth = BoolSector {
            he,
            carried: carried(None, Some(arc(below))),
            ..corner(0.0, [(3, line, None), (4, line, bent(below))])
        };
        assert_eq!(
            bounds_overlap(&first, &fourth, &Shared::default(), band).unwrap(),
            BoundsOverlap::Tied(vec![(true, false)])
        );
        let either = [(&first, &fourth), (&fourth, &first)];
        either.map(|(a, b)| {
            let [a, b] = [a, b].map(|sector| Corner {
                body: &body,
                sectors: &[],
                sector,
            });
            sector_overlap(a, b, &ReductionContacts::default(), None, band).unwrap()
        })
    };
    assert_eq!(overlap(0.25, 0.5), [true; 2]);
    assert_eq!(overlap(0.5, 0.25), [false; 2]);
}
