//! **Two straight spans on one line**: where the projections of two
//! segments on one segment's axis overlap, or how far apart they lie.
//!
//! One reading, in the one crate every reader of two straight spans can
//! see, so each decides its own question on the same values;
//! `geom_brep::curve_pair`'s router reads its gap here. The question
//! comes before any end-against-carrier reading: for any two segments,
//! collinear or not, a point `p` of one and `q` of the other satisfy
//! `|p − q| ≥ |(p − q)·û|`, so projections on a unit `û` that lie apart
//! by more than the band hold every pair of points apart by as much.
//!
//! **The axis and its anchor.** The projections are read along the unit
//! `û` the caller passes (its carrier's or its chord's) from the first
//! span's START, by arc length from there, never from a carrier's origin
//! or the origin of space. Each is one difference and one dot of points
//! as given, a short chain whose rounding is at the spans' own lengths
//! (`crates/geom-core/README.md`, "Float rounding"), so the overlap, the
//! gap and their ends are plain values, decided as they read.

use crate::{Point2, Point3, Real, Vec2, Vec3};

/// The overlap of two intervals on one line. The overlap's ends
/// ([`Self::lo`], [`Self::hi`]) are read off the two intervals, so they
/// cannot disagree with them.
#[derive(Clone, Copy, Debug)]
pub struct OnOneLine<T> {
    /// The first interval as read, its ends in the order given.
    pub a: (T, T),
    /// The second interval as read, its ends in the order given: for
    /// [`on_one_line`](fn@on_one_line), `b`'s ends' projections
    /// `((b0 − a0)·û, (b1 − a0)·û)`, which a caller deciding which end
    /// bounds the overlap reads on their own.
    pub b: (T, T),
}

impl<T: Real> OnOneLine<T> {
    /// The overlap of the intervals `a` and `b`, each a pair of ends in
    /// either order, read by value.
    #[must_use]
    pub fn of(a: (T, T), b: (T, T)) -> Self {
        Self { a, b }
    }

    /// The overlap's lower end: the greater of the two intervals' lower
    /// ends.
    #[must_use]
    pub fn lo(&self) -> T {
        self.a.0.min(self.a.1).max(self.b.0.min(self.b.1))
    }

    /// The overlap's upper end: the lesser of the two intervals' upper
    /// ends.
    #[must_use]
    pub fn hi(&self) -> T {
        self.a.0.max(self.a.1).min(self.b.0.max(self.b.1))
    }

    /// The overlap's signed length: positive an overlap, negative the
    /// gap between the intervals, negated.
    #[must_use]
    pub fn extent(&self) -> T {
        self.hi() - self.lo()
    }

    /// The overlap's middle (between the intervals where they are
    /// apart).
    #[must_use]
    pub fn mid(&self) -> T {
        crate::mid_param(self.lo(), self.hi())
    }

    /// The signed gap between the intervals: positive where they lie
    /// apart, so no point of one comes within it of the other (module
    /// docs). A caller decides it on its own row.
    ///
    /// Where they overlap it is negative by the overlap's DEPTH, the
    /// lesser run from one interval's lower end to the other's upper
    /// end, not by its length: an interval that is a point (a span
    /// across the axis) inside the other reads how deep inside it lies,
    /// where its overlap's length is zero at every depth. Where the
    /// intervals are apart it is the overlap's negated length, bit for
    /// bit; where they overlap it is never above it.
    #[must_use]
    pub fn apart(&self) -> T {
        let (a_lo, a_hi) = (self.a.0.min(self.a.1), self.a.0.max(self.a.1));
        let (b_lo, b_hi) = (self.b.0.min(self.b.1), self.b.0.max(self.b.1));
        (b_lo - a_hi).max(a_lo - b_hi)
    }
}

macro_rules! on_one_line {
    ($(#[$doc:meta])* $name:ident, $point:ident, $vec:ident) => {
        $(#[$doc])*
        #[must_use]
        pub fn $name<T: Real>(
            unit: $vec<T>,
            (a0, a1): ($point<T>, $point<T>),
            (b0, b1): ($point<T>, $point<T>),
        ) -> OnOneLine<T> {
            let along = |p: $point<T>| (p - a0).dot(unit);
            OnOneLine::of((T::zero(), along(a1)), (along(b0), along(b1)))
        }
    };
}

on_one_line!(
    /// **The overlap of the segments `b0 b1` and `a0 a1` projected on the
    /// unit `unit`, read from `a0`** (module docs): `a`'s interval is
    /// `[0, (a1 − a0)·û]`, `b`'s its ends' projections. `unit` is the
    /// caller's normalization of a nonzero vector (its carrier's
    /// direction, or its chord's).
    on_one_line,
    Point3,
    Vec3
);

on_one_line!(
    /// [`on_one_line`](fn@on_one_line) in the plane: the reading for a
    /// planar reader of two straight spans, such as `profile::seg`'s
    /// segment pairs.
    on_one_line_2d,
    Point2,
    Vec2
);

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used)]

    use crate::{Bounds, Interval, Point3, Real, Vec3};
    use test_utils::fuzz;

    use super::on_one_line;

    /// `v` as an enclosure.
    fn iv(v: Point3<f64>) -> Point3<Interval> {
        v.map(Interval::from_f64)
    }

    /// A unit direction drawn uniformly over the cube's directions.
    fn direction(rng: &mut fuzz::Rng) -> Vec3<f64> {
        Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        )
        .normalize()
    }

    /// The farthest any of `lo`, `hi`, the extent and the gap of `got`
    /// stands from either end of the enclosure `real` of the same real
    /// quantity, after checking `real` holds it.
    fn spread(got: super::OnOneLine<f64>, real: super::OnOneLine<Interval>) -> f64 {
        [
            ("lo", got.lo(), real.lo()),
            ("hi", got.hi(), real.hi()),
            ("extent", got.extent(), real.extent()),
            ("gap", got.apart(), real.apart()),
        ]
        .into_iter()
        .map(|(what, v, e)| {
            assert!(
                e.lo() <= v && v <= e.hi(),
                "{what}: {v} outside its enclosure {e:?} — {}",
                fuzz::replay()
            );
            (v - e.lo()).max(e.hi() - v)
        })
        .fold(0.0, f64::max)
    }

    /// **The reading's family test: every value fits under the admission
    /// floor across a kilometre and a half of span.** The same formula at
    /// `Interval`, over the same `f64` points and axis, encloses the real
    /// projections; each `f64` value of `lo`, `hi`, the extent and the
    /// gap lies within [`crate::tolerance::ADMISSION_FLOOR`] of both ends
    /// of its enclosure. The spans are drawn anywhere in the session box,
    /// each end within 1.5 km of `a0`, half of them near each other.
    #[test]
    fn the_readings_fit_under_the_admission_floor_across_a_kilometre_and_a_half() {
        let floor = crate::tolerance::ADMISSION_FLOOR;
        let reach = 1500.0 / 3f64.sqrt();
        let mut rng = fuzz::start("one-line-floor");
        let mut worst = 0.0_f64;
        for _ in 0..fuzz::scaled(20_000) {
            let box_point = |rng: &mut fuzz::Rng| {
                Point3::new(
                    rng.range(-500.0, 500.0),
                    rng.range(-500.0, 500.0),
                    rng.range(-500.0, 500.0),
                )
            };
            let near = |rng: &mut fuzz::Rng, p: Point3<f64>, r: f64| {
                p + Vec3::new(rng.range(-r, r), rng.range(-r, r), rng.range(-r, r))
            };
            let a0 = box_point(&mut rng);
            let scale = reach * 10f64.powf(rng.range(-6.0, 0.0));
            let d = direction(&mut rng);
            let a1 = a0 + d * (scale * rng.range(-1.0, 1.0));
            let b0 = near(&mut rng, a0, scale);
            let b1 = near(&mut rng, a0, scale);
            let got = on_one_line(d, (a0, a1), (b0, b1));
            let real = on_one_line(
                d.map(Interval::from_f64),
                (iv(a0), iv(a1)),
                (iv(b0), iv(b1)),
            );
            worst = worst.max(spread(got, real));
        }
        assert!(
            worst <= floor,
            "a reading stands {worst:e} from its enclosure's end, past the floor {floor:e} — {}",
            fuzz::replay()
        );
    }

    /// **Each projection is read from the first span's start.** Points a
    /// millimetre to ten metres from `a0` along and across a tilted axis,
    /// `a0` at the origin and up to 900 m out: each `f64` projection lies
    /// inside the `Interval` enclosure of `(p − a0)·û`, written out here
    /// over the same `f64` inputs, an enclosure about `u` of the point's
    /// distance from `a0` wide. Red where the projections are read from
    /// the origin of space (`p·û − a0·û`), whose rounding is about `u` of
    /// the points' distance from the origin.
    #[test]
    fn each_projection_is_read_from_the_first_spans_start() {
        let unit = Vec3::new(0.3, -0.7, 0.2).normalize();
        let across = Vec3::new(0.7, 0.3, 0.0).normalize();
        let iu = unit.map(Interval::from_f64);
        for out in [0.0, 30.0, 900.0] {
            let a0 = Point3::new(out * 0.6, out * 0.71, -out * 0.37);
            for s in [1e-3, 0.37, 10.0] {
                let p = |k: f64| a0 + unit * (s * k) + across * (s / 3.0);
                let (a1, b0, b1) = (p(1.0), p(-0.5), p(2.5));
                let got = on_one_line(unit, (a0, a1), (b0, b1));
                let real = |q: Point3<f64>| (iv(q) - iv(a0)).dot(iu);
                for (what, v, e) in [
                    ("a1", got.a.1, real(a1)),
                    ("b0", got.b.0, real(b0)),
                    ("b1", got.b.1, real(b1)),
                ] {
                    assert!(
                        e.lo() <= v && v <= e.hi(),
                        "{out} m out, {s} m along: {what} reads {v}, outside {e:?}"
                    );
                }
            }
        }
    }

    /// **An overlap reads its depth, not its length, and both as plain
    /// values.** A span across the axis projects to a point; one metre
    /// inside a three-metre span its overlap is zero long, and the gap
    /// reads it exactly a metre deep. Red where any charge is taken off
    /// the gap.
    #[test]
    fn a_point_inside_the_other_span_reads_how_deep_it_lies() {
        let x = Vec3::new(1.0, 0.0, 0.0);
        let across = on_one_line(
            x,
            (Point3::new(0.0, 0.0, 0.0), Point3::new(3.0, 0.0, 0.0)),
            (Point3::new(1.0, 1.5, 0.0), Point3::new(1.0, 3.0, 0.0)),
        );
        assert_eq!(across.extent(), 0.0, "the overlap is a point");
        assert_eq!(
            across.apart(),
            -1.0,
            "the gap is the point's depth inside the span"
        );
        let beyond = on_one_line(
            x,
            (Point3::new(0.0, 0.0, 0.0), Point3::new(3.0, 0.0, 0.0)),
            (Point3::new(4.0, 1.5, 0.0), Point3::new(4.0, 3.0, 0.0)),
        );
        assert_eq!(
            beyond.apart(),
            1.0,
            "apart, the gap is the distance between the spans"
        );
    }

    /// **Two spans that meet end to end read an overlap of zero wherever
    /// they lie.** `[0, 3]` and `[3, 5]` along `x̂`, at the origin and
    /// 900 m out along `ŷ`: the overlap and the gap read exactly zero.
    /// Red where a charge widens either.
    #[test]
    fn spans_meeting_end_to_end_read_no_overlap_and_no_gap_wherever_they_lie() {
        let x = Vec3::new(1.0, 0.0, 0.0);
        for out in [0.0, 0.1, 900.0] {
            let p = |s: f64| Point3::new(s + 0.1, out, 0.3);
            let along = on_one_line(x, (p(0.0), p(3.0)), (p(3.0), p(5.0)));
            assert_eq!(
                along.extent(),
                0.0,
                "{out} m out: the overlap is the meeting point"
            );
            assert_eq!(along.apart(), 0.0, "{out} m out: no gap");
        }
    }
}
