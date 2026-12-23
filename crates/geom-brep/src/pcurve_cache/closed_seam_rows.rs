//! **An image past the seam of a spline chart closed in a channel.** The
//! chart there is the net a period back (C4), never the boundary cell's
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
fn doughnut() -> NurbsSurface<f64> {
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
fn tube_apart(gap: f64) -> NurbsSurface<f64> {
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
fn exchanged(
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
    assert!(off > 0.09, "the carrier leaves the wall: {off:e}");
    let door = certify(&carrier, &image, &wall);
    assert!(
        matches!(door, Err(PcurveCertifyError::Incidence(_))),
        "{door:?}"
    );
    let surface = Surface::Nurbs(Arc::new(wall));
    let bound = super::fitted_lane(
        &carrier,
        &image,
        super::FittedChart::Spline(&surface),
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

/// **The trimmed quadrature lane holds an image to a closed channel's
/// domain, and to nothing past an open one's end**, which check 4 holds.
/// *Breaks if* a run past the seam is read clamped (the first arm answers),
/// a rounding past it is dropped and not answered for the pad, or an iso
/// row's chord is not asked.
#[test]
fn a_trim_past_its_seam_is_refused_and_a_rounding_past_it_is_answered() {
    use crate::props::PropsError;
    use crate::props::quad::{TrimChord, TrimPiece, trim_past_seam};
    use geom_core::interval::certification::Certification as _;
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
        trim_past_seam(&chord, &wall, band())
    };
    for general in [true, false] {
        assert_eq!(read((0.0, 0.2), (1.0, 0.8), general), Ok(0.0));
        for (a, b) in [((0.9, 0.2), (1.1, 0.8)), ((-0.1, 0.2), (0.1, 0.2))] {
            assert!(
                matches!(
                    read(a, b, general),
                    Err(PropsError::QuadratureUnsupported { what }) if what.contains("past the seam")
                ),
                "{a:?} to {b:?}"
            );
        }
        // The seam's speed is 8, and its sup no more than twice that.
        let hair = 64.0 * f64::EPSILON;
        let past = read((0.9, 0.2), (1.0 + hair, 0.8), general).unwrap();
        assert!((8.0 * hair..16.0 * hair).contains(&past), "{past:e}");
        assert_eq!(read((0.9, 0.2), (0.9, 1.1), general), Ok(0.0));
    }
}

// ---------------------------------------------------------------------
// Review probes for PR 10026
// ---------------------------------------------------------------------

/// A tube over `domain` in `u`, quadratic in `v` over three rows, whose last
/// column's middle row stands `gap` off its first's along `y`: the two
/// boundary curves meet at `v = 0` and `v = 1` and stand `gap/2` apart at
/// `v = 1/2`.
fn tube_apart_between_ends(domain: (f64, f64), gap: f64) -> NurbsSurface<f64> {
    let tube = tube();
    let ring: Vec<_> = tube.control().iter().step_by(2).copied().collect();
    let mut control: Vec<Point3<f64>> = ring
        .iter()
        .flat_map(|p| [0.0, 0.5, 1.0].map(|z| Point3::new(p.x, p.y, z)))
        .collect();
    control[8 * 3 + 1].y -= gap;
    let k = [
        0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
    ]
    .map(|x: f64| {
        if x == 1.0 {
            domain.1
        } else {
            domain.0 + x * (domain.1 - domain.0)
        }
    });
    NurbsSurface::new(
        KnotVector::clamped(k.to_vec(), 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        control,
        vec![1.0; 27],
    )
    .unwrap()
}

/// PROBE: a net with one span ALONG the seam `u = d1` and one that leaves
/// past it; the carrier follows the FIRST column (`u = d0`) along the seam.
/// Prints the certificate's envelope beside its own sampled residual and
/// the scan of the wall's value at `u = d1`.
#[test]
fn probe_a_span_along_the_seam_of_a_net_that_crosses_it() {
    let gap = 0.6 * band().zero();
    for domain in [(0.0, 1.0), (0.1, 0.8)] {
        let wall = tube_apart_between_ends(domain, gap);
        assert!(crate::spline_net_closes(&wall, ChartAxis::U, band()));
        let (d0, d1) = domain;
        let length = d1 - d0;
        let image = NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            vec![
                Point2::new(d1, 0.0),
                Point2::new(d1, 1.0),
                Point2::new(d1 + 0.1 * length, 0.5),
            ],
            vec![1.0; 3],
        )
        .unwrap();
        let degree = 4;
        let first = through3(degree, |s| wall.eval(d0, s));
        let second = through3(degree, |s| wall.eval(d0 + 0.1 * length * s, 1.0 - 0.5 * s));
        let mut control = first.control().to_vec();
        control.extend_from_slice(&second.control()[1..]);
        let mut knots = vec![0.0; degree + 1];
        knots.extend(vec![0.5; degree]);
        knots.extend(vec![1.0; degree + 1]);
        let weights = vec![1.0; control.len()];
        let carrier = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(knots, degree).unwrap(),
                control,
                weights,
            )
            .unwrap(),
        ));
        let scan = (0..=200)
            .map(|k| {
                let t = 0.5 * f64::from(k) / 200.0;
                (wall.eval(d1, 2.0 * t) - carrier.eval(t)).norm()
            })
            .fold(0.0, f64::max);
        let read = certify(&carrier, &image, &wall);
        match read {
            Ok(row) => {
                let c = row.certificate();
                println!(
                    "domain {domain:?}: certified; envelope {:e}, sampled max residual {:e}; scan of |S(d1, v) − C| along the seam {scan:e}; gap {gap:e}, band zero {:e}",
                    c.envelope,
                    c.max_residual,
                    band().zero()
                );
            }
            Err(e) => println!("domain {domain:?}: refused {e:?}; scan {scan:e}"),
        }
    }
}

/// PROBE (claim 5): `eval_in_cover` against the wall read a whole number of
/// lengths back, at `f64` and at `Interval`, on, past and astride a seam.
#[test]
fn probe_eval_in_cover_reads_the_chart_the_bound_reads() {
    let wall = tube();
    let surface = Surface::Nurbs(Arc::new(wall.clone()));
    for u in [
        0.0, 1.0, 1.0 + 1e-15, 1.0 + 1e-13, 1.0 + 1e-10, 1.0 + 1e-8, 1.3, 2.0, 2.7, 17.25, -1e-15, -1e-10, -0.3,
        -1.0, -5.6, 1.0e6 + 0.3,
    ] {
        let got = crate::eval_in_cover(&surface, Point2::new(u, 0.4), band());
        let back = u - u.floor();
        let want = wall.eval(back, 0.4);
        let want_end = wall.eval(if back == 0.0 && u > 0.5 { 1.0 } else { back }, 0.4);
        let off = (got - want).norm().min((got - want_end).norm());
        let ext = (wall.eval(u, 0.4) - want).norm();
        println!("u = {u:e}: cover read is {off:e} off the net a turn back (the extension is {ext:e} off)");
        assert!(off < 1e-9, "u = {u}: {off:e}");
    }
    let c = Interval::from_f64;
    let enclosed = surface.fixture_at(Stated(&c));
    for (lo, hi) in [(0.99, 1.01), (1.0, 1.0), (1.0 - 1e-12, 1.0 + 1e-12), (1.2, 1.3), (-0.01, 0.01), (2.99, 3.02)] {
        let got = crate::eval_in_cover(
            &enclosed,
            Point2::new(Interval::from_bounds(lo, hi), c(0.4)),
            band(),
        );
        for k in 0..=20 {
            let u = lo + (hi - lo) * f64::from(k) / 20.0;
            let p = wall.eval(u - u.floor(), 0.4);
            use geom_core::Bounds as _;
            let holds = got.x.lo() <= p.x + 1e-12 && p.x - 1e-12 <= got.x.hi()
                && got.y.lo() <= p.y + 1e-12 && p.y - 1e-12 <= got.y.hi();
            assert!(holds, "[{lo}, {hi}] at {u}: {got:?} misses {p:?}");
        }
        use geom_core::Bounds as _;
        println!("[{lo}, {hi}]: x width {:e}, y width {:e}", got.x.hi() - got.x.lo(), got.y.hi() - got.y.lo());
    }
}
