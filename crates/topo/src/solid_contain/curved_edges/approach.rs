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
//! **The step is posed across the ray.** The way from the edge to the ray is
//! square to the ray, so the step reads only the part of the edge's direction
//! that is square to it too ([`Search::across`]). Read off the whole direction,
//! what matters is lost beside a shallow ray in what the two have along the ray,
//! and the place is then known only to a rounding over the square of the sine.
//!
//! **It has settled where what is left to go cannot move the distance** by more
//! than [`SETTLED`] of ε ([`Search::settled`]). That is asked once, where the
//! steps end, and of the distance, since that is what the verdict reads. What
//! is left goes with the place, as the two ends of [`Approach::advance`].
//!
//! **Over a box the search settles for its middle**, and what is left is the
//! middle's. That a member's would settle as well is asked of the steps
//! ([`Search::closes`]): each has to be the shorter, by a tenth, for every
//! member and wherever it passes. It fails where the ray stands off the edge by
//! about the edge's radius times the square of the sine between them. There two
//! places become one, and a member started beside the middle's goes elsewhere or
//! nowhere.

use geom_core::{Band, Point3, Vec3};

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

/// How much of the way left a step may leave, for the search to go by it.
const SHRINKS: f64 = 0.9;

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
        let step = search.turned(near);
        // Twice as far as any member's place lies, so that where they lie is
        // itself read off steps that shrink there.
        let about = search.held(near + step * T::from_f64(2.0));
        let boxed = step.structure_ends().is_some_and(|ends| ends.width() > 0.0);
        if boxed && !search.closes(about) {
            return Err(begun);
        }
        let own = search.held(near + step);
        if own.structure_ends().is_none() {
            return Err(begun);
        }
        Some((own, search.on(own)))
    };
    // At the members' own places, and by what is left open of the middle's: at
    // the one place it would miss most members' on a shallow ray, and without
    // what is open the crossings beside a flat arc part from it at the least ε.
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
        let foot = self.span.carrier().foot(on, near, self.band);
        #[expect(
            clippy::disallowed_methods,
            reason = "a foot's seed: the search steps on from any place of the carrier, and what it settles at `Span::read` reads"
        )]
        let seed = foot.seed();
        Self::place(seed)
    }

    /// How far the ray passes from the edge's place `t`.
    fn gap(&self, t: T) -> T {
        (self.span.carrier().eval(t) - self.on(t)).norm()
    }

    /// The edge's velocity across the ray at `t`: nothing where the ray runs
    /// along its tangent.
    fn across(&self, t: T) -> Vec3<T> {
        let (tau, d) = (self.span.carrier().deriv(t), self.ray.dir.get());
        tau - d * tau.dot(d)
    }

    /// From `t` to where the edge's tangent there comes nearest the ray.
    fn step(&self, t: T) -> T {
        let across = self.across(t);
        across.dot(self.on(t) - self.span.carrier().eval(t)) / across.norm_squared()
    }

    /// The tangent step with the edge's curvature in it: Newton's, for where
    /// the distance from the ray is stationary.
    fn turned(&self, t: T) -> T {
        let (carrier, across) = (self.span.carrier(), self.across(t));
        let apart = self.on(t) - carrier.eval(t);
        across.dot(apart) / (across.norm_squared() - carrier.deriv2(t).dot(apart))
    }

    /// **Whether a step from anywhere in `t` leaves at most [`SHRINKS`] of the
    /// way**, at every member. The tangent's line leaves out how the edge bends
    /// away from it: a step leaves the edge's second derivative towards the ray,
    /// over the square of its speed across the ray, of the way it had to go.
    fn closes(&self, t: T) -> bool {
        let (carrier, across) = (self.span.carrier(), self.across(t));
        let apart = self.on(t) - carrier.eval(t);
        most(carrier.deriv2(t).dot(apart) / across.norm_squared()) <= SHRINKS
    }

    /// Whether the ray runs exactly along the edge's tangent at `t`. Over a
    /// box the speed across it is never exactly nothing.
    fn runs_along(&self, t: T) -> bool {
        let across = self.across(t);
        across.norm_squared().point_value() == Some(0.0)
    }

    /// How long the step from `t` still is.
    fn left(&self, t: T) -> f64 {
        value(self.step(t)).abs()
    }

    /// The place to try after `near`: the tangent step's, where the ray passes
    /// it nearer, or no farther by what moves no verdict and the way left
    /// shrinks; or else the foot's, where that is nearer. `None` where neither
    /// is.
    ///
    /// The allowance is for rounding, which can lift the distance at a place
    /// that is nearer: at the least ε a ray beside a flat arc reads nothing
    /// without it. The foot is for a bend that throws the tangent's step past
    /// the place, where it lets a few boxes in a thousand settle.
    fn after(&self, near: T) -> Option<T> {
        let gap = value(self.gap(near));
        let closer = |next: &T| value(self.gap(*next)) < gap;
        let level = |next: &T| {
            value(self.gap(*next)) <= gap + SETTLED * self.band.zero()
                && self.left(*next) < SHRINKS * self.left(near)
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
        let search = geom_core::work::Search::open();
        for _ in 0..PLACES {
            search.round();
            match self.after(near) {
                Some(next) => near = next,
                None => break,
            }
        }
        self.settled(near)
            .ok_or_else(|| self.ray.param(self.on(near)))
    }

    /// **Whether the search has settled at `near`** (module docs): whether what
    /// is left to go from the box's middle moves the distance by [`SETTLED`] of ε
    /// at most. A distance under ε is asked as one of ε. It reads as on the edge
    /// however far under it lies, and one under [`SETTLED`] of ε could move by no
    /// more than itself, so it would settle however long the step (no row holds
    /// this, and it turns a few boxes in ten thousand).
    ///
    /// What is left is ten times the step: with each step at most [`SHRINKS`] of
    /// the one before, that is all that could follow. A member's own steps are
    /// asked for that in [`approach`].
    ///
    /// The distance is least where the step ends, and there it is a side of a
    /// right triangle: the step's way across the ray is the other, and the
    /// distance now is the long one. The shorter it is the more it moves, so
    /// over a box the nearest member is asked. So is the fastest across the ray,
    /// where a box turns the ray or moves the edge.
    fn settled(&self, near: T) -> Option<Settled<T>> {
        if self.runs_along(near) {
            return Some(Settled {
                near,
                open: 0.0,
                along: true,
            });
        }
        let left = 10.0 * self.left(near);
        let zero = self.band.zero();
        let gap = least(self.gap(near)).max(zero);
        let across = most(self.across(near).norm()) * left;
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
