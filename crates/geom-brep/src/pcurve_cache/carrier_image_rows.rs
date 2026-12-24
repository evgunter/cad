//! **The mint's `General` image is the carrier's one image on its wall**
//! (C2, [`crate::carrier_image`]): the wall's foot path interpolated on
//! the carrier's own knots, refined by knot insertion only where its
//! measured miss asks. A refusal of the image the mint produced is the
//! lane's gap ([`super::minted_refusal`]), never a tolerance offer.
//!
//! - A curved spline carrier, the rational one-span arc of a ring's
//!   circle on that ring, and a line on a flat wall whose `v` is not
//!   affine in height (control rows at `z = 0, 0.1, 1`) bend on their
//!   walls and take knots past their chains: each certifies at `f64` and
//!   at `Interval`.
//! - A line and a degree-1 spline on a flat bilinear wall follow their
//!   chains' images and keep them. Nor does a line a few ε off that wall
//!   take a knot: the image's miss is read on the wall, against the foot
//!   path, and the carrier's standoff from the wall is no part of it.
//! - The threshold: a line on the uneven wall whose chain misses by 0.6
//!   of the image's share of the band keeps its chain, one at 1.6 of it
//!   takes a knot.
//! - A miss beside a standoff across the wall takes a knot where it
//!   passes the image's share of the band, whatever the standoff: the
//!   miss is read on the wall, the standoff apart from it.
//! - A carrier's knots are the image's: a polyline's corner is a break
//!   of its cubic image, a carrier above cubic is imaged at its own
//!   degree, and a periodic carrier on its clamped view's knots.
//! - The foot path: it reads a closed wall's seam from the side it runs
//!   on, stays on the sheet of a folded wall it started on, and where it
//!   crosses a wall's knot line the image breaks with its foot on the
//!   line, at any fraction of the span.
//! - The entry and the band: a carrier off its wall, two sheets within
//!   the band, a seam crossed, a side overrun within the band and past
//!   it, a crease under the carrier, and what each lane's refusal
//!   carries of them.
//! - A pair's image is the single image refined onto the union of the
//!   two charts' knots, and the image is one per scalar.

use crate::carrier_image::WallFoot;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Decide, Interval, Point3, Vec3};

use super::spline_door_rows::band;
use super::{LaneGap, PcurveCertifyError};
use crate::FittedLane;
use crate::carrier_image::IMAGE_DEGREE;
use crate::recourse::Reading;
use geom::test_support::walls::{
    apex_wall, closed_wall, folded_wall, tent_wall, valley_over_floor,
};

/// The unit cylinder over `z ∈ [−½, ½]` through `1.2` rad from `x̂`, in
/// two rational quadratic sub-arcs: its `u = ½` knot line is the joint.
fn ring_wall() -> NurbsSurface<f64> {
    let h = 0.6_f64;
    let mut ku = vec![0.0; 3];
    ku.extend([0.5; 2]);
    ku.extend([1.0; 3]);
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for j in 0..=4 {
        let theta = f64::from(j) * h / 2.0;
        let (reach, w) = if j % 2 == 1 {
            (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
        } else {
            (1.0, 1.0)
        };
        for z in [-0.5, 0.5] {
            control.push(Point3::new(reach * theta.cos(), reach * theta.sin(), z));
            weights.push(w);
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// The ring's circle at `z = 0` through its whole `1.2` rad, as the
/// rational one-span quadratic arc: a spline carrier that bends.
fn ring_arc() -> Curve3<f64> {
    let h = 0.6_f64;
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, h.tan(), 0.0),
                Point3::new((2.0 * h).cos(), (2.0 * h).sin(), 0.0),
            ],
            vec![1.0, h.cos(), 1.0],
        )
        .unwrap(),
    ))
}

/// The plane `y = 0` over `x ∈ [0, 1]`, its `v` quadratic in height:
/// control rows at `z = 0, 0.1, 1`, so `z(v) = 0.2v − 0.1v² + … ` is
/// not affine and a straight line's feet bend in the chart.
fn uneven_wall() -> NurbsSurface<f64> {
    let mut control = Vec::new();
    for x in [0.0, 1.0] {
        for z in [0.0, 0.1, 1.0] {
            control.push(Point3::new(x, 0.0, z));
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        control,
        vec![1.0; 6],
    )
    .unwrap()
}

/// A diagonal line across [`uneven_wall`], over `t ∈ [0, 1.2]`.
fn uneven_line() -> Curve3<f64> {
    let r = core::f64::consts::FRAC_1_SQRT_2;
    Curve3::line(
        Point3::new(0.05, 0.0, 0.05),
        geom::stated_direction(Vec3::new(r, 0.0, r)),
    )
}

/// The plane `y = 0` over `[0, 1]²` as a bilinear wall: its chart is
/// affine, so every line's feet are straight in it.
fn flat_wall() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    NurbsSurface::new(
        k(),
        k(),
        vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.0, 0.0, 1.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 1.0),
        ],
        vec![1.0; 4],
    )
    .unwrap()
}

/// What the mint does with `carrier` on `wall` over `span` at `T`: the
/// image `general_image_lane` derives, and its certificate's refusal as
/// the mint ends it ([`minted_refusal`]).
struct Minted {
    image: NurbsCurve2<f64>,
    certified: Result<(), PcurveCertifyError>,
}

/// Whether a mint's refusal is the band's undecided reading of the
/// image: its general lane escalated, or the chart foot's incidence
/// undecided.
fn undecided_in_band(e: &PcurveCertifyError) -> bool {
    matches!(
        e,
        PcurveCertifyError::Escalated {
            check: super::PcurveCheck::GeneralLane,
            ..
        } | PcurveCertifyError::Incidence(super::IncidenceRefusal(
            super::IncidenceShape::Undecided { .. }
        ))
    )
}

fn mint<T: geom_core::Certifies>(
    lane: FittedLane<T>,
    carrier: &Curve3<f64>,
    span: (f64, f64),
    wall: &NurbsSurface<f64>,
) -> Minted {
    let lift = |x: f64| T::from_f64(x);
    let carrier = carrier.fixture_at(geom_core::lift::Stated(lift));
    let wall = wall.fixture_at(lift);
    let (t0, t1) = (lift(span.0), lift(span.1));
    let image = lane
        .fit(&carrier, (t0, t1), &wall, band())
        .unwrap_or_else(|e| panic!("the producer images the carrier at {}: {e:?}", T::NAME));
    let surface = Surface::Nurbs(Arc::new(wall));
    let certified = lane
        .general_image(&carrier, (t0, t1), &surface, band())
        .map(|_| ());
    Minted { image, certified }
}

/// The control points of a closed form's chain: its 8 uniform spans at
/// the image's degree 3. Stated as numbers: a row that read the
/// function's constants would move with them.
const CLOSED_FORM_CHAIN: usize = 11;

/// A carrier whose feet bend on its wall takes knots past its chain of
/// `chain` control points. Where `certifies`, the image certifies;
/// anywhere else its refusal ends the lane's gap, "not yet"
/// ([`LaneGap::Image`], or the same check escalated in band), never a
/// tolerance offer.
fn bends_and_refines<T: Decide>(name: &str, minted: &Minted, chain: usize, certifies: bool) {
    if let Err(got) = &minted.certified {
        let ending = got.ending(Reading::Build);
        assert!(
            matches!(
                got,
                PcurveCertifyError::NoGeneralLane {
                    gap: LaneGap::Image,
                    ..
                } | PcurveCertifyError::Escalated {
                    check: super::PcurveCheck::GeneralLane,
                    ..
                }
            ) && ending.contains(geom_core::NOT_YET_ENDING)
                && !ending.contains("loosen"),
            "{name} at {}: a refused image is the lane's gap: {got:?} :: {ending}",
            T::NAME
        );
    }
    assert!(
        !certifies || minted.certified.is_ok(),
        "{name} at {}: the image certifies: {:?}",
        T::NAME,
        minted.certified
    );
    assert!(
        minted.image.degree() == IMAGE_DEGREE && minted.image.control().len() > chain,
        "{name} at {}: the feet bend, so the image takes knots past its chain of {chain} \
         (degree {}, {} control points)",
        T::NAME,
        minted.image.degree(),
        minted.image.control().len()
    );
}

fn the_bending_carriers_refine<T: geom_core::Certifies>(lane: FittedLane<T>) {
    // A one-span quadratic's chain at the image's degree: one cubic span.
    bends_and_refines::<T>(
        "the ring's spline arc",
        &mint::<T>(lane, &ring_arc(), (0.0, 1.0), &ring_wall()),
        IMAGE_DEGREE + 1,
        true,
    );
    // Below `ε = 1e-10` the hull over-reads the image's miss on this
    // stretched chart
    // (`a-climbed-general-image-on-a-stretched-chart-reads-its-hull-wide-at-fine-eps`),
    // which ends the lane's gap.
    bends_and_refines::<T>(
        "a line on the uneven wall",
        &mint::<T>(lane, &uneven_line(), (0.0, 1.2), &uneven_wall()),
        CLOSED_FORM_CHAIN,
        band().zero() >= 1e-10,
    );
}

#[test]
fn the_bending_carriers_refine_at_f64() {
    the_bending_carriers_refine(FittedLane::<f64>::certified());
}

#[test]
fn the_bending_carriers_refine_at_interval() {
    the_bending_carriers_refine(FittedLane::<Interval>::certified());
}

/// A carrier whose chain's image follows it keeps that chain, and
/// certifies.
fn straight_feet_keep_their_chain<T: geom_core::Certifies>(lane: FittedLane<T>) {
    let line = Curve3::line(
        Point3::new(0.1, 0.0, 0.2),
        geom::stated_direction(Vec3::new(0.6, 0.0, 0.8)),
    );
    let spline = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point3::new(0.1, 0.0, 0.2), Point3::new(0.7, 0.0, 1.0)],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    for (name, carrier, chain) in [
        ("the line", line, CLOSED_FORM_CHAIN),
        ("the degree-1 spline", spline, IMAGE_DEGREE + 1),
    ] {
        let minted = mint::<T>(lane, &carrier, (0.0, 1.0), &flat_wall());
        assert!(
            minted.image.control().len() == chain && minted.certified.is_ok(),
            "{name} at {}: its chain's image, certified (degree {}, {} control points): {:?}",
            T::NAME,
            minted.image.degree(),
            minted.image.control().len(),
            minted.certified
        );
    }
    // In band of the wall: its certificate is the incidence read's, but
    // its image is its chain's.
    let standoff = 3.0 * band().zero();
    let off = Curve3::line(
        Point3::new(0.1, standoff, 0.2),
        geom::stated_direction(Vec3::new(0.6, 0.0, 0.8)),
    );
    let image = lane
        .fit(
            &off.fixture_at(geom_core::lift::Stated(|x: f64| T::from_f64(x))),
            (T::from_f64(0.0), T::from_f64(1.0)),
            &flat_wall().fixture_at(|x: f64| T::from_f64(x)),
            band(),
        )
        .unwrap();
    assert!(
        image.control().len() == CLOSED_FORM_CHAIN,
        "a line {standoff:e} m off the wall at {}: its standoff is no bend (degree {}, {} \
         control points)",
        T::NAME,
        image.degree(),
        image.control().len()
    );
}

#[test]
fn straight_feet_keep_their_chain_at_f64() {
    straight_feet_keep_their_chain(FittedLane::<f64>::certified());
}

#[test]
fn straight_feet_keep_their_chain_at_interval() {
    straight_feet_keep_their_chain(FittedLane::<Interval>::certified());
}

/// The largest miss of the chain's image of `carrier` on `wall` over
/// `(0, l)`, midway between its feet and net of the standoff its feet
/// carry, as the producer reads it, at `f64`: the image taken under a
/// band too wide for any miss to ask a knot.
fn chain_miss(carrier: &Curve3<f64>, l: f64, wall: &NurbsSurface<f64>) -> f64 {
    let wide = geom_core::Band::new(1e3, 2e3).unwrap();
    let image = FittedLane::<f64>::certified()
        .fit(carrier, (0.0, l), wall, wide)
        .unwrap();
    assert_eq!(
        image.control().len(),
        CLOSED_FORM_CHAIN,
        "a band of a kilometre keeps the chain"
    );
    let gap = |t: f64| {
        let p = image.eval(t);
        wall.eval(p.x, p.y) - carrier.eval(t)
    };
    // The chain's feet: the Greville abscissae of its uniform cubic knots.
    let n = 8_usize;
    let knot = |i: isize| (i.clamp(0, n as isize) as f64) / n as f64;
    let nodes: Vec<f64> = (0..CLOSED_FORM_CHAIN as isize)
        .map(|j| l * (knot(j - 2) + knot(j - 1) + knot(j)) / 3.0)
        .collect();
    nodes
        .windows(2)
        .map(|w| (gap(0.5 * (w[0] + w[1])) - (gap(w[0]) + gap(w[1])) * 0.5).norm())
        .fold(0.0, f64::max)
}

/// The length of [`uneven_line`] whose chain's miss is `share` of the
/// band: the miss grows as the fourth power of the length, read again
/// until it lands within 2% of the share.
fn uneven_line_at(share: f64) -> f64 {
    let target = share * band().zero();
    let mut l = 0.3_f64;
    for _ in 0..12 {
        let miss = chain_miss(&uneven_line(), l, &uneven_wall());
        if (miss / target - 1.0).abs() <= 0.02 {
            return l;
        }
        l *= (target / miss).powf(0.25);
    }
    panic!("no length of the uneven line reads {share} of the band");
}

/// **The threshold**: the image keeps its chain where the chain's miss
/// is within `IMAGE_MISS` of the band. A line on the uneven wall whose
/// miss is 0.6 of that share keeps its chain, and one at 1.6 of it takes
/// a knot: halving the share reds the first, doubling it the second.
fn the_threshold_is_the_images_share<T: geom_core::Certifies>(lane: FittedLane<T>) {
    // `IMAGE_MISS`, pinned here as a value: a row that read the constant
    // would move with it.
    let share = 1.0 / 16.0;
    for (r, refines) in [(0.6, false), (1.6, true)] {
        let l = uneven_line_at(r * share);
        let lift = |x: f64| T::from_f64(x);
        let image = lane
            .fit(
                &uneven_line().fixture_at(geom_core::lift::Stated(lift)),
                (lift(0.0), lift(l)),
                &uneven_wall().fixture_at(lift),
                band(),
            )
            .unwrap();
        assert!(
            (image.control().len() > CLOSED_FORM_CHAIN) == refines,
            "a line {l:e} m long whose chain's miss is {r} of the share at {}: takes a knot \
             {refines} (degree {}, {} control points)",
            T::NAME,
            image.degree(),
            image.control().len()
        );
    }
}

#[test]
fn the_threshold_is_the_images_share_at_f64() {
    the_threshold_is_the_images_share(FittedLane::<f64>::certified());
}

#[test]
fn the_threshold_is_the_images_share_at_interval() {
    the_threshold_is_the_images_share(FittedLane::<Interval>::certified());
}

/// **A miss beside a standoff takes a knot where it passes the image's
/// share of the band.** A line 0.9 ε off the uneven wall, across it,
/// whose chain misses its foot path by 0.3 ε along the wall. The miss is
/// read on the wall, between the image's point and the carrier's foot,
/// apart from the standoff; its allowance is the image's share of the
/// band (ε/16) whatever the standoff, and 0.3 ε is past it: the image
/// takes a knot.
///
/// Red against: the miss read as how far the carrier's distance from the
/// image's point exceeds its standoff, as norms
/// (`√(0.9² + 0.3²) − 0.9 ≈ 0.05` ε, under the share: the chain is
/// kept), and an allowance of half the standoff (0.45 ε).
fn a_miss_beside_a_standoff_takes_a_knot<T: geom_core::Certifies>(lane: FittedLane<T>) {
    let l = uneven_line_at(0.3);
    let r = core::f64::consts::FRAC_1_SQRT_2;
    let off = Curve3::line(
        Point3::new(0.05, 0.9 * band().zero(), 0.05),
        geom::stated_direction(Vec3::new(r, 0.0, r)),
    );
    let lift = |x: f64| T::from_f64(x);
    let image = lane
        .fit(
            &off.fixture_at(geom_core::lift::Stated(lift)),
            (lift(0.0), lift(l)),
            &uneven_wall().fixture_at(lift),
            band(),
        )
        .unwrap();
    assert!(
        image.control().len() > CLOSED_FORM_CHAIN,
        "a miss of 0.3 ε beside a standoff of 0.9 ε takes a knot at {} (degree {}, {} control \
         points)",
        T::NAME,
        image.degree(),
        image.control().len()
    );
}

#[test]
fn a_miss_beside_a_standoff_takes_a_knot_at_f64() {
    a_miss_beside_a_standoff_takes_a_knot(FittedLane::<f64>::certified());
}

#[test]
fn a_miss_beside_a_standoff_takes_a_knot_at_interval() {
    a_miss_beside_a_standoff_takes_a_knot(FittedLane::<Interval>::certified());
}

/// The largest distance between `carrier` and `wall`'s point at `image`
/// over `span`, at 65 samples.
fn image_gap(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    wall: &NurbsSurface<f64>,
    image: &NurbsCurve2<f64>,
) -> f64 {
    (0..=64)
        .map(|i| {
            let t = t0 + (t1 - t0) * f64::from(i) / 64.0;
            let p = image.eval(t);
            wall.eval(p.x, p.y).distance(carrier.eval(t))
        })
        .fold(0.0, f64::max)
}

/// The largest distance between `carrier` and `wall`'s point at `image` over
/// `span`, the image read in the cover of the wall's `u`, whose domain is
/// `[0, 1]`.
fn in_cover(
    wall: &NurbsSurface<f64>,
    image: &NurbsCurve2<f64>,
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
) -> f64 {
    (0..=256)
        .map(|i| {
            let t = t0 + (t1 - t0) * f64::from(i) / 256.0;
            let p = image.eval(t);
            let u = if (0.0..=1.0).contains(&p.x) {
                p.x
            } else {
                p.x.rem_euclid(1.0)
            };
            wall.eval(u, p.y).distance(carrier.eval(t))
        })
        .fold(0.0, f64::max)
}

/// **The foot path reads a closed wall's seam from the side it runs on**
/// (C2). The circle at `z = ½` of [`closed_wall`], whose seam ruling is
/// at azimuth 0:
///
/// - an arc from the seam toward positive azimuth starts at `u = 0`;
/// - the same arc run the other way round the axis leaves the seam
///   toward negative azimuth, and starts at `u = 1`, the same point of
///   the wall on the far side of its rectangle;
/// - an arc from azimuth −1 to the seam ends at `u = 1`.
///
/// Each image holds its carrier to the image's share of the band: the
/// path is entered at the middle of the arc, where the wall has one
/// chart point, and reaches the seam from inside. An arc across the seam is
/// `across_seam_rows`' own.
///
/// Red against: the first foot taken as the wall's nearest point to the
/// arc's start (the second arc starts at `u = 0`, stalls against the
/// rectangle's side and is refused), and each foot taken as the wall's
/// nearest point with no continuation (the third arc's last foot reads
/// `u = 0`).
#[test]
fn the_foot_path_reads_a_closed_walls_seam_from_the_side_it_runs_on() {
    let wall = closed_wall();
    let circle = |axis: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(0.0, 0.0, axis),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let lane = FittedLane::<f64>::certified();
    for (what, carrier, span, (u0, u1)) in [
        (
            "from the seam, up",
            circle(1.0),
            (0.0, 1.0),
            (Some(0.0), None),
        ),
        (
            "from the seam, down",
            circle(-1.0),
            (0.0, 1.0),
            (Some(1.0), None),
        ),
        ("to the seam", circle(1.0), (-1.0, 0.0), (None, Some(1.0))),
    ] {
        let image = lane
            .fit(&carrier, span, &wall, band())
            .unwrap_or_else(|e| panic!("{what}: the arc is imaged: {e:?}"));
        let gap = image_gap(&carrier, span, &wall, &image);
        assert!(
            gap <= band().zero(),
            "{what}: the image holds the arc: {gap:e} m"
        );
        for (end, t, want) in [("start", span.0, u0), ("end", span.1, u1)] {
            let u = image.eval(t).x;
            assert!(
                want.is_none_or(|w: f64| (u - w).abs() <= 1e-9),
                "{what}: its {end} reads the seam at u = {want:?}: {u}"
            );
        }
    }
}

/// **The foot path stays on the sheet of a folded wall its carrier lies
/// on** (C2). A carrier across the upper sheet of [`folded_wall`], from
/// `u = 0.8` back to `u = 0.55`: the wall's nearest point by the
/// projection's one seed lands on the lower sheet at its start and at
/// others of its points (the row's own check), and the image follows the
/// upper one, holding the carrier to the band.
///
/// Red against: the path entered at the foot the seed grid's nearest
/// point reaches (a foot `gap` below the carrier: the carrier reads off
/// the wall there), and each foot taken as the projection's with no
/// continuation.
#[test]
fn the_foot_path_stays_on_the_sheet_its_carrier_lies_on() {
    let gap = 0.02;
    let wall = folded_wall(gap);
    let at = |t: f64| wall.eval(0.8 - 0.25 * t, 0.3 + 0.5 * t);
    let points: Vec<Point3<f64>> = (0..=1024).map(|i| at(f64::from(i) / 1024.0)).collect();
    let carrier = Curve3::Nurbs(Arc::new(NurbsCurve3::interpolate(&points, 3).unwrap()));
    let jumps = (0..=64)
        .filter(|i| {
            let p = carrier.eval(f64::from(*i) / 64.0);
            wall.project(p)
                .best
                .is_some_and(|foot| foot.distance > 0.5 * gap)
        })
        .count();
    let start_jumps = wall
        .project(carrier.eval(0.0))
        .best
        .is_some_and(|foot| foot.distance > 0.5 * gap);
    assert!(
        jumps > 0 && start_jumps,
        "the fixture folds: the projection's own seed reads the lower sheet at the carrier's \
         start and at {jumps} of its points"
    );
    let image = FittedLane::<f64>::certified()
        .fit(&carrier, (0.0, 1.0), &wall, band())
        .unwrap_or_else(|e| panic!("the carrier is imaged: {e:?}"));
    let miss = image_gap(&carrier, (0.0, 1.0), &wall, &image);
    let lowest = (0..=64)
        .map(|i| image.eval(f64::from(i) / 64.0).x)
        .fold(f64::INFINITY, f64::min);
    // The carrier is a cubic through 1025 points of the upper sheet, so it
    // stands off that sheet between them: its distance from the sheet,
    // each foot followed from the chart point the carrier was drawn
    // through. The image holds it to that standoff and the band.
    let standoff = (0..=64)
        .map(|i| {
            let t = f64::from(i) / 64.0;
            wall.project_from_seed(carrier.eval(t), 0.8 - 0.25 * t, 0.3 + 0.5 * t)
                .best
                .map_or(f64::INFINITY, |foot| foot.distance)
        })
        .fold(0.0, f64::max);
    assert!(
        standoff < 1e-3 * gap,
        "the fixture: the carrier is {standoff:e} m off its own sheet, far under the gap"
    );
    assert!(
        miss <= (1.0 + 1.0 / 32.0) * standoff + band().zero() && lowest > 0.5,
        "the image stays on the upper sheet: {miss:e} m off the carrier, which stands \
         {standoff:e} m off that sheet, u down to {lowest}"
    );
}

/// [`ring_wall`]'s cylinder over `z ∈ [−½, 1]` with its sub-arcs' shared
/// knot at `u = 0.4`: the same wall, its chart's speed along `u` jumping
/// across that line.
fn split_ring_wall() -> NurbsSurface<f64> {
    let h = 0.6_f64;
    let mut ku = vec![0.0; 3];
    ku.extend([0.4; 2]);
    ku.extend([1.0; 3]);
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for j in 0..=4 {
        let theta = f64::from(j) * h / 2.0;
        let (reach, w) = if j % 2 == 1 {
            (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
        } else {
            (1.0, 1.0)
        };
        for z in [-0.5, 1.0] {
            control.push(Point3::new(reach * theta.cos(), reach * theta.sin(), z));
            weights.push(w);
        }
    }
    NurbsSurface::new(
        KnotVector::clamped(ku, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// **A foot where the path crosses a wall's knot line stands on the
/// line.** The circle at `z = 0` of [`split_ring_wall`] crosses the line
/// `u = 0.4` at `t = 0.6`, where the chart's speed jumps and the foot
/// path with it. The image breaks there, and its point at the break is
/// on the line to the bit, so the span on either side lies in one cell
/// of the wall, and the image certifies at every ε.
///
/// Red against: no break at a knot line (the image misses the path's
/// kink past its cap), and the break's foot left where Newton put it, an
/// ulp past the line, where the certificate's hull of the span before it
/// reads the next cell (refused at ε = 1e-12).
#[test]
fn a_foot_at_a_walls_knot_line_stands_on_the_line() {
    let wall = split_ring_wall();
    let carrier = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let minted = mint::<f64>(FittedLane::<f64>::certified(), &carrier, (0.0, 1.2), &wall);
    let at_the_line = minted.image.eval(0.6).x;
    assert!(
        at_the_line.to_bits() == 0.4_f64.to_bits(),
        "the image's point at the crossing is on the line u = 0.4: {at_the_line:e}"
    );
    assert!(
        minted.certified.is_ok(),
        "the image certifies: {:?}",
        minted.certified
    );
}

/// **A foot where the path crosses a knot line along `v` stands on the
/// line**: [`a_foot_at_a_walls_knot_line_stands_on_the_line`] on the
/// wall transposed, so the circle crosses `v = 0.4` at `t = 0.6`. The
/// image's point at the break is on the line to the bit and the image
/// certifies, at every ε.
///
/// Red against: a break snapped onto its knot line along `u` alone (the
/// point at the crossing an ulp off `v = 0.4`).
#[test]
fn a_foot_at_a_knot_line_along_v_stands_on_the_line() {
    let wall = split_ring_wall().transposed();
    let carrier = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let minted = mint::<f64>(FittedLane::<f64>::certified(), &carrier, (0.0, 1.2), &wall);
    let at_the_line = minted.image.eval(0.6).y;
    assert!(
        at_the_line.to_bits() == 0.4_f64.to_bits(),
        "the image's point at the crossing is on the line v = 0.4: {at_the_line:e}"
    );
    assert!(
        minted.certified.is_ok(),
        "the image certifies: {:?}",
        minted.certified
    );
}

/// The image's knots and control points, as bits.
fn bits(image: &NurbsCurve2<f64>) -> Vec<u64> {
    image
        .knot_values()
        .runs()
        .flat_map(|(k, m)| core::iter::repeat_n(k, m))
        .chain(image.control().iter().flat_map(|p| [p.x, p.y]))
        .map(f64::to_bits)
        .collect()
}

/// **A crossing at any fraction of the span stands on the line.** The
/// circle of [`split_ring_wall`] over 64 spans whose crossing of
/// `u = 0.4` falls at fractions that are no dyadic number: the break's
/// control point is on the line to the bit and the image certifies, at
/// every ε.
///
/// Red against: the break's Greville abscissa taken as the mean of its
/// three equal knots, which is not that knot for about one double in
/// six, so the foot there is not snapped onto the line (refused at
/// ε = 1e-12 on some of these spans).
#[test]
fn a_crossing_at_any_fraction_stands_on_the_line() {
    let wall = split_ring_wall();
    let carrier = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let mut spans: Vec<(f64, f64)> = (0..40).map(|i| (0.0, 0.8 + 0.01 * f64::from(i))).collect();
    spans.extend([
        (0.0, 0.7),
        (0.0, 1.05),
        (0.0, 1.15),
        (0.0, 0.75),
        (0.0, 0.66),
        (0.0, 0.62),
        (0.1, 1.2),
        (0.2, 1.2),
        (0.3, 1.2),
        (0.05, 1.1),
        (0.15, 0.95),
        (0.25, 1.0),
        (0.35, 0.75),
        (0.45, 1.2),
        (0.05, 0.65),
        (0.11, 0.99),
        (0.33, 0.77),
    ]);
    for span in spans {
        let minted = mint::<f64>(FittedLane::<f64>::certified(), &carrier, span, &wall);
        let runs: Vec<(f64, usize)> = minted.image.knot_values().runs().collect();
        let mut before = 0;
        let mut breaks = 0;
        for &(k, m) in &runs {
            before += m;
            if m < IMAGE_DEGREE || k <= span.0 || k >= span.1 {
                continue;
            }
            breaks += 1;
            // The control point whose abscissa is the break.
            let u = minted.image.control()[before - m - 1].x;
            assert!(
                u.to_bits() == 0.4_f64.to_bits(),
                "{span:?}: the break at t = {k} is on the line u = 0.4: off by {:e}",
                u - 0.4
            );
        }
        assert_eq!(breaks, 1, "{span:?}: one break, at the crossing: {runs:?}");
        assert!(
            minted.certified.is_ok(),
            "{span:?}: the image certifies: {:?}",
            minted.certified
        );
    }
}

/// **A carrier's knot keeps its continuity at the image's degree.** A
/// polyline's corner at `t = ½` is a break of its cubic image (the
/// knot at multiplicity 3, the carrier's 1 raised by the two degrees
/// the image stands above it), and on a flat wall the chain needs no
/// knot more: 7 control points, certified.
///
/// Red against: the carrier's knots taken at their own multiplicity
/// (the image is C² across the corner, misses it, and takes knots).
#[test]
fn a_polylines_corner_is_a_break_of_its_image() {
    let corner = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            vec![
                Point3::new(0.1, 0.0, 0.2),
                Point3::new(0.5, 0.0, 0.8),
                Point3::new(0.9, 0.0, 0.3),
            ],
            vec![1.0; 3],
        )
        .unwrap(),
    ));
    let minted = mint::<f64>(
        FittedLane::<f64>::certified(),
        &corner,
        (0.0, 1.0),
        &flat_wall(),
    );
    let runs: Vec<(f64, usize)> = minted.image.knot_values().runs().collect();
    assert!(
        runs.iter().any(|&(k, m)| k == 0.5 && m == 3),
        "the corner's knot is the image's break: {runs:?}"
    );
    assert!(
        minted.image.control().len() == 7 && minted.certified.is_ok(),
        "its chain and no knot more, certified: {} control points, {:?}",
        minted.image.control().len(),
        minted.certified
    );
}

/// **A carrier above cubic is imaged at its own degree.** A quintic
/// Bézier arc on the flat wall: the image is a quintic on the carrier's
/// one span, 6 control points, and certifies.
///
/// Red against: the image always cubic (a quintic's chain has no cubic
/// on its knots at the carrier's continuity, and the count is 4).
#[test]
fn a_carrier_above_cubic_is_imaged_at_its_own_degree() {
    let quintic = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(vec![0.0; 6].into_iter().chain(vec![1.0; 6]).collect(), 5).unwrap(),
            vec![
                Point3::new(0.1, 0.0, 0.2),
                Point3::new(0.2, 0.0, 0.7),
                Point3::new(0.4, 0.0, 0.9),
                Point3::new(0.6, 0.0, 0.1),
                Point3::new(0.8, 0.0, 0.4),
                Point3::new(0.9, 0.0, 0.8),
            ],
            vec![1.0; 6],
        )
        .unwrap(),
    ));
    let minted = mint::<f64>(
        FittedLane::<f64>::certified(),
        &quintic,
        (0.0, 1.0),
        &flat_wall(),
    );
    assert!(
        minted.image.degree() == 5 && minted.image.control().len() == 6,
        "the image is the carrier's degree on its span: degree {}, {} control points",
        minted.image.degree(),
        minted.image.control().len()
    );
    assert!(
        minted.certified.is_ok(),
        "the image certifies: {:?}",
        minted.certified
    );
}

/// **A periodic carrier is imaged on its own knots.** A closed cubic
/// through 12 points of a loop on the flat wall, over a span of its
/// period: the image's interior knots are the knots of the carrier's
/// clamped view over that span, which the edge certificate reads, and
/// the mint's image is rest's bit for bit.
///
/// Red against: a periodic carrier taken as a closed form (8 uniform
/// spans, none of them the carrier's).
#[test]
fn a_periodic_carriers_image_is_on_its_own_knots() {
    let points: Vec<Point3<f64>> = (0..12)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 12.0;
            Point3::new(
                0.5 + 0.3 * a.cos() + 0.05 * (2.0 * a).cos(),
                0.0,
                0.5 + 0.25 * a.sin(),
            )
        })
        .collect();
    let closed = geom::PeriodicNurbs3::interpolate(&points).unwrap();
    let period = closed.period();
    let span = (0.13 * period, 0.71 * period);
    let view = closed.clamped_view(span).unwrap();
    let own: Vec<u64> = view
        .knot_values()
        .runs()
        .map(|(k, _)| k)
        .filter(|k| *k > span.0 && *k < span.1)
        .map(f64::to_bits)
        .collect();
    assert!(
        own.len() >= 5,
        "the span holds knots of the carrier: {own:?}"
    );
    let carrier = Curve3::Periodic(Arc::new(closed));
    let wall = flat_wall();
    // The mint's producer alone: its certificate has no enclosure of a
    // periodic carrier, which is the pcurve door's gap and not the
    // image's.
    let minted = FittedLane::<f64>::certified()
        .fit(&carrier, span, &wall, band())
        .unwrap_or_else(|e| panic!("the mint images the carrier: {e:?}"));
    let knots: Vec<u64> = minted
        .knot_values()
        .runs()
        .map(|(k, _)| k)
        .filter(|k| *k > span.0 && *k < span.1)
        .map(f64::to_bits)
        .collect();
    assert!(
        knots == own,
        "the image's knots are the carrier's, to the bit, and a loop on a flat wall needs none \
         past them: {own:?} against {knots:?}"
    );
    let gap = image_gap(&carrier, span, &wall, &minted);
    assert!(
        gap <= band().zero(),
        "the image holds the carrier: {gap:e} m"
    );
    let rest = crate::edge_nurbs::chart_image(&carrier, span, (&wall, None), band(), |_, _| Ok(()))
        .unwrap_or_else(|e| panic!("rest images the carrier: {e:?}"));
    assert!(
        bits(&rest) == bits(&minted),
        "rest's image is the mint's, bit for bit"
    );
}

/// **A pair's image is the function's value refined onto the union of
/// knots.** The ring's arc imaged on [`ring_wall`] and on the plane
/// `z = 0` as a bilinear wall, each alone and then as a pair: the two
/// images of the pair share one list of knots, which holds every knot
/// of either single image, so the ring wall's image holds knots only
/// the plane's asked for. It is the same curve in the chart as the
/// single image to rounding, and not the same control points.
///
/// Red against: the pair's images not put on one list of knots (the
/// two lists differ, and the two-chart tube has no spans to pair).
#[test]
fn a_pairs_image_is_the_single_image_on_the_union_of_knots() {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let plane = NurbsSurface::new(
        k(),
        k(),
        vec![
            Point3::new(0.0, -0.2, 0.0),
            Point3::new(0.0, 1.2, 0.0),
            Point3::new(1.2, -0.2, 0.0),
            Point3::new(1.2, 1.2, 0.0),
        ],
        vec![1.0; 4],
    )
    .unwrap();
    let (carrier, ring, span) = (ring_arc(), ring_wall(), (0.0, 1.0));
    let alone = |wall| crate::carrier_image::carrier_image(&carrier, span, wall, band()).unwrap();
    let (alone_ring, alone_plane) = (alone(&ring), alone(&plane));
    let (beside_ring, beside_plane) =
        crate::carrier_image::carrier_images(&carrier, span, (&ring, &plane), band()).unwrap();
    let knots = |image: &NurbsCurve2<f64>| -> Vec<(u64, usize)> {
        image
            .knot_values()
            .runs()
            .map(|(k, m)| (k.to_bits(), m))
            .collect()
    };
    let union = knots(&beside_ring);
    assert!(
        union == knots(&beside_plane),
        "the pair's two images share one list of knots"
    );
    for (what, single) in [
        ("the ring wall's", &alone_ring),
        ("the plane's", &alone_plane),
    ] {
        assert!(
            knots(single)
                .iter()
                .all(|(k, m)| union.iter().any(|(q, n)| q == k && n >= m)),
            "{what} single image's knots are among the pair's"
        );
    }
    assert!(
        beside_ring.control().len() > alone_ring.control().len(),
        "the ring wall's image beside the plane holds knots the plane's asked for: {} control \
         points alone, {} beside",
        alone_ring.control().len(),
        beside_ring.control().len()
    );
    let apart = (0..=64)
        .map(|i| {
            let t = f64::from(i) / 64.0;
            alone_ring.eval(t).distance(beside_ring.eval(t))
        })
        .fold(0.0, f64::max);
    assert!(
        apart <= 1e-12,
        "the two are one curve in the chart: {apart:e} apart"
    );
}

/// **The image is one per scalar**: the function run at `f64` and at
/// `Interval` places the same carrier's feet through each scalar's own
/// reads, so the two images are the same curve in the chart to the
/// image's share of the band and need not hold the same knots. Rest
/// re-derives a trace's image bit for bit at the scalar the trace ran
/// at, which is what the parity rows pin.
#[test]
fn the_image_at_each_scalar_is_one_curve_to_the_band() {
    for (what, carrier, span, wall) in [
        ("the ring's arc", ring_arc(), (0.0, 1.0), ring_wall()),
        ("the uneven line", uneven_line(), (0.0, 1.2), uneven_wall()),
    ] {
        let at_f64 = crate::carrier_image::carrier_image(&carrier, span, &wall, band()).unwrap();
        let lift = |x: f64| <Interval as geom_core::Real>::from_f64(x);
        let at_interval = crate::carrier_image::carrier_image(
            &carrier.fixture_at(geom_core::lift::Stated(lift)),
            (lift(span.0), lift(span.1)),
            &wall.fixture_at(lift),
            band(),
        )
        .unwrap();
        let apart = (0..=64)
            .map(|i| {
                let t = span.0 + (span.1 - span.0) * f64::from(i) / 64.0;
                let (p, q) = (at_f64.eval(t), at_interval.eval(t));
                let on = |p: geom_core::Point2<f64>| wall.eval(p.x, p.y);
                on(p).distance(on(q))
            })
            .fold(0.0, f64::max);
        assert!(
            apart <= band().zero(),
            "{what}: the two scalars' images are {apart:e} m apart on the wall"
        );
    }
}

/// **An arc starting short of a seam is pressed against it while the
/// band holds it, and past the band is a crossing** (C2). The circle of
/// [`closed_wall`] from an azimuth short of the seam, through it and on
/// to 1 rad: the carrier's first point is on the far side of the seam,
/// where the wall's nearest point by any seed is at `u = 1`. The path is
/// entered at the arc's middle and followed back to its start, pressed
/// against the seam's side `u = 0` from where it lands on it.
///
/// - A start within the band's zero of the seam (from `1e-15` rad) is
///   imaged, the image held at `u = 0` and the carrier within the band of
///   it; within a tenth of the zero, within the zero.
/// - A start past the zero is the carrier crossing the seam, in the band
///   and past its far edge alike: its image runs past `u = 0` in the
///   cover, and certifies.
///
/// Red against: the path started at the wall's nearest point to the
/// carrier's start (`u = 1`: the path stalls against that side, and with
/// a share of the carrier's standoff allowed the image, 0.96 m off the
/// arc, came back `Ok`), and a path with no break where it lands on the
/// side (a start half the band's zero short of the seam
/// misses past the cap).
#[test]
fn an_arc_starting_short_of_a_seam_is_pressed_against_it_within_the_zero() {
    use crate::carrier_image::carrier_image;
    let wall = closed_wall();
    let circle = Curve3::circle(
        Point3::new(0.0, 0.0, 0.5),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let (zero, far) = (band().zero(), band().escalate());
    let within = [1e-15, 1e-14, 1e-13, 1e-12, 1e-11, 1e-10]
        .into_iter()
        .filter(|short| *short < 0.9 * zero)
        .chain([0.05, 0.5, 0.9].map(|k| k * zero));
    for short in within {
        let span = (-short, 1.0);
        let image = carrier_image(&circle, span, &wall, band())
            .unwrap_or_else(|e| panic!("an arc starting {short:e} rad short of the seam: {e:?}"));
        let gap = image_gap(&circle, span, &wall, &image);
        let start = image.eval(span.0).x;
        let held = if short <= 0.1 * zero { zero } else { far };
        assert!(
            gap <= held && start <= 1e-9,
            "an arc starting {short:e} rad short of the seam is held to the band from u = 0: \
             {gap:e} m off, starting at u = {start}"
        );
        // The image is not the certificate: at a coarse tolerance the
        // mint may read such a start as undecided.
        let minted = mint::<f64>(FittedLane::certified(), &circle, span, &wall).certified;
        assert!(
            minted.is_ok() || minted.as_ref().is_err_and(undecided_in_band),
            "an arc starting {short:e} rad short of the seam: {minted:?}"
        );
        if band().zero() == geom_core::tolerance::DEFAULT_EPS {
            assert!(
                minted.is_ok(),
                "an arc starting {short:e} rad short of the seam: {minted:?}"
            );
        }
    }
    for short in [1.1 * zero, 3.0 * zero, 1.1 * far, 100.0 * far] {
        let span = (-short, 1.0);
        let image = carrier_image(&circle, span, &wall, band())
            .unwrap_or_else(|e| panic!("an arc starting {short:e} rad before the seam: {e:?}"));
        let start = image.eval(span.0).x;
        assert!(
            start < 0.0 && in_cover(&wall, &image, &circle, span) <= band().zero(),
            "an arc starting {short:e} rad before the seam runs past it in the cover: from \
             u = {start}"
        );
        assert!(
            mint::<f64>(FittedLane::certified(), &circle, span, &wall)
                .certified
                .is_ok(),
            "and certifies: {short:e}"
        );
    }
}

/// **The path's entry is the carrier's own sheet however the far sheet's
/// chart is cut.** [`the_foot_path_stays_on_the_sheet_its_carrier_lies_on`]'s
/// carrier, on [`folded_wall`] with 50 to 400 knots inserted into the
/// lower sheet's stretch of `u` (the same surface): the seed grid is
/// then dense on the lower sheet and sparse on the upper, and every one
/// of its nearest points is the lower sheet's. The image is the upper
/// sheet's at every cut.
///
/// Red against: the entry taken from the seed grid's nearest points
/// (the image lies wholly on the lower sheet, 1.7e-2 m off the carrier,
/// and with a share of that standoff allowed it came back `Ok`).
#[test]
fn the_entry_is_the_carriers_sheet_however_the_far_sheet_is_cut() {
    let gap = 0.02;
    for dense in [50_u32, 100, 200, 400] {
        let add: Vec<f64> = (1..dense)
            .map(|i| 0.45 * f64::from(i) / f64::from(dense))
            .collect();
        let wall = folded_wall(gap).refine_knots_u(&add).unwrap();
        let at = |t: f64| wall.eval(0.8 - 0.25 * t, 0.3 + 0.5 * t);
        let points: Vec<Point3<f64>> = (0..=1024).map(|i| at(f64::from(i) / 1024.0)).collect();
        let carrier = Curve3::Nurbs(Arc::new(NurbsCurve3::interpolate(&points, 3).unwrap()));
        let image = FittedLane::<f64>::certified()
            .fit(&carrier, (0.0, 1.0), &wall, band())
            .unwrap_or_else(|e| panic!("{dense} cuts: the carrier is imaged: {e:?}"));
        let miss = image_gap(&carrier, (0.0, 1.0), &wall, &image);
        let lowest = (0..=64)
            .map(|i| image.eval(f64::from(i) / 64.0).x)
            .fold(f64::INFINITY, f64::min);
        assert!(
            miss <= band().escalate() && lowest > 0.5,
            "{dense} cuts: the image is the upper sheet's: {miss:e} m off the carrier, u down \
             to {lowest}"
        );
    }
}

/// **A carrier with no point of the wall within the band is refused as
/// off the wall, with where and how far** (C2). On [`flat_wall`]:
///
/// - a line a millimetre above the wall has no foot within the band at
///   the path's entry, the middle of its span, and is refused there
///   with that millimetre;
/// - a line in the wall that runs out across its side `x = 1` (an open
///   side: the wall does not close across it) is entered inside and
///   refused where its path leaves the band, just past the side, as
///   off the wall and not as crossing a closed side. The
///   refusal lists the chain's parameters past the side, and its
///   distance is the wall's where the path left the band, just past the
///   band's far edge.
///
/// Red against: a path whose feet are not held to the band (the second
/// line is not refused where it leaves the wall), a path entered at
/// its span's start (the first refusal names the start), and a distance
/// taken from the feet read past the first one off (0.3 m, the line's
/// end's).
#[test]
fn a_carrier_off_the_wall_is_refused_with_where_and_how_far() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let wall = flat_wall();
    let along_x =
        |from: Point3<f64>| Curve3::line(from, geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)));
    let above = carrier_image(
        &along_x(Point3::new(0.2, 1e-3, 0.5)),
        (0.0, 0.6),
        &wall,
        band(),
    );
    let Err(ImageRefusal::OffWall { t, distance, .. }) = above else {
        panic!("a line a millimetre above the wall is off it: {above:?}")
    };
    assert!(
        t == 0.3 && (distance - 1e-3).abs() <= 1e-12,
        "refused at the entry, the span's middle, with its distance: t = {t}, {distance:e} m"
    );
    let out = carrier_image(
        &along_x(Point3::new(0.2, 0.0, 0.5)),
        (0.0, 1.1),
        &wall,
        band(),
    );
    let Err(ImageRefusal::OffWall {
        t, distance, all, ..
    }) = out
    else {
        panic!("a line out across an open side is off the wall: {out:?}")
    };
    // The step that leaves the band is halved 16 deep, so the parameter
    // is past the side by no more than that share of the span.
    let past = t - 0.8;
    assert!(
        past > 0.0 && past <= 1.1 / 65536.0,
        "refused where the path leaves the band past the side: {past:e} m past it"
    );
    assert!(
        all.len() >= 2 && all.iter().all(|t| *t > 0.8) && (distance - past).abs() <= 1e-12,
        "every parameter listed is past the side, and the distance is the wall's where the \
         path left the band, not the line's end's: {all:?}, {distance:e} m"
    );
}

/// **Two sheets of a wall within the band of the carrier are an
/// ambiguous branch** (C2). [`folded_wall`] folded to a gap of the
/// band's far edge, and a carrier on its upper sheet: at the path's
/// entry the lower sheet stands within the band too, farther from the
/// upper than the band's zero (the row's own check, by the inversion),
/// so no one path is the carrier's and the image is refused as that.
///
/// Red against: an entry that takes the nearest of the feet it is
/// answered, or the first (the carrier is imaged on the upper sheet).
#[test]
fn two_sheets_within_the_band_are_an_ambiguous_branch() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let wall = folded_wall(band().escalate());
    let at = |t: f64| wall.eval(0.8 - 0.25 * t, 0.3 + 0.5 * t);
    let points: Vec<Point3<f64>> = (0..=1024).map(|i| at(f64::from(i) / 1024.0)).collect();
    let carrier = Curve3::Nurbs(Arc::new(NurbsCurve3::interpolate(&points, 3).unwrap()));
    let feet = wall
        .invert_within(
            carrier.eval(0.5),
            band().escalate(),
            crate::carrier_image::wall_foot(band(), WallFoot::Image),
        )
        .unwrap()
        .feet;
    let sheets = feet
        .iter()
        .flat_map(|a| feet.iter().map(move |b| a.foot.distance(b.foot)))
        .fold(0.0, f64::max);
    assert!(
        feet.len() == 2 && sheets > band().zero(),
        "the fixture folds within the band: {} feet at the entry, {sheets:e} m apart",
        feet.len()
    );
    let got = carrier_image(&carrier, (0.0, 1.0), &wall, band());
    let Err(ImageRefusal::AmbiguousBranch { t, apart }) = got else {
        panic!("two sheets within the band are no one path: {got:?}")
    };
    assert!(
        t == 0.5 && (apart - sheets).abs() <= 1e-3 * sheets,
        "refused at the entry with the sheets' distance: t = {t}, {apart:e} m"
    );
}

/// **A line overrunning an open side within the band is imaged to the
/// side, and past the band is off the wall** (C2). A line in
/// [`flat_wall`] from `x = 0.2` out past its side `x = 1`, along `x` and
/// on a diagonal: where it overruns the side by a tenth of the band's
/// zero up to 0.9 of its far edge, its path is pressed against the side
/// from where it lands, the image breaks there, and the carrier is
/// within the band of the image. Past the far edge it is off the wall
/// where it leaves the band, by a distance between the band's far edge
/// and its overrun. The mint certifies the image where the overrun is
/// inside the band's zero and is undecided where it is between the zero
/// and the far edge.
///
/// Red against: a path with no break where it lands on a side (an
/// overrun of half the band's zero to nine of them misses past the
/// cap), and a foot pressed against a side refused inside the band.
#[test]
fn a_line_overrunning_an_open_side_is_pressed_against_it_within_the_band() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let wall = flat_wall();
    let (zero, far) = (band().zero(), band().escalate());
    let lines = [
        (
            "along x",
            Vec3::new(1.0, 0.0, 0.0),
            Point3::new(0.2, 0.0, 0.5),
        ),
        (
            "diagonal",
            Vec3::new(1.0, 0.0, 0.5),
            Point3::new(0.2, 0.0, 0.3),
        ),
    ];
    for (name, along, from) in lines {
        let line = Curve3::line(from, geom::stated_direction(along * (1.0 / along.norm())));
        // The line's length to the side, and its speed across it.
        let (reach, across) = (0.8 * along.norm(), 1.0 / along.norm());
        for over in [
            0.1 * zero,
            0.5 * zero,
            zero,
            3.0 * zero,
            0.5 * far,
            0.9 * far,
        ] {
            let span = (0.0, reach + over / across);
            let image = carrier_image(&line, span, &wall, band())
                .unwrap_or_else(|e| panic!("{name}, {over:e} m past the side: {e:?}"));
            let gap = image_gap(&line, span, &wall, &image);
            let end = image.eval(span.1);
            assert!(
                gap <= far && end.x == 1.0,
                "{name}, {over:e} m past the side: the image ends on the side, the carrier \
                 within the band of it: {gap:e} m off, ending at u = {}",
                end.x
            );
            // The image is not the certificate. The mint certifies the
            // overrun inside the band's zero and refuses, undecided, the
            // one between the zero and the far edge, as it did before
            // the image held such a carrier: the band reads the
            // carrier's end as neither on the wall nor off it.
            let minted = mint::<f64>(FittedLane::certified(), &line, span, &wall).certified;
            let undecided = minted.as_ref().is_err_and(undecided_in_band);
            assert!(
                if over > zero {
                    undecided
                } else {
                    minted.is_ok() || undecided
                },
                "{name}, {over:e} m past the side: the mint certifies inside the zero and \
                 is undecided past it: {minted:?}"
            );
            if over < zero && band().zero() == geom_core::tolerance::DEFAULT_EPS {
                assert!(
                    minted.is_ok(),
                    "{name}, {over:e} m past the side: {minted:?}"
                );
            }
        }
        for over in [1.1 * far, 2.0 * far, 100.0 * far] {
            let span = (0.0, reach + over / across);
            let got = carrier_image(&line, span, &wall, band());
            let Err(ImageRefusal::OffWall { t, distance, .. }) = got else {
                panic!("{name}, {over:e} m past the side, is off the wall: {got:?}")
            };
            assert!(
                t > reach && distance >= far && distance <= over + 1e-15,
                "{name}, {over:e} m past the side: refused past it at the wall's distance \
                 there: t = {t}, {distance:e} m"
            );
        }
    }
}

/// **An image refined where its path lands on a side breaks there, however
/// few rounds would have cleared it without** (`[failure]`: a cap decides
/// whether there is an answer, never which). The lines of
/// [`a_line_overrunning_an_open_side_is_pressed_against_it_within_the_band`],
/// at tolerances of a micrometre to a tenth of a millimetre and overruns
/// from a thousandth of the band's zero up to it: an image either keeps
/// its chain, its corner rounded within the share, or holds a knot at its
/// degree on the landing.
///
/// Red against: the break taken only by a second build, once the first has
/// spent its rounds. Halving to the middle clears these within a dozen or
/// two, on smooth spans crowded at the landing.
#[test]
fn an_image_refined_at_a_landing_breaks_there_in_the_round_that_misses() {
    use crate::carrier_image::carrier_image;
    let wall = flat_wall();
    let (mut kept, mut broken) = (0, 0);
    // The least image that refines: its chain and the one break.
    let mut least = usize::MAX;
    for eps in [1e-6, 1e-5, 1e-4] {
        let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
        for (along, from) in [
            (Vec3::new(1.0, 0.0, 0.0), Point3::new(0.2, 0.0, 0.5)),
            (Vec3::new(1.0, 0.0, 0.5), Point3::new(0.2, 0.0, 0.3)),
        ] {
            let line = Curve3::line(from, geom::stated_direction(along * (1.0 / along.norm())));
            let (reach, across) = (0.8 * along.norm(), 1.0 / along.norm());
            for step in 0..=6 {
                let over = 10.0_f64.powf(-3.0 + 0.5 * f64::from(step)) * band.zero();
                let span = (0.0, reach + over / across);
                let image = carrier_image(&line, span, &wall, band)
                    .unwrap_or_else(|e| panic!("{over:e} m past the side: {e:?}"));
                if image.control().len() <= CLOSED_FORM_CHAIN {
                    kept += 1;
                    continue;
                }
                broken += 1;
                least = least.min(image.control().len());
                let knots = image.knot_values();
                let whole = knots
                    .runs()
                    .filter(|&(k, m)| k > span.0 && k < span.1 && m == image.degree())
                    .any(|(k, _)| (k - reach).abs() <= 1e-9 * reach);
                assert!(
                    whole,
                    "at ε = {eps:e}, {over:e} m past the side: refined to {} control points \
                     with no break at the landing, {reach}: {knots:?}",
                    image.control().len()
                );
            }
        }
    }
    assert!(
        kept > 0 && broken > 0,
        "the ladder crosses the share: {kept} kept, {broken} broken"
    );
    // The break is the first knot such an image takes. One that waits a
    // round halves the span first, and has a control point more.
    assert_eq!(
        least,
        CLOSED_FORM_CHAIN + IMAGE_DEGREE,
        "the first miss at a landing is mended by the break alone"
    );
}

/// **A line along a seam is one image, on the side it runs on** (C2).
/// A ruling of [`closed_wall`] at an azimuth on the seam, and off it to
/// either side by lengths from far inside the band's zero to five of
/// them: at the path's entry the wall has two chart points within the
/// band, the ruling's own and the seam's far side, which are one stretch
/// of the wall and one foot. The image holds the line to the band.
///
/// Red against: the two sides of a seam read as two branches (a ruling
/// one to five zeros off the seam is an ambiguous branch), and a foot on
/// a closed side beside another read as a crossing (a ruling on the seam
/// is refused as crossing it).
#[test]
fn a_line_along_a_seam_is_one_image() {
    use crate::carrier_image::carrier_image;
    let wall = closed_wall();
    let zero = band().zero();
    let offsets = [
        0.0,
        1e-12,
        1e-10,
        1e-9,
        5e-9,
        0.5 * zero,
        2.0 * zero,
        5.0 * zero,
    ];
    for azimuth in offsets.into_iter().flat_map(|a| [a, -a]) {
        let line = Curve3::line(
            Point3::new(azimuth.cos(), azimuth.sin(), 0.1),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        );
        let span = (0.0, 0.8);
        let image = carrier_image(&line, span, &wall, band())
            .unwrap_or_else(|e| panic!("a ruling {azimuth:e} rad off the seam: {e:?}"));
        let gap = image_gap(&line, span, &wall, &image);
        assert!(
            gap <= band().zero(),
            "a ruling {azimuth:e} rad off the seam is held to the band: {gap:e} m off"
        );
    }
}

/// **A line touching a closed wall at its seam is off the wall, not a
/// crossing** (C2). The tangent to [`closed_wall`] at its seam's point,
/// touching at the middle of its span: either way from there it leaves
/// the wall, and no point of the wall is within the band of it.
///
/// Red against: a foot off the carrier on a closed side read as the
/// carrier crossing that side whether or not the wall is still under it.
#[test]
fn a_tangent_at_a_seam_is_off_the_wall() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let line = Curve3::line(
        Point3::new(1.0, 0.0, 0.5),
        geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
    );
    for span in [(-0.25, 0.25), (0.0, 0.25), (-0.25, 0.0)] {
        let got = carrier_image(&line, span, &closed_wall(), band());
        let Err(ImageRefusal::OffWall { distance, all, .. }) = got else {
            panic!("the tangent over {span:?} is off the wall: {got:?}")
        };
        assert!(
            distance >= band().escalate() && distance <= 0.25 && !all.is_empty(),
            "over {span:?}: {distance:e} m, at {all:?}"
        );
    }
}

/// **The band's door is what refuses a carrier leaving the wall, not how
/// finely a step is halved.** A line through [`flat_wall`] at a slant so
/// shallow that it is twice the band's far edge off the wall at each
/// end: it is off the wall.
///
/// Red against: a door a hundred times the band wide (the line is
/// imaged).
#[test]
fn a_line_leaving_the_band_by_twice_its_edge_is_off_the_wall() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let e = band().escalate();
    let length = (0.36_f64 + 16.0 * e * e).sqrt();
    let line = Curve3::line(
        Point3::new(0.2, -2.0 * e, 0.5),
        geom::stated_direction(Vec3::new(0.6, 4.0 * e, 0.0) * (1.0 / length)),
    );
    let got = carrier_image(&line, (0.0, length), &flat_wall(), band());
    let Err(ImageRefusal::OffWall { distance, .. }) = got else {
        panic!("a line two far edges off the wall at its ends: {got:?}")
    };
    assert!(
        distance >= e && distance <= 2.0 * e + 1e-15,
        "refused at the wall's distance where it left the band: {distance:e} m"
    );
}

/// A carrier across the upper sheet of `wall`, a [`folded_wall`], from
/// `u = 0.8` back to `u = 0.55`.
fn fold_carrier(wall: &NurbsSurface<f64>) -> Curve3<f64> {
    let at = |t: f64| wall.eval(0.8 - 0.25 * t, 0.3 + 0.5 * t);
    let points: Vec<Point3<f64>> = (0..=1024).map(|i| at(f64::from(i) / 1024.0)).collect();
    Curve3::Nurbs(Arc::new(NurbsCurve3::interpolate(&points, 3).unwrap()))
}

/// **The entry reads a second sheet as ambiguous within its radius and
/// its threshold, and not past them** (C2). [`fold_carrier`] on a wall
/// folded to twice the band's zero is an ambiguous branch: the sheets
/// are farther apart than the zero and nearer than the band's far edge.
/// On a wall folded to three far edges the lower sheet is past the
/// entry's radius, and the carrier is imaged on its own.
///
/// Red against: an ambiguity threshold of twice the zero or of half the
/// far edge (the first wall is imaged), and an entry radius of a hundred
/// far edges (the second is ambiguous).
#[test]
fn the_entry_reads_two_sheets_as_ambiguous_only_within_its_radius() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let near = folded_wall(2.0 * band().zero());
    let got = carrier_image(&fold_carrier(&near), (0.0, 1.0), &near, band());
    assert!(
        matches!(got, Err(ImageRefusal::AmbiguousBranch { .. })),
        "sheets twice the zero apart: {got:?}"
    );
    let far = folded_wall(3.0 * band().escalate());
    let carrier = fold_carrier(&far);
    let image = carrier_image(&carrier, (0.0, 1.0), &far, band())
        .unwrap_or_else(|e| panic!("the far sheet is past the entry's radius: {e:?}"));
    let gap = image_gap(&carrier, (0.0, 1.0), &far, &image);
    assert!(gap <= band().escalate(), "{gap:e} m off");
}

/// **An ambiguous branch ends where its ending says** (C2):
/// [`crate::AMBIGUOUS_BRANCH_ENDING`] names a tolerance whose band's far
/// edge is below the sheets' distance. On [`fold_carrier`]'s wall, whose
/// sheets stand the refusal's `apart` from each other at the entry, a
/// band whose far edge is a tenth above `apart` is still ambiguous,
/// though its zero is ten times finer than the sheets' distance; one
/// whose far edge is a tenth below it is not.
///
/// Red against: an ending that names a tolerance finer than the sheets'
/// distance (the first band is that, and refuses); an entry radius or an
/// ambiguity threshold that is not the band's far edge and zero.
#[test]
fn an_ambiguous_branch_ends_below_the_far_edge_its_ending_names() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let wall = folded_wall(5.0 * band().zero());
    let carrier = fold_carrier(&wall);
    let read = |far: f64| {
        let band = geom_core::Band::new(far / 10.0, far).unwrap();
        carrier_image(&carrier, (0.0, 1.0), &wall, band)
    };
    let Err(ImageRefusal::AmbiguousBranch { apart, .. }) =
        carrier_image(&carrier, (0.0, 1.0), &wall, band())
    else {
        panic!("sheets within the band's far edge are an ambiguous branch");
    };
    assert!(
        apart > band().zero() && apart < band().escalate(),
        "{apart:e} m apart"
    );
    let above = read(1.1 * apart);
    assert!(
        matches!(above, Err(ImageRefusal::AmbiguousBranch { .. })),
        "a far edge above the sheets' distance: {above:?}"
    );
    let below = read(0.9 * apart);
    assert!(
        below.is_ok(),
        "a far edge below the sheets' distance: one sheet within it, and its image: {below:?}"
    );
}

/// **A wall image's stop reads as one sentence**: no run of spaces in
/// what a refusal prints.
///
/// Red against: a literal broken across source lines without its
/// continuation.
#[test]
fn a_wall_image_stops_display_is_one_sentence() {
    for stop in [
        crate::WallImageStop::OffWall {
            t: 0.3,
            distance: 1e-3,
            margin: geom_core::MarginDiag::value(1e-3),
            every_sheet: true,
        },
        crate::WallImageStop::OffWall {
            t: 0.3,
            distance: 1e-3,
            margin: geom_core::MarginDiag::value(1e-3),
            every_sheet: false,
        },
        crate::WallImageStop::AmbiguousBranch {
            t: 0.5,
            apart: 7.8e-9,
        },
    ] {
        let said = stop.to_string();
        assert!(!said.contains("  "), "{said}");
    }
    assert!(!crate::AMBIGUOUS_BRANCH_ENDING.contains("  "));
}

/// **A crease of the wall within the band of the carrier's sheet is not
/// passed over** (C2). A line on the floor of [`valley_over_floor`],
/// under the valley's crease, which hangs twice the band's zero above
/// it: the crease is a point of another sheet within the band, a foot
/// the inversion does not read (it is stationary on neither panel) and
/// reports as unsettled. The image refuses as a foot not read, and on
/// the `1e-6` tolerance row as the ambiguous branch the crease owes; the
/// chart foot of the point refuses as unsettled, and on that row reads
/// feet on both the floor and the crease. It is not imaged on the floor
/// as though the floor were the wall's one sheet there. With the valley a
/// millimetre up, the line is imaged.
///
/// The crease is a second sheet within the band, so the refusal owed is
/// an ambiguous branch
/// (`work/sectarms/a-wall-image-refuses-a-carrier-along-a-crease-of-its-wall.md`).
///
/// Red against: an entry, or a chart foot, that reads the inversion's
/// feet and not what it left unsettled (the line is imaged, the point
/// has one foot).
#[test]
fn a_crease_within_the_band_of_the_carriers_sheet_is_not_passed_over() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let line = Curve3::line(
        Point3::new(0.5, 0.1, 0.0),
        geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
    );
    let span = (0.0, 0.8);
    let hung = valley_over_floor(2.0 * band().zero());
    let got = carrier_image(&line, span, &hung, band());
    let foot = crate::edge_nurbs::chart_foot(line.eval(0.4), &hung, band());
    let both_sheets = |feet: &[geom_core::Point2<f64>]| {
        feet.iter()
            .any(|f| (f.x - feet[0].x).abs() > 0.1 || (f.y - feet[0].y).abs() > 0.1)
    };
    // Each reading is keyed to its row, so the two swapping rows is red.
    if test_utils::kernel_limit::at_row(geom_core::Tol::witness().eps(), &[1e-6]) {
        assert!(
            matches!(got, Err(ImageRefusal::AmbiguousBranch { t, .. }) if t == 0.4),
            "a crease within the band over the entry, on the 1e-6 row: {got:?}"
        );
        assert!(
            matches!(&foot, Ok(feet) if both_sheets(feet)),
            "the chart foot of a point under the crease, on the 1e-6 row: {foot:?}"
        );
    } else {
        assert!(
            matches!(got, Err(ImageRefusal::Foot { t, .. }) if t == 0.4),
            "a crease within the band over the entry: {got:?}"
        );
        assert!(
            matches!(
                &foot,
                Err(crate::PlaneNurbsRefusal::FootPointInconclusive { .. })
            ),
            "the chart foot of a point under the crease: {foot:?}"
        );
    }
    let clear = valley_over_floor(1e-3);
    let image = carrier_image(&line, span, &clear, band())
        .unwrap_or_else(|e| panic!("the valley a millimetre up: {e:?}"));
    let gap = image_gap(&line, span, &clear, &image);
    assert!(gap <= band().zero(), "{gap:e} m off");
    let feet = crate::edge_nurbs::chart_foot(line.eval(0.4), &clear, band()).unwrap();
    assert_eq!(feet.len(), 1, "one foot under a valley a millimetre up");
}

/// The least distance from `p` to `wall` near the chart points of a
/// dense sweep of `u` at `p`'s own `v`: the nearest of 20001 samples,
/// settled by the projection from it. An upper bound on the wall's
/// distance, and the distance where the sweep's nearest sample is in the
/// nearest foot's basin.
fn swept_distance(wall: &NurbsSurface<f64>, p: Point3<f64>, v: f64) -> f64 {
    let (u, d) = (0..=20000)
        .map(|i| f64::from(i) / 20000.0)
        .map(|u| (u, wall.eval(u, v).distance(p)))
        .fold((0.0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
    wall.project_from_seed(p, u, v)
        .best
        .map_or(d, |foot| foot.distance.min(d))
}

/// **A refusal as off the wall carries the wall's distance, not a lost
/// path's** (C2). A carrier through 513 points of [`folded_wall`] round
/// its tip, folded to a micrometre and to two nanometres: the cubic
/// through them cuts the tip's corner, which is sharper than their
/// spacing. However the image answers, where it refuses the carrier as
/// off the wall the distance it carries is no more than the wall's
/// distance there by an independent sweep, and at every parameter it
/// lists the wall is farther than the band's zero.
///
/// Red against: the feet past the first one off the band followed from
/// it and the largest of their distances reported (0.99 m: the far end
/// of the other sheet).
#[test]
fn a_carrier_off_a_fold_tip_is_refused_at_the_walls_distance() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    for gap in [1e-6, 2e-9] {
        let wall = folded_wall(gap);
        let points: Vec<Point3<f64>> = (0..=512)
            .map(|i| wall.eval(0.1 + 0.8 * f64::from(i) / 512.0, 0.5))
            .collect();
        let carrier = Curve3::Nurbs(Arc::new(NurbsCurve3::interpolate(&points, 3).unwrap()));
        match carrier_image(&carrier, (0.0, 1.0), &wall, band()) {
            Ok(image) => {
                let off = image_gap(&carrier, (0.0, 1.0), &wall, &image);
                assert!(
                    off <= band().escalate(),
                    "gap {gap:e}: imaged {off:e} m off"
                );
            }
            Err(ImageRefusal::OffWall {
                t, distance, all, ..
            }) => {
                let truth = swept_distance(&wall, carrier.eval(t), 0.5);
                assert!(
                    distance <= truth * (1.0 + 1e-6) + 1e-12,
                    "gap {gap:e}: off the wall by {distance:e} m at t = {t}, where the wall \
                     is {truth:e} m away"
                );
                for at in all {
                    let truth = swept_distance(&wall, carrier.eval(at), 0.5);
                    assert!(
                        truth > band().zero(),
                        "gap {gap:e}: listed as off the wall at t = {at}, {truth:e} m from it"
                    );
                }
            }
            Err(ImageRefusal::AmbiguousBranch { .. } | ImageRefusal::Foot { .. }) => {}
            Err(e) => panic!("gap {gap:e}: {e:?}"),
        }
    }
}

/// **A carrier off its wall is refused at the wall's nearest foot's
/// distance, not at the foot a one-seed projection reaches** (C2). A
/// line a tenth of the gap above the upper sheet of [`folded_wall`],
/// on the side away from the lower one: the seed grid's projection of
/// its entry reads the lower sheet, several lifts away (the row's own
/// check), and the wall's distance is the upper sheet's, the lift.
///
/// Red against: the refusal carrying the distance of the foot the
/// projection reached, unrefined by the all-answers inversion.
#[test]
fn a_carrier_off_a_folded_wall_is_refused_at_its_nearest_sheets_distance() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let gap = 0.02;
    let lift = 0.1 * gap;
    let wall = folded_wall(gap);
    let on = wall.eval(0.8, 0.3);
    let line = Curve3::line(
        Point3::new(on.x, 0.2, on.z + lift),
        geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
    );
    let seeded = wall.project(line.eval(0.1)).best.unwrap().distance;
    assert!(
        seeded > 5.0 * lift,
        "the fixture: the seed grid's foot is on the far sheet, {seeded:e} m off"
    );
    let got = carrier_image(&line, (0.0, 0.2), &wall, band());
    let Err(ImageRefusal::OffWall { t, distance, .. }) = got else {
        panic!("a line off both sheets: {got:?}")
    };
    assert!(t == 0.1, "refused at its entry: {t}");
    assert!(
        distance <= lift && distance >= 0.9 * lift,
        "the upper sheet is {lift:e} m under it at most: {distance:e}"
    );
}

/// **A carrier along a crease of its wall, or through a collapsed side,
/// is refused as a foot not read: pinned as it reads** (C2,
/// `work/sectarms/a-wall-image-refuses-a-carrier-along-a-crease-of-its-wall.md`).
/// On [`tent_wall`], a line along the ridge is imaged where it lies on
/// the ridge exactly, and refused where it stands above the ridge. Its
/// foot is on the ridge, stationary on neither panel. A half of the
/// band's far edge above, the inversion does not read it. A twentieth
/// above, the carrier is within the band's zero of the ridge, which the
/// reading door reads as a foot on that alone
/// ([`crate::stopped_foot::foot`]): the path follows the ridge, and the
/// image still misses it at its cap. On the `1e-12` tolerance row the
/// entry's inversion leaves the ridge unsettled (the row reads it), and
/// the image refuses there as a foot not read, as a half above does. On
/// [`apex_wall`], a line from the
/// apex up the triangle's middle is refused beside the apex, where every
/// `v` is the one point.
///
/// Each of these carriers lies within the band of its wall and is owed
/// an image. The row holds the refusal to its type, so that the day it
/// is imaged the row says so.
#[test]
fn a_carrier_along_a_crease_or_through_an_apex_is_a_foot_not_read() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let e = band().escalate();
    let tent = tent_wall(0.1);
    let ridge = |lift: f64| {
        Curve3::line(
            Point3::new(0.5, 0.1, 0.1 + lift),
            geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
        )
    };
    let on = carrier_image(&ridge(0.0), (0.0, 0.8), &tent, band());
    assert!(on.is_ok(), "on the ridge: {on:?}");
    let within = carrier_image(&ridge(0.05 * e), (0.0, 0.8), &tent, band());
    // The entry's inversion: at 1e-12 it leaves the ridge unsettled, at
    // the other rows it settles and the path is followed to its cap.
    let entry = tent
        .invert_within(
            ridge(0.05 * e).eval(0.4),
            band().escalate(),
            crate::carrier_image::wall_foot(band(), WallFoot::Image),
        )
        .unwrap_or_else(|e| panic!("the entry's inversion answers: {e:?}"));
    if test_utils::kernel_limit::at_row(geom_core::Tol::witness().eps(), &[1e-12]) {
        assert!(
            !entry.unsettled.is_empty(),
            "the entry's inversion leaves the ridge unsettled"
        );
        assert!(
            matches!(within, Err(ImageRefusal::Foot { t, .. }) if t == 0.4),
            "a twentieth of the band's far edge above the ridge, its entry unsettled: {within:?}"
        );
    } else {
        assert!(
            entry.unsettled.is_empty(),
            "the entry's inversion settles: {entry:?}"
        );
        assert!(
            matches!(within, Err(ImageRefusal::Miss(_))),
            "a twentieth of the band's far edge above the ridge: {within:?}"
        );
    }
    let above = carrier_image(&ridge(0.5 * e), (0.0, 0.8), &tent, band());
    assert!(
        matches!(above, Err(ImageRefusal::Foot { .. })),
        "half the band's far edge above the ridge: {above:?}"
    );
    let up = Curve3::line(
        Point3::new(0.0, 0.0, 0.0),
        geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
    );
    let got = carrier_image(&up, (0.0, 0.9), &apex_wall(), band());
    assert!(
        matches!(got, Err(ImageRefusal::Foot { .. })),
        "from the apex: {got:?}"
    );
}

/// A closed cubic through 12 points of a loop in [`flat_wall`]'s plane,
/// centred at `x = centre`: inside the wall at `0.5`, and out across its
/// side `x = 0` round the middle of its period at `0.25`.
fn flat_loop(centre: f64) -> geom::PeriodicNurbs3<f64> {
    let points: Vec<Point3<f64>> = (0..12)
        .map(|i| {
            let a = core::f64::consts::TAU * f64::from(i) / 12.0;
            Point3::new(centre + 0.3 * a.cos(), 0.0, 0.5 + 0.25 * a.sin())
        })
        .collect();
    geom::PeriodicNurbs3::interpolate(&points).unwrap()
}

/// **A periodic carrier is entered at the middle of its period,
/// whichever interval of it is asked for** (C2). A loop in
/// [`flat_wall`], over a fifth of its period that does not hold the
/// period's middle: the path is entered at the middle, walked to the
/// interval and imaged there, the carrier within the band of it. The
/// same loop moved so that it runs out across the wall's side round the
/// middle of its period, over the same interval, which lies on the
/// wall: the entry is the carrier's, so it is refused as off the wall
/// there, at the period's middle.
///
/// Red against: the entry taken at the middle of the interval asked for
/// (the second loop is imaged over an interval of it, and two edges on
/// one loop enter at different points of it).
#[test]
fn a_periodic_carrier_is_entered_at_the_middle_of_its_period() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let wall = flat_wall();
    let inside = flat_loop(0.5);
    let period = inside.period();
    let span = (0.05 * period, 0.25 * period);
    let carrier = Curve3::Periodic(Arc::new(inside));
    let image = carrier_image(&carrier, span, &wall, band())
        .unwrap_or_else(|e| panic!("an interval short of the period's middle: {e:?}"));
    let gap = image_gap(&carrier, span, &wall, &image);
    assert!(gap <= band().zero(), "{gap:e} m off");
    let out = flat_loop(0.25);
    let period = out.period();
    let span = (0.05 * period, 0.25 * period);
    let carrier = Curve3::Periodic(Arc::new(out));
    assert!(
        (0..=16)
            .map(|i| carrier.eval(span.0 + (span.1 - span.0) * f64::from(i) / 16.0))
            .all(|p| p.x > 0.05 && p.x < 0.95 && p.z > 0.05 && p.z < 0.95),
        "the fixture: the interval asked for lies on the wall"
    );
    let got = carrier_image(&carrier, span, &wall, band());
    let Err(ImageRefusal::OffWall { t, .. }) = got else {
        panic!("a loop off the wall at the middle of its period: {got:?}")
    };
    assert!(
        t == 0.5 * period,
        "refused at the entry, the period's middle: t = {t} of a period of {period}"
    );
}

/// **A round that still misses at the cap is refused, whatever the miss
/// reads.** No span that can take a knot, the rounds spent, or the
/// knots: each is the cap. There a miss of half the band's zero, inside
/// the band and past the image's share of it, is refused in limb 2's
/// words.
///
/// These are the two functions that decide the cap; the carrier that
/// reaches it is [`a_path_with_more_corners_than_the_image_holds_knots_is_refused_inside_the_band`]'s.
#[test]
fn a_miss_at_the_cap_is_refused_inside_the_band() {
    use crate::carrier_image::{IMAGE_KNOTS, IMAGE_ROUNDS, ImageRefusal, at_cap, capped};
    assert!(capped(0, 3, 10), "no span can take a knot");
    assert!(capped(2, IMAGE_ROUNDS, 10), "the rounds are spent");
    assert!(capped(2, 3, IMAGE_KNOTS - 1), "the knots are spent");
    assert!(!capped(2, 3, IMAGE_KNOTS - 2), "a round within every cap");
    let refusal = at_cap(0.5 * band().zero(), band());
    assert!(
        matches!(
            refusal,
            ImageRefusal::Miss(
                crate::ssi::SsiError::CertificateLimb {
                    limb: crate::ssi::SsiLimb::ImageMiss,
                    ..
                } | crate::ssi::SsiError::CertificateEscalated {
                    limb: crate::ssi::SsiLimb::ImageMiss,
                    ..
                }
            )
        ),
        "{refusal:?}"
    );
}

/// **A path with more corners than the image holds knots is refused at
/// the cap, its miss inside the band** (C2). A flat wall of 4000 cells,
/// linear in `u`, whose control points stand alternately 0.45 of the
/// band's zero either side of even spacing: the wall is a plane, and its
/// chart turns a corner at every knot line. A line across 3200 of them
/// has a foot path with a corner at each, and a break at each is three
/// knots, more than the image holds ([`crate::carrier_image::IMAGE_KNOTS`]).
/// At the cap the image misses the path by less than the band's zero and
/// more than its share of it, and is refused in limb 2's words.
///
/// Red against: an image kept at the cap where its miss is within the
/// band.
#[test]
fn a_path_with_more_corners_than_the_image_holds_knots_is_refused_inside_the_band() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let cells = 4000_u32;
    let jitter = 0.45 * band().zero();
    let mut knots = vec![0.0];
    knots.extend((0..=cells).map(|i| f64::from(i) / f64::from(cells)));
    knots.push(1.0);
    let mut control = Vec::new();
    for i in 0..=cells {
        let side = if i % 2 == 0 { jitter } else { -jitter };
        let x = f64::from(i) / f64::from(cells) + if i == 0 || i == cells { 0.0 } else { side };
        control.extend([Point3::new(x, 0.0, 0.0), Point3::new(x, 0.0, 1.0)]);
    }
    let n = control.len();
    let wall = NurbsSurface::new(
        KnotVector::clamped(knots, 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; n],
    )
    .unwrap();
    // From off a knot line, so the entry at the middle is in a cell.
    let line = Curve3::line(
        Point3::new(0.1003, 0.0, 0.5),
        geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
    );
    let got = carrier_image(&line, (0.0, 0.8), &wall, band());
    let margin = match got {
        Err(ImageRefusal::Miss(crate::ssi::SsiError::CertificateLimb {
            limb: crate::ssi::SsiLimb::ImageMiss,
            margin,
        })) => margin,
        Err(ImageRefusal::Miss(crate::ssi::SsiError::CertificateEscalated {
            limb: crate::ssi::SsiLimb::ImageMiss,
            cause,
        })) => cause.margin,
        other => panic!(
            "refused at the cap on its miss: {:?}",
            other.map(|image| image.control().len())
        ),
    };
    let miss = geom_core::test_support::upper(margin);
    assert!(
        miss > band().zero() / 16.0 && miss <= band().zero(),
        "the miss at the cap is past the image's share and inside the band: {miss:e}"
    );
}

/// **Every lane's refusal carries where the image stopped and the
/// length it turned on** (C2). The mint's lane, rest's and the trace's,
/// each on a line a millimetre off [`flat_wall`] and [`fold_carrier`] on a
/// wall folded within the band: the carrier's parameter with the wall's
/// distance, or the sheets' distance. An ambiguous branch ends in the tolerance's
/// lever, not "not yet": it is the input at this tolerance, and no
/// feature is missing.
///
/// Red against: a lane that maps the refusal to a class named in words
/// (`Unsupported`, a fitted certificate ending "not yet"), with no
/// parameter and no length; a trace that turns a carrier off its wall
/// into limb 1's refusal (`CertificateLimb`), dropping where it stopped.
#[test]
fn every_lane_carries_where_an_image_stopped() {
    use crate::carrier_image::carrier_image;
    use crate::{PlaneNurbsRefusal, WallImageStop};
    let off = (
        Curve3::line(
            Point3::new(0.2, 1e-3, 0.5),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        ),
        (0.0, 0.6),
        flat_wall(),
    );
    let folded = folded_wall(band().escalate());
    let ambiguous = (fold_carrier(&folded), (0.0, 1.0), folded);
    let holds = |stop: WallImageStop, case: usize| match (case, stop) {
        (0, WallImageStop::OffWall { t, distance, .. }) => {
            t == 0.3 && (distance - 1e-3).abs() <= 1e-12
        }
        (1, WallImageStop::AmbiguousBranch { t, apart }) => {
            t == 0.5 && apart > band().zero() && apart <= band().escalate()
        }
        _ => false,
    };
    for (case, (carrier, span, wall)) in [off, ambiguous].into_iter().enumerate() {
        let minted = FittedLane::<f64>::certified().fit(&carrier, span, &wall, band());
        let Err(PcurveCertifyError::WallImage(stop)) = minted else {
            panic!("case {case}, the mint: {minted:?}")
        };
        assert!(holds(stop, case), "case {case}, the mint: {stop:?}");
        let rest =
            crate::edge_nurbs::chart_image(&carrier, span, (&wall, None), band(), |_, _| Ok(()));
        let Err(PlaneNurbsRefusal::WallImage(at_rest)) = rest else {
            panic!("case {case}, rest: {rest:?}")
        };
        assert!(
            at_rest == stop,
            "case {case}: rest's is the mint's: {at_rest:?}"
        );
        // The trace's own path from the image's refusal to its lane
        // (`located_image_refusal`, with no analytic partner, whose
        // limbs are all that function reads the fitted carrier for).
        let fitted = {
            let points: Vec<Point3<f64>> = (0..=8)
                .map(|i| carrier.eval(span.0 + (span.1 - span.0) * f64::from(i) / 8.0))
                .collect();
            NurbsCurve3::interpolate(&points, 3).unwrap()
        };
        let traced = carrier_image(&carrier, span, &wall, band())
            .map_err(|e| crate::ssi::certify::located_image_refusal(e, &fitted, None, band()));
        let Err(located) = traced else {
            panic!("case {case}, the trace: an image")
        };
        let crate::ssi::SsiError::WallImage(at_trace) = located.error else {
            panic!("case {case}, the trace: {:?}", located.error)
        };
        assert!(at_trace == stop, "case {case}: the trace's is the mint's");
        assert_eq!(
            located.at.is_some(),
            case == 0,
            "case {case}: only a carrier off its wall is located for refinement"
        );
        let endings = [
            PcurveCertifyError::WallImage(stop).ending(Reading::Build),
            PlaneNurbsRefusal::WallImage(stop).ending(Reading::Build),
            crate::ssi::SsiError::WallImage(stop).ending(Reading::Build),
        ];
        assert!(
            endings.iter().all(|e| *e == endings[0]),
            "case {case}: one ending at every lane: {endings:?}"
        );
        match case {
            1 => assert_eq!(endings[0], crate::AMBIGUOUS_BRANCH_ENDING),
            _ => assert!(
                endings[0] != geom_core::NOT_YET_ENDING,
                "a carrier off its wall is not a missing feature: {}",
                endings[0]
            ),
        }
    }
}

/// **A carrier rising off its sheet under a crease is off the wall by
/// its path's reading, the other sheets unread** (C2). A line on the
/// floor of [`valley_over_floor`] rising at 45° towards the crease,
/// which hangs one and a half times the band's far edge above the
/// floor. The path follows the floor until the carrier stands past the
/// band's far edge above it; there the crease is within the band of the
/// carrier, a point the inversion does not read (it is stationary on
/// neither panel) and leaves unsettled. The refusal is the path's own
/// foot off past the band, and says the other sheets went unread.
///
/// Red against: a stop that reads an unsettled stretch with no foot as
/// the wall read on every sheet (`every_sheet: true`), or as a foot lost
/// to another sheet.
#[test]
fn a_carrier_rising_under_a_crease_is_off_its_sheet_with_the_others_unread() {
    use crate::carrier_image::{ImageRefusal, carrier_image};
    let far = band().escalate();
    let hung = valley_over_floor(1.5 * far);
    let line = Curve3::line(
        Point3::new(0.5, 0.5, 0.0),
        geom::stated_direction(Vec3::new(0.0, 1.0, 1.0) * (1.0 / 2.0_f64.sqrt())),
    );
    let got = carrier_image(&line, (-10.0 * far, 10.0 * far), &hung, band());
    let Err(ImageRefusal::OffWall {
        t,
        every_sheet: false,
        ..
    }) = got
    else {
        panic!("off the floor under the crease, the crease unread: {got:?}")
    };
    assert!(t > 0.0, "refused rising towards the crease: t = {t:e}");
}

/// **The wall's runs read pressed against a side only where they are a
/// foot there** ([`crate::carrier_image::wall_foot`]). A best iterate on
/// a side of the rectangle whose free residual decides zero and whose
/// fall out of the rectangle reads in the band (between the band's zero
/// and its escalation) is the side's foot, which the reading door leaves
/// unread; one whose fall decides into the rectangle, or whose free
/// residual is not zero, is no foot, whatever stopped its run.
///
/// Red against: a reader that takes any best iterate on a side as its
/// foot (the 5 m iterate with a free residual of 2 reads as a foot), and
/// one that reads a side's foot only through the door (the in-band fall
/// is left unread).
#[test]
fn a_run_pressed_on_a_side_is_a_foot_only_where_it_stands_still_there() {
    use geom::{Along, ProjectionStop, SurfaceProjection, SurfaceProjectionRun};
    let band = band();
    let in_band = 0.5 * (band.zero() + band.escalate());
    let run = |distance: f64, along: [Along<f64>; 2], stop: ProjectionStop| SurfaceProjectionRun {
        stop,
        iterations: 3,
        best: Some(SurfaceProjection {
            u: 0.0,
            v: 0.5,
            foot: Point3::new(0.0, 0.5, 0.0),
            distance,
            along,
        }),
    };
    let reads = crate::carrier_image::wall_foot(band, WallFoot::Image);
    let pressed = run(
        1e-3,
        [Along::Edge(-in_band), Along::Free(0.0)],
        ProjectionStop::Zero,
    );
    assert!(
        crate::stopped_foot::foot(pressed, band, WallFoot::Image).is_err(),
        "the fixture: the door leaves an in-band fall unread"
    );
    assert!(
        reads(pressed).is_some(),
        "a fall out of the side in the band is its foot"
    );
    for (what, no_foot) in [
        (
            "a fall into the rectangle and a free residual, its budget spent",
            run(
                5.0,
                [Along::Edge(1.0), Along::Free(2.0)],
                ProjectionStop::Budget,
            ),
        ),
        (
            "a fall into the rectangle",
            run(
                5.0,
                [Along::Edge(1.0), Along::Free(0.0)],
                ProjectionStop::Degenerate,
            ),
        ),
        (
            "a free residual beside a fall out of the side",
            run(
                1e-3,
                [Along::Edge(-1.0), Along::Free(0.149)],
                ProjectionStop::Repeat,
            ),
        ),
    ] {
        assert!(reads(no_foot).is_none(), "{what} is no foot");
    }
}

/// **A point past a flat wall's rim within the band is a chart foot on
/// the rim** (`edge_nurbs::chart_foot` reading through
/// `carrier_image::wall_foot`). A point in [`flat_wall`]'s plane, past
/// its `u = 0` rim by a distance between the band's zero and its
/// escalation, has one chart foot, on the rim at its own `v`: the
/// projection pins `u` at the rim with the distance falling out of the
/// rectangle by an amount the band leaves undecided, which the pressed
/// reading takes as that side's foot. Past the escalation it has none.
/// The band is the row's own ε, so the row is keyed to it as the band
/// is.
///
/// Red against: `WallFoot::Chart` reading the inversion through the door
/// alone (`stopped_foot::foot`), which leaves the in-band fall unread and
/// refuses the point as unsettled.
#[test]
fn a_point_past_a_flat_walls_rim_within_the_band_has_its_foot_on_the_rim() {
    let wall = flat_wall();
    let band = band();
    let between = 0.5 * (band.zero() + band.escalate());
    let near = crate::edge_nurbs::chart_foot(Point3::new(-between, 0.0, 0.5), &wall, band)
        .unwrap_or_else(|e| panic!("a point past the rim by {between:e}: {e:?}"));
    assert_eq!(
        near.len(),
        1,
        "one foot past the rim by {between:e}: {near:?}"
    );
    assert!(
        near[0].x == 0.0 && (near[0].y - 0.5).abs() <= 1e-9,
        "the foot is on the rim at the point's own v: {near:?}"
    );
    let far = 2.0 * band.escalate();
    let none = crate::edge_nurbs::chart_foot(Point3::new(-far, 0.0, 0.5), &wall, band)
        .unwrap_or_else(|e| panic!("a point past the rim by {far:e}: {e:?}"));
    assert!(none.is_empty(), "no foot past the escalation: {none:?}");
}

/// **A side's fall the band cannot read refuses the pressed foot**
/// (`stopped_foot::foot_pressed`, through `carrier_image::wall_foot`). A
/// best iterate on a side with its free residual zero and a `NaN` fall
/// is no foot, whether its distance is a number or not.
///
/// Red against: the side's clause stated as "decides nothing positive"
/// (a `NaN` decides nothing, so it read as a foot).
#[test]
fn a_pressed_run_whose_fall_is_no_number_is_no_foot() {
    use geom::{Along, ProjectionStop, SurfaceProjection, SurfaceProjectionRun};
    let band = band();
    let reads = crate::carrier_image::wall_foot(band, WallFoot::Image);
    for distance in [1e-3, f64::NAN] {
        let run = SurfaceProjectionRun {
            stop: ProjectionStop::Zero,
            iterations: 3,
            best: Some(SurfaceProjection {
                u: 0.0,
                v: 0.5,
                foot: Point3::new(0.0, 0.5, 0.0),
                distance,
                along: [Along::Edge(f64::NAN), Along::Free(0.0)],
            }),
        };
        assert!(
            reads(run).is_none(),
            "a NaN fall at distance {distance:e} is no foot"
        );
    }
}
