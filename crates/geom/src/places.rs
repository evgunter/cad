//! **A place, handed to the evaluator as an `f64`** (DL5.2's place row,
//! `geom_core`'s README, "Numbers in and out of a scalar").
//!
//! A place is an `f64` the code chose to evaluate at: a sample, a
//! station, a cell corner, a foot that is only read. The evaluators of
//! this module take it as an `f64` and answer at the geometry's own
//! scalar, and they exist only where that scalar carries no tangent:
//! `T: SpanLocate<Value = T>` for the curves and surfaces,
//! `T: Real<Value = T>` for a curve's span window, `T: CertifiedBounds`
//! for [`NurbsSurface::project_at`]. No dual meets any of the three, so
//! a geometry that carries a tangent has no place-taking evaluator. It
//! is first read without its tangent, through its `value_view()` (for
//! instance [`NurbsCurve3::value_view`]), and evaluated there.
//!
//! The one step from the `f64` to the scalar is private to this module,
//! so no caller of these evaluators holds a place as a scalar. (A crate
//! whose own evaluators take a scalar parameter steps a place itself,
//! privately and under the same bound: `from-computed-sites.sh` lists
//! each step.) These evaluators are also handed values found by
//! iteration (a projection's foot, a Newton or bisection iterate), which
//! stand in for each member's own, so the step enters every number as
//! its own unknown at `Sym` ([`Real::from_computed`]): no read over a box
//! takes its number as its enclosure (DL5.2, E12). A re-valuation of
//! what is read there at other values refuses rather than reading at a
//! number nobody would have reached there.
//!
//! **A sample is the exception.** A projection's seeding sweep reads the
//! geometry at samples of each span, which the code chose and no search
//! found, so it enters them as places ([`Real::from_place`]) through a
//! step of its own.
//!
//! ```compile_fail,E0599
//! fn at_a_dual(c: &geom::NurbsCurve3<geom_core::Dual64>) {
//!     let _ = c.eval_at(0.5);
//! }
//! ```
//!
//! ```
//! fn at_f64(c: &geom::NurbsCurve3<f64>) -> f64 {
//!     c.eval_at(0.5).x
//! }
//! ```
//!
//! ```compile_fail,E0599
//! fn at_a_dual(s: &geom::Surface<geom_core::DualInterval>) {
//!     let _ = s.eval_at(0.5, 0.5);
//! }
//! ```
//!
//! ```compile_fail,E0599
//! fn at_a_dual(s: &geom::NurbsSurface<geom_core::DualInterval>) {
//!     let _ = s.ders_at(0.5, 0.5);
//! }
//! ```
//!
//! ```
//! fn at_an_interval_with_its_partials(s: &geom::NurbsSurface<geom_core::Interval>) {
//!     let _ = s.ders_at(0.5, 0.5);
//! }
//! ```
//!
//! ```
//! fn at_an_interval(s: &geom::Surface<geom_core::Interval>) -> geom_core::Interval {
//!     s.eval_at(0.5, 0.5).x
//! }
//! ```
//!
//! The step is private to the function, not only to the module:
//!
//! ```compile_fail,E0603
//! let _: f64 = geom::places::at_place(0.5);
//! ```
//!
//! ```
//! fn on_its_values(c: &geom::NurbsCurve3<geom_core::Dual64>) -> f64 {
//!     c.value_view().eval_at(0.5).x
//! }
//! ```
//!
//! **What is read on a value view is not the scalar** (DL5.3: code a
//! dual reaches through its value view returns no `T`). A view's
//! geometry is held at `T::Value`, which code generic over `T` cannot
//! turn back into a `T`: `Real` has no function from one to the other
//! (a solved root's door, [`crate::StoresFoot::found`], takes the root's
//! tangent with it). An `f64` read off it comes back as a `T` through
//! `from_f64` or `from_place`, with a zero tangent, and a gate lists each
//! site (`scripts/gates/from-f64-allowlist.sh`, `from-computed-sites.sh`);
//! `from_computed` answers at `T::Value`. So
//! a point read there cannot be returned as the build's own, and a
//! reader takes it at `T::Value` or takes a selection from it:
//!
//! ```compile_fail,E0308
//! fn a_point_of_the_build<T: geom_core::Decide>(
//!     c: &geom::NurbsCurve3<T>,
//! ) -> geom_core::Point3<T> {
//!     c.value_view().eval_at(0.5)
//! }
//! ```
//!
//! ```
//! fn a_point_on_the_value_channel<T: geom_core::Decide>(
//!     c: &geom::NurbsCurve3<T>,
//! ) -> geom_core::Point3<T::Value> {
//!     c.value_view().eval_at(0.5)
//! }
//! ```
//!
//! ```compile_fail,E0308
//! fn a_scalar_of_the_build<T: geom_core::Real>(x: T) -> T {
//!     x.without_tangent()
//! }
//! ```
//!
//! ```
//! use geom_core::spline::SpanLocate;
//! fn a_selection<T: geom_core::Decide>(x: T, y: T) -> bool {
//!     x.without_tangent().value_channel() < y.without_tangent().value_channel()
//! }
//! ```

use geom_core::scalar_map::MapScalar;
use geom_core::spline::SpanLocate;
use geom_core::{CertifiedBounds, Point2, Point3, Real, Vec2, Vec3};

use crate::curves::{Curve3, CurveWindow2, CurveWindow3, NurbsCurve2, NurbsCurve3, PeriodicNurbs3};
use crate::surfaces::{NurbsSurface, Surface, SurfaceJet, SurfaceProjectionRun, SurfaceWindow};

/// **The step from a place to the scalar**, at a scalar that carries no
/// tangent. Private, and called only in this file
/// (`the_steps_to_a_place_are_this_files_own` pins both). What it means at
/// each scalar the bound admits:
///
/// - `f64` and the probe: the number itself.
/// - `Interval`: the point `[x, x]`; what is evaluated there encloses
///   the geometry's exact value at that point.
/// - `Sym`: its own unknown ([`Real::from_computed`]): some callers hand
///   a number found by iteration, which stands in for each member's
///   own, so none is read at its number over a box; a re-valuation of
///   what is read there at other values refuses, where an exact constant
///   would re-value at a number nobody would have reached there.
fn at_place<T: Real<Value = T>>(x: f64) -> T {
    // from_computed: found — geom::places::at_place: the evaluators' step, handed chosen
    //   samples and found feet and iterates alike, read at and never held
    T::from_computed(x)
}

/// **The step from a sample the code chose to the scalar**, at a scalar
/// that carries no tangent, private as [`at_place`] is: the number itself
/// at `f64` and the probe, the point `[x, x]` at `Interval`, and at `Sym`
/// a node a read over the box takes at its number ([`Real::from_place`]).
/// Every caller is a seeding sweep, whose samples are fixed fractions of a
/// span.
fn at_sample<T: Real<Value = T>>(x: f64) -> T {
    T::from_place(x)
}

macro_rules! value_views {
    ($($family:ident: $($ty:ident)::+ by $projected:path;)*) => {$(
        /// The family `Real::view` reads this type through.
        struct $family;

        impl geom_core::OverScalar for $family {
            type At<S: Real> = $($ty)::+<S>;

            fn projected<S: Real>(x: &$($ty)::+<S>) -> $($ty)::+<S::Value> {
                $projected(x)
            }
        }

        impl<T: Real> $($ty)::+<T> {
            /// This geometry without its tangent: itself, borrowed, where
            /// the scalar carries none, and its projection at a dual
            /// ([`geom_core::scalar_map::MapScalar::projected`]; a
            /// [`Curve3`]'s spline holds its own, and every view of it
            /// reads that one). Places are evaluated on it.
            #[must_use]
            pub fn value_view(&self) -> geom_core::ValueView<'_, $($ty)::+<T::Value>> {
                T::view::<$family>(self)
            }
        }
    )*};
}

value_views! {
    CurveValues: crate::curves::Curve3 by Curve3::held_projection;
    SurfaceValues: crate::surfaces::Surface by MapScalar::projected;
    NurbsCurve2Values: crate::curves::NurbsCurve2 by MapScalar::projected;
    NurbsCurve3Values: crate::curves::NurbsCurve3 by MapScalar::projected;
    NurbsSurfaceValues: crate::surfaces::NurbsSurface by MapScalar::projected;
}

macro_rules! curve_places {
    ($Curve:ident, $Window:ident, $Point:ident, $Vector:ident) => {
        impl<T: SpanLocate<Value = T>> $Curve<T> {
            /// The point at the place `t`.
            #[must_use]
            pub fn eval_at(&self, t: f64) -> $Point<T> {
                self.eval(at_place(t))
            }

            /// The first derivative at the place `t`.
            #[must_use]
            pub fn deriv_at(&self, t: f64) -> $Vector<T> {
                self.deriv(at_place(t))
            }

            /// The point and the first derivative at the place `t`.
            #[must_use]
            pub fn ders1_at(&self, t: f64) -> ($Point<T>, $Vector<T>) {
                self.ders1(at_place(t))
            }
        }

        impl<T: Real<Value = T>> $Window<'_, T> {
            /// The point at the place `t` inside this span.
            #[must_use]
            pub fn eval_in_span_at(self, t: f64) -> $Point<T> {
                self.eval_in_span(at_place(t))
            }

            /// The point at the sample `t` of this span ([`at_sample`]).
            pub(crate) fn sampled_in_span(self, t: f64) -> $Point<T> {
                self.eval_in_span(at_sample(t))
            }

            /// The point and the first and second derivative at the place
            /// `t` inside this span.
            pub(crate) fn ders_in_span_at(self, t: f64) -> ($Point<T>, $Vector<T>, $Vector<T>) {
                self.ders_in_span(at_place(t))
            }

            /// [`Self::ders_in_span_at`] with `other`'s point there: one
            /// place, so at `Sym` the two read one unknown.
            #[allow(clippy::type_complexity)] // a jet beside a point
            pub(crate) fn ders_beside_at(
                self,
                other: Self,
                t: f64,
            ) -> (($Point<T>, $Vector<T>, $Vector<T>), $Point<T>) {
                let at = at_place(t);
                (self.ders_in_span(at), other.eval_in_span(at))
            }
        }
    };
}

curve_places!(NurbsCurve2, CurveWindow2, Point2, Vec2);
curve_places!(NurbsCurve3, CurveWindow3, Point3, Vec3);

impl<T: SpanLocate<Value = T>> Curve3<T> {
    /// The point at the place `t`.
    #[must_use]
    pub fn eval_at(&self, t: f64) -> Point3<T> {
        self.eval(at_place(t))
    }

    /// The point and the first derivative at the place `t`.
    #[must_use]
    pub fn ders1_at(&self, t: f64) -> (Point3<T>, Vec3<T>) {
        self.ders1(at_place(t))
    }

    /// The point and the first and second derivative at the place `t`.
    #[must_use]
    pub fn jet_at(&self, t: f64) -> (Point3<T>, Vec3<T>, Vec3<T>) {
        let at = at_place(t);
        let (c, d1) = self.ders1(at);
        (c, d1, self.deriv2(at))
    }

    /// **The region the carrier occupies between the places `a` and `b`**
    /// ([`Curve3::cover_over`]).
    ///
    /// # Errors
    ///
    /// [`Curve3::cover_over`]'s.
    pub fn cover_over_at(&self, a: f64, b: f64) -> crate::cover::Covered<T> {
        self.cover_over(crate::cover::ParamWindow::new(at_place(a), at_place(b)))
    }

    /// The sup of the speed over every parameter between the places `a`
    /// and `b` ([`crate::carrier_speed::speed_sup_between`]).
    #[must_use]
    pub fn speed_hi_between_at(&self, a: f64, b: f64) -> T {
        crate::carrier_speed::speed_sup_between(self, at_place(a), at_place(b)).get()
    }

    /// Bounds on the speed, and on the second and third derivative, over every
    /// parameter between the places `a` and `b` ([`Self::speed_hi_between_at`],
    /// [`crate::carrier_speed::accel_hi_over`], [`crate::carrier_speed::jerk_hi`]).
    #[must_use]
    pub fn rates_hi_between_at(&self, a: f64, b: f64) -> [T; 3] {
        let (a, b) = (at_place(a), at_place(b));
        [
            crate::carrier_speed::speed_sup_between(self, a, b).get(),
            crate::carrier_speed::accel_hi_over(self, (a, b)),
            crate::carrier_speed::jerk_hi(self),
        ]
    }
}

impl<T: SpanLocate<Value = T>> NurbsSurface<T> {
    /// The point at the place `(u, v)`.
    #[must_use]
    pub fn eval_at(&self, u: f64, v: f64) -> Point3<T> {
        self.eval(at_place(u), at_place(v))
    }

    /// The jet at the place `(u, v)`.
    #[must_use]
    pub fn ders_at(&self, u: f64, v: f64) -> SurfaceJet<T> {
        self.ders(at_place(u), at_place(v))
    }
}

impl<T: Real<Value = T>> SurfaceWindow<'_, T> {
    /// The point at the sample `(u, v)` of this span pair ([`at_sample`]).
    pub(crate) fn sampled_in_span(self, u: f64, v: f64) -> Point3<T> {
        self.eval_in_span(at_sample(u), at_sample(v))
    }

    /// The jet at the place `(u, v)` inside this span pair.
    pub(crate) fn ders_in_span_at(self, u: f64, v: f64) -> SurfaceJet<T> {
        self.ders_in_span(at_place(u), at_place(v))
    }

    /// [`Self::ders_in_span_at`] with `other`'s point there: one place, so
    /// at `Sym` the two read one pair of unknowns.
    pub(crate) fn ders_beside_at(self, other: Self, u: f64, v: f64) -> (SurfaceJet<T>, Point3<T>) {
        let (u, v) = (at_place(u), at_place(v));
        (self.ders_in_span(u, v), other.eval_in_span(u, v))
    }
}

impl<T: SpanLocate<Value = T>> Surface<T> {
    /// The point at the place `(u, v)`.
    #[must_use]
    pub fn eval_at(&self, u: f64, v: f64) -> Point3<T> {
        self.eval(at_place(u), at_place(v))
    }
}

impl<T: CertifiedBounds> NurbsSurface<T> {
    /// [`Self::project`] of the place `p`, a point in space the caller
    /// chose to project from.
    #[must_use]
    pub fn project_at(&self, p: Point3<f64>) -> SurfaceProjectionRun<T> {
        self.project(p.map(at_place))
    }
}

impl<T: CertifiedBounds> PeriodicNurbs3<T> {
    /// **The whole turn from the place `start`** on, as its clamped view
    /// ([`PeriodicNurbs3::clamped_view`]): `None` where the period is no
    /// single number, and where the loop has no view there. The turn is
    /// the period on from its start, which is what a view admits.
    pub(crate) fn turn_from(&self, start: f64) -> Option<NurbsCurve3<T>> {
        let period = self.period().point_value()?;
        let ends = (at_place(start), at_place(start + period));
        self.clamped_view(ends).ok()
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    /// **Each step to a place is this file's own**: `at_place` and
    /// `at_sample` are declared without `pub` of any kind, and no other
    /// file of the crate names either. Red on a `pub`, `pub(crate)` or
    /// `pub(super)` step, and on a caller elsewhere, which the E0603
    /// doctest outside the crate cannot see.
    #[test]
    fn the_steps_to_a_place_are_this_files_own() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let own = test_utils::source::code_only(
            &std::fs::read_to_string(src.join("places.rs")).expect("places.rs reads"),
        );
        let body = own.split("#[cfg(test)]").next().unwrap_or_default();
        for step in ["at_place", "at_sample"] {
            let named = format!("fn {step}");
            let declared: Vec<&str> = body.lines().filter(|l| l.contains(&named)).collect();
            assert_eq!(
                declared,
                [format!("fn {step}<T: Real<Value = T>>(x: f64) -> T {{")],
                "{step} is declared once, at column zero, with no visibility"
            );
            let elsewhere: Vec<std::path::PathBuf> = test_utils::source::rust_sources(&src)
                .into_iter()
                .filter(|path| {
                    !path.ends_with("places.rs")
                        && test_utils::source::code_only(
                            &std::fs::read_to_string(path).expect("a source file reads"),
                        )
                        .contains(step)
                })
                .collect();
            assert!(
                elsewhere.is_empty(),
                "{step} named outside places.rs: {elsewhere:?}"
            );
        }
    }
}
