//! **Where a ray comes nearest an edge** ([`approach`]).
//!
//! **The search is a choice of place, made on the values.** From each place it
//! steps to where the edge's tangent line comes nearest the ray, and beside the
//! edge each step doubles the digits. Where the tangent is no guide, it goes to
//! the foot of the ray's point. It runs on the edge's whole carrier, from the
//! seed's foot there, so a seed past the edge's end is searched from where it
//! stands. An alternating foot alone closes only the square of the sine of the
//! angle between ray and edge each time, so beside a shallow ray it stops
//! short, at a place that depends on the seed.
//!
//! **It has settled where what is left to go cannot move the distance** by more
//! than [`SETTLED`] of ε ([`Search::settled`]). That is asked once, where the
//! steps end, and it is asked of the distance since that is what the verdict
//! reads. The place itself is known much less well: rounding leaves it open by
//! the size of a unit over the square of the sine, thousands of ε beside a
//! shallow ray, while the distance is flat there. What is left open of the
//! place goes with it, as the two ends of [`Approach::advance`], and an order
//! that needs it finer is decided on those.
//!
//! **What rounding leaves is a bound, and not what the last step happened to
//! be**, so a box settles only where its members do: the bound is taken over
//! the box.

use geom_core::{Band, Point3};

/// Where a ray comes nearest an edge ([`approach`]).
pub(super) struct Approach<T: geom_core::Real> {
    /// The one place that the distance is measured at, and the ray's nearest
    /// point to it.
    pub(super) measured: (T, Point3<T>),
    /// The members' own places on the edge, and the ray's nearest points to
    /// them, which the edge's ends are asked of. `None` where the ray runs
    /// exactly along the edge's tangent.
    pub(super) members: Option<(T, Point3<T>)>,
    /// The advances along the ray between which every member passes the edge,
    /// by what the search leaves open of its place.
    pub(super) advance: (T, T),
}

/// The most places [`approach`] tries.
// work-bound: cap — what is left to go is asked there as where the steps end; a passage it leaves unsettled sets the ray aside, and another is cast
const PLACES: usize = 32;

/// How far what is left to go may move the distance of a settled place, as a
/// share of ε: too little to turn a verdict that reads the distance in ε.
pub(super) const SETTLED: f64 = 0.05;

/// The place [`Search::settle`] ends at.
struct Settled<T> {
    near: T,
    /// How far along the ray the nearest place may lie from it.
    open: f64,
    /// Whether the ray runs exactly along the edge there.
    along: bool,
}

/// **Where `ray` comes nearest the edge, searched from `seed`** (module docs).
/// `Err` where no place settles, with the advance it stopped at.
///
/// **Over a box the ends of the seed's stretch have to settle at the same place
/// as its middle**, or none has: members start all along it, and a ray can pass
/// an edge at two places.
///
/// **The distance is measured at that one place, and `members` holds every
/// member's.** Any place on the edge is a fair one to bound the ray's distance
/// from. But each member passes the edge at a place of its own, which moves by
/// many times the box's width on a shallow ray. So `members` is taken one step
/// of Newton's more, over the box, the edge's curvature in it. That is first
/// order: it leaves out how the slope changes over the members' places, by the
/// square of the box
/// (`work/attempts/a-ray-is-read-clear-of-a-curved-edge-at-a-closest-approach-nothing-shows.md`).
/// The step also carries a dual's derivative, which the place, a value, does
/// not.
pub(super) fn approach<T: geom::StoresFoot>(
    span: &crate::census::EdgeSpan<T>,
    ray: &geom::Line<T>,
    seed: Point3<T>,
    band: Band,
) -> Result<Approach<T>, T> {
    let begun = ray.param(seed);
    let search = Search { span, ray, band };
    let found = search.settle(seed)?;
    if let Some(ends) = begun.structure_ends()
        && ends.width() > 0.0
    {
        for start in [ends.lo(), ends.hi()] {
            let other = search.settle(ray.origin + ray.dir.get() * Search::chosen(start))?;
            if !search.one_place(&found, &other) {
                return Err(begun);
            }
        }
    }
    let near = found.near;
    let measured = (near, search.on(near));
    let members = if found.along {
        None
    } else {
        let own = search.held(near + search.turned(near));
        if own.structure_ends().is_none() {
            return Err(begun);
        }
        Some((own, search.on(own)))
    };
    let s = ray.param(members.unwrap_or(measured).1);
    let open = Search::<T>::chosen(found.open);
    Ok(Approach {
        measured,
        members,
        advance: (s - open, s + open),
    })
}

/// The search of [`approach`]: an edge, a ray and the band it settles by.
struct Search<'a, T: geom_core::Real> {
    span: &'a crate::census::EdgeSpan<T>,
    ray: &'a geom::Line<T>,
    band: Band,
}

/// The middle of `x`; NaN where it has none.
fn value<T: geom::StoresFoot>(x: T) -> f64 {
    x.middle().unwrap_or(f64::NAN)
}

/// The least that `x` is at any member; NaN where it has no value.
fn least<T: geom::StoresFoot>(x: T) -> f64 {
    x.structure_ends().map_or(f64::NAN, |ends| ends.lo())
}

/// The greatest that `x`'s size is at any member; NaN where it has no value.
fn most<T: geom::StoresFoot>(x: T) -> f64 {
    x.structure_ends()
        .map_or(f64::NAN, |ends| ends.lo().abs().max(ends.hi().abs()))
}

impl<T: geom::StoresFoot> Search<'_, T> {
    /// A number the search chose to stand at: a place, and no value of the
    /// box.
    fn chosen(x: f64) -> T {
        T::from_place(x)
    }

    /// The middle of `x`, a place; `None` where it has none.
    fn place(x: T) -> Option<T> {
        x.middle().map(Self::chosen)
    }

    /// The ray's nearest point to the edge's place `t`.
    fn on(&self, t: T) -> Point3<T> {
        self.ray.foot(self.span.carrier().eval(t))
    }

    /// `t` within a spline's domain, where its parameter runs out. Any other
    /// carrier goes on past the edge's ends, and so does the search: whether
    /// the place it settles at is of the edge is the span's to read.
    fn held(&self, t: T) -> T {
        match self.span.carrier() {
            geom::Curve3::Nurbs(spline) => {
                let (from, to) = spline.domain();
                t.max(Self::chosen(from)).min(Self::chosen(to))
            }
            _ => t,
        }
    }

    /// The carrier's place at the foot of `on`, sought from `near`.
    fn foot(&self, on: Point3<T>, near: T) -> Option<T> {
        let on = Point3::new(Self::place(on.x)?, Self::place(on.y)?, Self::place(on.z)?);
        Self::place(self.span.carrier().foot(on, near, self.band).seed())
    }

    /// How far the ray passes from the edge's place `t`.
    fn gap(&self, t: T) -> T {
        (self.span.carrier().eval(t) - self.on(t)).norm()
    }

    /// The square of the edge's speed across the ray at `t`: zero where the ray
    /// runs along its tangent.
    fn across(&self, t: T) -> T {
        let (tau, d) = (self.span.carrier().deriv(t), self.ray.dir.get());
        tau.dot(tau) - tau.dot(d).powi(2)
    }

    /// From `t` to where the edge's tangent there comes nearest the ray.
    fn step(&self, t: T) -> T {
        let carrier = self.span.carrier();
        carrier.deriv(t).dot(self.on(t) - carrier.eval(t)) / self.across(t)
    }

    /// The tangent step with the edge's curvature in it: Newton's, for where
    /// the distance from the ray is stationary.
    fn turned(&self, t: T) -> T {
        let carrier = self.span.carrier();
        let apart = self.on(t) - carrier.eval(t);
        carrier.deriv(t).dot(apart) / (self.across(t) - carrier.deriv2(t).dot(apart))
    }

    /// Whether the ray runs exactly along the edge's tangent at `t`. Over a
    /// box the speed across it is never exactly nothing.
    fn runs_along(&self, t: T) -> bool {
        self.across(t).point_value() == Some(0.0)
    }

    /// How long the step from `t` still is.
    fn left(&self, t: T) -> f64 {
        value(self.step(t)).abs()
    }

    /// **The longest step that rounding alone can leave at `t`**, at any member:
    /// the edge's point and the ray's are each known to a few units of their
    /// size, and the step divides what that puts along the edge by the square of
    /// the speed across the ray.
    fn rounding(&self, t: T) -> f64 {
        let size = |p: Point3<T>| most(p.x) + most(p.y) + most(p.z);
        let on = self.on(t);
        let known = size(on) + size(self.ray.origin) + most(self.ray.param(on));
        let speed = self.span.carrier().deriv(t).norm();
        let across = least(self.across(t));
        if across > 0.0 {
            2.0 * f64::EPSILON * known * most(speed) / across
        } else {
            // Some member's ray may run along the edge.
            f64::INFINITY
        }
    }

    /// The place to try after `near`: the tangent step's, where the ray passes
    /// it nearer, or no farther by what moves no verdict and the way left
    /// shrinks; or else the foot's, where that is nearer. `None` where neither
    /// is.
    fn after(&self, near: T) -> Option<T> {
        let gap = value(self.gap(near));
        let closer = |next: &T| value(self.gap(*next)) < gap;
        let level = |next: &T| {
            value(self.gap(*next)) <= gap + SETTLED * self.band.zero()
                && self.left(*next) < 0.9 * self.left(near)
        };
        Self::place(self.held(near + self.step(near)))
            .filter(|next| closer(next) || level(next))
            .or_else(|| self.foot(self.on(near), near).filter(closer))
    }

    /// The place the search from `seed` ends at, where it has settled there;
    /// `Err`, the advance it stopped at.
    fn settle(&self, seed: Point3<T>) -> Result<Settled<T>, T> {
        let begun = self.ray.param(seed);
        let mut near = self.foot(seed, self.span.middle()).ok_or(begun)?;
        for _ in 0..PLACES {
            if self.left(near) <= self.rounding(near) {
                break;
            }
            match self.after(near) {
                Some(next) => near = next,
                None => break,
            }
        }
        self.settled(near)
            .ok_or_else(|| self.ray.param(self.on(near)))
    }

    /// **Whether the search has settled at `near`** (module docs): whether what
    /// is left to go moves the distance by [`SETTLED`] of ε at most, at every
    /// member. A distance under ε is asked as one of ε, since it reads as on the
    /// edge however far under it lies.
    ///
    /// What is left is twice what rounding leaves, where the step is no longer
    /// than that. A longer one was still closing when the steps ended, each at
    /// most nine tenths of the one before, so ten times it is all there is.
    ///
    /// The distance is least where the step ends, and there it is a side of a
    /// right triangle: the step's way across the ray is the other, and the
    /// distance now is the long one. The shorter it is the more it moves, so
    /// over a box the nearest member is asked.
    fn settled(&self, near: T) -> Option<Settled<T>> {
        if self.runs_along(near) {
            return Some(Settled {
                near,
                open: 0.0,
                along: true,
            });
        }
        let (left, rounding) = (self.left(near), self.rounding(near));
        let left = if left <= rounding {
            2.0 * rounding
        } else {
            10.0 * left
        };
        let zero = self.band.zero();
        let gap = least(self.gap(near)).max(zero);
        let across = most(self.across(near)).sqrt() * left;
        let moves = gap - (gap.powi(2) - across.powi(2)).max(0.0).sqrt();
        let along = most(self.span.carrier().deriv(near).dot(self.ray.dir.get()));
        (moves <= SETTLED * zero).then_some(Settled {
            near,
            open: along * left,
            along: false,
        })
    }

    /// Whether two settled places are one: no farther apart along the ray than
    /// what is left open of each.
    fn one_place(&self, a: &Settled<T>, b: &Settled<T>) -> bool {
        let at = |place: &Settled<T>| value(self.ray.param(self.on(place.near)));
        (at(a) - at(b)).abs() <= a.open + b.open
    }
}
