//! **How far one curve lies off another, or off a surface, over a whole
//! span**, as what decided it says ([`OffBy`]), and the one sum of two.
//!
//! A check that passes "within the band" says that and no more. One that read
//! an enclosure of the distance over the whole span says more: the
//! enclosure's upper end bounds the distance at every point, whatever scalar
//! the body is held at. Two passes may stand two bands apart, so a sum that
//! holds one is never within the band; two bounds sum to a bound, which is
//! compared once. The two are different values here, so that a pass is not
//! summed as a number.

use geom::{Curve3, Surface};
use geom_core::scalar_map::Reads as _;
use geom_core::{Band, CertifiedEnclosure as _, Interval};

use crate::Pcurve;

/// **A certified upper bound on a distance over a whole span**, in metres:
/// the upper end of an enclosure over the whole of it, never a value read at
/// points. Built of the enclosure ([`SpanBound::of`]), or of an end that a
/// limb decided by and kept as a number ([`OffBy::at_most`]), or nothing, where
/// an identity proves it ([`SpanBound::NOTHING`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpanBound(f64);

impl SpanBound {
    /// No distance at all, at any point of the span: for a curve that is
    /// proved on a surface as an identity ([`crate::image_is_on`]), of which
    /// nothing is read.
    pub const NOTHING: Self = Self(0.0);

    /// The upper end of `distance`, an enclosure of the distance at every
    /// point of the span; `None` where it is not certified and finite.
    pub(crate) fn of(distance: Interval) -> Option<Self> {
        let hi = distance.certified_bracket()?.hi();
        (hi.is_finite() && hi >= 0.0).then_some(Self(hi))
    }

    /// The bound, in metres.
    #[must_use]
    pub fn metres(self) -> f64 {
        self.0
    }
}

/// **A distance over a whole span, decided within the band**: by a bound, or
/// by a pass that hands none on (the module docs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OffBy {
    /// At most this, everywhere on the span.
    Bound(SpanBound),
    /// Within the band, as the check that passed it reads the distance, and
    /// no more: a closed form's residual, a line's two ends, a reading taken
    /// at the body's own scalar. It counts the whole band at least
    /// ([`crate::distance_within`] says how much over a residual may stand),
    /// which leaves nothing for a second distance.
    Pass,
}

impl OffBy {
    /// [`Self::Bound`] of `distance`'s upper end, and [`Self::Pass`] where
    /// it has none ([`SpanBound::of`]).
    pub(crate) fn enclosed(distance: Interval) -> Self {
        SpanBound::of(distance).map_or(Self::Pass, Self::Bound)
    }

    /// [`Self::Bound`] of `hi`, the upper end of an enclosure over the whole
    /// span that a limb read and kept as a number, and [`Self::Pass`] where it
    /// is not finite. The caller says of which enclosure it is the end: nothing
    /// in a number does.
    pub(crate) fn at_most(hi: f64) -> Self {
        Self::enclosed(Interval::from_bounds(0.0, hi))
    }

    /// **Two distances end to end, where they are within the band as one**:
    /// both bounds, their sum rounded up and compared with ε once. `None`
    /// where it is past ε, or where either is a pass.
    #[must_use]
    pub fn sum_within(self, other: Self, band: Band) -> Option<SpanBound> {
        let (Self::Bound(a), Self::Bound(b)) = (self, other) else {
            return None;
        };
        let at = |b: SpanBound| Interval::from_bounds(b.0, b.0);
        SpanBound::of(at(a) + at(b)).filter(|sum| crate::ssi::certify::clears(sum.0, band))
    }
}

/// **How an edge's image on a face lies off the edge's carrier**
/// ([`crate::Certificate::image_within`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageOff {
    /// A stored row, as far off as was read of it ([`image_off`]).
    Row(OffBy),
    /// The carrier's projection onto a plane, which stores no row: as far off
    /// as the carrier is from that plane, the other of its pair.
    Projection,
}

/// **How far an edge's image on an analytic chart lies from its carrier over
/// the edge's span**: the projected row's envelope read again at `Interval`
/// from the brackets of what is stored
/// (`crate::pcurve_cache::projected::image_distance`), so it encloses the
/// distance whatever the body's scalar. At a point scalar the row's own certificate does not:
/// its frame's and its fidelity's terms are computed at that scalar.
///
/// [`OffBy::Pass`] for a row of any other kind, or one whose envelope is not
/// read at `Interval`. Nothing here is a verdict of the body's, whose row was
/// certified at its own scalar, so its decisions are not logged.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a projected row's own certificate, taken at the
// interval scalar from the stored brackets
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the reading only says whether a distance is bounded, and one that is not leaves the pass that decided the row, so no answer rests on a reading in band (ledger row F104)"
)]
#[must_use]
pub fn image_off<T: geom_core::Certifies + geom_core::CertifiedBounds>(
    row: &Pcurve<T>,
    span: (T, T),
    carrier: &Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> OffBy {
    let Some(Pcurve::Projected(image)) = row.read_brackets() else {
        return OffBy::Pass;
    };
    let (carrier, surface) = (carrier.read_brackets(), surface.read_brackets());
    let span = (
        Interval::from_certified(span.0),
        Interval::from_certified(span.1),
    );
    let lane = Some(crate::FittedLane::certified());
    let distance = geom_core::k_stats::sealed(|| {
        crate::pcurve_cache::projected_image_distance(&image, span, &carrier, &surface, band, lane)
    })
    .dropped_under("F104");
    let ends = distance.ok().and_then(geom_core::Held::ends);
    ends.map_or(OffBy::Pass, |d| {
        OffBy::enclosed(Interval::from_bounds(d.lo(), d.hi()))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows {
    use super::OffBy;
    use geom_core::{Band, Interval};

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    /// `lo..hi` of the band.
    fn enclosed(lo: f64, hi: f64) -> OffBy {
        let eps = band().zero();
        OffBy::enclosed(Interval::from_bounds(lo * eps, hi * eps))
    }

    /// **A bound is the enclosure's upper end, and one that has none is a
    /// pass.** Red if the lower end is taken, or its middle.
    #[test]
    fn a_bound_is_the_upper_end_of_its_enclosure() {
        let OffBy::Bound(b) = enclosed(0.1, 0.6) else {
            panic!("certified and finite")
        };
        assert_eq!(b.metres(), 0.6 * band().zero());
        let unbounded = Interval::from_bounds(0.0, f64::INFINITY);
        assert_eq!(OffBy::enclosed(unbounded), OffBy::Pass);
        let poison = Interval::from_bounds(f64::NAN, f64::NAN);
        assert_eq!(OffBy::enclosed(poison), OffBy::Pass);
    }

    /// **Two bounds are within the band by their sum rounded up, and a pass
    /// is never one of them.** Two of half the band sum to it exactly and
    /// pass; a hair more on one does not. Red if either is dropped, if the
    /// lower ends are summed, or if a pass counts as nothing.
    #[test]
    fn two_distances_are_within_the_band_by_one_sum() {
        for ((a, b), within) in [
            ((enclosed(0.1, 0.5), enclosed(0.1, 0.45)), true),
            ((enclosed(0.1, 0.6), enclosed(0.1, 0.6)), false),
            ((enclosed(0.0, 0.9), enclosed(0.0, 0.2)), false),
            ((enclosed(0.0, 0.0), enclosed(0.0, 0.9)), true),
            ((OffBy::Pass, enclosed(0.0, 0.0)), false),
            ((OffBy::Pass, OffBy::Pass), false),
        ] {
            assert_eq!(a.sum_within(b, band()).is_some(), within, "{a:?} and {b:?}");
            assert_eq!(b.sum_within(a, band()).is_some(), within, "{b:?} and {a:?}");
        }
        // The sum is rounded up: the band and the least number above
        // nothing are past it, though they add to it in `f64`.
        let (whole, least) = (band().zero(), f64::from_bits(1));
        assert_eq!(whole + least, whole);
        let [whole, least] = [whole, least].map(|x| OffBy::enclosed(Interval::from_bounds(0.0, x)));
        assert_eq!(whole.sum_within(least, band()), None);
    }

    /// **A projected row's distance is bounded at `Interval` from a body at
    /// `f64`**: an arc of a cylinder's section as a cubic net, one control stood
    /// out by the band, so that it bulges off the cylinder a third of the way
    /// along, between the stations a certificate samples. Its image is its foot
    /// on the cylinder. The bound is no less than the farthest of a dense
    /// sampling, and close above it. A circle's image, of
    /// another kind, is a pass. Red if a sample or a lower end is taken for
    /// the bound, or if a row of another kind is given one.
    #[test]
    fn a_projected_rows_image_is_bounded_whatever_the_bodys_scalar() {
        use geom::{Curve3, NurbsCurve3, Surface};
        use geom_core::{Point3, Vec3};
        let tol = geom_core::Tol::witness();
        let (z, x) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), z, x),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let (from, to) = (0.3_f64, 1.1_f64);
        let (m, h) = (0.5 * (from + to), 0.5 * (to - from));
        let at = |phi: f64, r: f64| Vec3::new(r * phi.cos(), r * phi.sin(), r * phi.sin());
        // The arc's quadratic net, its controls times their weights, raised
        // a degree.
        let quadratic = [at(from, 1.0), at(m, 1.0), at(to, 1.0)];
        let (third, w) = (1.0 / 3.0, h.cos());
        let raised = [
            (quadratic[0], 1.0),
            (
                (quadratic[0] + quadratic[1] * 2.0) * third,
                (1.0 + 2.0 * w) * third,
            ),
            (
                (quadratic[1] * 2.0 + quadratic[2]) * third,
                (1.0 + 2.0 * w) * third,
            ),
            (quadratic[2], 1.0),
        ];
        let out = Vec3::new(from.cos(), from.sin(), 0.0) * band().zero();
        let mut controls = raised.map(|(p, w)| Point3::origin() + p * (1.0 / w));
        controls[1] = controls[1] + out;
        let net = NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                .unwrap(),
            controls.to_vec(),
            raised.map(|(_, w)| w).to_vec(),
        )
        .unwrap();
        let arc = Curve3::Nurbs(std::sync::Arc::new(net));
        let row = crate::chart_pcurve_over(&arc, 0.0, 1.0, &cylinder, band()).unwrap();
        assert!(matches!(row, crate::Pcurve::Projected(_)), "{row:?}");
        let OffBy::Bound(b) = super::image_off(&row, (0.0, 1.0), &arc, &cylinder, band()) else {
            panic!("a projected row certifies at Interval")
        };
        let farthest = (0..=1000)
            .map(|k| {
                let t = f64::from(k) / 1000.0;
                let p = row.eval(t);
                cylinder.eval(p.x, p.y).distance(arc.eval(t))
            })
            .fold(0.0, f64::max);
        assert!(farthest > 0.4 * band().zero(), "{farthest:e}");
        // The samples round by a few units of the radius's last place.
        let slack = 8.0 * f64::EPSILON;
        assert!(b.metres() >= farthest - slack, "{b:?} under {farthest:e}");
        assert!(b.metres() <= 2.0 * farthest, "{b:?} far over {farthest:e}");

        let circle = Curve3::circle(Point3::origin(), z, geom_core::Size::fixture(1.0), x);
        let row = crate::chart_pcurve_over(&circle, 0.0, 1.0, &cylinder, band()).unwrap();
        assert_eq!(
            super::image_off(&row, (0.0, 1.0), &circle, &cylinder, band()),
            OffBy::Pass
        );
    }

    /// **A distance is bounded where a point of the curve is not placed that
    /// closely.** An arc on a cylinder over a third of a parameter's unit, a
    /// long way from zero: the parameter's own rounding moves an evaluated
    /// point by more than the band at `Interval`, and the row's certificate,
    /// which evaluates it, refuses there. Its envelope reads the controls, and
    /// the image is a thousandth of the band off. Red if the distance is asked
    /// of the certificate, or with the row's placement.
    #[test]
    fn a_distance_is_read_of_the_controls_and_not_of_points() {
        use geom::{Curve3, NurbsCurve3, Surface};
        use geom_core::scalar_map::Reads as _;
        use geom_core::{Point3, Vec3};
        let tol = geom_core::Tol::witness();
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let t0 = (band().zero() * 1e15).floor() + 0.1;
        let t1 = t0 + 1.0 / 3.0;
        let w = 0.4_f64.cos();
        let at = |phi: f64, r: f64| Point3::new(r * phi.cos(), r * phi.sin(), r * phi.sin());
        let net = NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![t0, t0, t0, t1, t1, t1], 2).unwrap(),
            vec![at(0.3, 1.0), at(0.7, 1.0 / w), at(1.1, 1.0)],
            vec![1.0, w, 1.0],
        )
        .unwrap();
        let arc = Curve3::Nurbs(std::sync::Arc::new(net));
        let row = crate::chart_pcurve_over(&arc, t0, t1, &cylinder, band()).unwrap();
        let OffBy::Bound(b) = super::image_off(&row, (t0, t1), &arc, &cylinder, band()) else {
            panic!("the envelope is read at Interval")
        };
        assert!(b.metres() < 0.01 * band().zero(), "{b:?}");

        let Some(crate::Pcurve::Projected(image)) = row.read_brackets() else {
            panic!("a spline's image on a cylinder is projected")
        };
        let whole = crate::PcurveCache::certify_projected(
            *image,
            Interval::from_bounds(t0, t0),
            Interval::from_bounds(t1, t1),
            &arc.read_brackets(),
            &cylinder.read_brackets(),
            band(),
            Some(crate::FittedLane::certified()),
        );
        assert!(whole.is_err(), "the control: a point is not placed");
    }
}
