//! **A curve across a closed wall's seam has one image, and certifies**
//! (C2, C4): the image breaks where it crosses, its foot on the seam line,
//! runs on in the chart's cover, and is placed by its middle; limb 2
//! charges the seam's closure gap, and limb 3 reads each lap's piece on the
//! wall's own cells.
//!
//! The carriers are exact sections of [`tube`], a net closed in `u` over
//! `[0, 1]`, by planes `z = ½ + x·a + y·b`: its ring lifted onto the plane,
//! run on for three laps and cut to the interval asked for.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Bounds, Interval, Point2, Point3, Vec3};

use super::closed_seam_rows::{
    band, doughnut, exchanged, line, on_wall, tube, tube_apart, tube_over,
};
use super::{Pcurve, PcurveCache, PcurveCertifyError};
use crate::FittedLane;
use crate::carrier_image::{ImageRefusal, alone::carrier_image};
use crate::chart_cover::laps::{NetClosure, between_seams};
use crate::edge_nurbs::{
    PlaneNurbsLimbs, PlaneNurbsRefusal, chart_image, nurbs_pair_limbs, plane_nurbs_limbs,
};

/// The plane `z = ½ + x·a + y·b`.
fn plane((a, b): (f64, f64)) -> Surface<f64> {
    let unit = |v: Vec3<f64>| v / v.norm();
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.5),
            unit(Vec3::new(-a, -b, 1.0)),
            unit(Vec3::new(1.0, 0.0, a)),
        ),
    }
}

/// The tube's section by [`plane`] over `u ∈ [lo, hi]`, three laps wide from
/// `u = −1`.
fn section((a, b): (f64, f64), (lo, hi): (f64, f64)) -> Curve3<f64> {
    let tube = tube();
    let ring: Vec<_> = tube.control().iter().step_by(2).copied().collect();
    let lift = |p: &Point3<f64>| Point3::new(p.x, p.y, 0.5 + a * p.x + b * p.y);
    let mut control = vec![lift(&ring[0])];
    let mut knots = vec![-1.0];
    for lap in -1..2 {
        control.extend(ring[1..].iter().map(lift));
        for quarter in 0..4 {
            knots.extend([f64::from(lap) + 0.25 * f64::from(quarter); 2]);
        }
    }
    knots.extend([2.0; 3]);
    let weights = vec![1.0; control.len()];
    let laps = NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), control, weights).unwrap();
    let (_, from) = laps.split_at(lo).unwrap();
    let (cut, _) = from.split_at(hi).unwrap();
    Curve3::Nurbs(Arc::new(cut))
}

/// `image`'s knots of multiplicity its degree at which it stands on a whole
/// `u`, to the bit: its breaks on a seam line of a unit domain.
fn seam_breaks(image: &NurbsCurve2<f64>) -> Vec<(f64, f64)> {
    let knots = image.knot_values();
    (knots.runs())
        .filter(|(_, m)| *m >= knots.degree())
        .map(|(k, _)| (k, image.eval(k).x))
        .filter(|(_, u)| u.fract() == 0.0)
        .collect()
}

/// The farthest `image` stands from `wall`'s own chart at 257 points of
/// `span`, a chart point past the unit domain read a whole lap back.
fn gap(
    wall: &NurbsSurface<f64>,
    image: &NurbsCurve2<f64>,
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
) -> f64 {
    let base = |x: f64| {
        if (0.0..=1.0).contains(&x) {
            x
        } else {
            x.rem_euclid(1.0)
        }
    };
    (0..=256)
        .map(|i| {
            let t = t0 + (t1 - t0) * f64::from(i) / 256.0;
            let p = image.eval(t);
            wall.eval(base(p.x), base(p.y)).distance(carrier.eval(t))
        })
        .fold(0.0, f64::max)
}

/// The at-rest limbs of a carrier over a span on [`plane`] and a wall, at a
/// scalar.
macro_rules! at_rest {
    ($T:ty, $carrier:expr, $span:expr, $tilt:expr, $wall:expr) => {{
        let at = <$T as geom_core::Real>::from_f64;
        let lift = geom_core::lift::Stated(at);
        let answer: Result<PlaneNurbsLimbs<$T>, PlaneNurbsRefusal> = plane_nurbs_limbs(
            &$carrier.fixture_at(lift),
            (at($span.0), at($span.1)),
            &plane($tilt).fixture_at(lift),
            &$wall.fixture_at(at),
            geom_core::test_support::fixture_lever(at(1.0)),
            band(),
        );
        answer
    }};
}

/// Whether an edge's limbs refuse its carrier for coming back past where it
/// has been.
fn comes_back(got: &Result<(), PlaneNurbsRefusal>) -> bool {
    matches!(
        got,
        Err(PlaneNurbsRefusal::TubeNotOneArc {
            cause: crate::ssi::OneArcRefusal::ComesBack { .. },
            ..
        })
    )
}

/// A span named: its parameters, the image's `u` at its two ends, and how
/// many seam lines the image crosses.
type Across = (&'static str, (f64, f64), (f64, f64), usize);

/// The spans the rows cross the seam over, in `u` of the section's laps,
/// with the image's ends in its placed copy.
const ACROSS: [Across; 6] = [
    ("at the middle", (0.8, 1.2), (0.8, 1.2), 1),
    ("past the middle", (0.6, 1.1), (0.6, 1.1), 1),
    ("before the middle", (0.9, 1.4), (-0.1, 0.4), 1),
    ("near an end", (0.4, 1.004), (0.4, 1.004), 1),
    ("over a whole lap", (0.7, 1.8), (-0.3, 0.8), 1),
    ("twice", (-0.2, 1.1), (-0.2, 1.1), 2),
];

/// **The image of a carrier across a seam** (C2): it holds the carrier to
/// the band, breaks at each crossing with its foot on the seam line to the
/// bit, and its point at the span's middle is in the knot domain (C4). One
/// image at the mint and at rest.
///
/// *Breaks if* the image does not cross; if no knot is taken at a crossing
/// that the unbroken image already holds within its share of the band; if
/// the foot there is not put on the line; if the copy is not placed.
#[test]
fn an_image_breaks_on_the_seam_and_is_placed_by_its_middle() {
    let wall = tube();
    for tilt in [(0.2, 0.1)] {
        for (name, span, ends, crossings) in ACROSS {
            let carrier = section(tilt, span);
            let image = carrier_image(&carrier, span, &wall, band())
                .unwrap_or_else(|e| panic!("{name}, {tilt:?}: {e:?}"));
            let off = gap(&wall, &image, &carrier, span);
            assert!(off <= band().zero(), "{name}, {tilt:?}: {off:e} m off");
            let (from, to) = (image.eval(span.0).x, image.eval(span.1).x);
            assert!(
                (from - ends.0).abs() < 1e-5 && (to - ends.1).abs() < 1e-5,
                "{name}, {tilt:?}: from {from} to {to}, placed at {ends:?}"
            );
            let breaks = seam_breaks(&image);
            assert!(
                breaks.len() == crossings,
                "{name}, {tilt:?}: broken at {breaks:?}"
            );
            for (t, u) in breaks {
                let on = wall.eval(0.0, image.eval(t).y);
                assert!(
                    on.distance(carrier.eval(t)) <= band().zero(),
                    "{name}, {tilt:?}: the break at {t}, u = {u}, is where the carrier crosses"
                );
            }
            let rest = chart_image(&carrier, span, (&wall, None), band())
                .map(crate::carrier_image::alone::image)
                .unwrap();
            assert!(
                rest.control().len() == image.control().len()
                    && (rest.control().iter().zip(image.control())).all(|(a, b)| a.same_bits(*b)),
                "{name}: rest's image is the mint's"
            );
        }
    }
}

/// **An edge across a seam certifies at all three limbs**, beside a plane:
/// at rest at both scalars, on the wall and on the wall with its channels
/// exchanged, and on domains whose length no double holds. A span longer
/// than a lap has an image, and is no edge: it runs past its own start, and
/// is refused as coming back.
///
/// *Breaks if* limb 3 reads the whole image on the one rectangle (it refuses
/// at the side); if a piece past a seam is not moved into the domain.
#[test]
fn an_edge_across_a_seam_certifies_beside_a_plane() {
    let read =
        |name: &str, carrier: &Curve3<f64>, span: (f64, f64), tilt, wall: &NurbsSurface<f64>| {
            let limbs = at_rest!(f64, carrier, span, tilt, wall)
                .unwrap_or_else(|e| panic!("{name}, {tilt:?}: {e:?}"));
            assert!(limbs.hull_sup <= band().zero(), "{name}, {tilt:?}");
        };
    for tilt in [(0.0, 0.0), (0.2, 0.1)] {
        for (name, span, _, _) in ACROSS {
            let (carrier, wall) = (section(tilt, span), tube());
            if span.1 - span.0 > 1.0 {
                let got = at_rest!(f64, &carrier, span, tilt, &wall).map(drop);
                assert!(comes_back(&got), "{name}, {tilt:?}: {got:?}");
                continue;
            }
            read(name, &carrier, span, tilt, &wall);
            read(name, &carrier, span, tilt, &wall.transposed());
        }
    }
    let (_, span, _, _) = ACROSS[1];
    let tilt = (0.2, 0.1);
    let carrier = section(tilt, span);
    for domain in [(0.1, 0.8), (0.1, 0.75), (-0.3, 0.4)] {
        read(
            "an inexact domain",
            &carrier,
            span,
            tilt,
            &tube_over(domain),
        );
    }
    at_rest!(Interval, carrier, span, tilt, tube()).unwrap();
}

/// **An edge across a seam certifies on two spline walls**: the tube beside
/// a bilinear net of the plane, in both orders. The plane's image crosses
/// nothing and is cut where the tube's is.
///
/// *Breaks if* the pair's tube reads the two images on different pieces, or
/// the tube's on the one rectangle.
#[test]
fn an_edge_across_a_seam_certifies_on_two_nets() {
    let tilt = (0.2, 0.1);
    let at = |x: f64, y: f64| Point3::new(x, y, 0.5 + tilt.0 * x + tilt.1 * y);
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let sheet = NurbsSurface::new(
        knots(),
        knots(),
        vec![at(-2.0, -2.0), at(-2.0, 2.0), at(2.0, -2.0), at(2.0, 2.0)],
        vec![1.0; 4],
    )
    .unwrap();
    let wall = tube();
    for (name, span, _, _) in [ACROSS[0], ACROSS[2]] {
        let carrier = section(tilt, span);
        for (a, b) in [(&wall, &sheet), (&sheet, &wall)] {
            nurbs_pair_limbs(
                &carrier,
                span,
                a,
                b,
                geom_core::test_support::fixture_lever(1.0),
                band(),
            )
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        }
    }
}

/// **A loop across a seam runs round once**: the tube's section once round
/// from any start certifies, and so does one that runs past its own start
/// by less than ε; one that runs 1.1 or 3 ε past, on the other side of the
/// seam, is refused as coming back, beside a plane and beside a net.
///
/// *Breaks if* the carrier is read piece by piece between the seams, each
/// of which passes no start of its own; or if an overrun is refused for
/// being one.
#[test]
fn a_loop_across_a_seam_runs_round_once() {
    let flat = (0.0, 0.0);
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let at = |x: f64, y: f64| Point3::new(x, y, 0.5);
    let sheet = NurbsSurface::new(
        knots(),
        knots(),
        vec![at(-2.0, -2.0), at(-2.0, 2.0), at(2.0, -2.0), at(2.0, 2.0)],
        vec![1.0; 4],
    )
    .unwrap();
    let lever = || geom_core::test_support::fixture_lever(1.0);
    let read = |from: f64, past: f64| {
        let span = (from, from + 1.0 + past);
        let carrier = section(flat, span);
        [
            at_rest!(f64, &carrier, span, flat, &tube()).map(drop),
            nurbs_pair_limbs(&carrier, span, &tube(), &sheet, lever(), band()).map(drop),
        ]
    };
    for from in [-0.95, -0.55, -0.3, -0.05, 0.2] {
        let near = section(flat, (from, from + 1.0));
        let speed = (near.eval(from + 1e-3) - near.eval(from)).norm() / 1e-3;
        for over in [0.0, 0.5, 0.9, 1.1, 3.0] {
            for (got, beside) in read(from, over * band().zero() / speed)
                .iter()
                .zip(["a plane", "a net"])
            {
                let right = if over < 1.0 {
                    got.is_ok()
                } else {
                    comes_back(got)
                };
                assert!(
                    right,
                    "from {from}, {over} ε past, beside {beside}: {got:?}"
                );
            }
        }
    }
}

/// What the mint makes of `carrier` on `wall`, at `T`: its row.
fn minted<T: geom_core::Certifies>(
    lane: FittedLane<T>,
    carrier: &Curve3<f64>,
    span: (f64, f64),
    wall: &NurbsSurface<f64>,
) -> Result<PcurveCache<T>, PcurveCertifyError> {
    let lift = geom_core::lift::Stated(T::from_f64);
    lane.general_image(
        &carrier.fixture_at(lift),
        (T::from_f64(span.0), T::from_f64(span.1)),
        &Surface::Nurbs(Arc::new(wall.fixture_at(T::from_f64))),
        band(),
    )
}

/// **The seam's closure gap is charged** (C2), by the image derived here:
/// on a net whose boundary columns stand `gap` apart, which the band reads
/// as closed, the row across the seam is bounded by no less than the gap,
/// at both scalars. On one whose columns stand past the band there is no
/// seam to cross, and the carrier is off the wall.
///
/// *Breaks if* the gap is read as zero, or as a miss of the image to refine
/// away; if a channel that does not close is
/// followed on.
#[test]
fn a_crossing_charges_the_seams_gap_and_an_open_seam_is_none() {
    let (_, span, _, _) = ACROSS[1];
    let carrier = section((0.2, 0.1), span);
    let parted = 0.4 * band().zero();
    let wall = tube_apart(parted);
    // The gap is a jump that no refinement of the image takes up, so the
    // image spends none on it: it is the closed wall's in size.
    let size = |wall| {
        let image = carrier_image(&carrier, span, wall, band());
        image.map(|image| image.control().len())
    };
    let (closed, apart) = (size(&tube()), size(&wall));
    assert!(
        matches!((&closed, &apart), (Ok(a), Ok(b)) if a == b),
        "{parted:e} m apart: {apart:?}, closed: {closed:?}"
    );
    let envelopes = [
        minted(FittedLane::<f64>::certified(), &carrier, span, &wall)
            .map(|r| r.certificate().envelope),
        minted(FittedLane::<Interval>::certified(), &carrier, span, &wall)
            .map(|r| r.certificate().envelope.ends().unwrap().hi()),
    ];
    for (scalar, envelope) in ["f64", "Interval"].into_iter().zip(envelopes) {
        match envelope {
            Ok(envelope) => assert!(
                parted <= envelope && envelope <= band().zero(),
                "{scalar}: {envelope:e} of {parted:e}"
            ),
            // Past a seam an enclosure keeps the rounding of the cover's
            // coordinate, 1e-12 m through this wall's speed: at that
            // tolerance the samples do not decide.
            Err(e) => assert!(
                scalar == "Interval"
                    && band().zero() < 1e-11
                    && matches!(e, PcurveCertifyError::Escalated { .. }),
                "{scalar}: {e:?}"
            ),
        }
    }
    let open = tube_apart(20.0 * band().escalate());
    let got = carrier_image(&carrier, span, &open, band());
    assert!(
        matches!(got, Err(ImageRefusal::OffWall { .. })),
        "a side the net does not close across: {got:?}"
    );
}

/// **A curve across the seams of a net closed in both channels** is imaged
/// across each: `u`'s, `v`'s, and both, at one point and apart. Its image is
/// placed by its middle in both, and certifies as a row.
///
/// *Breaks if* a foot pressed on two sides is sought across one of them
/// only.
#[test]
fn a_curve_across_either_seam_of_a_doubly_closed_net_certifies() {
    let wall = doughnut();
    for (name, a, b) in [
        ("u's", (0.88, 0.2), (1.1, 0.8)),
        ("v's", (0.3, 0.9), (0.6, 1.2)),
        ("both at one point", (0.9, 0.9), (1.1, 1.1)),
        ("both apart", (0.9, 0.85), (1.1, 1.1)),
        ("both, one way each", (0.9, 0.12), (1.15, -0.1)),
    ] {
        let carrier = on_wall(&wall, a, b);
        let image = carrier_image(&carrier, (0.0, 1.0), &wall, band())
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let off = gap(&wall, &image, &carrier, (0.0, 1.0));
        assert!(off <= band().zero(), "{name}: {off:e} m off");
        let middle = image.eval(0.5);
        assert!(
            (0.0..=1.0).contains(&middle.x) && (0.0..=1.0).contains(&middle.y),
            "{name}: placed at {middle:?}"
        );
        let (turned, _) = exchanged(&wall, &image);
        for wall in [&wall, &turned] {
            minted(FittedLane::<f64>::certified(), &carrier, (0.0, 1.0), wall)
                .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        }
    }
}

/// **An edge along a seam keeps one image, on the line** (C4), and one a
/// share of the band off it is held to the line from the side it is on.
/// One that stands past the band is the wall's own point beside the line.
///
/// *Breaks if* an edge along a seam is followed into the cover and back,
/// broken at each rounding off the line.
#[test]
fn an_edge_along_a_seam_has_one_unbroken_image() {
    let wall = tube();
    for off in [0.0, 1e-3, 0.5, -0.5].map(|k| k * band().zero()) {
        let line = Curve3::line(
            Point3::new(1.0, off, 0.1),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        );
        let span = (0.0, 0.8);
        let image = carrier_image(&line, span, &wall, band())
            .unwrap_or_else(|e| panic!("{off:e} m off the seam: {e:?}"));
        let us: Vec<f64> = image.control().iter().map(|p| p.x).collect();
        let near = |line: f64| us.iter().all(|u| (u - line).abs() <= band().zero());
        assert!(
            near(0.0) || near(1.0),
            "{off:e} m off the seam: one side of it, {us:?}"
        );
    }
    // Slanted across the seam's line, by a share of the band, by several
    // bands and by more: pressed to the line, and run past it. The wall
    // moves 8 m per unit of `u` there.
    for (metres, crosses) in [
        (0.4 * band().zero(), false),
        (3.0 * band().zero(), true),
        (0.08, true),
    ] {
        let reach = metres / 8.0;
        let carrier = on_wall(&wall, (-reach, 0.1), (reach, 0.9));
        let image = carrier_image(&carrier, (0.0, 1.0), &wall, band())
            .unwrap_or_else(|e| panic!("{metres:e} m either side: {e:?}"));
        let off = gap(&wall, &image, &carrier, (0.0, 1.0));
        assert!(
            off <= band().zero(),
            "{metres:e} m either side: {off:e} m off"
        );
        let us = [0.0, 1.0].map(|t| image.eval(t).x);
        let past = us.iter().any(|&u| !(0.0..=1.0).contains(&u));
        assert!(past == crosses, "{metres:e} m either side: ends at {us:?}");
    }
}

/// The row of an image named by hand, on the wall it lies on.
#[test]
fn the_derived_image_is_a_row_by_the_stated_door_too() {
    let (_, span, _, _) = ACROSS[2];
    let (carrier, wall) = (section((0.2, 0.1), span), tube());
    let image = carrier_image(&carrier, span, &wall, band()).unwrap();
    PcurveCache::certify_stated_image(
        &Pcurve::General(Arc::new(image.clone())),
        span,
        &carrier,
        &Surface::Nurbs(Arc::new(wall.clone())),
        band(),
        Some(FittedLane::<f64>::certified()),
    )
    .unwrap();
    // The same image a lap on is no row: the placed copy is the derived one.
    let lap = image.map_points(|p| Point2::new(p.x + 1.0, p.y));
    let moved = PcurveCache::certify_stated_image(
        &Pcurve::General(Arc::new(lap)),
        span,
        &carrier,
        &Surface::Nurbs(Arc::new(wall)),
        band(),
        Some(FittedLane::<f64>::certified()),
    );
    assert!(moved.is_err());
}
/// **A crossing breaks the image though the unbroken one holds the wall**
/// (C2). Beside this wall's seam, the middle of a square tube's side, the
/// chart is one affine map, so a straight carrier's image is straight
/// through it and misses nothing: the break is the seam's, not a miss's.
///
/// *Breaks if* a seam is broken at only where a span misses.
#[test]
fn a_crossing_is_broken_at_where_nothing_misses() {
    let ring = [
        (0, 0.0),
        (1, 1.0),
        (-1, 1.0),
        (-1, -1.0),
        (1, -1.0),
        (0, 0.0),
    ];
    let ring = ring.map(|(x, y)| (if x == 0 { 1.0 } else { f64::from(x) }, y));
    let wall = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.125, 0.375, 0.625, 0.875, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        ring.iter()
            .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
            .collect(),
        vec![1.0; 12],
    )
    .unwrap();
    // The second's crossing falls on a foot of the unbroken chain.
    for (from, to) in [(0.96, 0.05), (0.97, 0.05), (0.95, 0.05)] {
        let (a, b) = (wall.eval(from, 0.3), wall.eval(to, 0.6));
        let reach = (b - a).norm();
        let carrier = Curve3::line(a, geom::stated_direction((b - a) / reach));
        let image = carrier_image(&carrier, (0.0, reach), &wall, band()).unwrap();
        let breaks = seam_breaks(&image);
        assert!(breaks.len() == 1, "from {from}: broken at {breaks:?}");
        let off = gap(&wall, &image, &carrier, (0.0, reach));
        assert!(off <= band().zero(), "from {from}: {off:e} m off");
    }
}

/// **An image is placed by the middle of its edge, not of its carrier**
/// (C4): an edge on the last part of a carrier that crosses the seam before
/// it is in the knot domain, and the carrier's start is a lap below.
///
/// *Breaks if* the copy is the one the path was entered on.
#[test]
fn an_image_is_placed_by_its_edge() {
    let wall = tube();
    let carrier = section((0.2, 0.1), (0.1, 1.4));
    for (span, lap) in [((1.1, 1.3), -1.0), ((0.4, 0.8), 0.0), ((0.7, 1.4), -1.0)] {
        let image = carrier_image(&carrier, span, &wall, band()).unwrap();
        let middle = 0.5 * (span.0 + span.1);
        let u = image.eval(middle).x;
        assert!(
            (u - middle - lap).abs() < 1e-5,
            "over {span:?} the middle is at u = {u}"
        );
        minted(FittedLane::<f64>::certified(), &carrier, span, &wall).unwrap();
    }
}

/// **An edge along one seam and across another stays on the first's line**
/// (C4): one that wanders a rounding either side of `v`'s seam while it
/// crosses `u`'s has every point of its image on the one line.
///
/// *Breaks if* a stretch past a seam by less than the image's share of the
/// band is not put on the line.
#[test]
fn an_edge_along_one_seam_and_across_another_stays_on_the_line() {
    let wall = doughnut();
    for off in [0.0, 1e-3 * band().zero()] {
        let carrier = on_wall(&wall, (0.9, -off), (1.1, off));
        let image = carrier_image(&carrier, (0.0, 1.0), &wall, band()).unwrap();
        let line = image.control()[0].y;
        assert!(
            (line == 0.0 || line == 1.0) && image.control().iter().all(|p| p.y == line),
            "{off:e} either side: {:?}",
            image.control()
        );
    }
}

/// **An image is cut for limb 3 where it crosses a seam, and laid in the
/// knot rectangle** ([`between_seams`]): one piece a lap, on the image's own
/// parameter, each the image a whole number of laps back; an image that
/// stays in the rectangle, on its side included, is not cut. On two charts
/// both images are cut at either one's crossings.
///
/// *Breaks if* a crossing is not cut at, a piece is left where it is, or an
/// image in the rectangle is cut.
#[test]
fn an_image_is_cut_at_its_seams_and_laid_in_the_rectangle() {
    let (wall, both) = (tube(), doughnut());
    for (name, wall, a, b, pieces) in [
        ("inside", &wall, (0.1, 0.2), (0.9, 0.8), 1),
        ("from a side to a side", &wall, (0.0, 0.2), (1.0, 0.8), 1),
        ("once", &wall, (0.6, 0.2), (1.1, 0.8), 2),
        ("once, down", &wall, (0.3, 0.2), (-0.1, 0.8), 2),
        ("a lap on", &wall, (1.2, 0.2), (1.7, 0.8), 1),
        ("three times", &wall, (-0.3, 0.2), (2.2, 0.8), 4),
        ("v too, apart", &both, (0.9, 0.8), (1.2, 1.3), 3),
        ("v too, at one point", &both, (0.9, 0.9), (1.1, 1.1), 2),
    ] {
        let image = line(a, b);
        let laid = between_seams([(wall, &image, NetClosure::of(wall, band()))], band()).unwrap();
        let out = [a.0, a.1, b.0, b.1]
            .iter()
            .any(|x| !(0.0..=1.0).contains(x));
        assert_eq!(laid.is_some(), out, "{name}");
        let laid = laid.unwrap_or_else(|| vec![[image.clone()]]);
        assert_eq!(laid.len(), pieces, "{name}");
        let mut from = 0.0;
        for [piece] in &laid {
            let (lo, hi) = piece.domain();
            assert_eq!(lo, from, "{name}: the pieces follow on");
            from = hi;
            for i in 0..=8 {
                let t = lo + (hi - lo) * f64::from(i) / 8.0;
                let (p, q) = (piece.eval(t), image.eval(t));
                for (p, q) in [(p.x, q.x), (p.y, q.y)] {
                    let laps = q - p;
                    assert!(
                        (0.0..=1.0).contains(&p) && (laps - laps.round()).abs() < 1e-12,
                        "{name}: {p} of {q} at {t}"
                    );
                }
            }
        }
        assert_eq!(from, 1.0, "{name}: to the image's end");
    }
    let (over, inside) = (line((0.6, 0.2), (1.1, 0.8)), line((0.1, 0.1), (0.9, 0.9)));
    let laid = between_seams(
        [
            (&wall, &over, NetClosure::of(&wall, band())),
            (&both, &inside, NetClosure::of(&both, band())),
        ],
        band(),
    )
    .unwrap();
    let laid = laid.unwrap();
    assert!(laid.len() == 2 && laid.iter().all(|[a, b]| a.domain() == b.domain()));
}

/// **Limb 3 across a seam answers for every piece** (C2.3): the tube has a
/// box on each lap, and its least crossing angle is the least of the
/// pieces', whichever holds it.
///
/// *Breaks if* a piece's clearance stands for the whole image's.
#[test]
fn a_tube_across_a_seam_has_the_least_angle_of_its_pieces() {
    for (tilt, shallow_first) in [((0.4, 0.2), false), ((0.3, -0.3), true)] {
        let read = |span| {
            at_rest!(f64, section(tilt, span), span, tilt, tube())
                .unwrap_or_else(|e| panic!("{tilt:?} over {span:?}: {e:?}"))
        };
        let (whole, first, last) = (read((0.8, 1.1)), read((0.8, 1.0)), read((1.0, 1.1)));
        assert_eq!(whole.tube_boxes, 2, "{tilt:?}: a box a lap");
        let [least, other] = if shallow_first {
            [&first, &last]
        } else {
            [&last, &first]
        }
        .map(|l| l.tube_transversality);
        let got = whole.tube_transversality;
        assert!(
            least < 0.5 * other && (got - least).abs() < 1e-9,
            "{tilt:?}: {got} of {least} and {other}"
        );
    }
}

/// **A later piece's neighbourhood decides the rung** (C2.3): the edge
/// crosses the seam of a creased wall and ends beside the crease at the
/// origin, whose other leg stands close by. The tube that is one arc there
/// is half as wide as the one that is over the edge's first lap alone.
///
/// *Breaks if* limb 3 reads the first piece only.
#[test]
fn a_piece_past_the_seam_narrows_the_tube() {
    let ring = [
        (0.15, 0.45),
        (0.3, 0.9),
        (0.3, 2.0),
        (-2.0, 2.0),
        (-2.0, -2.0),
        (0.3, -2.0),
        (0.3, -0.9),
        (0.0, 0.0),
        (0.15, 0.45),
    ];
    let mut knots = vec![0.0];
    knots.extend((0..=8).map(|k| f64::from(k) / 8.0));
    knots.push(1.0);
    let wall = NurbsSurface::new(
        KnotVector::clamped(knots, 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        ring.iter()
            .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
            .collect(),
        vec![1.0; 18],
    )
    .unwrap();
    // The locus `(0.3s, 0.9s, 0.1 + 1.2s)`, run from high `s` to low.
    let run = Vec3::new(0.3, 0.9, 1.2);
    let foot = Point3::new(0.0, 0.0, 0.1);
    let carrier = Curve3::line(foot, geom::stated_direction(run / -run.norm()));
    let unit = |v: Vec3<f64>| v / v.norm();
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            foot,
            unit(Vec3::new(-4.0, 0.0, 1.0)),
            unit(Vec3::new(1.0, 0.0, 4.0)),
        ),
    };
    let read = |from: f64, to: f64| {
        let limbs = plane_nurbs_limbs(
            &carrier,
            (-from * run.norm(), -to * run.norm()),
            &plane,
            &wall,
            geom_core::test_support::fixture_lever(1.0),
            band(),
        )
        .unwrap_or_else(|e| panic!("from {from} to {to}: {e:?}"));
        match limbs.tube {
            crate::ssi::SsiTube::Chart { rung, .. } => (rung, limbs.tube_boxes),
            other => panic!("from {from} to {to}: {other:?}"),
        }
    };
    // The seam is at `s = 0.5`.
    let (first, last, whole) = (read(0.6, 0.5), read(0.5, 0.01), read(0.6, 0.01));
    assert_eq!((first.0, last.0, whole.0), (0.125, 0.0625, 0.0625));
    assert_eq!(whole.1, last.1 + 1, "a box more, for the first lap's piece");
}
