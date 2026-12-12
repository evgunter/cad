//! **The one door a proposed crossing is stored through**
//! ([`StoresCrossing`]; DUAL-DESIGN DL5.2, DL5.3).
//!
//! A searched meeting is a proposal and holds no `T`
//! ([`super::Proposal`]). A reader that stores a crossing (a parameter an
//! edge is split at, an end an edge is re-anchored to) gets its `T` here,
//! by the scalar's own side of the door:
//!
//! - **where the scalar certifies**, the candidate is admitted by its
//!   check: the carrier's point there reads ON the surface within the
//!   band's zero (`geom_core::solved::decide_admit`). At an enclosure
//!   scalar the admitted value is one number for the whole family. The
//!   check states how far along the carrier another candidate it would
//!   admit lies ([`super::Along`], as the searched door stated it), and
//!   the door hands the admitted value back with that reach
//!   (`geom_core::solved::Reach`); a reach with no finite bound admits
//!   nothing. What the check admits, by the searched door:
//!
//!   - **the ring composite**: any parameter whose point reads ON, and
//!     the reach is the stretch on which one does (the band over a floor
//!     on the crossing's sine);
//!   - **a conic's bisected root**: a parameter inside the bracket the
//!     bisection closed on ([`crate::half_angle::Bisected`]), whose point
//!     reads ON. The door reads the residual's sign at the bracket's two
//!     ends again at its own scalar and refuses a bracket that does not
//!     show the change ([`StoreRefusal::Unbracketed`]): at `f64` two
//!     adjacent scalars of the copy of the turn the root is reported
//!     on, which the bisection closed on there, at an enclosure scalar the
//!     least and greatest parameter the members' roots lie between. That
//!     the bracket holds one root is the walk's proof (the piece is
//!     monotone), which the bracket's type carries. The reach is the
//!     carrier's length over the bracket;
//!   - **a line's crossing of a spline chart**: a parameter inside the
//!     line's parameters the crossing's region spans
//!     ([`super::line_patch::Advance`]), whose point is within the
//!     band's zero of its foot on the chart. That the region holds the
//!     crossing is the walk's proof, carried by the type. The reach is
//!     the line's length over it.
//!
//!   A parameter outside the bracket is no candidate of the root, however
//!   its point reads ([`StoreRefusal::OutsideBracket`]).
//! - **at a dual**, the base build made that finding, so no check runs.
//!   The value's bits are kept, and the tangent is the one the equation
//!   the root solves determines: with `F(t, p)` the surface's residual
//!   along the carrier, `dt/dp = −(∂F/∂p)/F′(t)`. `∂F/∂p` is the tangent
//!   of `F` read at the dual carrier and surface with the candidate held
//!   fixed; `F′` is the residual's gradient against the carrier's
//!   derivative, on the value channel. The searched door proved the slope
//!   one-signed where it found the root.
//!
//!   The base build's reach is stated beside the lifted value
//!   (`geom_core::solved::Reach::restated`).
//!
//! The stored parameter leaves the door beside what bounds its other
//! candidates ([`Stored`], [`Bounded`]), at every scalar: a reader that
//! decides where the crossing stands (inside a face's trim, or on its
//! boundary) decides for every candidate within the reach
//! (`geom-core` README, DL5.2).
//!
//! - a side that is not built refuses, typed
//!   ([`StoreRefusal::NotBuilt`]): a line against a spline chart at a
//!   dual, whose tangent is `−J⁻¹·∂R/∂p` over the chart's cell.

use geom::Surface;
use geom_core::solved::{Reach, Unadmitted};
use geom_core::{Band, Decide, Dual, Interval, Point3, Sym};

use super::{Along, Door, Place, Proposal};
use crate::curve_pair::Span;

/// Why the door stored nothing.
#[derive(Clone, Copy, Debug)]
pub enum StoreRefusal {
    /// The candidate's check refused it (DL5.2): its point does not read
    /// ON, or reads in the band's gap.
    Unadmitted(Unadmitted),
    /// The candidate's point has no foot on the chart to be checked at.
    NoFoot,
    /// This scalar's side of the door is not built for the searched door
    /// that proposed the root.
    NotBuilt {
        /// The searched door.
        door: Door,
        /// The scalar.
        scalar: &'static str,
    },
    /// The residual's slope along the carrier at the candidate is zero, or
    /// its enclosure straddles zero, read as a sign (it is metres per
    /// parameter unit, no length the band is held against): the
    /// implicit-function tangent `−(∂F/∂p)/F′` has no bound there, so no
    /// tangent is stored. The reading where it straddled; `None` where it
    /// was zero.
    FlatSlope(Option<geom_core::Indeterminate>),
    /// The candidate lies outside the bracket its search proved holds the
    /// crossing, so it is no candidate of this root, whatever its point
    /// reads. The search proposes a parameter of its own bracket: a
    /// kernel fault.
    OutsideBracket {
        /// The searched door.
        door: Door,
        /// The candidate.
        candidate: f64,
        /// The bracket, ascending.
        bracket: (f64, f64),
    },
    /// A conic's bisected bracket does not show the residual's sign
    /// change at this scalar: the residual read at its two ends is not
    /// proved of opposite sides. The reading where it straddled zero;
    /// `None` where the two ends read one side, which the bisection that
    /// closed on them contradicts (a kernel fault).
    Unbracketed(Option<geom_core::Indeterminate>),
    /// A proposal handed to the door with a span or a surface its searched
    /// door does not read: a kernel fault.
    Desync,
}

impl StoreRefusal {
    /// **The kernel fault's words where a search's own proposal is not
    /// held by its own bracket** ([`Self::OutsideBracket`], or
    /// [`Self::Unbracketed`] with both ends read one side): the search
    /// and the door read one bracket, so every caller of the door spells
    /// the fault with these.
    pub const UNHELD: &'static str = "a crossing's proposal is not held by the bracket its search closed on: outside it, or \
         the bracket does not show the sign change it was closed on";

    /// What the door could not do, completing "the crossing could not be
    /// kept:".
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Unadmitted(Unadmitted::Off { .. }) => {
                "the point found does not lie on the face".to_owned()
            }
            Self::Unadmitted(Unadmitted::Undecided(_)) => {
                "the point found lies neither on the face nor off it at this tolerance".to_owned()
            }
            Self::Unadmitted(Unadmitted::Unbounded { .. }) => {
                "where the crossing lies along the edge has no bound: it is too shallow, or the \
                 face too large beside the tolerance"
                    .to_owned()
            }
            Self::NoFoot => "the point found has no foot on the face to be checked at".to_owned(),
            Self::NotBuilt { door, scalar } => format!(
                "keeping a crossing that {door:?} finds is not built at the scalar {scalar}"
            ),
            Self::FlatSlope(_) => {
                "the crossing is too shallow for how it moves with the document's values to be \
                 known"
                    .to_owned()
            }
            Self::OutsideBracket { door, .. } => format!(
                "the point {door:?} found lies outside the stretch of the edge it was searched on"
            ),
            Self::Unbracketed(_) => {
                "the edge is not shown to cross the face between the two points the search \
                 closed on"
                    .to_owned()
            }
            Self::Desync => "the crossing was read against another edge or face".to_owned(),
        }
    }
}

pub(crate) mod sealed {
    pub trait Sealed {}
}

/// **A scalar's side of the storing door** (module docs): implemented
/// once per deciding scalar, and by nothing else.
pub trait StoresCrossing: Decide + sealed::Sealed {
    /// The stored parameter of `found`, a root `span`'s searched door
    /// proposed against `surface`, and what bounds its other candidates
    /// ([`Bounded`]), which [`Place::stored`] hands back beside it.
    ///
    /// # Errors
    ///
    /// [`StoreRefusal`], as its variants say.
    fn store(
        found: &Proposal<Self>,
        span: &Span<'_, Self>,
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<(Self, Bounded<Self>), StoreRefusal>;
}

/// **What bounds a stored crossing's other candidates, as its door left
/// it** ([`StoresCrossing::store`]). A reader reads it at its band
/// ([`Self::candidates`]).
#[derive(Clone, Copy, Debug)]
pub enum Bounded<T> {
    /// A root in closed form: the model's own parameter, and no candidate
    /// among others.
    Model,
    /// A searched root a check admitted: every candidate that check
    /// admits has its point within this reach
    /// (`geom_core::solved::decide_admit`).
    Admitted(Reach),
    /// A searched root lifted at a dual from the base build's, which ran
    /// the check: the reach its searched door stated, on the value
    /// channel.
    Lifted(Along<T>),
}

/// **A stored crossing's other candidates, for a reader that decides
/// where it stands** ([`Bounded::candidates`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Candidates {
    /// None: the model's own parameter, read at the band.
    Model,
    /// Every candidate's point lies within this reach of the stored one's.
    Within(Reach),
}

impl<T: geom_core::Bounds> Bounded<T> {
    /// **What a reader at `band` decides against.** An admitted root's
    /// reach is its door's. A dual's is the base build's, stated again
    /// (`geom_core::solved::Reach::restated`): `band`'s zero across, and
    /// along the searched door's reach read up to a number
    /// ([`Along::metres`]).
    #[must_use]
    pub fn candidates(self, band: Band) -> Candidates {
        match self {
            Self::Model => Candidates::Model,
            Self::Admitted(reach) => Candidates::Within(reach),
            Self::Lifted(along) => {
                Candidates::Within(Reach::restated(band.zero(), along.metres(band.zero())))
            }
        }
    }
}

/// **A crossing as a body stores it** ([`Place::stored`]): the parameter,
/// the carrier's point there, and what bounds its other candidates
/// ([`Bounded`]). The three are handed out together
/// ([`Self::into_parts`]); a reader that decides where the crossing
/// stands reads the third, and one that drops it says at its site why
/// its answer does not turn on it.
#[derive(Clone, Copy, Debug)]
pub struct Stored<T: geom_core::Real> {
    t: T,
    point: Point3<T>,
    bounded: Bounded<T>,
    /// The parameters that hold every candidate, where the searched door
    /// stated them.
    over: Option<(T, T)>,
}

impl<T: geom_core::Real> Stored<T> {
    /// A root in closed form, stored as it is: the model's own parameter
    /// and its point, with no other candidate.
    pub const fn solved(t: T, point: Point3<T>) -> Self {
        Self {
            t,
            point,
            bounded: Bounded::Model,
            over: None,
        }
    }

    /// The parameter, its point, and what bounds its other candidates.
    pub fn into_parts(self) -> (T, Point3<T>, Bounded<T>) {
        (self.t, self.point, self.bounded)
    }
}

impl<T: Decide> Stored<T> {
    /// **The stretch of `span` a refusal of this crossing's place is
    /// recorded over**, as the placement records its own
    /// (`cross::place`): the parameters that hold every candidate, and
    /// the band's escalation about them at the span's least speed.
    #[must_use]
    pub fn window(&self, span: &Span<'_, T>, band: Band) -> (T, T) {
        let reach = super::escalation_reach(span, band);
        let (lo, hi) = self.over.unwrap_or((self.t, self.t));
        (lo.min(self.t) - reach, hi.max(self.t) + reach)
    }
}

impl<T: StoresCrossing> Place<T> {
    /// **The place as a body stores it**: a solved root as it is, and a
    /// proposal through the door ([`StoresCrossing::store`]), with the
    /// carrier's point at the stored parameter.
    ///
    /// # Errors
    ///
    /// The door's.
    pub fn stored(
        &self,
        span: &Span<'_, T>,
        surface: &Surface<T>,
        band: Band,
    ) -> Result<Stored<T>, StoreRefusal> {
        match self {
            Self::Solved { t, point } => Ok(Stored::solved(*t, *point)),
            Self::Proposed(found) => {
                let (t, bounded) = T::store(found, span, surface, band)?;
                Ok(Stored {
                    t,
                    point: span.carrier().eval(t),
                    bounded,
                    over: Some(found.along().over()),
                })
            }
        }
    }
}

macro_rules! admits {
    ($($scalar:ty),*) => {$(
        impl sealed::Sealed for $scalar {}
        impl StoresCrossing for $scalar {
            fn store(
                found: &Proposal<Self>,
                span: &Span<'_, Self>,
                surface: &Surface<Self>,
                band: Band,
            ) -> Result<(Self, Bounded<Self>), StoreRefusal> {
                crate::NurbsLane::<Self>::admit_stored(found, span, surface, band)
            }
        }
    )*};
}

admits!(f64, Interval);
#[cfg(feature = "probe")]
admits!(geom_core::Probe);

impl<T> sealed::Sealed for Sym<T> {}

impl<B, D> sealed::Sealed for Dual<B, D> {}

impl<B: Decide, D: geom_core::Tangent<B>> StoresCrossing for Dual<B, D>
where
    Self: Decide<Value = B>,
{
    /// The lift (module docs): the base value's bits, and the tangent of
    /// the equation the root solves. No check runs, and no band is read:
    /// the one decision, the slope's sign, is the enclosure's own. What
    /// bounds the other candidates is the searched door's statement,
    /// handed on as it is ([`Bounded::Lifted`]).
    fn store(
        found: &Proposal<Self>,
        span: &Span<'_, Self>,
        surface: &Surface<Self>,
        _band: Band,
    ) -> Result<(Self, Bounded<Self>), StoreRefusal> {
        let value: B = found.candidate();
        let carrier = span.carrier();
        let bounded = Bounded::Lifted(found.along());
        match found.door() {
            Door::SplineComposite | Door::ConicQuadric | Door::ConicTorus => {
                // `F` at the candidate held fixed: its tangent is `∂F/∂p`.
                let held = crate::implicit_residual(surface, carrier.eval(Self::still(value)));
                let (on_surface, on_carrier) = (surface.value_view(), carrier.value_view());
                let slope = crate::implicit_gradient(&on_surface, on_carrier.eval(value))
                    .dot(on_carrier.deriv(value));
                // A slope that is zero, or whose enclosure straddles zero,
                // bounds no tangent: refused typed rather than divided by.
                // Its side of zero is the whole answer, and it is metres
                // per parameter unit, so a reparameterized curve's slope
                // is no length the run's band could be held against: it
                // is decided as a sign under the enclosure's own band.
                match geom_core::k_stats::decide(
                    "curve_face_lift_slope",
                    geom_core::Margin::sign_of(slope),
                    Band::enclosure_sign(),
                ) {
                    Ok(geom_core::Sign::Positive | geom_core::Sign::Negative) => {
                        Ok((Self::new(value, held.deriv.map(|d| -(d / slope))), bounded))
                    }
                    Ok(geom_core::Sign::Zero) => Err(StoreRefusal::FlatSlope(None)),
                    Err(diag) => Err(StoreRefusal::FlatSlope(Some(diag))),
                }
            }
            door @ Door::SplineFace => Err(StoreRefusal::NotBuilt {
                door,
                scalar: <Self as geom_core::Real>::NAME,
            }),
            Door::PlaneCrossing
            | Door::LineRoots
            | Door::SpiricPlane
            | Door::Spiric
            | Door::Sheet => Err(StoreRefusal::Desync),
        }
    }
}
