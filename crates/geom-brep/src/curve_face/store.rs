//! **The one door a proposed crossing is stored through**
//! ([`StoresCrossing`]; DUAL-DESIGN DL5.2, DL5.3).
//!
//! A searched meeting is a proposal and holds no `T`
//! ([`super::Proposal`]). A reader that stores a crossing (a parameter an
//! edge is split at, an end an edge is re-anchored to) gets its `T` here,
//! by the scalar's own side of the door:
//!
//! - **where the scalar certifies**, the candidate is admitted by the
//!   solved-value door (`geom_core::solved::decide_admit`) inside the
//!   enclosure its search proved (`geom_core::solved::Encloses`), by its
//!   check: the carrier's point there reads ON the surface within the
//!   band's zero. At an enclosure scalar the admitted value is one number
//!   for the whole family. The door hands the admitted value back with
//!   the enclosure's length along the carrier for its reach
//!   (`geom_core::solved::CandidateBound`); an enclosure with no finite bound
//!   admits nothing. What the check admits, by the searched door:
//!
//!   - **the ring composite**: a parameter inside the bracket its walk
//!     closed on about the metred residual's sign change
//!     ([`super::composite::Bracket`]), whose point reads ON. The door
//!     reads the residual's sign at the bracket's two ends again as the
//!     walk read them ([`super::composite::Closing`]): proved for a steep
//!     crossing, as for a conic below; decided past the band for a
//!     shallow one; and for a shallow one joined to a span end, that end
//!     decided within the band and the other past it. That the bracket
//!     holds one crossing is the form's monotonicity, which its type
//!     carries. A span end the walk reads as the meeting is its own
//!     bracket and has no sign change to read. The reach is the carrier's
//!     length over the bracket;
//!   - **a conic's bisected root**: a parameter inside the bracket the
//!     bisection closed on ([`crate::half_angle::Bisected`]), whose point
//!     reads ON. The door reads the residual's sign at the bracket's two
//!     ends again at its own scalar and refuses a bracket that does not
//!     show the change ([`StoreRefusal::Unbracketed`]): at `f64` two
//!     adjacent scalars of the copy of the turn the root is reported
//!     on, which the bisection closed on there, at an enclosure scalar the
//!     least and greatest parameter the members' roots lie between. That
//!     the bracket holds one root is the walk's proof (the piece is
//!     monotone), which the bracket's type carries and the door does
//!     not read again. The reach is the carrier's length over the
//!     bracket;
//!   - **a conic's touch** of a sphere or a round wall: a parameter inside the
//!     bracket its turning point was closed on, whose point reads ON. It
//!     crosses nothing, so there is no sign change to read;
//!   - **a line's crossing of a spline chart**: a parameter inside the
//!     line's parameters the crossing's region spans
//!     ([`super::line_patch::Advance`]), whose point is within the
//!     band's zero of its foot on the chart. That the region holds the
//!     crossing is the walk's proof, carried by the type. The reach is
//!     the line's length over it.
//!
//!   A parameter outside the bracket is no candidate of the root, however
//!   its point reads (the door's `Unadmitted::Outside`).
//! - **at a dual**, the proposal, the carrier and the surface are handed
//!   on the value channel to the base scalar's own side, which admits or
//!   refuses exactly as a build at the base would: the carrier and the
//!   surface by their value views (`geom::Curve3::value_view`,
//!   `geom::Surface::value_view`), the proposal by its projection
//!   (`geom_core::scalar_map::MapScalar::projected`, its scalar's value
//!   scalar and no other). The projection holds what the base's own
//!   search proposes: a dual's search decides on the value channel, whose
//!   arithmetic is the base's bit for bit, so it closes on the base
//!   search's candidate, bracket and point, and the proof its bracket
//!   carries is the one the base search earns. A proposal has no
//!   inclusion, so it is held at a scalar only by that scalar's search or
//!   by a dual's projected. The admitted value's bits are kept
//!   with the reach the base states, and
//!   the tangent is the one the equation the root solves determines: with
//!   `F(t, p)` the surface's residual along the carrier,
//!   `dt/dp = −(∂F/∂p)/F′(t)`, read at the admitted value. `∂F/∂p` is
//!   the tangent of `F` read at the dual carrier and surface with the
//!   value held fixed; `F′` is the residual's gradient against the
//!   carrier's derivative, on the value channel. A conic's touch solves
//!   another equation, that its distance turns: `F` is there the distance's
//!   rate along the carrier, and `F′` its bend
//!   ([`crate::conic_distance`]).
//!
//! The stored parameter leaves the door beside what bounds its other
//! candidates ([`Stored`], [`Candidates`]), at every scalar: a reader that
//! decides where the crossing stands decides for every candidate
//! (`geom-core` README, DL5.2), within the reach, or as a face's trim does,
//! of the span's stretch about the crossing, which holds them all
//! ([`Stored::part_about`], [`Stored::until`]).
//!
//! - a side that is not built refuses, typed
//!   ([`StoreRefusal::NotBuilt`]): a line against a spline chart at a
//!   dual, whose tangent is `−J⁻¹·∂R/∂p` over the chart's cell.

use geom::{Curve3, Surface};
use geom_core::solved::{CandidateBound, Unadmitted};
use geom_core::{Band, Decide, Dual, Interval, Point3, Sym};

use super::carrier_distance::{Between, Root};
use super::{Door, Place, Proposal};
use crate::curve_pair::{Hit, Span, SpanEnd};

geom_core::decisions! {
    /// Whether a stored crossing's tangent can be carried.
    pub enum LiftRead {
        /// The residual's slope at the crossing is not zero.
        Slope,
    }
}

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
    /// held by its own bracket** (the door's [`Unadmitted::Outside`], or
    /// [`Self::Unbracketed`] with both ends read one side): the search
    /// and the door read one bracket, so every caller of the door spells
    /// the fault with these.
    pub const UNHELD: &'static str = "a crossing's proposal is not held by the bracket its search closed on: outside it, or \
         the bracket does not show the sign change it was closed on";

    /// **The refusal's fault, where it is one**: a proposal the door was
    /// handed against another span or surface, or one its own bracket
    /// does not hold ([`Self::UNHELD`]). A kernel fault, never a reading
    /// the band leaves undecided: a reader fails loud on it rather than
    /// set it aside, as on [`super::CrossWhy::fault`].
    #[must_use]
    pub const fn fault(&self) -> Option<&'static str> {
        match self {
            Self::Desync => Some("a crossing's proposal stored against another span or surface"),
            Self::Unadmitted(Unadmitted::Outside { .. }) | Self::Unbracketed(None) => {
                Some(Self::UNHELD)
            }
            Self::Unadmitted(_)
            | Self::NoFoot
            | Self::NotBuilt { .. }
            | Self::FlatSlope(_)
            | Self::Unbracketed(Some(_)) => None,
        }
    }

    /// **The refusal's diagnostics, where it was read in the band**: the
    /// check's residual in the band's gap, a bracket's re-read sign that
    /// straddles, or a slope whose enclosure straddles zero. `None` for a
    /// refusal no margin reads.
    #[must_use]
    pub const fn diag(&self) -> Option<geom_core::Indeterminate> {
        match self {
            Self::Unadmitted(Unadmitted::Undecided(diag))
            | Self::Unbracketed(Some(diag))
            | Self::FlatSlope(Some(diag)) => Some(*diag),
            Self::Unadmitted(_)
            | Self::NoFoot
            | Self::NotBuilt { .. }
            | Self::FlatSlope(None)
            | Self::Unbracketed(None)
            | Self::Desync => None,
        }
    }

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
            Self::Unadmitted(Unadmitted::Outside { .. }) => {
                "the point found lies outside the stretch of the edge it was searched on".to_owned()
            }
            Self::Unadmitted(Unadmitted::Unbounded { .. }) => {
                "the stretch of the edge the crossing was found on has no bound on its length"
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
/// once per deciding scalar, and by nothing else. What the stored value
/// and its reach are at each:
///
/// - `f64`: the candidate, its point read ON the surface within the
///   band's zero; the reach bounds where every candidate the check admits
///   lies.
/// - `Interval`: one number for the whole family, every member's point
///   read ON within the band's zero; the reach covers every member's
///   admissible candidates.
/// - `Sym<_>`: the same check, decided at `Sym`; the value is an opaque
///   unknown and claims nothing (DL5.2).
/// - `Probe`, under its feature: `f64`'s, whose every decision it makes
///   and records.
/// - `Dual<f64>`: the base scalar's admitted value, bit for bit, carrying
///   the tangent of the equation the root solves at it, `−F_p/F′`; the
///   reach is the base's, so it bounds the value channel's candidates and
///   says nothing of the tangent.
/// - `Dual<Interval>`: the base's one number for the family, bit for bit,
///   carrying `−F_p/F′` read over the family at that one number: an
///   enclosure of each member's `−F_p/F′` there, not of the derivative of
///   any member's own root, which lies elsewhere. The reach is the base's,
///   as at `Dual<f64>`.
///
/// A dual of a `Sym` is no scalar (`Dual` takes a base with kink
/// Jacobians, which `Sym` is not), and a dual's side is bounded by its
/// base's (`B: StoresCrossing`), so no other scalar stores a crossing.
pub trait StoresCrossing: Decide + sealed::Sealed {
    /// The stored parameter of `found`, a root a searched door proposed
    /// on `carrier` against `surface`, and what bounds its other
    /// candidates ([`Candidates`]), which [`Place::stored`] hands back
    /// beside it.
    ///
    /// # Errors
    ///
    /// [`StoreRefusal`], as its variants say.
    fn store(
        found: &Proposal<Self>,
        carrier: &Curve3<Self>,
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<(Self, Candidates), StoreRefusal>;

    /// The parameter `at`, found on the value channel, with the tangent of
    /// the equation it solves, its value bit for bit: at a dual `−F_p/F′`,
    /// `F` the `residual` and `F′` the value of the `slope`, each read at
    /// `at` held fixed. At a scalar with no tangent, `at`, and neither is
    /// read.
    ///
    /// # Errors
    ///
    /// [`StoreRefusal::FlatSlope`] at a dual whose slope is zero or
    /// undecided.
    fn lifted(
        at: Self::Value,
        residual: impl Fn(Self) -> Self,
        slope: impl Fn(Self) -> Self,
    ) -> Result<Self, StoreRefusal>;
}

/// What a span meets, for [`stored_beside`]: a boundary member of a face,
/// or, for a boundary edge's own parameter, the span that meets it.
#[derive(Clone, Copy)]
pub enum Member<'a, T: geom_core::Real> {
    /// An edge's span, and the parameter on it where the meeting stands:
    /// the one the reading that found the meeting holds, a value with no
    /// tangent. Nothing here checks it.
    Edge(&'a Span<'a, T>, T::Value),
    /// A vertex's point.
    Vertex(Point3<T>),
}

/// **The parameter `t` of `span`, where the span is one meeting with
/// `member`, as a body stores it.** [`Span::beside`] finds it as the closest
/// pair's, on the value channel. So the tangent is read here, from the
/// equation the place solves: the span's point over the member's nearest
/// one is square to the member and to their common normal, or, at a vertex,
/// to the span.
///
/// The member's own parameter comes in as a value, since a search for it
/// can end on another of the member's branches, and it moves as the member's
/// foot of the span's point, whose equation has a slope at any angle
/// between the two. That motion turns the normal and no more, so it enters
/// by the gap. Where the two meet exactly the tangent is the model's; where
/// they pass within the band of each other it is the closest pair's to first
/// order in that gap over the squared sine.
///
/// # Errors
///
/// [`StoresCrossing::lifted`]'s, where the two are parallel at a dual.
pub fn stored_beside<T: StoresCrossing + geom::StoresFoot>(
    t: T::Value,
    span: &Span<'_, T>,
    member: Member<'_, T>,
) -> Result<T, StoreRefusal> {
    // The span's point over the member's, and the direction it is square to.
    let read = |t: T| {
        let (p, da) = span.carrier().ders1(t);
        match member {
            Member::Vertex(v) => (p - v, da, da),
            Member::Edge(edge, u) => {
                let [u] = T::found([u], |[u]| {
                    [crate::curve_pair::tangent::foot_step(edge, u, p)]
                });
                let (b, db) = edge.carrier().ders1(u);
                (p - b, da, db.cross(da.cross(db)))
            }
        }
    };
    T::lifted(
        t,
        |t| {
            let (off, _, square) = read(t);
            off.dot(square)
        },
        |t| {
            let (_, da, square) = read(t);
            da.dot(square)
        },
    )
}

/// **What bounds a stored crossing's other candidates, as its door left
/// it** ([`StoresCrossing::store`]), for a reader that decides where it
/// stands.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(any(test, feature = "test-support"), derive(PartialEq))]
pub enum Candidates {
    /// None: a root in closed form, the model's own parameter, read at
    /// the band.
    Model,
    /// A searched root a check admitted: every candidate that check admits
    /// has its point within this reach of the stored one's
    /// (`geom_core::solved::decide_admit`).
    Within(CandidateBound),
}

/// **A crossing as a body stores it** ([`Place::stored`]): the parameter,
/// the carrier's point there, and what bounds its other candidates
/// ([`Candidates`]). The three are handed out together
/// ([`Self::into_parts`]); a reader that decides where the crossing
/// stands reads the third, and one that drops it says at its site why
/// its answer does not turn on it.
#[derive(Clone, Copy, Debug)]
pub struct Stored<T: geom_core::Real> {
    t: T,
    point: Point3<T>,
    candidates: Candidates,
    /// Whether the point is held on the surface, as a root's is, or read on
    /// it within the band, as a span end's is ([`Self::at_end`]).
    on: Root,
}

impl<T: geom_core::Real> Stored<T> {
    /// A root in closed form, stored as it is: the model's own parameter
    /// and its point, with no other candidate.
    pub const fn solved(t: T, point: Point3<T>) -> Self {
        Self {
            t,
            point,
            candidates: Candidates::Model,
            on: Root::Held,
        }
    }

    /// The parameter, its point, and what bounds its other candidates.
    pub fn into_parts(self) -> (T, Point3<T>, Candidates) {
        (self.t, self.point, self.candidates)
    }
}

impl<T: Decide> Stored<T> {
    /// **The meeting that `end` of `span` owns** (C5's end rule), for a
    /// reader that decided the end on the surface: the body stores the end
    /// already, and the end is where the meeting stands, wherever the root
    /// it owns was found. So a reading of the span about it needs no root.
    #[must_use]
    pub fn at_end(span: &Span<'_, T>, end: SpanEnd) -> Self {
        let t = span.at(Hit::End(end));
        Self {
            t,
            point: span.carrier().eval(t),
            candidates: Candidates::Model,
            on: Root::Read,
        }
    }

    /// The parameter.
    pub const fn at(&self) -> T {
        self.t
    }

    /// **Whether the span stays on `surface` from this crossing to its
    /// point at `s`** ([`Between`]): a feature of the surface met there is
    /// one meeting with the crossing only where it does (`geom-core`'s
    /// README, DL5.2). Where the span leaves between, the meeting at `s` is
    /// another crossing's.
    #[must_use]
    pub fn until(&self, span: &Span<'_, T>, surface: &Surface<T>, s: T, band: Band) -> Between {
        super::carrier_distance::between(surface, span.carrier(), (self.t, s), self.on, band)
    }

    /// **A part of `span` about this crossing that holds every feature of
    /// `surface` one meeting with it**, for a reader choosing which features
    /// to read. Each end is the span's, or a point of it decided off the
    /// surface: past that point the span has left, so a feature met there is
    /// another crossing's. One met on the part may be too: the part says
    /// nothing of the way there.
    ///
    /// The points asked double away from the crossing, and the first decided
    /// off is the end.
    ///
    /// **No answer rests on where an end lands.** A meeting past an end is
    /// one that [`Self::until`] drops, since the end is a point off on the
    /// way to it: the part leaves out only what its reader would. The
    /// readings are therefore a choice, off every record of the node, the
    /// symbolic one too (`k_stats::trial`, ledger row F77), and one left
    /// undecided ends nothing. Nor are they samples of the K
    /// statistics: how near the band one falls is set by the doubling, not by
    /// the model.
    ///
    /// **The record does feel the length.** What the reader asks on the part
    /// is logged, and the part's length is in some of it: whether a line pair
    /// stands apart is answered by a margin that holds half their overlap
    /// (`EdgePairPose::StandsApart`), so a longer part can turn the answer or
    /// leave a box's open, and a member far off a short part is pruned where a longer one reads it
    /// (`topo::CarrierTouchRead::EdgeClear`). The points halve from the span's end, so
    /// that length turns on where the span ends
    /// (`work/scalar/a-crossings-record-turns-on-how-far-its-edge-runs.md`).
    #[must_use]
    pub fn part_about(&self, span: &Span<'_, T>, surface: &Surface<T>, band: Band) -> (T, T) {
        let (t0, t1) = super::ascending(span.params());
        let asked = [t0, t1].map(|end| {
            let halves = std::iter::successors(Some(end), |&s| Some(geom::mid_param(self.t, s)));
            halves.take(PART_HALVINGS).collect::<Vec<T>>()
        });
        // Only which point is the end leaves the trial, so nothing that its
        // dropped record names does.
        let found = geom_core::k_stats::trial(&[PART_TRIAL], "F77", || {
            asked.each_ref().map(|points| {
                points.iter().rposition(|&s| {
                    super::carrier_distance::off(surface, span.carrier().eval(s), band)
                })
            })
        });
        let end = |points: &[T], found: Option<usize>, end| found.map_or(end, |i| points[i]);
        (end(&asked[0], found[0], t0), end(&asked[1], found[1], t1))
    }
}

/// The word that names the mint scope of [`Stored::part_about`]'s trial.
// work-bound: unspendable — no loop: the name of a mint scope
const PART_TRIAL: u64 = 0x5041_5254_4142_4f55;

/// How many points [`Stored::part_about`] asks at most each way: the first
/// of them on a span a kilometre long is two nanometres from the crossing.
///
/// The farthest point asked that is decided off is the part's end, and the
/// record of what is read on the part feels its length.
// work-bound: construction — the farthest point asked that is decided off is the part's end
const PART_HALVINGS: usize = 40;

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
                let (t, candidates) = T::store(found, span.carrier(), surface, band)?;
                Ok(Stored {
                    t,
                    point: span.carrier().eval(t),
                    candidates,
                    on: Root::Held,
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
                carrier: &Curve3<Self>,
                surface: &Surface<Self>,
                band: Band,
            ) -> Result<(Self, Candidates), StoreRefusal> {
                crate::NurbsLane::<Self>::admit_stored(found, carrier, surface, band)
            }

            fn lifted(
                at: Self,
                _residual: impl Fn(Self) -> Self,
                _slope: impl Fn(Self) -> Self,
            ) -> Result<Self, StoreRefusal> {
                Ok(at)
            }
        }
    )*};
}

admits!(f64, Interval);
#[cfg(feature = "probe")]
admits!(geom_core::Probe);

impl<T> sealed::Sealed for Sym<T> {}

impl<B, D> sealed::Sealed for Dual<B, D> {}

impl<B: StoresCrossing, D: geom_core::Tangent<B>> StoresCrossing for Dual<B, D>
where
    Self: Decide<Value = B>,
{
    /// The base scalar's side on the value channel, then the tangent
    /// (module docs). The one decision of the dual's own, the slope's
    /// sign, is the enclosure's.
    fn store(
        found: &Proposal<Self>,
        carrier: &Curve3<Self>,
        surface: &Surface<Self>,
        band: Band,
    ) -> Result<(Self, Candidates), StoreRefusal> {
        let (on_carrier, on_surface) = (carrier.value_view(), surface.value_view());
        let (value, candidates) = B::store(
            &geom_core::scalar_map::MapScalar::projected(found),
            &on_carrier,
            &on_surface,
            band,
        )?;
        if let (
            Door::ConicQuadric,
            super::Held::Composite(super::composite::Bracket::Touch { .. }),
        ) = (found.door(), found.held())
        {
            let conic = carrier.conic().ok_or(StoreRefusal::Desync)?;
            let of = crate::conic_distance::Surface::of(surface).ok_or(StoreRefusal::Desync)?;
            let distance = crate::conic_distance::ConicDistance::new(&conic, of);
            let lifted = Self::lifted(value, |t| distance.jet(t)[1], |t| distance.jet(t)[2])?;
            return Ok((lifted, candidates));
        }
        match found.door() {
            Door::SplineComposite | Door::ConicQuadric | Door::ConicTorus => {
                let slope = crate::implicit_gradient(&on_surface, on_carrier.eval(value))
                    .dot(on_carrier.deriv(value));
                let lifted = Self::lifted(
                    value,
                    |t| crate::implicit_residual(surface, carrier.eval(t)),
                    |_| Self::still(slope),
                )?;
                Ok((lifted, candidates))
            }
            // Reached only once the base admitted, so a base refusal is the
            // answer here and masks this one.
            door @ Door::SplineFace => Err(StoreRefusal::NotBuilt {
                door,
                scalar: <Self as geom_core::Real>::NAME,
            }),
            // A kernel defect: the base refuses these doors' proposals
            // first, so a base that admitted one has read a proposal its
            // searched door does not make.
            Door::PlaneCrossing
            | Door::LineRoots
            | Door::SpiricPlane
            | Door::Spiric
            | Door::Sheet
            | Door::EllipticCylinder
            | Door::Spheroid => Err(StoreRefusal::Desync),
        }
    }

    fn lifted(
        at: B,
        residual: impl Fn(Self) -> Self,
        slope: impl Fn(Self) -> Self,
    ) -> Result<Self, StoreRefusal> {
        // `F` at the value held fixed: its tangent is `∂F/∂p`, per slot.
        let held = residual(Self::still(at));
        let slope = slope(Self::still(at)).value;
        // A slope that is zero, or whose enclosure straddles zero, bounds no
        // tangent: refused typed rather than divided by. It is metres per
        // parameter unit, no length the run's band could be held against, so
        // it is decided as a sign under the enclosure's own band.
        match geom_core::k_stats::decide(
            LiftRead::Slope,
            geom_core::Margin::sign_of(slope),
            Band::enclosure_sign(),
        ) {
            Ok(geom_core::Sign::Positive | geom_core::Sign::Negative) => {
                Ok(Self::new(at, held.deriv.map(|d| -(d / slope))))
            }
            Ok(geom_core::Sign::Zero) => Err(StoreRefusal::FlatSlope(None)),
            Err(diag) => Err(StoreRefusal::FlatSlope(Some(diag.erased()))),
        }
    }
}
