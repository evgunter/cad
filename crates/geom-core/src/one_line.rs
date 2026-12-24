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
//! (`crates/geom-core/README.md`, "Float rounding"). Between points the
//! session box bounds that rounding stays under the admission floor to
//! the box's diagonal (the family test,
//! `rows::the_readings_fit_under_the_admission_floor_to_the_box_diagonal`),
//! so the overlap, the gap and their ends are plain values, decided as
//! they read. A reader whose points no box bounds reads them past a
//! charge of its own (`profile::seg`'s `on_one_line_charged`).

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

    use crate::exact::Dyadic;
    use crate::test_support::RawEnds as _;
    use crate::{Interval, Point3, Real, Vec3};
    use test_utils::fuzz;

    use super::on_one_line;

    /// `v` as an enclosure.
    fn iv(v: Point3<f64>) -> Point3<Interval> {
        v.map(Interval::from_f64)
    }

    /// Each of `lo`, `hi`, the extent and the gap of `got` lies inside
    /// the enclosure `real` of the same real quantity.
    fn enclosed(got: super::OnOneLine<f64>, real: super::OnOneLine<Interval>) {
        for (what, v, e) in [
            ("lo", got.lo(), real.lo()),
            ("hi", got.hi(), real.hi()),
            ("extent", got.extent(), real.extent()),
            ("gap", got.apart(), real.apart()),
        ] {
            assert!(
                e.lo() <= v && v <= e.hi(),
                "{what}: {v} outside its enclosure {e:?} — {}",
                fuzz::replay()
            );
        }
    }

    /// The exact value of `x`.
    fn exact(x: f64) -> Dyadic {
        Dyadic::of(x).unwrap()
    }

    /// `lo`, `hi`, the extent and the gap of [`on_one_line`]'s formula
    /// over the same `f64` points and axis, each in exact arithmetic:
    /// the real quantities the `f64` reading stands for.
    fn exact_reading(unit: Vec3<f64>, [a0, a1, b0, b1]: [Point3<f64>; 4]) -> [Dyadic; 4] {
        let along = |p: Point3<f64>| {
            [
                (p.x, a0.x, unit.x),
                (p.y, a0.y, unit.y),
                (p.z, a0.z, unit.z),
            ]
            .into_iter()
            .fold(Dyadic::zero(), |sum, (p, o, u)| {
                sum.plus(&exact(p).minus(&exact(o)).times(&exact(u)))
            })
        };
        let a = (Dyadic::zero(), along(a1));
        let b = (along(b0), along(b1));
        let (a_lo, a_hi) = (a.0.clone().min(a.1.clone()), a.0.max(a.1));
        let (b_lo, b_hi) = (b.0.clone().min(b.1.clone()), b.0.max(b.1));
        let lo = a_lo.clone().max(b_lo.clone());
        let hi = a_hi.clone().min(b_hi.clone());
        let extent = hi.minus(&lo);
        let gap = b_lo.minus(&a_hi).max(a_lo.minus(&b_hi));
        [lo, hi, extent, gap]
    }

    /// The farthest any of `lo`, `hi`, the extent and the gap of `got`
    /// stands from its exact value `real`.
    fn error(got: super::OnOneLine<f64>, real: &[Dyadic; 4]) -> f64 {
        [got.lo(), got.hi(), got.extent(), got.apart()]
            .into_iter()
            .zip(real)
            .map(|(v, e)| exact(v).minus(e).magnitude_above())
            .fold(0.0, f64::max)
    }

    /// **The reading's family test: every value fits under the admission
    /// floor between any two points of the session box.** The ends are
    /// drawn anywhere in the box, `±1000` m on each axis, the axis `a`'s
    /// own chord, and the draws binned by the farthest end's reach from
    /// `a0`, from `0.75` of each bin's reach to all of it, up to the box's
    /// diagonal. Each `f64` value of `lo`, `hi`, the extent and the gap
    /// lies within [`crate::tolerance::ADMISSION_FLOOR`] of the same
    /// formula over the same `f64` points and axis read exactly.
    ///
    /// The exact value takes the rounded axis as given. `û` is a unit to
    /// about `2u`, which scales every coordinate along it by as much,
    /// `2u·D` at the diagonal: a sixteenth of the floor, on top of the
    /// error measured here. A common scale moves no gap near zero, and the
    /// sum still fits the floor.
    ///
    /// The same formula at `Interval` encloses each value too, and that is
    /// checked; its width is not the reading's error but the enclosure's
    /// own rounding, the products and sums each widened outward, so the
    /// floor is read against the exact value.
    #[test]
    fn the_readings_fit_under_the_admission_floor_to_the_box_diagonal() {
        let floor = crate::tolerance::ADMISSION_FLOOR;
        let mut rng = fuzz::start("one-line-floor");
        let in_box = |rng: &mut fuzz::Rng| {
            Point3::new(
                rng.range(-1000.0, 1000.0),
                rng.range(-1000.0, 1000.0),
                rng.range(-1000.0, 1000.0),
            )
        };
        for reach in [375.0, 1500.0, 2000.0, 2500.0, 3464.2] {
            let mut worst = 0.0_f64;
            let mut drawn = 0;
            while drawn < fuzz::scaled(20_000) {
                let a0 = in_box(&mut rng);
                let far = in_box(&mut rng);
                let r = (far - a0).norm();
                if r > reach || r < 0.75 * reach {
                    continue;
                }
                let near = |rng: &mut fuzz::Rng| loop {
                    let q = a0
                        + Vec3::new(
                            rng.range(-reach, reach),
                            rng.range(-reach, reach),
                            rng.range(-reach, reach),
                        );
                    let inside = [q.x, q.y, q.z].iter().all(|c| c.abs() <= 1000.0);
                    if inside && (q - a0).norm() <= r {
                        break q;
                    }
                };
                let mut ends = [far, near(&mut rng), near(&mut rng)];
                ends.swap(0, (rng.range(0.0, 3.0) as usize).min(2));
                let [a1, b0, b1] = ends;
                drawn += 1;
                let d = (a1 - a0).normalize();
                let got = on_one_line(d, (a0, a1), (b0, b1));
                let real = on_one_line(
                    d.map(Interval::from_f64),
                    (iv(a0), iv(a1)),
                    (iv(b0), iv(b1)),
                );
                enclosed(got, real);
                worst = worst.max(error(got, &exact_reading(d, [a0, a1, b0, b1])));
            }
            assert!(
                worst <= floor,
                "reach {reach} m: a reading stands {worst:e} from its exact value, \
                 past the floor {floor:e} — {}",
                fuzz::replay()
            );
        }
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
