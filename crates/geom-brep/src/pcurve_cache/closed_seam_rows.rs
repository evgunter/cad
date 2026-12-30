//! **An image past the seam of a spline chart closed in a channel.** The
//! chart there is the net a period back, never the boundary cell's
//! polynomial extension, which leaves a curved wall.
//!
//! The wall is a round-cornered tube: a quadratic net through four arcs,
//! C1 all round, its seam at `(1, 0)` included, and curved there. A step
//! `δ` past the seam its extension stands `2(4δ)²` metres off the arc
//! that follows.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_core::lift::Stated;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point2, Point3, Real as _, Tol};

use super::{EnvelopeTerm, Pcurve, PcurveCache, PcurveCertifyError, PcurveCheck};
use crate::ssi::SsiLimb;
use crate::{ChartAxis, FittedLane, Period};

pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The tube, closed in `u` over `[0, 1]`, its axis along `z = v`.
pub(crate) fn tube() -> NurbsSurface<f64> {
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
        .collect::<Vec<_>>();
    let weights = vec![1.0; control.len()];
    NurbsSurface::new(
        KnotVector::clamped(
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
            2,
        )
        .unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// The polynomial of degree `degree` through `at` at evenly spaced
/// parameters of `[0, 1]`.
fn through3(degree: usize, at: impl Fn(f64) -> Point3<f64>) -> NurbsCurve3<f64> {
    let params = stations(degree);
    let points: Vec<_> = params.iter().map(|&t| at(t)).collect();
    NurbsCurve3::interpolate_with_params(&points, degree, &params).unwrap()
}

/// The knot vector `knots` holds.
fn again(knots: &Knots<f64>) -> KnotVector {
    KnotVector::clamped(knots.values().to_vec(), knots.degree()).unwrap()
}

#[allow(clippy::cast_precision_loss)]
fn stations(degree: usize) -> Vec<f64> {
    (0..=degree).map(|i| i as f64 / degree as f64).collect()
}

/// The ring's `(x, y)` control points as rows of a net closed in both
/// channels: a tube of the ring's section swept round the ring at radius 3.
pub(crate) fn doughnut() -> NurbsSurface<f64> {
    let tube = tube();
    let ring: Vec<_> = tube.control().iter().step_by(2).copied().collect();
    let control = ring
        .iter()
        .flat_map(|a| {
            ring.iter()
                .map(|b| Point3::new(a.x * (3.0 + b.x), a.y * (3.0 + b.x), b.y))
        })
        .collect();
    let knots = || again(tube.knot_values_u());
    NurbsSurface::new(knots(), knots(), control, vec![1.0; 81]).unwrap()
}

/// The tube with its last column `gap` metres off its first, along `y`.
pub(crate) fn tube_apart(gap: f64) -> NurbsSurface<f64> {
    let tube = tube();
    let mut control = tube.control().to_vec();
    for p in &mut control[16..] {
        p.y -= gap;
    }
    NurbsSurface::new(
        again(tube.knot_values_u()),
        again(tube.knot_values_v()),
        control,
        vec![1.0; 18],
    )
    .unwrap()
}

/// The image running straight from `a` to `b` over `[0, 1]`.
pub(crate) fn line(a: (f64, f64), b: (f64, f64)) -> NurbsCurve2<f64> {
    NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![Point2::new(a.0, a.1), Point2::new(b.0, b.1)],
        vec![1.0; 2],
    )
    .unwrap()
}

/// **The curve on `wall`** over the image running straight from `a` to
/// `b` in its cover, its unit period a channel's: one polynomial of the
/// wall's degree along the image on each cell the image crosses, each
/// interpolated from the wall's own points in the domain.
pub(crate) fn on_wall(wall: &NurbsSurface<f64>, a: (f64, f64), b: (f64, f64)) -> Curve3<f64> {
    let at = |t: f64| (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
    let mut cuts = vec![0.0, 1.0];
    for (from, to) in [(a.0, b.0), (a.1, b.1)] {
        for k in -16..=16 {
            let t = (f64::from(k) * 0.25 - from) / (to - from);
            if t > 1e-9 && t < 1.0 - 1e-9 && cuts.iter().all(|c| (c - t).abs() > 1e-9) {
                cuts.push(t);
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    let degree = wall.knot_values_u().degree() + wall.knot_values_v().degree();
    let mut knots = vec![0.0; degree + 1];
    let mut control: Vec<Point3<f64>> = Vec::new();
    for cut in cuts.windows(2) {
        let within = |s: f64| cut[0] + s * (cut[1] - cut[0]);
        let (u, v) = at(within(0.5));
        let turns = (u.floor(), v.floor());
        let piece = through3(degree, |s| {
            let (u, v) = at(within(s));
            wall.eval(u - turns.0, v - turns.1)
        });
        let first = usize::from(!control.is_empty());
        control.extend_from_slice(&piece.control()[first..]);
        knots.extend(vec![cut[1]; degree]);
    }
    knots.push(1.0);
    let weights = vec![1.0; control.len()];
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            KnotVector::clamped(knots, degree).unwrap(),
            control,
            weights,
        )
        .unwrap(),
    ))
}

fn certify(
    carrier: &Curve3<f64>,
    image: &NurbsCurve2<f64>,
    wall: &NurbsSurface<f64>,
) -> Result<PcurveCache<f64>, PcurveCertifyError> {
    PcurveCache::certify_stated_image(
        &Pcurve::General(Arc::new(image.clone())),
        (0.0, 1.0),
        carrier,
        &Surface::Nurbs(Arc::new(wall.clone())),
        band(),
        Some(FittedLane::<f64>::certified()),
    )
}

/// The same row at `Interval`, its geometry entered as points.
fn certify_enclosed(
    carrier: &Curve3<f64>,
    image: &NurbsCurve2<f64>,
    wall: &NurbsSurface<f64>,
) -> Result<PcurveCache<Interval>, PcurveCertifyError> {
    let c = Interval::from_f64;
    let Curve3::Nurbs(net) = carrier else {
        unreachable!("the rows' carriers are nets")
    };
    PcurveCache::certify_stated_image(
        &Pcurve::General(Arc::new(image.fixture_at(c))),
        (c(0.0), c(1.0)),
        &Curve3::Nurbs(Arc::new(net.fixture_at(c))),
        &Surface::Nurbs(Arc::new(wall.clone())).fixture_at(Stated(&c)),
        band(),
        Some(FittedLane::<Interval>::certified()),
    )
}

/// The channels of a chart exchanged, and of a point in it.
pub(crate) fn exchanged(
    wall: &NurbsSurface<f64>,
    image: &NurbsCurve2<f64>,
) -> (NurbsSurface<f64>, NurbsCurve2<f64>) {
    let control = image
        .control()
        .iter()
        .map(|p| Point2::new(p.y, p.x))
        .collect();
    let image = NurbsCurve2::new(
        again(image.knot_values()),
        control,
        image.weights().to_vec(),
    );
    (wall.transposed(), image.unwrap())
}

/// **A curve on the wall across a seam certifies**, at rest: over `u`'s
/// seam, `v`'s, both at one point, both apart, and running round the wall
/// more than once.
#[test]
fn a_curve_on_a_wall_across_its_seam_certifies() {
    let (tube, doughnut) = (tube(), doughnut());
    for (name, wall, a, b) in [
        ("the u seam, up", &tube, (0.88, 0.2), (1.1, 0.8)),
        ("the u seam, down", &tube, (0.13, 0.2), (-0.08, 0.8)),
        ("more than a period", &tube, (-0.3, 0.2), (1.35, 0.8)),
        ("both seams at once", &doughnut, (0.9, 0.9), (1.1, 1.1)),
        ("both seams apart", &doughnut, (0.9, 0.85), (1.1, 1.1)),
    ] {
        let (carrier, image) = (on_wall(wall, a, b), line(a, b));
        let (turned, turned_image) = exchanged(wall, &image);
        for (wall, image) in [(wall, &image), (&turned, &turned_image)] {
            certify(&carrier, image, wall).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        }
    }
}

/// The same at `Interval`, whose stations are enclosures.
#[test]
fn a_curve_on_a_wall_across_its_seam_certifies_at_interval() {
    let wall = tube();
    let (a, b) = ((0.9, 0.2), (1.1, 0.8));
    certify_enclosed(&on_wall(&wall, a, b), &line(a, b), &wall).unwrap();
}

/// **A span short of the seam certifies on a net that crosses it**, as a
/// split's child does, whose carrier and image are its parent's: the
/// composite bounds the whole net, so past the span it is read on the wall
/// too.
#[test]
fn a_span_short_of_the_seam_certifies_on_a_net_across_it() {
    let wall = tube();
    let (a, b) = ((0.88, 0.2), (1.1, 0.8));
    let (carrier, image) = (on_wall(&wall, a, b), line(a, b));
    // The image meets the seam at 6/11.
    for span in [(0.0, 0.4), (0.0, 0.52)] {
        PcurveCache::certify_stated_image(
            &Pcurve::General(Arc::new(image.clone())),
            span,
            &carrier,
            &Surface::Nurbs(Arc::new(wall.clone())),
            band(),
            Some(FittedLane::<f64>::certified()),
        )
        .unwrap_or_else(|e| panic!("{span:?}: {e:?}"));
    }
}

/// A carrier on the extension of `wall`'s last arc past its seam and the
/// image that names it, whose `u` runs `0.9 → 1.05 → 0.98 → 0.9`.
pub(crate) fn off_the_wall(wall: &NurbsSurface<f64>) -> (Curve3<f64>, NurbsCurve2<f64>) {
    let image = {
        let at = [0.0, 0.25, 0.5, 1.0];
        let points: Vec<_> = [0.9, 1.05, 0.98, 0.9]
            .into_iter()
            .zip(at)
            .map(|(u, t)| Point2::new(u, 0.2 + 0.6 * t))
            .collect();
        NurbsCurve2::interpolate_with_params(&points, 3, &at).unwrap()
    };
    let carrier = Curve3::Nurbs(Arc::new(through3(6, |t| {
        let p = image.eval(t);
        wall.eval(p.x, p.y)
    })));
    (carrier, image)
}

/// **A carrier that follows the last arc's extension off the wall is
/// refused**, between two parts of its image that lie in the rectangle
/// ([`off_the_wall`]). Once through the whole
/// door, which reads the carrier off the wall, and once at check 4 alone, whose bound must
/// say so by itself.
#[test]
fn a_carrier_on_the_extension_past_the_seam_is_refused() {
    let wall = tube();
    let (carrier, image) = off_the_wall(&wall);
    let off = (0..=64)
        .map(|k| {
            let p = carrier.eval(f64::from(k) / 64.0);
            wall.project(p).best.unwrap().distance
        })
        .fold(0.0, f64::max);
    // A search of the wall over a grid of 2000 by 200 leaves the carrier
    // 0.02246 off it at the farthest of these samples, its nearest point
    // across the seam from where the image ends; short of the seam the
    // nearest is over 0.09 away.
    assert!(
        (off - 0.02246).abs() < 5e-5,
        "the carrier's distance off the wall: {off:e}"
    );
    let door = certify(&carrier, &image, &wall);
    assert!(
        matches!(door, Err(PcurveCertifyError::Incidence(_))),
        "{door:?}"
    );
    let surface = Surface::Nurbs(Arc::new(wall));
    let bound = super::fitted_lane(
        &carrier,
        &image,
        super::FittedChart::Spline(
            &surface,
            crate::chart_cover::laps::NetClosure::of_surface(&surface, band()),
        ),
        (0.0, 1.0),
        band(),
    );
    assert!(
        matches!(
            bound,
            Err(PcurveCertifyError::FittedLimb {
                limb: SsiLimb::HullValueChart | SsiLimb::HullSupChart,
                ..
            })
        ),
        "{bound:?}"
    );
}

/// **A seam closed only to the band charges its gap where a row meets
/// it**: the wall's two boundary columns stand `gap` apart, which the band
/// reads as closed, and the carrier follows the wall off one of them. The
/// row across the seam is bounded by no less than the gap, and one that
/// stays on its own side charges none.
#[test]
fn a_row_across_a_seam_closed_to_the_band_charges_the_gap() {
    let gap = 0.6 * band().zero();
    let wall = tube_apart(gap);
    let read = |a, b, carrier| {
        certify(&carrier, &line(a, b), &wall)
            .unwrap()
            .certificate()
            .envelope
    };
    let (a, b) = ((0.9, 0.2), (1.1, 0.8));
    // On the wall whose columns meet: `gap` off this one before the seam at
    // most, and on it past the seam.
    let across = read(a, b, on_wall(&tube(), a, b));
    assert!(
        gap <= across && across < band().zero(),
        "{across:e} of {gap:e}"
    );
    let (e, f) = ((0.0, 0.2), (0.2, 0.8));
    let beside = read(e, f, on_wall(&tube(), e, f));
    assert!(beside < 0.1 * gap, "{beside:e} of {gap:e}");
}

/// **A lifted copy is no row** (C4): an image a whole period, or several,
/// off the one its edge's span places certifies as the curve it is and is
/// refused as a row, in the channel it is lifted in. On a seam, the
/// midpoint is an end of the knot domain on either copy, and both are the
/// row.
#[test]
fn a_lifted_copy_on_a_closed_wall_is_refused() {
    let wall = tube();
    let lift = |image: &NurbsCurve2<f64>, k: f64| {
        let [a, b] = [0, 1].map(|i| image.control()[i]);
        line((a.x + k, a.y), (b.x + k, b.y))
    };
    for (name, a, b) in [
        ("across the seam", (0.88, 0.2), (1.1, 0.8)),
        ("clear of it", (0.3, 0.2), (0.6, 0.8)),
    ] {
        let (carrier, image) = (on_wall(&wall, a, b), line(a, b));
        certify(&carrier, &image, &wall).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        for k in [-1.0, 1.0, 3.0] {
            let lifted = lift(&image, k);
            let (turned, turned_lifted) = exchanged(&wall, &lifted);
            for (wall, lifted, term) in [
                (&wall, &lifted, EnvelopeTerm::FidelityU),
                (&turned, &turned_lifted, EnvelopeTerm::FidelityV),
            ] {
                let read = certify(&carrier, lifted, wall);
                assert!(
                    matches!(
                        read,
                        Err(PcurveCertifyError::ResidualExceeded {
                            check: PcurveCheck::EnvelopeTerm(t),
                            ..
                        }) if t == term
                    ),
                    "{name}, {k} periods: {read:?}"
                );
            }
        }
        let read = certify_enclosed(&carrier, &lift(&image, 1.0), &wall);
        assert!(read.is_err(), "{name} at Interval: {read:?}");
    }
    let (a, b) = ((0.875, 0.2), (1.125, 0.8));
    let (carrier, image) = (on_wall(&wall, a, b), line(a, b));
    for k in [0.0, -1.0] {
        certify(&carrier, &lift(&image, k), &wall).unwrap_or_else(|e| panic!("{k}: {e:?}"));
    }
}

/// **[`crate::placed_on_net`] names the copy the row's door takes**: any
/// lift of an image moves back to the one whose midpoint is in the knot
/// domain, that one and a tie on the seam are left as they are, and an
/// open channel's image is not moved.
#[test]
fn an_image_is_placed_in_the_knot_domain_of_a_closed_channel() {
    let place = |a, b, wall: NurbsSurface<f64>| {
        crate::placed_on_net(
            &Pcurve::General(Arc::new(line(a, b))),
            (0.0, 1.0),
            &Surface::Nurbs(Arc::new(wall)),
            band(),
        )
        .unwrap()
        .map(|placed| placed.eval(0.5))
    };
    for (a, b, mid) in [
        ((2.88, 0.2), (3.1, 0.8), Some(0.99)),
        ((1.1, 0.2), (0.92, 0.4), Some(0.01)),
        ((-0.7, 0.2), (-0.4, 0.8), Some(0.45)),
        ((0.88, 0.2), (1.1, 0.8), None),
        ((0.875, 0.2), (1.125, 0.8), None),
        ((-0.125, 0.2), (0.125, 0.8), None),
        ((0.3, 1.2), (0.6, 1.8), None),
    ] {
        let placed = place(a, b, tube());
        match (placed, mid) {
            (None, None) => {}
            (Some(p), Some(mid)) => assert!((p.x - mid).abs() < 1e-12, "{a:?}: {p:?}"),
            other => panic!("{a:?} → {b:?}: {other:?}"),
        }
    }
    let both = place((1.2, -0.9), (1.4, -0.7), doughnut()).unwrap();
    assert!((both.x - 0.3).abs() < 1e-12 && (both.y - 0.2).abs() < 1e-12);
}

/// **A fit off its placed copy is refused as a row and never moved**: a
/// net across the seam, read over a span past it as a split's child is.
/// Stated, it is named again by the copy that span places; nothing maps a
/// fit (`geom-core` README, DL5.3), so its row refuses.
#[test]
fn a_fit_off_its_placed_copy_is_refused_and_not_moved() {
    let wall = tube();
    let (a, b) = ((0.6, 0.2), (1.2, 0.8));
    let (carrier, image) = (on_wall(&wall, a, b), line(a, b));
    let surface = Surface::Nurbs(Arc::new(wall));
    let lane = FittedLane::<f64>::certified();
    let fit =
        PcurveCache::admit_fit(image.clone(), 0.0, 1.0, &carrier, &surface, band(), lane).unwrap();
    assert!(matches!(fit.pcurve(), Pcurve::Fitted(_)));
    let past = (0.8, 1.0);
    let place = |image: &Pcurve<f64>| crate::placed_on_net(image, past, &surface, band()).unwrap();
    let read = |image: &Pcurve<f64>| {
        PcurveCache::certify_stated_image(image, past, &carrier, &surface, band(), Some(lane))
    };
    let stated = place(&Pcurve::General(Arc::new(image))).unwrap();
    read(&stated).unwrap();
    assert!(place(fit.pcurve()).is_none());
    let refused = read(fit.pcurve());
    assert!(
        matches!(
            refused,
            Err(PcurveCertifyError::ResidualExceeded {
                check: PcurveCheck::EnvelopeTerm(EnvelopeTerm::FidelityU),
                ..
            })
        ),
        "{refused:?}"
    );
}

/// **An iso row is held to the knot domain by its own lane**: a row or a
/// column of a closed wall stored a period off is refused, in both
/// channels, at `f64` and at `Interval`.
#[test]
fn a_lifted_iso_row_on_a_closed_wall_is_refused() {
    let tube = tube();
    let turned = tube.transposed();
    for (axis, wall) in [(ChartAxis::U, &tube), (ChartAxis::V, &turned)] {
        // The straight generator at a quarter turn, its closed channel held.
        let (p, q) = (tube.eval(0.25, 0.0), tube.eval(0.25, 1.0));
        let carrier = Curve3::line(p, geom::stated_direction(q - p));
        let image = Pcurve::IsoLine {
            line: match axis {
                ChartAxis::U => crate::ChartLine::column(0.25),
                ChartAxis::V => crate::ChartLine::row(0.25),
            },
            at0: 0.0,
            rate: 1.0,
        };
        let lifted = |k| {
            match axis {
                // chart-branch: mover — the lifted copies the iso lane is asked to refuse
                ChartAxis::U => image.shift_branch(k, Period::of_domain(0.0, 1.0)),
                ChartAxis::V => image.shift_branch_v(k, Period::of_domain(0.0, 1.0)),
            }
            .unwrap()
        };
        let c = Interval::from_f64;
        let surface = Surface::Nurbs(Arc::new(wall.clone()));
        for k in [0, 1, -1] {
            let read = PcurveCache::certify(lifted(k), 0.0, 1.0, &carrier, &surface, band());
            let enclosed = PcurveCache::certify(
                lifted(k).fixture_at(Stated(&c)),
                c(0.0),
                c(1.0),
                &carrier.fixture_at(Stated(&c)),
                &surface.fixture_at(Stated(&c)),
                band(),
            );
            assert_eq!(read.is_ok(), k == 0, "{axis:?}, {k}: {read:?}");
            assert_eq!(enclosed.is_ok(), k == 0, "{axis:?}, {k}: {enclosed:?}");
        }
    }
}

/// **An image past the side of a wall its weights tear is refused as off the
/// chart**, in either channel, and it is this certificate that refuses it:
/// the volume lane reads such a trim on the net's own domain, as it does past
/// any open side. The image runs along the rim where the two sides meet, so
/// its edge is on the wall on both of them, and certifies on the wall that is
/// not torn.
///
/// *Breaks if* a net closes by its control points alone: the image then
/// crosses a seam, and certifies.
#[test]
fn an_image_past_a_torn_walls_side_is_refused_as_off_the_chart() {
    let tube = tube();
    let mut weights = tube.weights().to_vec();
    weights[17] = 2.0;
    let torn = NurbsSurface::new(
        again(tube.knot_values_u()),
        again(tube.knot_values_v()),
        tube.control().to_vec(),
        weights,
    )
    .unwrap();
    let (a, b) = ((0.9, 0.0), (1.1, 0.0));
    let (carrier, image) = (on_wall(&torn, a, b), line(a, b));
    for (wall, closes) in [(&tube, true), (&torn, false)] {
        let (turned, turned_image) = exchanged(wall, &image);
        for (wall, image) in [(wall, &image), (&turned, &turned_image)] {
            let read = certify(&carrier, image, wall);
            if closes {
                assert!(read.is_ok(), "{read:?}");
            } else {
                assert!(
                    matches!(read, Err(PcurveCertifyError::ResidualExceeded { .. })),
                    "{read:?}"
                );
            }
        }
    }
}

/// **A trim past a closed channel's seam is read on the net repeated past
/// it**, and one past an open channel's end, which check 4 holds, on the
/// chart's own.
/// *Breaks if* a run past the seam is read clamped (no net is laid), a
/// rounding past it lays a lap or is dropped and not charged to the chord, or
/// an iso row's chord is not asked.
#[test]
fn a_trim_past_its_seam_lays_the_net_past_it_and_a_rounding_is_charged() {
    use crate::props::quad::{TrimChord, TrimPiece, trim_in_cover};
    use geom_core::interval::certification::Certification as _;
    use geom_core::test_support::RawEnds as _;
    let wall = tube();
    let pt = |(u, v): (f64, f64)| (Interval::point(u), Interval::point(v));
    let read = |a, b, general: bool| {
        let chord = TrimChord {
            a: pt(a),
            b: pt(b),
            piece: general.then(|| {
                let image = line(a, b);
                TrimPiece::new(again(image.knot_values()), vec![pt(a), pt(b)], vec![1.0; 2])
                    .unwrap()
            }),
            forward: true,
            env: pt((0.0, 0.0)).0,
        };
        let (chords, net) = trim_in_cover(vec![chord], &wall, band()).unwrap();
        (
            chords[0].env.hi(),
            net.control().len() > wall.control().len(),
        )
    };
    for general in [true, false] {
        assert_eq!(read((0.0, 0.2), (1.0, 0.8), general), (0.0, false));
        for (a, b) in [((0.9, 0.2), (1.1, 0.8)), ((-0.1, 0.2), (0.1, 0.2))] {
            let (_, laid) = read(a, b, general);
            assert!(laid, "{a:?} to {b:?}");
        }
        // The seam's speed is 8, and its sup no more than twice that; the
        // chord is widened by twice the run.
        let hair = 64.0 * f64::EPSILON;
        let (past, laid) = read((0.9, 0.2), (1.0 + hair, 0.8), general);
        assert!(
            !laid && (16.0 * hair..32.0 * hair).contains(&past),
            "{past:e}"
        );
        assert_eq!(read((0.9, 0.2), (0.9, 1.1), general), (0.0, false));
    }
}

/// **A row along the side of a wall that its weights tear is held to its own
/// side**: the wall's boundary rows agree in their control points and not in
/// one weight, and stand 7.5e-2 m apart over one piece of `v`, between the
/// certificate's breaks and samples, so its `u` does not close. The image runs
/// up `u = 0.75`, the last row, and on past it; the carrier runs up the first.
#[test]
fn a_row_along_a_seam_whose_rows_part_between_the_breaks_is_refused() {
    let (lo, hi, past) = (0.1, 0.75, 0.065);
    let (a, b) = (10.25 / 32.0, 10.75 / 32.0);
    let zs = [0.0, 0.5 * a, a, 0.5 * (a + b), b, 0.5 * (1.0 + b), 1.0];
    let tube = tube();
    let ring: Vec<_> = tube.control().iter().step_by(2).copied().collect();
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (i, p) in ring.iter().enumerate() {
        for (j, &z) in zs.iter().enumerate() {
            let bump = if j == 3 { 0.3 } else { 0.0 };
            control.push(Point3::new(p.x + bump, p.y, z));
            weights.push(if i == 8 && j == 3 { 3.0 } else { 1.0 });
        }
    }
    let us = tube
        .knot_values_u()
        .values()
        .iter()
        .map(|&x| if x == 1.0 { hi } else { lo + x * (hi - lo) });
    let vs = vec![0.0, 0.0, 0.0, a, a, b, b, 1.0, 1.0, 1.0];
    let wall = NurbsSurface::new(
        KnotVector::clamped(us.collect(), 2).unwrap(),
        KnotVector::clamped(vs, 2).unwrap(),
        control,
        weights,
    )
    .unwrap();
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
        vec![
            Point2::new(hi, 0.0),
            Point2::new(hi, 0.5),
            Point2::new(hi + past, 1.0),
        ],
        vec![1.0; 3],
    )
    .unwrap();
    let up = |z: f64| Point3::new(1.0, 0.0, z);
    let (p, m, q) = (
        up(0.5),
        wall.eval(lo + 0.5 * past, 0.75),
        wall.eval(lo + past, 1.0),
    );
    let carrier = NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, a, a, b, b, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![
            up(0.0),
            up(0.5 * a),
            up(a),
            Point3::new(1.3, 0.0, 0.5 * (a + b)),
            up(b),
            up(0.5 * (b + 0.5)),
            p,
            p + (m - p) * 2.0 - (q - p) * 0.5,
            q,
        ],
        vec![1.0; 9],
    )
    .unwrap();
    let t = 0.5 * (a + b);
    assert!(!crate::spline_net_closes(
        &wall,
        crate::ChartAxis::U,
        band()
    ));
    let off = carrier.eval(t).distance(wall.eval(hi, t));
    assert!(off > 0.07, "the edge leaves the image's own point: {off:e}");
    let read = certify(&Curve3::Nurbs(Arc::new(carrier)), &image, &wall);
    assert!(
        read.is_err(),
        "accepted {off:e} m off: {:?}",
        read.map(|row| row.certificate().envelope)
    );
}

/// The tube with its `u` over `[lo, hi]`, its bends at the quarters of it.
pub(crate) fn tube_over((lo, hi): (f64, f64)) -> NurbsSurface<f64> {
    let tube = tube();
    let at = |&x: &f64| if x == 1.0 { hi } else { lo + x * (hi - lo) };
    NurbsSurface::new(
        KnotVector::clamped(tube.knot_values_u().values().iter().map(at).collect(), 2).unwrap(),
        again(tube.knot_values_v()),
        tube.control().to_vec(),
        tube.weights().to_vec(),
    )
    .unwrap()
}

/// Domains no double holds the length of, so no copy of a break is exact.
const INEXACT: [(f64, f64); 3] = [(0.1, 0.8), (0.1, 0.75), (-0.3, 0.4)];

/// `f` of the unit domain, on `domain`.
fn over((lo, hi): (f64, f64), f: f64) -> f64 {
    lo + f * (hi - lo)
}

/// **A curve across a seam certifies on a domain of inexact length**: a
/// moved break's enclosure charges its two cells and not the extension. A
/// *description* of the same curve by a copy
/// two periods up certifies as well, which its row does not.
///
/// *Breaks if* a moved break's width reaches the bound, or if the
/// description's door does not name the image by its placed copy.
#[test]
fn a_seam_of_an_inexact_domain_is_crossed() {
    use super::stated::{EdgeSpan, StatedDoor};
    for domain in INEXACT {
        let wall = tube_over(domain);
        let (a, b) = ((0.88, 0.2), (1.1, 0.8));
        let carrier = on_wall(&tube(), a, b);
        let image = |k: f64| line((over(domain, a.0 + k), a.1), (over(domain, b.0 + k), b.1));
        let row = certify(&carrier, &image(0.0), &wall);
        assert!(row.is_ok(), "{domain:?}: {:?}", row.err());
        assert!(certify(&carrier, &image(2.0), &wall).is_err(), "{domain:?}");
        let described = PcurveCache::certify_stated_bound(
            StatedDoor::Pcurve(&Pcurve::General(Arc::new(image(2.0)))),
            EdgeSpan {
                params: (0.0, 1.0),
                outer: (0.0, 1.0),
            },
            &carrier,
            &Surface::Nurbs(Arc::new(wall)),
            band(),
            FittedLane::<f64>::certified(),
        );
        assert!(described.is_ok(), "{domain:?}: {described:?}");
    }
}

/// **An image whose midpoint is on a seam is placed on either copy of it,
/// rounding and all**, and one on a seam further off is moved to an end of
/// the domain.
#[test]
fn a_midpoint_a_rounding_off_a_seam_is_left_where_it_is() {
    for domain in INEXACT {
        let surface = Surface::Nurbs(Arc::new(tube_over(domain)));
        let place = |mid: f64| {
            let image = line((mid - 0.05, 0.2), (mid + 0.05, 0.8));
            crate::placed_on_net(
                &Pcurve::General(Arc::new(image)),
                (0.0, 1.0),
                &surface,
                band(),
            )
            .unwrap()
            .map(|placed| placed.eval(0.5).x)
        };
        let hair = 8.0 * f64::EPSILON;
        for end in [domain.0, domain.1] {
            for off in [-hair, hair] {
                assert_eq!(place(end + off), None, "{domain:?} at {end}, {off:e}");
            }
        }
        for turns in [-3.0, 3.0] {
            let placed = place(over(domain, turns)).unwrap();
            let near = (placed - domain.0).abs().min((placed - domain.1).abs());
            assert!(near < 1e-12, "{domain:?}, {turns}: {placed}");
        }
    }
}

/// **[`crate::eval_in_cover`] is the wall a whole number of lengths back**,
/// on, past and astride a seam, up and down, near and far; and at
/// `Interval` it holds the wall's point at every coordinate of the box, on
/// both sides of a seam the box is astride.
#[test]
fn a_point_in_the_cover_is_the_walls_a_whole_number_of_lengths_back() {
    use geom_core::test_support::RawEnds as _;
    let unit = tube();
    let c = Interval::from_f64;
    for domain in [(0.0, 1.0)].into_iter().chain(INEXACT) {
        let surface = Surface::Nurbs(Arc::new(tube_over(domain)));
        let enclosed = surface.fixture_at(Stated(&c));
        let want = |f: f64| unit.eval(f - f.floor(), 0.4);
        for f in [
            0.0,
            1.0,
            1.0 + 1e-13,
            1.3,
            2.0,
            2.7,
            17.25,
            -1e-13,
            -0.3,
            -1.0,
            -5.6,
        ] {
            let got = crate::eval_in_cover(&surface, Point2::new(over(domain, f), 0.4), band());
            assert!(got.distance(want(f)) < 1e-11, "{domain:?} at {f}: {got:?}");
        }
        for (lo, hi) in [(0.99, 1.01), (1.2, 1.3), (-0.01, 0.01), (2.99, 3.02)] {
            let x = Interval::from_bounds(over(domain, lo), over(domain, hi));
            let got = crate::eval_in_cover(&enclosed, Point2::new(x, c(0.4)), band());
            for k in 0..=20 {
                let p = want(lo + (hi - lo) * f64::from(k) / 20.0);
                for (box_, x) in [(got.x, p.x), (got.y, p.y)] {
                    assert!(
                        box_.lo() <= x + 1e-12 && x - 1e-12 <= box_.hi(),
                        "{domain:?}, [{lo}, {hi}]: {got:?} misses {p:?}"
                    );
                }
            }
        }
    }
}

/// **A wedge's station past the seam reads the wall's own normal**, on
/// every copy of its parameters: beside the seam, on it, and far past it,
/// where the boundary cell's extension leans by up to a radian.
#[test]
fn a_station_past_the_seam_reads_the_walls_normal() {
    use crate::dihedral_side::{Runs, chart_station_jets};
    for domain in INEXACT {
        let wall = tube_over(domain);
        let (a, b) = ((0.8, 0.2), (1.3, 0.8));
        let carrier = on_wall(&tube(), a, b);
        for t in [0.1, 0.4, 0.5, 0.7, 0.95] {
            let f = a.0 + t * (b.0 - a.0);
            let v = a.1 + t * (b.1 - a.1);
            let own = tube().ders(f - f.floor(), v);
            let want = own.du.cross(own.dv).normalize();
            for k in [-2.0, 0.0, 1.0] {
                let (jets, _) = chart_station_jets(
                    &wall,
                    (over(domain, f + k), v),
                    &crate::dihedral::Station::on(&carrier, t),
                    (crate::FaceSense::ALONG, Runs::Along),
                    2.0,
                    band(),
                )
                .unwrap_or_else(|e| panic!("{domain:?}, {f} + {k}: {e:?}"));
                for jet in jets {
                    let got = jet.du.cross(jet.dv).normalize();
                    assert!(
                        (got - want).norm() < 1e-9,
                        "{domain:?}, {f} + {k}: {got:?} for {want:?}"
                    );
                }
            }
        }
    }
}

/// The square tube, closed in `u` over `[0, 1]`, its seam at a corner.
pub(crate) fn square() -> NurbsSurface<f64> {
    let corners = [
        (1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
    ];
    let control = corners
        .iter()
        .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
        .collect();
    let knots = vec![0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0];
    NurbsSurface::new(
        KnotVector::clamped(knots, 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 10],
    )
    .unwrap()
}

/// **A window in the cover is read as its parts in the domain**, joined
/// across the seams at the normal's own turn there: nothing on the tube,
/// which is smooth at its seam, and a right angle on a square one.
#[test]
fn a_window_across_a_seam_is_its_parts_and_the_turn_between_them() {
    let split = |wall: &NurbsSurface<f64>, u: (f64, f64), v: (f64, f64)| {
        let window = super::ChartWindow {
            u_min: u.0,
            u_max: u.1,
            v_min: v.0,
            v_max: v.1,
        };
        crate::chart_cover::windows_in_domain(wall, &[window], None, band()).map(|(parts, turn)| {
            let us: Vec<_> = parts.iter().map(|w| (w.u_min, w.u_max)).collect();
            (us, turn)
        })
    };
    let near = |got: &[(f64, f64)], want: &[(f64, f64)]| {
        got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| (g.0 - w.0).abs().max((g.1 - w.1).abs()) < 1e-12)
    };
    let square = square();
    for (wall, corner) in [(&tube(), 0.0), (&square, core::f64::consts::FRAC_PI_2)] {
        for (u, want, seams) in [
            ((0.2, 0.4), &[(0.2, 0.4)][..], 0.0),
            ((1.2, 1.4), &[(0.2, 0.4)], 0.0),
            ((0.9, 1.1), &[(0.9, 1.0), (0.0, 0.1)], 1.0),
            ((-0.1, 0.1), &[(0.9, 1.0), (0.0, 0.1)], 1.0),
            ((0.9, 2.1), &[(0.9, 1.0), (0.0, 1.0), (0.0, 0.1)], 2.0),
        ] {
            let (parts, turn) = split(wall, u, (0.2, 0.8)).unwrap();
            assert!(near(&parts, want), "{u:?}: {parts:?}");
            // At least the corner's turn, and at most √2 of it.
            let turned = seams * corner;
            assert!(
                turned - 1e-12 <= turn && turn <= 1.42 * turned + 1e-12,
                "{u:?}: {turn} of {turned}"
            );
        }
        assert!(split(wall, (0.0, 9.0), (0.2, 0.8)).is_none());
        // The other channel's seam is charged as this one's.
        let (_, along) = split(wall, (0.9, 1.1), (0.2, 0.8)).unwrap();
        let (_, turned) = split(&wall.transposed(), (0.2, 0.8), (0.9, 1.1)).unwrap();
        assert!((along - turned).abs() < 1e-12, "{along} and {turned}");
    }
    // An open channel's window is its reader's.
    let (parts, _) = split(&tube(), (0.2, 0.4), (0.9, 1.1)).unwrap();
    assert_eq!(parts, [(0.2, 0.4)]);
    let (parts, turn) = split(&doughnut(), (0.9, 1.1), (0.9, 1.1)).unwrap();
    assert!(parts.len() == 4 && turn < 1e-12, "{parts:?}, {turn}");
}

/// **A window that meets a seam is read on both sides of it**, whichever side
/// it reaches it from and whichever end of the domain it is on; one short of it
/// by more than the band is read on its own, moved into the domain. Past an
/// open end a window is cut to the domain by no more than the band's zero, and
/// not read by more.
#[test]
fn a_window_is_read_on_both_sides_of_a_seam_and_not_past_an_open_end() {
    let wall = tube();
    let eps = Tol::witness().eps();
    let read = |u: (f64, f64), v: (f64, f64)| {
        let w = crate::ChartWindow {
            u_min: u.0,
            u_max: u.1,
            v_min: v.0,
            v_max: v.1,
        };
        crate::window_in_domain(&wall, &w, band())
    };
    let us = |u| {
        let parts = read(u, (0.0, 1.0)).unwrap();
        let mut parts: Vec<_> = parts.iter().map(|w| (w.u_min, w.u_max)).collect();
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        parts
    };
    let near = 0.01 * eps;
    for (u, want) in [
        ((0.25, 0.75), vec![(0.25, 0.75)]),
        ((1.25, 1.75), vec![(0.25, 0.75)]),
        ((-0.75, -0.25), vec![(0.25, 0.75)]),
        // Across it.
        ((0.75, 1.25), vec![(0.0, 0.25), (0.75, 1.0)]),
        ((-0.25, 0.25), vec![(0.0, 0.25), (0.75, 1.0)]),
        // Up to it, and from it.
        ((0.5, 1.0), vec![(0.0, 0.0), (0.5, 1.0)]),
        ((1.0, 1.5), vec![(0.0, 0.5), (1.0, 1.0)]),
        ((0.0, 0.5), vec![(0.0, 0.5), (1.0, 1.0)]),
        ((-0.5, 0.0), vec![(0.0, 0.0), (0.5, 1.0)]),
        // Along it.
        ((1.0, 1.0), vec![(0.0, 0.0), (1.0, 1.0)]),
        ((0.0, 0.0), vec![(0.0, 0.0), (1.0, 1.0)]),
        ((2.0, 2.0), vec![(0.0, 0.0), (1.0, 1.0)]),
        // Short of it in the band.
        ((0.5, 1.0 - near), vec![(0.0, 0.0), (0.5, 1.0 - near)]),
    ] {
        let got = us(u);
        let same = got.len() == want.len()
            && got.iter().zip(&want).all(|(a, b)| {
                (a.0 - b.0).abs() <= 1e-15 + near && (a.1 - b.1).abs() <= 1e-15 + near
            });
        assert!(same, "{u:?}: {got:?}, not {want:?}");
    }
    let vs = |v| read((0.25, 0.75), v).map(|parts| [parts[0].v_min, parts[0].v_max]);
    assert_eq!(vs((-near, 1.0 + near)), Some([0.0, 1.0]));
    assert_eq!(vs((0.5, 1.0 + 100.0 * eps)), None);
    assert_eq!(vs((-100.0 * eps, 0.5)), None);
    assert_eq!(vs((f64::NAN, 0.5)), None);
    for (at, off) in [
        ((1.25, 0.5), false),
        ((0.5, 1.0 + near), false),
        ((0.5, 1.0 + 100.0 * eps), true),
        ((0.5, -100.0 * eps), true),
    ] {
        assert_eq!(crate::off_an_open_end(&wall, at, band()), off, "{at:?}");
    }
}

/// **A chain of windows is charged no seam it only reaches the band of**,
/// and is read there in the copy the rest of it is in; one that lies along
/// a seam is read in one copy. A window that ends in the band of a seam
/// its chain passes is charged it. The wall is square, its seam a right
/// angle.
#[test]
fn a_chain_of_windows_is_charged_the_seams_it_passes() {
    let square = square();
    let window = |(u_min, u_max): (f64, f64)| super::ChartWindow {
        u_min,
        u_max,
        v_min: 0.2,
        v_max: 0.8,
    };
    let off = 8.0 * f64::EPSILON;
    for (u, chain, parts, charged) in [
        ((-off, 0.2), (-off, 0.2), 1, false),
        ((0.8, 1.0 + off), (0.8, 1.0 + off), 1, false),
        ((-off, 1.0 + off), (-off, 1.0 + off), 1, false),
        ((-off, -off), (-off, -off), 1, false),
        ((1.0 + off, 1.0 + off), (1.0 + off, 1.0 + off), 1, false),
        ((2.0 + off, 2.0 + off), (2.0 + off, 2.0 + off), 1, false),
        ((0.8, 1.0 + off), (0.8, 1.2), 2, true),
        ((1.0 + off, 1.2), (0.8, 1.2), 2, true),
        ((-off, 0.2), (-0.2, 0.2), 2, true),
    ] {
        let read = crate::chart_cover::windows_in_domain(
            &square,
            &[window(u)],
            Some(&window(chain)),
            band(),
        );
        let (read, turn) = read.unwrap();
        assert_eq!(
            (read.len(), turn > 1.0),
            (parts, charged),
            "{u:?} of {chain:?}: {turn}"
        );
        let inside = |w: &super::ChartWindow<f64>| 0.0 <= w.u_min && w.u_max <= 1.0;
        assert!(read.iter().all(inside), "{u:?} of {chain:?}: {read:?}");
    }
    // Along a seam of the domain's own, the side read is that end's, as a
    // station there is read.
    for (u, end) in [(-off, 0.0), (1.0 + off, 1.0)] {
        let along = window((u, u));
        let read = crate::chart_cover::windows_in_domain(&square, &[along], Some(&along), band());
        let (read, _) = read.unwrap();
        assert_eq!((read[0].u_min, read[0].u_max), (end, end), "at {u}");
    }
}

/// A net whose two sides have the points and weights `first` and `last`, over
/// the knots `across`, the other channel linear.
fn two_sides(
    across: &KnotVector,
    first: &[(Point3<f64>, f64)],
    last: &[(Point3<f64>, f64)],
) -> NurbsSurface<f64> {
    let both = || first.iter().chain(last);
    NurbsSurface::new(
        KnotVector::unit_segment(core::num::NonZeroUsize::MIN),
        across.clone(),
        both().map(|&(p, _)| p).collect(),
        both().map(|&(_, w)| w).collect(),
    )
    .unwrap()
}

/// The greatest of [`crate::pcurve_cache::sides_apart`]'s lengths.
fn most<T: geom_core::Decide>(net: &NurbsSurface<T>, axis: ChartAxis) -> T {
    crate::pcurve_cache::sides_apart(net, axis)
        .unwrap()
        .into_iter()
        .fold(T::zero(), |most, apart| most.max(apart))
}

/// **The sides' bound holds their distance as curves**, in either channel, at
/// any degree, on knots that repeat inside, under weights a thousand times
/// apart; and at an enclosure, where its upper end is a bound too. It is
/// nought where the weights are in one proportion or the side is one point.
///
/// *Breaks if* the bound reads the points alone, if the pairs are cut to the
/// nearer places of a span, if it charges a factor common to a side's weights,
/// or if a scalar's `max` or `abs` loses an upper end.
#[test]
fn the_sides_bound_holds_their_distance_as_curves() {
    let mut rng = test_utils::fuzz::pinned("the sides bound", 0x5ea1_b01d);
    let mut nearest = f64::INFINITY;
    for case in 0..300 {
        let degree = 1 + case % 9;
        let mut knots = vec![0.0; degree + 1];
        let mut at = 0.0;
        for _ in 0..case % 4 {
            at += rng.range(0.05, 1.0);
            knots.extend(vec![at; 1 + rng.below(degree)]);
        }
        knots.extend(vec![at + 1.0; degree + 1]);
        let across = KnotVector::clamped(knots, degree).unwrap();
        let mut side = || -> Vec<(Point3<f64>, f64)> {
            (0..across.control_count())
                .map(|_| {
                    let mut x = || rng.range(-1.0, 1.0);
                    (Point3::new(x(), x(), x()), rng.log_uniform(0.03, 30.0))
                })
                .collect()
        };
        let (first, other) = (side(), side());
        let under = |points: &[(Point3<f64>, f64)], weights: &[(Point3<f64>, f64)]| {
            let both = points.iter().zip(weights);
            both.map(|(&(p, _), &(_, w))| (p, w)).collect::<Vec<_>>()
        };
        for last in [under(&first, &other), other.clone()] {
            let net = two_sides(&across, &first, &last);
            let apart = (0..=200)
                .map(|k| f64::from(k) / 200.0 * (at + 1.0))
                .map(|v| net.eval(0.0, v).distance(net.eval(1.0, v)))
                .fold(0.0, f64::max);
            for (net, axis) in [(net.transposed(), ChartAxis::V), (net, ChartAxis::U)] {
                let bound = most(&net, axis);
                assert!(
                    apart <= bound * (1.0 + 1e-11),
                    "case {case}, degree {degree}, {axis:?}: {apart} past {bound}"
                );
                nearest = nearest.min(bound / apart);
                let enclosed = most(&net.fixture_at(Interval::from_f64), axis).hi();
                assert!(bound <= enclosed, "case {case}: {enclosed} under {bound}");
            }
        }
        let tripled: Vec<_> = first.iter().map(|&(p, w)| (p, 3.0 * w)).collect();
        let bound = most(&two_sides(&across, &first, &tripled), ChartAxis::U);
        assert!(bound <= 1e-14, "case {case}: in one proportion, {bound:e}");
        let one = vec![(Point3::new(0.3, -0.7, 0.1), 0.0); first.len()];
        let point = two_sides(&across, &under(&one, &first), &under(&one, &other));
        assert_eq!(most(&point, ChartAxis::U), 0.0, "case {case}: one point");
    }
    assert!(
        nearest < 2.0,
        "the bound is never nearer than {nearest} times"
    );
}

/// **A side's own scale is no part of its closing.** Rows torn by one weight
/// are open and rows in one proportion close, on scales where the product of
/// two weights is past `f64`'s range; and where the weights of one side leave
/// the range among themselves, no two sides that differ close.
///
/// *Breaks if* the share multiplies a weight of one side by one of the other,
/// or if a share that is no number reads as zero.
#[test]
fn a_seam_closes_alike_at_every_scale_of_its_weights() {
    let across = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let points = [(1.0, 0.0), (0.4, 0.5), (1.0, 1.0)].map(|(x, z)| Point3::new(x, 0.0, z));
    let side = |weights: [f64; 3]| -> Vec<_> { points.into_iter().zip(weights).collect() };
    let closes = |first: [f64; 3], last: [f64; 3]| {
        let net = two_sides(&across, &side(first), &side(last));
        let boxed = net.fixture_at(Interval::from_f64);
        let at = |axis, net: &NurbsSurface<f64>| crate::spline_net_closes(net, axis, band());
        let told = [
            at(ChartAxis::U, &net),
            at(ChartAxis::V, &net.transposed()),
            crate::spline_net_closes(&boxed, ChartAxis::U, band()),
        ];
        assert_eq!(told, [told[0]; 3], "{first:?} beside {last:?}");
        told[0]
    };
    let row = [1.0, 0.7, 2.0];
    let scales = [1e-300, 1e-200, 1.7e-162, 1e-160, 1.0, 1e155, 1e200, 1e300];
    for a in scales {
        for b in scales {
            let first = row.map(|w| a * w);
            for tear in [1.3, 1.0001] {
                let last = [b * row[0], b * row[1] * tear, b * row[2]];
                assert!(
                    !closes(first, last),
                    "torn by {tear}, scales {a:e} and {b:e}"
                );
            }
            assert!(closes(first, row.map(|w| 3.0 * b * w)), "{a:e}, {b:e}");
        }
    }
    for wide in [
        [1e-200, 1e200, 1.0],
        [1e200, 1e-200, 1.0],
        [1e-160, 1e155, 1.0],
    ] {
        for tear in [1.3, 1.0001] {
            let last = [2.0 * wide[0], 2.0 * wide[1] * tear, 2.0 * wide[2]];
            assert!(!closes(wide, last), "{wide:?} torn by {tear}");
        }
        assert!(closes(wide, wide), "{wide:?} beside itself");
    }
}

/// **A lap's gap holds what its seam's weights part it by**: the two rows
/// have the same points and part inside the band by their weights alone, so
/// the net closes and the gap is a bound on that distance, in either channel.
///
/// *Breaks if* the gap is read off the rows' points.
#[test]
fn a_lap_holds_what_its_seams_weights_part_it_by() {
    let wall = tube();
    let last = wall.control_counts().0 * wall.control_counts().1 - 1;
    let mut weights = wall.weights().to_vec();
    weights[last] += 1.5 * band().zero();
    let wall = NurbsSurface::new(
        wall.knot_values_u().clone(),
        wall.knot_values_v().clone(),
        wall.control().to_vec(),
        weights,
    )
    .unwrap();
    let apart = wall.eval(0.0, 0.5).distance(wall.eval(1.0, 0.5));
    assert!(apart > 0.3 * band().zero(), "{apart:e}");
    for (net, axis) in [(wall.transposed(), ChartAxis::V), (wall, ChartAxis::U)] {
        let laps = crate::chart_cover::laps::laps(&net, axis, band()).unwrap();
        assert!(
            laps.gap >= apart,
            "{axis:?}: {:e} under {apart:e}",
            laps.gap
        );
    }
}
