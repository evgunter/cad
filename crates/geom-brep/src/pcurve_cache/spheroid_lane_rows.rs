//! **An aslant section's image on a spheroid's chart** (`projected`'s
//! spheroid arm), at ratios from a hundredth to a hundred: that it
//! certifies at both scalars, that its bound covers the sampled miss of an
//! image whose stored carrier or stretch is off, and that a carrier moved
//! off the spheroid is refused.

use super::circle_lane_rows::{certifies_projected, lemma_envelopes};
use super::harmonic_sup_rows::{band, sampled_residual};
use super::projected::{FramedCarrier, ProjectedChart, SingularEnds};
use super::*;
use crate::intersect::{PlaneSpheroidSection, plane_spheroid_section};
use core::f64::consts::{FRAC_PI_2, TAU};
use geom::SpheroidRadii;
use geom_core::Interval;

const RADII: [(f64, f64); 6] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
];

/// The radii read at this run's band: a coordinate a hundred long rounds
/// by some `1e-14`, which the bounds lengthen by up to the radii's ratio,
/// so a body that long and a hundred times as thin is undecided, and
/// refused, where the band is finer than `1e-10`.
fn radii() -> impl Iterator<Item = (f64, f64)> {
    let fine = band().zero() < 1e-10;
    RADII
        .into_iter()
        .filter(move |&r| !(fine && r.0.max(r.1) == 100.0))
}

/// The spheroid's centre, axis and a unit direction across it.
fn placed() -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    (
        Point3::new(0.4, -1.1, 0.7),
        Vec3::new(2.0, -1.0, 2.0) / 3.0,
        Vec3::new(1.0, 2.0, 0.0) / 5.0_f64.sqrt(),
    )
}

fn spheroid((a, c): (f64, f64)) -> Surface<f64> {
    let (centre, axis, across) = placed();
    Surface::Spheroid {
        frame: geom::Frame::new(centre, axis, across),
        radii: SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
    }
}

/// The spheroid's section by the plane through `at`, given as the sphere's
/// point `(across, along)` it is stretched from, whose normal is the
/// sphere's own `turn` off the axis, stretched.
fn section((a, c): (f64, f64), turn: f64, at: (f64, f64)) -> Curve3<f64> {
    let (centre, axis, across) = placed();
    let n = (axis * (turn.cos() / c) + across * (turn.sin() / a)).normalize();
    let on = centre + across * (a * at.0) + axis * (c * at.1);
    let plane = Surface::Plane {
        frame: geom::Frame::new(on, n, axis.cross(across)),
    };
    match plane_spheroid_section(&plane, &spheroid((a, c)), band()) {
        Ok(PlaneSpheroidSection::Aslant(carrier)) => carrier,
        other => panic!("({a}, {c}) at {turn}: {other:?}"),
    }
}

/// The sections the rows read: the turn of the sphere's plane from the
/// parallels and the point it passes. The first two run round the axis and
/// the third beside it, near the equator; none meets a pole.
const CUTS: [(f64, (f64, f64)); 4] = [
    (0.4, (0.0, 0.0)),
    (0.9, (0.0, 0.3)),
    (1.5, (0.7, 0.0)),
    (0.2, (0.0, -0.8)),
];

fn moved(carrier: &Curve3<f64>, by: Vec3<f64>) -> Curve3<f64> {
    let Some(conic) = carrier.conic() else {
        panic!("{carrier:?}")
    };
    let (frame, (a, b)) = (conic.frame(), conic.semi_axes());
    Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(frame.origin() + by, frame.axis(), frame.u_ref()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    ))
}

/// **An aslant section certifies on the chart**, whole and in part, at both
/// scalars, inside the band and over its sampled miss.
///
/// Mutants: the height unscaled in the image's box; the form read with
/// heights scaled by `c/a`.
#[test]
fn an_aslant_section_certifies_at_every_ratio() {
    for radii in radii() {
        for (turn, at) in CUTS {
            let carrier = section(radii, turn, at);
            for span in [(0.0, TAU), (0.3, 2.9), (4.0, 7.5)] {
                let what = format!("{radii:?}, cut {turn} at {at:?}, over {span:?}");
                certifies_projected(&what, &carrier, span, &spheroid(radii));
            }
        }
    }
}

/// **The bound covers an image that is off**: with its stored carrier moved
/// or its stored stretch turned, by far more than rounding, the envelope is
/// at least the sampled miss.
///
/// Mutants: the Lipschitz constant read as the sphere's, `1`; the stretch's
/// drift left out.
#[test]
fn the_envelope_covers_an_image_whose_data_are_off() {
    // Most of the bound is reached somewhere, so it is not merely large.
    let mut tightest = f64::INFINITY;
    for radii in radii() {
        let surface = spheroid(radii);
        let least = radii.0.min(radii.1);
        for (turn, at) in CUTS {
            let carrier = section(radii, turn, at);
            let span = (0.0, TAU);
            let (Ok(image), Ok(wide)) = super::circle_lane_rows::derived(&carrier, span, &surface)
            else {
                panic!("{radii:?}, {turn}: derives")
            };
            let off = 1e-4 * least;
            for by in [
                Vec3::new(off, 0.0, 0.0),
                Vec3::new(0.0, 0.0, off),
                Vec3::new(0.6 * off, 0.0, 0.8 * off),
                Vec3::new(-0.6 * off, 0.0, 0.8 * off),
                Vec3::zero(),
            ] {
                let (mut image, mut wide) = (image.clone(), wide.clone());
                let (Pcurve::Projected(p), Pcurve::Projected(p_i)) = (&mut image, &mut wide) else {
                    panic!("{radii:?}, {turn}: projected")
                };
                let (FramedCarrier::Conic { centre, .. }, FramedCarrier::Conic { centre: w, .. }) =
                    (&mut p.carrier, &mut p_i.carrier)
                else {
                    panic!("{radii:?}, {turn}: a conic's")
                };
                *centre = *centre + by;
                *w = *w + by.map(Interval::from_f64);
                if by.norm() == 0.0 {
                    let (
                        ProjectedChart::Spheroid { unstretch },
                        ProjectedChart::Spheroid { unstretch: w },
                    ) = (&mut p.chart, &mut p_i.chart)
                    else {
                        panic!("{radii:?}, {turn}: a spheroid's")
                    };
                    *unstretch *= 1.0 + 1e-4;
                    *w = *w * Interval::from_f64(1.0 + 1e-4);
                }
                let (envelope, wide) = lemma_envelopes(&image, &wide, &carrier, span, &surface)
                    .unwrap_or_else(|e| panic!("{radii:?}, {turn}, {by:?}: {e:?}"));
                let sup = sampled_residual(&image, span, &carrier, &surface, 4096);
                assert!(
                    sup <= envelope && sup <= wide,
                    "{radii:?}, {turn}, {by:?}: {envelope:e} and {wide:e} against {sup:e}"
                );
                tightest = tightest.min(envelope / sup);
            }
        }
    }
    assert!(tightest < 1.2, "the tightest is {tightest} times its miss");
}

/// **A section moved off the spheroid by a few bands is refused**, along the
/// axis and across it.
#[test]
fn a_section_moved_off_is_refused() {
    let (_, axis, across) = placed();
    for radii in radii() {
        let surface = spheroid(radii);
        // The oblique cut, whose moved carrier leaves by a share of the
        // move whichever way it goes.
        let carrier = section(radii, 0.9, (0.0, 0.3));
        for by in [axis, across] {
            // A flat or thin body's section slides along it, so the move is
            // as much longer as the body is.
            let ratio = (radii.0 / radii.1).max(radii.1 / radii.0);
            let off = moved(&carrier, by * (8.0 * ratio * band().escalate()));
            let miss = (0..64)
                .map(|i| {
                    let p = off.eval(TAU * f64::from(i) / 64.0);
                    crate::implicit::implicit_residual(&surface, p).abs()
                })
                .fold(0.0, f64::max);
            assert!(
                miss > band().escalate(),
                "{radii:?}, {by:?}: moved {miss:e}"
            );
            let certified = chart_pcurve_over(&off, 0.0, TAU, &surface, band())
                .and_then(|image| PcurveCache::certify(image, 0.0, TAU, &off, &surface, band()));
            assert!(certified.is_err(), "{radii:?}, {by:?}: off by {miss:e}");
        }
    }
}

/// **A section through a pole certifies from it**, at the pole's own end,
/// reading its azimuth there off the reduced radial.
#[test]
fn a_section_through_a_pole_certifies_from_its_end() {
    let (centre, axis, _) = placed();
    for radii in radii() {
        let surface = spheroid(radii);
        let carrier = section(radii, 0.7, (0.0, 1.0));
        let conic = carrier.conic().unwrap();
        let (x, y) = conic.unit_in_plane(centre + axis * radii.1);
        let pole = y.atan2(x);
        for (span, start) in [((pole, pole + 2.0), true), ((pole - 2.0, pole), false)] {
            let ends = SingularEnds { start, end: !start };
            let what = format!("{radii:?}, from the pole {start}");
            let image = chart_pcurve_over_ends(&carrier, span.0, span.1, ends, &surface, band())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert!(
                image.projected().is_some_and(|p| p.pole().is_some()),
                "{what}"
            );
            let cache =
                PcurveCache::certify(image.clone(), span.0, span.1, &carrier, &surface, band())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let envelope = cache.certificate().envelope;
            let sup = sampled_residual(&image, span, &carrier, &surface, 4096);
            // The samples' own rounding, at coordinates of the body's size.
            let slack = 64.0 * f64::EPSILON * radii.0.max(radii.1).max(1.0);
            assert!(
                envelope >= sup - slack,
                "{what}: {envelope:e} against {sup:e}"
            );
        }
    }
}

/// **An image read past its pole is charged for the turn it reads there**:
/// over a span that starts before the pole that the edge leaves, the azimuth
/// is half a turn off up to it, though the stored carrier is exact.
///
/// Mutant: the pole term's factor zero.
#[test]
fn the_envelope_covers_an_image_read_past_its_pole() {
    let (centre, axis, _) = placed();
    let mut tightest = f64::INFINITY;
    for radii in radii() {
        let surface = spheroid(radii);
        let carrier = section(radii, 0.7, (0.0, 1.0));
        let conic = carrier.conic().unwrap();
        let (x, y) = conic.unit_in_plane(centre + axis * radii.1);
        let span = (y.atan2(x), y.atan2(x) + 2.0);
        let (wide_carrier, wide_surface) = (
            carrier.fixture_at(geom_core::lift::Stated(Interval::from_f64)),
            surface.fixture_at(geom_core::lift::Stated(&Interval::from_f64)),
        );
        let at_start = SingularEnds {
            start: true,
            end: false,
        };
        let (t0, t1) = (Interval::from_f64(span.0), Interval::from_f64(span.1));
        let (Ok(image), Ok(wide)) = (
            chart_pcurve_over_ends(&carrier, span.0, span.1, at_start, &surface, band()),
            chart_pcurve_over_ends(&wide_carrier, t0, t1, at_start, &wide_surface, band()),
        ) else {
            panic!("{radii:?}: derives")
        };
        let early = 1e-4;
        let span = (span.0 - early, span.1);
        let (envelope, wide) = lemma_envelopes(&image, &wide, &carrier, span, &surface)
            .unwrap_or_else(|e| panic!("{radii:?}: {e:?}"));
        let near = (span.0, span.0 + early);
        let sup = sampled_residual(&image, near, &carrier, &surface, 4096);
        assert!(
            sup <= envelope && sup <= wide,
            "{radii:?}: {envelope:e} and {wide:e} against {sup:e}"
        );
        tightest = tightest.min(envelope / sup);
    }
    assert!(tightest < 3.0, "the tightest is {tightest} times its miss");
}

/// **An aslant section's image moves no faster than its bound**, on short
/// pieces of its turn: on a flat body it climbs at the equator by the ratio,
/// and near a long body's tip its point is far from the centre and the point's
/// image on the sphere is not. Near a sphere most of some piece's bound is
/// reached. On a far body it is not: a flat one's latitude is charged the
/// ratio, which the whole conic's speed has in it already.
///
/// Mutant: the latitude's lever read with its heights unscaled.
#[test]
fn an_aslant_sections_image_is_no_faster_than_its_bound() {
    for radii in radii() {
        let mut reached = 0.0_f64;
        for (turn, at) in CUTS
            .into_iter()
            .chain([(0.1, (0.0, 0.98)), (FRAC_PI_2, (0.7, 0.0))])
        {
            let carrier = section(radii, turn, at);
            let (Ok(image), _) =
                super::circle_lane_rows::derived(&carrier, (0.0, TAU), &spheroid(radii))
            else {
                panic!("{radii:?}, {turn}: derives")
            };
            for k in 0..64 {
                let from = TAU * f64::from(k) / 64.0;
                let span = (from, from + 1e-3);
                let what = format!("{radii:?}, cut {turn} at {at:?}, over {span:?}");
                let bound = image.speed_bound(span.0, span.1).unwrap();
                let moves = super::speed_rows::sampled(&image, span, 250, (true, false));
                let (_, rv) = super::speed_rows::dominates(&what, moves, bound);
                reached = reached.max(rv);
            }
        }
        assert!(
            reached > 0.5 || radii.0.max(radii.1) > 2.0 * radii.0.min(radii.1),
            "{radii:?}: the latitude's bound is reached to {reached}"
        );
    }
}
