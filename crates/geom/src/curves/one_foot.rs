//! **One foot of a point on a carrier**: the one search, at `f64`, and
//! the one admission, at the scalar the body is built at (`geom-core`
//! README, DL5.2).
//!
//! A foot is a root of the along-residual `g(t) = C′(t)·(q − C(t))`, the
//! offset of `q` along the carrier's tangent: the derivative of
//! `−½|q − C(t)|²`, zero where the chord from the carrier to `q` is
//! orthogonal to it. It has no closed form on an ellipse, a spiric or a
//! spline, so it is proposed:
//!
//! - **the search** ([`search`]) runs on `f64` places read off the
//!   value channel: Gauss–Newton from the caller's seed, each step halved
//!   until the gap does not grow, held to an interval where the
//!   caller holds one. It then proves an enclosure of the residual's
//!   root about its last iterate: a bracket across which `g` is proved
//!   to change sign ([`geom_core::k_stats::prove`], `curve_foot_bracket`),
//!   widened from a unit in the last place until a proof holds. The
//!   candidate is then bisected to the root inside it, on the residual's
//!   `f64` sign, and a bracket proved about it again where that is
//!   narrower.
//!   A held end the residual is proved not to point into is the foot's
//!   end ([`FootSearch::End`]): the interval's own end, held at `T`,
//!   with nothing to admit;
//! - **the admission** ([`StoresFoot::store_foot`]) enters the candidate
//!   through [`geom_core::solved::decide_admit`] on the residual in
//!   metres, `g / |C′|` (`curve_foot_on`), with the bracket's length
//!   along the carrier as its reach: every candidate the bracket holds
//!   lies within that length of the admitted one, and the root does.
//!
//! The bracket proves a root, not that it is the only one: a bracket
//! about a hairpin's two feet holds both, and a reader decides for every
//! candidate within the reach or refuses ([`geom_core::solved::Reach`]).
//!
//! **At a dual** the foot is the base scalar's, bit for bit: the base's
//! admission runs on the value channel, and the dual side adds the
//! tangent of the equation the root solves, `dt/dp = −(∂g/∂p)/g′(t)`
//! with `g′ = C″·(q − C) − |C′|²`, refusing where `g′` is not decided
//! nonzero (`curve_foot_lift_slope`). No tangent is set to zero.

use geom_core::k_stats::{detached, prove, splice, splice_superseded};
use geom_core::solved::{Checked, Reach, Unadmitted, decide_admit};
use geom_core::{Band, Decide, Dual, Indeterminate, Margin, Point3, Real, Sign, Vec3};

/// The Gauss–Newton steps the search takes at most.
const SEARCH_STEPS: usize = 32;

/// The bisections that move the candidate to the root inside its proved
/// bracket.
const REFINE_STEPS: usize = 64;

/// The halvings a Gauss–Newton step is tried at before the search stops.
const STEP_HALVINGS: usize = 16;

/// The widenings of the bracket the search tries, each twice the last,
/// from [`BRACKET_FIRST`] of `1 + |t|` to about a sixteenth of it.
const BRACKET_TRIES: usize = 48;

/// The first bracket's half width, in units of `1 + |t|`: a unit in the
/// last place. The bracket's length along the carrier is its reach, so
/// it is widened only as far as the residual's reading needs.
const BRACKET_FIRST: f64 = f64::EPSILON;

/// **A root of the along-residual and the enclosure its search proved**:
/// only [`search`] makes one, so a candidate stands beside a bracket a
/// proof read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enclosed {
    candidate: f64,
    bracket: (f64, f64),
    reach: f64,
}

impl Enclosed {
    /// The candidate: the search's last iterate, inside the bracket.
    #[must_use]
    pub const fn candidate(&self) -> f64 {
        self.candidate
    }

    /// The parameters across which the residual was proved to change
    /// sign, `lo ≤ hi`.
    #[must_use]
    pub const fn bracket(&self) -> (f64, f64) {
        self.bracket
    }

    /// The bracket's length along the carrier, in metres: its width
    /// times the caller's bound on the carrier's speed over it.
    #[must_use]
    pub const fn reach(&self) -> f64 {
        self.reach
    }
}

/// The door reads the bracket as the enclosure its search proved, and
/// its length along the carrier as how far another candidate's point
/// could lie ([`geom_core::solved::Encloses`]).
impl geom_core::solved::Encloses for Enclosed {
    fn over(&self) -> (f64, f64) {
        self.bracket
    }

    fn length(&self) -> f64 {
        self.reach
    }
}

/// Which end of a held interval a foot stands at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldEnd {
    /// The interval's lower end.
    Lo,
    /// The interval's upper end.
    Hi,
}

/// **What the search found** ([`search`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FootSearch {
    /// A root, with the enclosure the search proved.
    Root(Enclosed),
    /// An end of the held interval, where the residual was proved not
    /// to point into it: the distance does not fall into the interval
    /// there, so the end is the interval's nearest point near the seed.
    End(HeldEnd),
    /// No enclosure was proved: the search's last iterate, a place.
    Unproved {
        /// The last iterate.
        last: f64,
    },
}

/// The along-residual `C′·(q − C)` and the speed `|C′|`, read at `T`.
fn along<T: Real>(q: Point3<T>, (c, d1): (Point3<T>, Vec3<T>)) -> (T, T) {
    (d1.dot(q - c), d1.norm())
}

/// The middle of a value's bracket: the `f64` the search reads, NaN for
/// poison.
fn mid<V: Decide>(x: V) -> f64 {
    x.structure_bracket()
        .map_or(f64::NAN, geom_core::bracket_mid)
}

/// **The one search of a foot** (module docs): from `seed`, held to
/// `hold` where there is one, on the carrier `jet` reads at a place
/// (its point and first derivative, on the value channel), `speed_hi`
/// a bound on the carrier's speed over every parameter between two
/// places, NaN where there is none.
#[must_use]
pub fn search<V: Decide<Value = V>>(
    jet: impl Fn(f64) -> (Point3<V>, Vec3<V>),
    q: Point3<V>,
    seed: f64,
    hold: Option<(f64, f64)>,
    speed_hi: impl Fn(f64, f64) -> f64,
) -> FootSearch {
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    let read = |t: f64| {
        let (c, d1) = jet(t);
        let off = q - c;
        (mid(d1.dot(off)), mid(d1.dot(d1)), mid(off.norm()))
    };
    let mut t = clamp(seed);
    let (mut g, mut speed2, mut gap) = read(t);
    for _ in 0..SEARCH_STEPS {
        // The Gauss–Newton step, halved until it does not grow the gap: a
        // step that overshoots a far point's foot is shortened, not
        // dropped.
        let mut step = g / speed2;
        let mut taken = None;
        for _ in 0..STEP_HALVINGS {
            let next = clamp(t + step);
            if !next.is_finite() || next == t {
                break;
            }
            let (g1, s1, gap1) = read(next);
            // A step that grows the gap, or reads no number, is not taken.
            if gap1.partial_cmp(&gap).is_some_and(|o| o.is_le()) {
                taken = Some((next, g1, s1, gap1));
                break;
            }
            step *= 0.5;
        }
        let Some(next) = taken else {
            break;
        };
        (t, g, speed2, gap) = next;
    }
    if !t.is_finite() {
        return FootSearch::Unproved { last: t };
    }
    let residual = |t: f64| along(q, jet(t)).0;
    // A held end the residual does not point into: `g ≤ 0` at the lower
    // end and `g ≥ 0` at the upper is a gap that does not fall into the
    // interval, zero where the point stands at the end.
    if let Some((lo, hi)) = hold {
        let out = |end: f64, row| {
            let (r, record) = detached(|| prove(row, Margin::sign_of(residual(end))));
            let out = if end == lo {
                Sign::Negative
            } else {
                Sign::Positive
            };
            if r == Ok(out) || r == Ok(Sign::Zero) {
                splice(record);
                true
            } else {
                splice_superseded(record);
                false
            }
        };
        if t == lo && out(lo, "curve_foot_held_end") {
            return FootSearch::End(HeldEnd::Lo);
        }
        if t == hi && out(hi, "curve_foot_held_end") {
            return FootSearch::End(HeldEnd::Hi);
        }
    }
    // The narrowest bracket about `t` whose sign change is proved, with
    // its proof's record.
    let bracket_about = |t: f64| {
        let mut half = BRACKET_FIRST * (1.0 + t.abs());
        for _ in 0..BRACKET_TRIES {
            let (a, b) = (clamp(t - half), clamp(t + half));
            if a < b {
                let (r, record) = detached(|| {
                    prove(
                        "curve_foot_bracket",
                        Margin::sign_of(residual(a) * residual(b)),
                    )
                });
                if r == Ok(Sign::Negative) {
                    return Some(((a, b), record));
                }
                splice_superseded(record);
            }
            half *= 2.0;
        }
        None
    };
    let Some(((a, b), record)) = bracket_about(t) else {
        return FootSearch::Unproved { last: t };
    };
    // The candidate moved to the root inside the proved bracket by
    // bisection on the residual's `f64` sign, then a bracket proved about
    // it, narrower where the search's iterate stood off the root.
    let sign = |x: f64| mid(along(q, jet(x)).0);
    let (mut lo, mut hi) = (a, b);
    let rising = sign(lo) < 0.0;
    for _ in 0..REFINE_STEPS {
        let m = geom_core::bracket_mid((lo, hi));
        if m <= lo || m >= hi {
            break;
        }
        if (sign(m) < 0.0) == rising {
            lo = m;
        } else {
            hi = m;
        }
    }
    let refined = geom_core::bracket_mid((lo, hi));
    let ((t, (a, b)), record) = match bracket_about(refined) {
        Some(((a2, b2), record2)) if b2 - a2 < b - a => {
            splice_superseded(record);
            ((refined, (a2, b2)), record2)
        }
        Some((_, record2)) => {
            splice_superseded(record2);
            ((refined, (a, b)), record)
        }
        None => ((refined, (a, b)), record),
    };
    splice(record);
    // Rounded up: the width, then the length at the bound.
    let width = (b - a) * (1.0 + 2.0 * f64::EPSILON);
    FootSearch::Root(Enclosed {
        candidate: t,
        bracket: (a, b),
        reach: width * speed_hi(a, b) * (1.0 + 2.0 * f64::EPSILON),
    })
}

/// The carrier at `T` as the admission reads it: its point, first and
/// second derivative at a parameter.
pub type Jet<'a, T> = &'a dyn Fn(T) -> (Point3<T>, Vec3<T>, Vec3<T>);

/// **Why a foot was not admitted**: the door's refusal, or at a dual a
/// slope that bounds no tangent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FootRefusal {
    /// [`decide_admit`]'s.
    Unadmitted(Unadmitted),
    /// At a dual, the residual's slope `g′` at the admitted foot is zero
    /// or its enclosure straddles zero: the foot's tangent has no bound.
    FlatSlope(Option<Indeterminate>),
}

/// **Why no foot was found** where a caller needs one: the search proved
/// no enclosure, or the door refused its candidate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FootUnsettled {
    /// [`FootSearch::Unproved`]: the search's last iterate, a place.
    Unproved {
        /// The last iterate.
        last: f64,
    },
    /// The admission's refusal.
    Refused(FootRefusal),
}

impl core::fmt::Display for FootUnsettled {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unproved { last } => write!(
                f,
                "no enclosure of the foot was proved about t = {}",
                geom_core::Readable(*last)
            ),
            Self::Refused(why) => write!(f, "the foot's candidate was not admitted: {why:?}"),
        }
    }
}

impl core::error::Error for FootUnsettled {}

mod sealed {
    pub trait Sealed {}
}

/// **The scalars a foot is stored at** (module docs): the admitting
/// door where the scalar certifies, the base's door and the root's
/// tangent at a dual.
pub trait StoresFoot: Decide + sealed::Sealed {
    /// The foot of `q` the search `found`, admitted on the carrier
    /// `jet` reads at `Self`, `base` the same carrier on the value
    /// channel: the value, and what its check bounded.
    ///
    /// # Errors
    ///
    /// [`FootRefusal`], as its variants say.
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        base: Jet<'_, Self::Value>,
        band: Band,
    ) -> Result<(Self, Reach), FootRefusal>;
}

/// **The admitting door at a scalar that certifies** (module docs): the
/// candidate `found` holds, entered at `T` through
/// [`decide_admit`] on the along-residual in metres (`curve_foot_on`),
/// with the bracket's length along the carrier as its reach. A caller
/// bounded on [`geom_core::Certifies`] reaches it directly; generic code
/// reaches it through [`StoresFoot`].
///
/// # Errors
///
/// [`FootRefusal::Unadmitted`].
pub fn admit<T: geom_core::Certifies>(
    found: &Enclosed,
    q: Point3<T>,
    jet: Jet<'_, T>,
    band: Band,
) -> Result<(T, Reach), FootRefusal> {
    decide_admit("curve_foot_on", found.candidate, found, band, |t: T| {
        let (c, d1, _) = jet(t);
        let (g, speed) = along(q, (c, d1));
        Checked {
            residual: Margin::of(g / speed),
            witness: (),
        }
    })
    .map(|(admitted, ())| admitted.into_parts())
    .map_err(FootRefusal::Unadmitted)
}

macro_rules! admits {
    ($($scalar:ty),*) => {$(
        impl sealed::Sealed for $scalar {}
        impl StoresFoot for $scalar {
            fn store_foot(
                found: &Enclosed,
                q: Point3<Self>,
                jet: Jet<'_, Self>,
                _base: Jet<'_, Self>,
                band: Band,
            ) -> Result<(Self, Reach), FootRefusal> {
                admit(found, q, jet, band)
            }
        }
    )*};
}

admits!(f64, geom_core::Interval);
#[cfg(feature = "probe")]
admits!(geom_core::Probe);

impl<T> sealed::Sealed for geom_core::Sym<T> {}

impl<T> StoresFoot for geom_core::Sym<T>
where
    Self: geom_core::Certifies,
{
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        _base: Jet<'_, Self>,
        band: Band,
    ) -> Result<(Self, Reach), FootRefusal> {
        admit(found, q, jet, band)
    }
}

impl<B, D> sealed::Sealed for Dual<B, D> {}

impl<B, D> StoresFoot for Dual<B, D>
where
    B: StoresFoot + Decide<Value = B>,
    D: geom_core::Tangent<B>,
    Self: Decide<Value = B>,
{
    fn store_foot(
        found: &Enclosed,
        q: Point3<Self>,
        jet: Jet<'_, Self>,
        base: Jet<'_, B>,
        band: Band,
    ) -> Result<(Self, Reach), FootRefusal> {
        let qv = Point3::new(q.x.value, q.y.value, q.z.value);
        let (value, reach) = B::store_foot(found, qv, base, base, band)?;
        // `g` at the value held fixed: its tangent is `∂g/∂p`, per slot.
        let (c, d1, _) = jet(Self::still(value));
        let held = d1.dot(q - c);
        let (cb, d1b, d2b) = base(value);
        let slope = d2b.dot(qv - cb) - d1b.dot(d1b);
        match geom_core::k_stats::decide(
            "curve_foot_lift_slope",
            Margin::sign_of(slope),
            Band::enclosure_sign(),
        ) {
            Ok(Sign::Positive | Sign::Negative) => {
                Ok((Self::new(value, held.deriv.map(|d| -(d / slope))), reach))
            }
            Ok(Sign::Zero) => Err(FootRefusal::FlatSlope(None)),
            Err(diag) => Err(FootRefusal::FlatSlope(Some(diag))),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows;
