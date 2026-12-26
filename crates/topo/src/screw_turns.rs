//! **Whether two walls of one screw meet, or stand too near to tell
//! apart**, asked of the curves that they are swept from.
//!
//! A screw moves its section rigidly. Where the section's plane holds the
//! axis, the wall of a curve passes through the plane again at each whole
//! climb: two walls meet exactly where one's curve meets the other's,
//! moved along the axis by some whole number of climbs, and a wall meets
//! itself where its curve does. Where the plane stands square to the
//! axis, a wall passes through it once, and the curves are compared as
//! they stand.
//!
//! # How near the walls are
//!
//! A gap `d` in the section's plane is not the gap between the walls: they
//! lean through the plane, and the way straight from one to the other
//! leaves it. Take two points of the walls `D` apart, and carry both by
//! the screw until the first is in the plane.
//!
//! - **The plane holds the axis** ([`Stance::Along`]). Let the second be
//!   `δ` further from the axis, `ζ` higher, and turned by `φ` in `±π`. The
//!   screw takes it back into the plane at a height of `ζ − cφ` over the
//!   first, for `c = climb/2π`, so `d² ≤ δ² + (ζ − cφ)²`. Both stand at
//!   least `r` from the axis, so `D² ≥ δ² + ζ² + t²` with
//!   `t = 2r·sin(|φ|/2)`, and `r|φ| ≤ κt` for `κ` the largest of
//!   `x/sin x` that such a `t` allows. By Cauchy and Schwarz
//!   `|ζ − cφ| ≤ F·√(ζ² + t²)` with `F = √(1 + (κc/r)²)`, so
//!   `D² ≥ δ² + ((ζ − cφ)/F)²`: the walls are as far apart as the curves
//!   are, *drawn shorter along the axis by `F`*, and so at least `d/F`.
//! - **The plane is square to the axis** ([`Stance::Across`]). Let the
//!   second be `h` higher. Carried back it turns by `h/c`, which moves it,
//!   as seen from the first, by at most `R|h/c|` more, for `R` how far
//!   the first stands from the axis. So `d ≤ F·D` with
//!   `F = √(1 + (R/c)²)`.
//!
//! [`Stance::nearness`] is the band that says so of the curves: `m` for two
//! straight segments drawn shorter, and `F·m` for any others as they
//! stand. The second asks more than it has to where the gap is across
//! the axis, and refuses some walls that stand apart.
//!
//! # One climb answers for every climb
//!
//! For a connected section `A` and the climb `v`: *if `A` is clear of
//! `A + v`, it is clear of every `A + kv`.* Take the strip across the axis'
//! direction between `A`'s two extremes, which each `A + kv` spans too,
//! and `α` an arc of `A` from one side of the strip to the other. It cuts the
//! strip in two. `A + v` misses `α` and is connected, and holds `α`'s end
//! moved by `v`, so it lies wholly on `v`'s side of `α`. Likewise `A + 2v` lies
//! on `v`'s side of `α + v`, and `A` on the other. So `A` is clear of
//! `A + 2v`, and by the same step of each `A + kv` in turn. `A` thickened by any
//! margin is connected too, so the same holds of *nearer than* that margin.
//!
//! A section drawn beside the axis is therefore read against one copy. An
//! outline that runs on into its own next copy is not clear of it, and is
//! read against each that it reaches.
//!
//! Each question here is one pair of curves and one such move. The curves
//! and the climb are what a wall carries (`geom::Surface::screw`), so a
//! reader of two finished walls asks it as the sweep that built them did.

use geom::Curve3;
use geom_brep::curve_pair::{self, Hit, MeetKind, Span, SpanEnd};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{
    Band, Decide, Indeterminate, Interval, Margin, Point3, Real, SpanLocate, UnitVec3,
};

geom_core::decisions! {
    /// What is asked of a screw's section besides its curves' meetings.
    pub enum SectionRead {
        /// Two points of one curve of it stand apart.
        Width,
    }
}

/// **How a screw's section stands to its axis**, with the distance from the
/// axis that sets how much nearer the walls are than the section's curves
/// (module docs).
#[derive(Clone, Copy, Debug)]
pub enum Stance<T: Real> {
    /// In a plane that holds the axis, no nearer to it than this.
    Along {
        /// The axis' direction.
        axis: UnitVec3<T>,
        /// The least distance from the axis.
        nearest: T,
    },
    /// In the plane square to the axis, one of the two curves no further
    /// from it than this.
    Across {
        /// The most distance from the axis.
        farthest: T,
    },
}

/// **What two curves of a section are asked for** so that their walls stand
/// apart ([`Stance::nearness`]).
#[derive(Clone, Copy, Debug)]
pub struct Nearness<T: Real> {
    /// The band for the curves as they stand.
    whole: Band,
    /// The axis, by how much a length along it is drawn shorter, and the
    /// band for the curves drawn so.
    short: Option<(UnitVec3<T>, T, Band)>,
}

impl<T: SpanLocate> Stance<T> {
    /// **What says "apart" of two walls at `band`**, where the two stray
    /// from their screw by `strays` metres together. `None` where a number
    /// it needs is not finite, or a section along the axis is not clear of
    /// it.
    #[must_use]
    pub fn nearness(self, climb: T, strays: f64, band: Band) -> Option<Nearness<T>> {
        let read = |x: T| x.structure_ends().map(|e| Interval::from(e).abs());
        let point = |x: f64| Interval::from_bounds(x, x);
        let apart = point(band.escalate()) + point(strays);
        let over = climb / T::tau();
        let (lean, axis) = match self {
            Self::Along { axis, nearest } => {
                // `x/sin x` at `sin x = D/2r`: it grows with `x`, and is
                // under 21/20 at `π/6`.
                let near = point(certified_lo(read(nearest)?));
                let turn = if certified_hi(apart / near) <= 1.0 {
                    T::integer(21) / T::integer(20)
                } else {
                    T::pi() / T::integer(2)
                };
                (turn * over / nearest, Some(axis))
            }
            Self::Across { farthest } => (farthest / over, None),
        };
        let nearer = (T::one() + lean.powi(2)).sqrt();
        let asked = apart * read(nearer)?;
        Some(Nearness {
            whole: band
                .padded(certified_hi(
                    (asked - point(band.escalate())).max(Interval::zero()),
                ))
                .ok()?,
            short: match axis {
                Some(axis) => Some((axis, nearer, band.padded(strays).ok()?)),
                None => None,
            },
        })
    }
}

impl<T: Real> Nearness<T> {
    /// The distance between two curves as they stand past which their walls
    /// stand apart, in metres.
    #[must_use]
    pub fn most(&self) -> f64 {
        self.whole.escalate()
    }

    /// The band for points that [`Self::drawn`] places.
    fn band(&self) -> Band {
        self.short.map_or(self.whole, |(_, _, band)| band)
    }

    /// `p` where the section is drawn shorter along the axis, about the
    /// world's origin: only distances between such points are read.
    fn drawn(&self, p: Point3<T>) -> Point3<T> {
        match self.short {
            None => p,
            Some((axis, nearer, _)) => {
                let axis = axis.get();
                let height = (p - Point3::origin()).dot(axis);
                p - axis * (height - height / nearer)
            }
        }
    }
}

/// Whether the walls' edges at two points of one curve of a section stand
/// apart.
///
/// # Errors
///
/// The escalation, in band.
pub fn stands_apart<T: Decide>(
    a: Point3<T>,
    b: Point3<T>,
    near: &Nearness<T>,
) -> Result<bool, Indeterminate> {
    let margin = Margin::norm3(near.drawn(a) - near.drawn(b));
    geom_core::k_stats::decide(SectionRead::Width, margin, near.band())
        .map(|read| read == geom_core::Sign::Positive)
        .map_err(geom_core::decision::Escalation::erased)
}

/// Whether the wall of a circle of this radius in a section stands apart
/// from itself: the circle's width, drawn as the axis would shorten it
/// most.
///
/// # Errors
///
/// The escalation, in band.
pub fn circle_stands_apart<T: Decide>(
    radius: T,
    near: &Nearness<T>,
) -> Result<bool, Indeterminate> {
    let width = T::integer(2) * radius;
    let drawn = near.short.map_or(width, |(_, nearer, _)| width / nearer);
    geom_core::k_stats::decide(SectionRead::Width, Margin::of(drawn), near.band())
        .map(|read| read == geom_core::Sign::Positive)
        .map_err(geom_core::decision::Escalation::erased)
}

/// Why [`sections_meet`] gave no answer.
#[derive(Clone, Debug)]
pub enum SectionsUnread {
    /// It is not decided, with the escalation where a margin fell in the
    /// band.
    Undecided(Option<Indeterminate>),
    /// The readings contradict each other: a kernel fault.
    Fault(&'static str),
}

/// **Whether two curves of a screw's section come nearer together** than
/// `near` other than at an end that they hold in common: each a
/// curve in the section's plane with its span, the second already moved.
/// `joined` answers whether an end of the first is that same end of the
/// second by construction. Two lines that hold one are asked for the free
/// end of each, and whether they run back over each other: their walls'
/// angle at the edge they share is the finished body's own question.
///
/// # Errors
///
/// [`SectionsUnread`].
pub fn sections_meet<T: geom::StoresFoot>(
    [(x, over_x), (y, over_y)]: [(&Curve3<T>, (T, T)); 2],
    joined: impl Fn(SpanEnd, SpanEnd) -> bool,
    near: &Nearness<T>,
) -> Result<bool, SectionsUnread> {
    let undecided = SectionsUnread::Undecided;
    if x.as_line().is_some() && y.as_line().is_some() {
        let at = |c: &Curve3<T>, (a, b): (T, T)| (near.drawn(c.eval(a)), near.drawn(c.eval(b)));
        let (a, b, band) = (at(x, over_x), at(y, over_y), near.band());
        let ends = [SpanEnd::Start, SpanEnd::Stop];
        let shared = ends
            .iter()
            .flat_map(|i| ends.iter().map(move |j| (*i, *j)))
            .find(|(i, j)| joined(*i, *j));
        return match shared {
            Some((i, j)) => {
                let at_start = [i == SpanEnd::Start, j == SpanEnd::Start];
                crate::line_segments_fold(a, b, at_start, band)
            }
            None => crate::line_segments_meet(a, b, band),
        }
        .map_err(|source| undecided(Some(source)));
    }
    let off_joint = |m: &curve_pair::Meeting<T>| match (m.on_a, m.on_b) {
        (Hit::End(a), Hit::End(b)) => !joined(a, b),
        _ => true,
    };
    match curve_pair::meet(&Span::new(x, over_x), &Span::new(y, over_y), near.whole) {
        Ok(met) => Ok(met.points.iter().any(off_joint)),
        Err(refusal) if refusal.found.iter().any(off_joint) => Ok(true),
        Err(refusal) => Err(match refusal.fault.kind() {
            MeetKind::Fault { what } => SectionsUnread::Fault(what),
            MeetKind::Escalated(source) | MeetKind::Touch(source) => undecided(Some(source)),
            MeetKind::Unread(_) => undecided(None),
        }),
    }
}
