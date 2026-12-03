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
//!   one with no finite bound admits nothing.
//! - **at a dual**, the base build made that finding, so no check runs.
//!   The value's bits are kept, and the tangent is the one the equation
//!   the root solves determines: with `F(t, p)` the surface's residual
//!   along the carrier, `dt/dp = −(∂F/∂p)/F′(t)`. `∂F/∂p` is the tangent
//!   of `F` read at the dual carrier and surface with the candidate held
//!   fixed; `F′` is the residual's gradient against the carrier's
//!   derivative, on the value channel. The searched door proved the slope
//!   one-signed where it found the root.
//!
//! The stored parameter leaves the door with that reach ([`Stored`]), at
//! every scalar: a reader that decides where the crossing stands (inside
//! a face's trim, or on its boundary) decides for every candidate within
//! it (`geom-core` README, DL5.2).
//!
//! - a side that is not built refuses, typed
//!   ([`StoreRefusal::NotBuilt`]): a line against a spline chart at a
//!   dual, whose tangent is `−J⁻¹·∂R/∂p` over the chart's cell.

use geom::Surface;
use geom_core::solved::Unadmitted;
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
    /// A proposal handed to the door with a span or a surface its searched
    /// door does not read: a kernel fault.
    Desync,
}

impl StoreRefusal {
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
    /// proposed against `surface`. Its reach is the proposal's
    /// ([`Proposal::along`]), which [`Place::stored`] hands back beside it.
    ///
    /// # Errors
    ///
    /// [`StoreRefusal`], as its variants say.
    fn store(
        found: &Proposal<Self>,
        span: &Span<'_, Self>,
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<Self, StoreRefusal>;
}

/// **A crossing as a body stores it** ([`Place::stored`]): the parameter,
/// the carrier's point there, and, for one a search proposed, how far
/// along the carrier another candidate its check would admit lies
/// ([`Along`]). The fields are private and read together
/// ([`Self::into_parts`]), so no reader has the parameter without what
/// bounds it.
#[derive(Clone, Copy, Debug)]
pub struct Stored<T: geom_core::Real> {
    t: T,
    point: Point3<T>,
    along: Option<Along<T>>,
}

impl<T: geom_core::Bounds> Stored<T> {
    /// **What the crossing's check bounded, in metres**, for a reader that
    /// decides against a band ([`geom_core::solved::Reach::bands`]):
    /// `band`'s zero across the surface, and along the carrier the
    /// searched door's reach read up to a number ([`Along::metres`]).
    /// `None` for a root in closed form, and for a searched door that
    /// states none.
    #[must_use]
    pub fn reach(&self, band: Band) -> Option<geom_core::solved::Reach> {
        self.along
            .map(|along| geom_core::solved::Reach::restated(band.zero(), along.metres(band.zero())))
    }
}

impl<T: geom_core::Real> Stored<T> {
    /// A root in closed form, stored as it is: the model's own parameter
    /// and its point, with no other candidate.
    pub const fn solved(t: T, point: Point3<T>) -> Self {
        Self {
            t,
            point,
            along: None,
        }
    }

    /// The parameter, its point, and the reach of a searched crossing:
    /// `None` for a root in closed form, which is the model's own
    /// parameter and no candidate among others, and for a searched door
    /// that states none ([`Proposal::along`]).
    pub fn into_parts(self) -> (T, Point3<T>, Option<Along<T>>) {
        (self.t, self.point, self.along)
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
                let t = T::store(found, span, surface, band)?;
                Ok(Stored {
                    t,
                    point: span.carrier().eval(t),
                    along: found.along(),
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
            ) -> Result<Self, StoreRefusal> {
                crate::NurbsLane::<Self>::admit_stored(found, span, surface, band)
            }
        }
    )*};
}

admits!(f64, Interval);
#[cfg(feature = "probe")]
admits!(geom_core::Probe);

impl<T> sealed::Sealed for Sym<T> {}

impl<B> sealed::Sealed for Dual<B> {}

impl<B: Decide> StoresCrossing for Dual<B>
where
    Self: Decide<Value = B>,
{
    /// The lift (module docs): the base value's bits, and the tangent of
    /// the equation the root solves. No check runs, and no band is read:
    /// the one decision, the slope's sign, is the enclosure's own.
    fn store(
        found: &Proposal<Self>,
        span: &Span<'_, Self>,
        surface: &Surface<Self>,
        _band: Band,
    ) -> Result<Self, StoreRefusal> {
        let value: B = found.candidate();
        let carrier = span.carrier();
        match found.door() {
            Door::SplineComposite | Door::ConicQuadric | Door::ConicTorus => {
                // `F` at the candidate held fixed: its tangent is `∂F/∂p`.
                let held = crate::implicit_residual(surface, carrier.eval(Self::constant(value)));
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
                        Ok(Self::new(value, -(held.deriv / slope)))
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
