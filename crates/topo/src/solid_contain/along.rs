//! **Which of two crossings a ray makes first** ([`OnSurfaces`]), for the
//! running count ([`crate::ray_walk::Crossings::first_count_as`]).
//!
//! A crossing's advance is off by its carrier's rounding *over the sine the
//! ray meets it at*, so two advances close together say nothing of their
//! order where either meeting is shallow. **So the order is read off the
//! carriers, as they are stored**: it is shown where each crossing's place
//! reads on its own side of the other's carrier past the band.
//!
//! A [`Run`] says what a distance off the carrier means along the ray. Let
//! the ray meet `A` at the sine `a` and `B` at `b`, `g` apart along it, and
//! let a root's place be good to `δ` off its own carrier, the rounding of a
//! distance read there included.
//! - `A`'s place is off by `δ/a` along the ray, and stands `b·g` off `B`:
//!   that reading is good to `δ·b/a`.
//! - `B`'s is off by `δ/b`, and stands `a·g` off `A`: good to `δ·a/b`.
//!
//! One of the two ratios is at most one, so one of the two readings is good
//! to `δ` and has its true sign past the band. Nothing here has to know
//! which. The other alone can be wrong by many bands, so a decided reading
//! beside one in band, or beside its opposite, shows nothing.
//!
//! What makes `δ` a rounding is the door that places the root on its carrier
//! (`geom_brep::curve_face::line_quadric`), whatever the sine; the row
//! `every_root_but_a_toruss_is_placed_on_its_own_carrier` holds it. *Not yet:* a
//! torus's root is placed off it by more than the band at a thin tube or a
//! large ring
//! (`work/oneround/a-lines-root-on-a-thin-ring-is-placed-tens-of-epsilon-off-its-crossing.md`).
//!
//! **An order not shown is no refusal**: the count sums the two, and the
//! sum is the same in either order. **Two with no run go by their spans**,
//! each its advance and the charge offered with it: a spline's root, and a
//! cone's whose side is not read.

use geom_core::{Decide, Margin, Point3, Real as _, Sign};

use super::{RayHit, Value, Waiting};
use crate::entity::FaceKey;
use crate::ray_walk::OnRay;

/// **A stretch of a ray that holds one crossing of a carrier and no
/// other**, `None` at an end that no other crossing bounds.
///
/// What bounds it: nothing on a plane, crossed once; the place half way
/// between the two on a wall (round or elliptic), a sphere, a spheroid and a
/// cone, whose residual keeps one sign between them; on a cone that a ray
/// crosses once on the run it was read over, that run's ends, since the other
/// crossing may stand anywhere past them; and on a torus the
/// turns that its count was read at ([`super::torus_ray`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stretch<T> {
    pub(super) from: Option<T>,
    pub(super) to: Option<T>,
}

impl<T> Stretch<T> {
    /// The whole ray.
    pub(super) const fn whole() -> Self {
        Self {
            from: None,
            to: None,
        }
    }

    /// The stretch `from` to `to`.
    pub(super) fn over((from, to): (T, T)) -> Self {
        Self {
            from: Some(from),
            to: Some(to),
        }
    }

    pub(super) fn map<U>(self, mut to: impl FnMut(T) -> U) -> Stretch<U> {
        Stretch {
            from: self.from.map(&mut to),
            to: self.to.map(&mut to),
        }
    }
}

impl<T: Decide> Stretch<T> {
    /// The stretches about a carrier's two crossings at `ts`, in the order
    /// given, parted half way. A crossing that is poison poisons both, so
    /// neither shows an order.
    pub(super) fn halves(ts: [T; 2]) -> [Self; 2] {
        let half = geom::mid_param(ts[0], ts[1]);
        let near = Self {
            from: None,
            to: Some(half),
        };
        let far = Self {
            from: Some(half),
            to: None,
        };
        // A pair closer than the band reads apart is a tangent ray, and
        // offers no crossing, so any scalar's own place tells the two.
        match (ts[0].middle(), ts[1].middle()) {
            (Some(a), Some(b)) if b < a => [far, near],
            _ => [near, far],
        }
    }
}

/// **A ray's crossing of a carrier**, as the carrier's door reads it: its
/// advance, the way the residual climbs along the ray there, and its
/// stretch.
#[derive(Clone, Copy, Debug)]
pub(super) struct Crossing<T> {
    pub(super) t: T,
    pub(super) climbs: Sign,
    pub(super) stretch: Stretch<T>,
}

impl<T: Decide> Crossing<T> {
    /// The crossings `ts` of a convex carrier (a wall, a sphere, a
    /// spheroid), in order: the ray enters at the first and leaves at the
    /// second.
    pub(super) fn pair(ts: [T; 2]) -> [Self; 2] {
        let [near, far] = Stretch::halves(ts);
        let at = |t, climbs, stretch| Self { t, climbs, stretch };
        [
            at(ts[0], Sign::Negative, near),
            at(ts[1], Sign::Positive, far),
        ]
    }
}

/// **A crossing of `face`'s carrier as the order reads it**: on its stretch
/// a place lies past the crossing just where the residual there has the sign
/// it climbs to, and off it, just where it is past the stretch's far end.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Run<T> {
    pub(super) face: FaceKey,
    /// Whether the carrier's residual climbs along the ray there.
    pub(super) climbs: bool,
    pub(super) stretch: Stretch<T>,
}

impl<T> Run<T> {
    /// The run of a crossing on `face`, `climbs` the sign its carrier's
    /// residual climbs at; none where that is not read.
    pub(super) fn about(face: FaceKey, climbs: Sign, stretch: Stretch<T>) -> Option<Self> {
        (climbs != Sign::Zero).then_some(Self {
            face,
            climbs: climbs == Sign::Positive,
            stretch,
        })
    }
}

/// The crossings that a place on the ray stands for ([`Run`]).
type Runs<T> = [Option<Run<T>>; 2];

/// How far a place stands past the crossings of [`Runs`], the most and the
/// least.
struct Past<T> {
    most: T,
    least: T,
}

/// A ray's line, on the value channel, and the body whose surfaces the
/// order of its crossings is read off (module docs).
pub(crate) struct OnSurfaces<'a, T: geom_core::Real> {
    body: &'a crate::Body<T>,
    line: (Point3<Value<T>>, geom_core::Vec3<Value<T>>),
}

impl<'a, T: geom_core::Real> OnSurfaces<'a, T> {
    /// For the crossings of `line` with faces of `body`.
    pub(crate) fn new(body: &'a crate::Body<T>, line: geom::Line<T>) -> Self {
        Self {
            body,
            line: (
                line.origin.map(super::value),
                line.dir.get().map(super::value),
            ),
        }
    }

    /// **How far the ray at `at` stands past `run`'s crossing**: positive
    /// past it, negative before it, a distance off its carrier within the
    /// stretch and along the ray off it.
    fn beyond(&self, at: Value<T>, run: &Run<Value<T>>) -> Value<T> {
        let (q, d) = self.line;
        let surface = self.body.proven_face(run.face).expect_described();
        let off = geom_brep::implicit_residual(&surface.value_view(), q + d * at);
        let climb = if run.climbs {
            off
        } else {
            Value::<T>::zero() - off
        };
        let climb = run.stretch.to.map_or(climb, |to| climb.max(at - to));
        run.stretch.from.map_or(climb, |from| climb.min(at - from))
    }

    /// How far `at` stands past the crossings of `on` ([`Self::beyond`]);
    /// none where it stands for none.
    fn past_all(&self, at: Value<T>, on: &Runs<Value<T>>) -> Option<Past<Value<T>>> {
        let read = on.iter().flatten().map(|run| self.beyond(at, run));
        read.map(|x| Past { most: x, least: x })
            .reduce(|all, one| Past {
                most: all.most.max(one.most),
                least: all.least.min(one.least),
            })
    }

    /// The margin of `a` before `b` ([`OnRay::past`]), each its runs and its
    /// place, `a`'s far end and `b`'s near one: both readings, by the one
    /// that shows it less; by the places alone where neither has a run.
    ///
    /// **An edge stands for a crossing of each of its faces**, and its ends
    /// hold both. So its near end is past `a` only where each of the two is,
    /// and what is said of a pair is said of `a` and each of them.
    fn before(
        &self,
        (a, far): (&Runs<Value<T>>, Value<T>),
        (b, near): (&Runs<Value<T>>, Value<T>),
    ) -> Margin<Value<T>> {
        let off_b = self.past_all(far, b).map(|past| past.most);
        let off_a = self
            .past_all(near, a)
            .map(|past| Value::<T>::zero() - past.least);
        Margin::of(match (off_b, off_a) {
            (Some(x), Some(y)) => x.max(y),
            // The other is a place on no carrier read here, good to a
            // rounding along the ray, and this carrier says it alone.
            (Some(x), None) | (None, Some(x)) => x,
            (None, None) => far - near,
        })
    }
}

impl<T: Decide> OnRay<Value<T>, RayHit<Value<T>>, Waiting<Value<T>>> for OnSurfaces<'_, T> {
    /// **Definitely negative only where the ray makes `a` before `b`**, by
    /// the exact order of the two on the carriers as they are stored
    /// (module docs).
    fn past(
        &self,
        (a, of_a): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
        (b, of_b): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
    ) -> Margin<Value<T>> {
        self.before((&a.runs, of_a.1), (&b.runs, of_b.0))
    }

    /// As [`Self::past`] reads the hit that a member may meet there.
    fn past_place(
        &self,
        (a, of_a): (&RayHit<Value<T>>, (Value<T>, Value<T>)),
        at: Value<T>,
        place: &Waiting<Value<T>>,
    ) -> Margin<Value<T>> {
        self.before((&a.runs, of_a.1), (&place.runs, at))
    }
}

#[cfg(test)]
#[path = "along_rows.rs"]
mod rows;
