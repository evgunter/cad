//! **The shared-rim routing** — the ruling's material-wedge table read
//! at a cross-operand contact, before a body exists to validate.
//!
//! Two faces of two operands meeting along one circle are two
//! physically different situations wearing one description, and which
//! one a rim is decides what the boolean owes it:
//!
//! - **wedge π** — the outward normals agree across the rim and the
//!   two faces leave it on opposite sides ([`departures`]): the
//!   composed material is smooth through it, and the rim is a SEAM of
//!   one composite wall, whatever its bend. Between two operands the
//!   boolean glues it a `Junction` where each operand's own rim edge is
//!   also a convex crease ([`rim_edges_convex`]): the rim's identity,
//!   this wedge (whose fold reads `second_order_walk` at each station,
//!   so an in-band bend still stops it), the departures and those edges,
//!   no touch read along the rim. The seam is read on the result; inside
//!   one body it is structural.
//! - **a corner all round** — no junction to glue: the crossing lanes
//!   meet the two faces as any corner.
//! - **normals agree, same departure** — the two faces leave the rim on
//!   ONE side (a bowl hanging in a tube's mouth): a nested touch, a
//!   cusp the normals alone cannot tell from the seam. The material
//!   table answers [`RimRouting::Seam`] for it, since it reads only the
//!   two sheets' normals and jets; [`departures`] is what tells the two
//!   apart, and the glue door asks it in the junction's test
//!   (`junction_of`), and again in `route_rim` after the table for a rim
//!   that is no junction.
//! - **wedge 0 or 2π** — the normals oppose across the rim. A pair
//!   reaching this routing has no tangent-locus arm for its two
//!   surface kinds, which is what its refusal names.
//! - **anything the samples cannot settle** — escalates, naming the
//!   predicate that failed to decide, or, where they settle on
//!   disagreeing, is routed as the disagreement it is. Never a silent
//!   verdict.
//!
//! **This is the tier-3 verdict table's own machinery, consumed one
//! stage earlier.** `validate`'s check 4 asks the same question of an
//! EDGE of a finished body through the whole-edge fold
//! (`geom_brep::edge_wedge_over`), whose reads are functions of two
//! SURFACES, two face senses, a point and a direction — no topology at
//! all. So the classification ports to a cross-operand rim by handing
//! the fold the rim's stations in place of the edge's: one fold, two
//! callers.
//!
//! What does NOT port is the rim's own identification. A body's edge
//! IS its two faces' shared locus; two operands share nothing, so the
//! rim is found geometrically — a boundary edge of each face riding
//! the same circle carrier, decided on the carrier's own data.

use geom_core::UnitVec3;
#[cfg(test)]
use geom_core::Vec3;
use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real};

use crate::contain::{ContainError, CurvedPlacement, FaceContainment, placement_on_carrier};
use crate::{Body, FaceKey};
use geom_brep::PairSide;
use geom_core::ladder::{Answering, AskedIdentity, Refusal, Rung, ask_identity, climb, climb_any};

geom_core::decisions! {
    /// How two rims on one circle cover each other.
    pub enum RimWedgeRead {
        /// The two faces end on one circle, asked of every pair of theirs.
        RimExists,
        /// Two circles are one, asked of their three data.
        OneCircle,
        /// The two radii are one.
        Radius,
        /// The two centres are one.
        Center,
        /// The two axes are parallel.
        AxisParallel,
        /// Two cuts of the rim are at one place.
        CoverPlace,
        /// Which of two places comes first round the rim.
        CoverOrder,
        /// An edge that rides the rim back to where it starts goes all the
        /// way round.
        CoverTurn,
        /// A rim runs with its seam.
        RimTraversal,
        /// Two rims' axes point one way.
        RimAxisSense,
    }
}

geom_core::decisions! {
    /// Where on a rim the touch along it runs.
    pub enum TouchExtentRead {
        /// A junction's end is where a stretch of the touch starts or stops.
        AtStop,
        /// A junction's end is within a stretch of the touch.
        InExtent,
    }
}

/// A rim circle: the circle itself, as the curve carries it
/// ([`Rim::of_circle`]), so its every reading is the circle's own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rim<T: Real> {
    circle: geom::Circle<T>,
}

impl<T: Real> Rim<T> {
    /// **The rim a circle is**: the circle itself, its placement kept.
    pub(crate) fn of_circle(circle: &geom::Circle<T>) -> Self {
        Self { circle: *circle }
    }

    /// The circle's stored centre, which the rim's readers decide on.
    #[expect(
        clippy::disallowed_methods,
        reason = "the circle's stored centre, read by decisions (`same_circle`, the crossings, `solid_contain`, `boolean::reduce`): owed a reading through the position (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
    )]
    pub(crate) fn center(&self) -> Point3<T> {
        self.circle.frame().origin()
    }

    /// The rim as the site a region's range is read about
    /// ([`geom::cover::Cover::range_about`]): its core circle.
    pub(crate) fn around(&self) -> geom::cover::Around<T> {
        geom::cover::Around::Circle(geom::cover::Core {
            axis: geom::Line {
                origin: self.center(),
                dir: self.axis(),
            },
            radius: self.radius(),
        })
    }

    /// The unit axis.
    pub(crate) fn axis(&self) -> UnitVec3<T> {
        self.circle.axis_unit()
    }

    /// The radius.
    pub(crate) fn radius(&self) -> T {
        self.circle.radius()
    }

    /// The unit reference direction where the parameter is zero.
    #[cfg(test)]
    pub(crate) fn u_ref(&self) -> Vec3<T> {
        self.circle.u_ref()
    }

    /// **The circle's point nearest to `p`**, a point decided on it: in the
    /// direction of `p` from the centre, square to the axis. Two points on
    /// the rim to within the zero may stand off it to opposite sides, up to
    /// two zeros apart, at one place of it; their nearest points are one.
    fn nearest(&self, p: Point3<T>) -> Point3<T> {
        let (centre, axis) = (self.center(), self.axis().get());
        let d = p - centre;
        centre + (d - axis * axis.dot(d)).normalize() * self.radius()
    }

    /// The circle with its seam turned to `p`, a point on it.
    #[expect(
        clippy::disallowed_methods,
        reason = "the circle's stored frame turned about its own axis, its centre handed on and not read"
    )]
    fn seamed_at(&self, p: Point3<T>) -> geom::Circle<T> {
        let toward = p - self.center();
        geom::Circle::new(
            self.circle.frame().turned_onto(toward),
            self.circle.radius_size(),
        )
    }

    /// The circle's point at its parameter `s`.
    fn point_at(&self, s: T) -> Point3<T> {
        geom::Conic::point_at(&self.circle, s)
    }
}

impl<T: Decide> Rim<T> {
    /// **The rim's circle**, the one the rim holds.
    pub(crate) fn circle(&self) -> geom::Curve3<T> {
        geom::Curve3::Circle(self.circle)
    }

    /// **The farthest the whole circle stands from `pivot`**: its cover's
    /// far distance ([`geom_brep::ExtentBall::of_cover_from`]), exact on
    /// a circle, so one read bounds it from both sides; poison where the
    /// circle has no cover.
    fn reach_from(&self, pivot: Point3<T>) -> geom_core::Lever<T> {
        let circle = self.circle();
        let cover = circle.cover().ok();
        geom_brep::ExtentBall::of_cover_from(cover.as_ref(), pivot).lever()
    }
}

/// What the ruling's table routes a shared rim to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RimRouting {
    /// Outward normals aligned along the rim: wedge π if the faces
    /// leave it on opposite sides (the smooth seam, the built arm), a
    /// nested touch if on one side. [`departures`] decides which.
    Seam,
    /// Wedge 0 or 2π: outward normals opposed along the rim. The glue
    /// door leaves it unglued; no arm builds its junction.
    Cusp(geom_brep::WedgeEnd),
    /// Opposed sides whose jets osculate — conformal contact along the
    /// locus, which is a `Rest` claim wearing a rim's clothes.
    Lamina,
    /// Tangent planes definitely DISTINCT at every station: a genuine
    /// corner, which is the ordinary crossing lanes' business and not a
    /// rim contact at all.
    Transverse,
    /// Neighbouring stations disagree about the class, the sign, the
    /// material pairing or, over opposed faces, which end of the wedge
    /// they make, named by their phases (`0..CERT_SAMPLES`): the rim is
    /// not one contact, and no single routing is honest for it.
    Mixed(geom_brep::MixedStations),
    /// A face the kernel cannot read along the rim: one of an analytic
    /// kind whose curvature is not read ([`geom_brep::WedgeRung::Kind`]),
    /// or a spline face whose normal is not: no image of it on the face's chart ([`rim_image`]), a station off
    /// a regular chart point ([`geom_brep::WedgeRung::Image`],
    /// [`geom_brep::WedgeRung::Normal`]), or a reading its stations agree
    /// on that the faces' normal bound does not carry across some span
    /// between them, or a tangency, which no span carries
    /// ([`geom_brep::WedgeRung::Span`]). A gap of the
    /// kernel's, not a contact in band.
    ChartUnread,
}

/// The circle two faces' boundaries share — the rim the routing is
/// taken along, carried with the seam reference the curve itself
/// stores so no perpendicular has to be invented for it.
///
/// Decided on the carrier's own data at the run's band, which is the
/// same three data `carrier_eq` compares for a cylinder and for the
/// same reason: a circle is its centre, its axis LINE and its radius,
/// and the axis's direction sign carries no information about the
/// point set. Every candidate pair is examined and the FIRST match
/// wins; a face pair riding two common circles at once is not a rim
/// contact and is outside what this door claims to see.
///
/// **Which question the caller asks** ([`Answering`]). A caller
/// that reads WHICH rim answered asks this door ([`Answering::First`]): that it is
/// THE shared rim rests on no earlier pair being one too, so an
/// undecided pair ahead of the answer stays live. A caller that asks
/// only whether a rim exists asks [`rim_exists`] ([`Answering::Any`]): every pair decided
/// one answers it alike, so an undecided pair ahead is superseded.
///
/// **The comparison is the identity ladder's** ([`same_circle`] asks it
/// through [`ask_identity`]; `carrier_eq`'s curved rungs read the same
/// ladder); only the subject is local. `carrier_eq` compares SURFACE carriers for a
/// material-side relation (`SameOriented` / `SameOpposite` /
/// `Distinct`); a rim is a CURVE with no material side, so the
/// question here is only "are these two boundary edges the same
/// circle", and its data are the circle's own.
///
/// **The angular margin is metered at the candidate's own extent**, not
/// at unit arm. A dimensionless sine says nothing until it is priced as
/// the displacement it induces over the reach the verdict is consumed
/// across, and that reach is the rim's diameter. That diameter is
/// derived here, not threaded in, because it cannot be: it is a
/// property of the rim, and the caller has no rim until this function
/// returns one. (The wedge screen and the material arm after it read a
/// different quantity, the faces' wedge, which the caller levers at the
/// faces' reach, `crate::wedge_reach`, as every reader of it does.) `ra.radius() +
/// rb.radius()` is that diameter for any pair whose radii agree, and a
/// pair whose radii disagree is about to be rejected on the radius
/// margin regardless.
///
/// **An in-band comparison ESCALATES where no pair of circles is
/// decided one; it never reads as "not this pair".** Two circles a hair
/// apart are the sliver case, not a separation: answering `None` there
/// would make an undecidable rim indistinguishable from a definitely
/// absent one and hand the caller the bare class refusal as though the
/// geometry had been examined and cleared. That is the silence this module's own docs forbid.
///
/// # Errors
///
/// [`Escalation`] naming the rim-identity predicate that landed in
/// the band.
pub(crate) fn shared_rim<T: Decide>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<Option<(Rim<T>, geom_core::MarginDiag)>, Escalation<RimWedgeRead>> {
    // Which pair answers is the rim, so a pair kept ahead stays live.
    climb(Answering::First, rim_pairs(a, fa, b, fb), |(ra, rb)| {
        Rung::of_asked(same_circle(ra, rb, band).map(|one| one.map(|margin| (ra, margin))))
    })
    .into_reading()
}

/// Whether `fa` and `fb` end on a common circle: [`shared_rim`]'s pairs,
/// asked only whether some pair is one ([`climb_any`]).
///
/// # Errors
///
/// As [`shared_rim`].
pub(crate) fn rim_exists<T: Decide>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<bool, Escalation<RimWedgeRead>> {
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    climb_any(
        RimWedgeRead::RimExists,
        rim_pairs(a, fa, b, fb),
        |(ra, rb)| same_circle(ra, rb, band).map(|one| one.is_some()),
        |cause| Ok(Refusal::Margin(cause.erased())),
    )
}

/// Every circle of `fa`'s boundary with every one of `fb`'s, `fa`'s
/// outermost.
fn rim_pairs<T: Decide>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
) -> Vec<(Rim<T>, Rim<T>)> {
    let bs = face_boundary_circles(b, fb);
    face_boundary_circles(a, fa)
        .into_iter()
        .flat_map(|ra| bs.iter().map(move |&rb| (ra, rb)))
        .collect()
}

/// Whether two circles are one, on their own data at `band`: the
/// identity ladder asked as one question ([`ask_identity`]), so an in-band
/// radius neither hides a centre decided elsewhere nor stays on the
/// record beside it. Radius and centre first, angle last — the
/// two LENGTH data separate almost every non-rim pair definitely and
/// cheaply. [`shared_rim`]'s docs carry the rest. The circles' one
/// margin, where every datum decides Zero: the data's, taken jointly.
fn same_circle<T: Decide>(
    ra: Rim<T>,
    rb: Rim<T>,
    band: Band,
) -> Result<Option<geom_core::MarginDiag>, Escalation<RimWedgeRead>> {
    ask_identity(
        RimWedgeRead::OneCircle,
        [
            (RimWedgeRead::Radius, Margin::of(ra.radius() - rb.radius())),
            (
                RimWedgeRead::Center,
                Margin::norm3(ra.center() - rb.center()),
            ),
            (
                RimWedgeRead::AxisParallel,
                // The tilt pinned at `ra`'s centre, levered at both
                // circles' far distance from there: their union's.
                Margin::levered(
                    ra.axis().get().cross(rb.axis().get()).norm(),
                    ra.reach_from(ra.center()).max(rb.reach_from(ra.center())),
                ),
            ),
        ],
        band,
    )
    .map(|asked| match asked {
        AskedIdentity::One(margin) => margin,
        AskedIdentity::Apart => None,
    })
}

/// **The curve two faces are tangent along**: a circle (a rim both faces'
/// boundaries ride, or the circle a coaxial pair's section reading
/// certifies, [`geom_brep::coaxial_tangent`]), or the DEV-1 closed-form
/// line (`origin + t·dir`, `dir` unit). A glued tangency's line or
/// coaxial circle is every point where the two carriers meet, each in one
/// closed side of the other: the cover's certificate and the contract of
/// the glue's `tangent_locus`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Locus<T: Real> {
    /// A circle: a rim both faces end on, which the glue keeps no locus
    /// of, or a glued coaxial pair's circle ([`Rim::of_circle`]). A
    /// reader of `Rim` meets both; a glued tangency's kept locus
    /// (`VerifiedGlue::loci`) is only ever the second.
    Rim(Rim<T>),
    /// A tangent line, its direction unit.
    Line(geom::Line<T>),
}

impl<T: Decide> Locus<T> {
    /// The locus as a carrier: a rim's circle on the frame the rim holds
    /// ([`Rim::circle`]).
    pub(crate) fn curve(self) -> geom::Curve3<T> {
        match self {
            Self::Line(line) => geom::Curve3::Line(line),
            Self::Rim(rim) => rim.circle(),
        }
    }
}

impl<T: Real> Locus<T> {
    /// A circle's whole turn, its parameter span read where the rim lane
    /// reads it.
    pub(crate) fn period() -> (T, T) {
        (T::zero(), geom::conic_period::<T>().length())
    }
}

/// Which way two faces leave a rim they share, over the
/// stretch where they touch ([`departures`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Departure {
    /// Wherever they touch, both faces end at the rim and leave it on
    /// opposite sides: the π wedge of a seam.
    Opposite,
    /// Wherever they touch, they leave it on the same side: a cusp.
    Same,
    /// Opposite sides along part of the touch and the same side along
    /// another, or a face whose boundary runs one stretch of the rim
    /// BOTH ways (the two half-edges of one edge, a chart seam or a
    /// bridge): no one claim fits the pair.
    Mixed,
    /// Somewhere the two faces touch along the rim, one of them has no
    /// boundary edge there: the rim runs through its interior, so the
    /// face does not END at the rim and leaves it on no one side.
    NoEdge,
    /// The two faces share no stretch of the rim, and no point of it
    /// where both END (an abutting pair is read there): the declaration
    /// meets no curve of contact.
    Untouched,
    /// The touch is not read, and the claim is refused as outside the
    /// envelope rather than answered: where a boundary edge of one face
    /// meets the rim is past a limit of the meeting reader ([`crossings`]),
    /// or a face's boundary pass places no touch piece's midpoint (it is on
    /// the face's boundary, or at an arc's end its corners disagree with).
    Unread,
}

/// **Why [`departures`] read nothing**: a reading in band, its
/// escalation whole; a face whose containment door placed a touch
/// piece's midpoint on no margin; or a reading that contradicts the
/// construction it was asked about, a fault.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RimUnread {
    /// A reading of this module's the band does not decide.
    InBand(Escalation<RimWedgeRead>),
    /// A margin of another reader that the band does not decide: a face's
    /// containment door at a piece's midpoint, or the meeting of a face's
    /// edge with the rim, its ends included.
    ReaderInBand(ReaderMargin),
    /// A face's containment door gave a piece's midpoint no verdict and
    /// read no margin.
    Unplaced {
        /// The face's side of the pair, in [`departures`]' order.
        side: PairSide,
        /// Why.
        why: Unplaced,
    },
    /// A definite reading the construction rules out.
    Fault(&'static str),
}

/// **A margin that another reader could not decide for the rim's**: a face's
/// containment door, placing a touch piece's midpoint, the reader of two
/// edges' meetings, on a face's edge and the rim, or the reader of a point on a
/// carrier, on such an edge's end ([`on_rim`]). Those readers' readings are
/// of families that ask other questions elsewhere, so what fixes this one's is
/// where it was asked. Its field is this module's, and only
/// [`RimUnread::of_door`], [`crossings`] and the end's own refusal fill it, from
/// the reader's own refusal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ReaderMargin {
    diag: Indeterminate,
}

impl ReaderMargin {
    /// The reading.
    pub(crate) fn reading(self) -> Indeterminate {
        self.diag
    }
}

/// Why a face's containment door placed a piece's midpoint nowhere, on
/// no margin ([`RimUnread::Unplaced`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Unplaced {
    /// The face's curved trim is one the chart door does not read.
    Trim,
    /// The door's own refusal, carried whole.
    Door(ContainError),
}

impl From<geom::CarrierRefusal> for RimUnread {
    /// Whether an edge's end lies on the rim ([`on_rim`]), in band: the
    /// question [`crossings`] asks of the rest of the edge.
    fn from(refusal: geom::CarrierRefusal) -> Self {
        match refusal.escalation() {
            Ok(diag) => Self::ReaderInBand(ReaderMargin { diag }),
            Err(_) => Self::Fault("a rim's circle was read by a spline's walk"),
        }
    }
}

impl From<Escalation<RimWedgeRead>> for RimUnread {
    fn from(why: Escalation<RimWedgeRead>) -> Self {
        Self::InBand(why)
    }
}

impl RimUnread {
    /// What this refusal of one piece is to the reading of them all
    /// ([`of_pieces`]).
    fn standing(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::InBand(why) => Ok(Refusal::Margin(why.erased())),
            Self::ReaderInBand(margin) => Ok(Refusal::Margin(margin.diag)),
            Self::Unplaced { why, .. } => match why {
                Unplaced::Trim => Ok(Refusal::Limit),
                Unplaced::Door(refusal) => refusal.refusal(),
            },
            Self::Fault(_) => Err(Aborts),
        }
    }

    /// The containment door's refusal of a piece's midpoint on `side`'s
    /// face, by its standing ([`ContainError::refusal`]): a margin is a
    /// reading in band, the rest leave the piece unplaced.
    fn of_door(side: PairSide, refusal: ContainError) -> Self {
        match refusal.refusal() {
            Ok(geom_core::ladder::Refusal::Margin(diag)) => {
                Self::ReaderInBand(ReaderMargin { diag })
            }
            _ => Self::Unplaced {
                side,
                why: Unplaced::Door(refusal),
            },
        }
    }
}

/// **Which way two faces leave a rim they share, wherever
/// they TOUCH**, read from the boundary half-edges that run along it:
/// the half of the wedge a pair of operands can get wrong and a body's
/// edge cannot.
///
/// A face's interior lies to the LEFT of each of its half-edges about
/// its outward normal (outer loops counterclockwise, rings clockwise:
/// `entity`'s convention), so at a point of the rim the direction a face
/// leaves along is `n × t`, with `t` its boundary's direction there.
/// For two faces whose outward normals are ALIGNED along the rim,
/// which the caller has verified (the rim routing, the boolean's
/// `route_rim`), those departures are opposite exactly when the two boundaries run the rim in
/// opposite directions: the sign of each riding half-edge's direction
/// against the rim's own tangent (`axis × (p − centre)`).
///
/// **The read is tied to where the faces touch.** A face's edge on the
/// rim names the face's side only where the face ENDS there; an edge
/// elsewhere on the same circle says nothing about the stretch where the
/// two faces meet. So the rim is cut at every point where
/// either face's membership can change ([`CutOrder`]): the ends of each face's
/// riding edges, each face's vertices on the rim, and each point
/// where one of its other boundary edges crosses the rim. Between two
/// consecutive cuts each face either contains the rim or does not,
/// and either rides it or does not: it rides the pieces its edges run
/// over from cut to cut, and any other is read at its midpoint by the
/// face's own containment door, whose boundary reading there places
/// nothing ([`Departure::Unread`] where the other face may hold the
/// piece). The TOUCH is the pieces both faces contain. On each touch
/// piece both faces must ride the rim ([`Departure::NoEdge`] otherwise),
/// and their traversals there give the piece's departure.
///
/// **No piece speaks first.** Every piece is read. That one of them has a
/// face with no edge there ([`Departure::NoEdge`]), or that two of them
/// fit no one claim ([`Departure::Mixed`]), is true of the touch whatever
/// the others read, so it answers past a piece left undecided. Any other
/// answer is of the whole touch, and needs every piece ([`of_pieces`]).
///
/// **A pair meeting at a point only** is read at that point when both
/// faces END there, their riding edges abutting: a declaration over
/// face sets pairs a half-wall with the half-cap across the rim, and
/// the boolean reads that pair's cover where the four faces meet at the
/// rim's vertex, so the pair is declared and must verify. Beside the
/// point each face ends at the rim, and their traversals compare the
/// banks there. A pair that shares no stretch and no such point is
/// [`Departure::Untouched`]: the declaration meets no contact.
///
/// Inside one body the question never arises: an edge's two half-edges
/// run it in opposite directions by construction.
///
/// # Errors
///
/// [`RimUnread`]: the deciding predicate when a riding, crossing,
/// containment or traversal margin lands in the band, or the face whose
/// containment door has no verdict for a piece and reads no margin.
pub(crate) fn departures<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    rim: Rim<T>,
    band: Band,
) -> Result<Departure, RimUnread> {
    touch(a, fa, b, fb, rim, band).map(|(departure, _)| departure)
}

/// [`departures`], with the touch it was read over: each stretch (or
/// point) of the rim both faces end on, and the way A rides it.
///
/// # Errors
///
/// As [`departures`].
pub(crate) fn touch<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    rim: Rim<T>,
    band: Band,
) -> Result<(Departure, Touch<T>), RimUnread> {
    let (Some(ra), Some(rb)) = (reach_as(a, fa, rim, band)?, reach_as(b, fb, rim, band)?) else {
        return Ok((Departure::Unread, Touch::default()));
    };
    touch_of([(a, fa, ra), (b, fb, rb)], rim, band)
}

/// [`touch`], of two faces whose edges are read against the rim.
///
/// # Errors
///
/// As [`departures`].
fn touch_of<T: geom_brep::ScalarLanes>(
    [(a, fa, ra), (b, fb, rb)]: [(&Body<T>, FaceKey, FaceOnRim<T>); 2],
    rim: Rim<T>,
    band: Band,
) -> Result<(Departure, Touch<T>), RimUnread> {
    let mut held = Touch::default();
    // A's cuts, then B's, so B's start past A's.
    let cuts: Vec<_> = ra.cuts.iter().chain(&rb.cuts).copied().collect();
    let places = CutOrder::over(rim, &cuts, band)?;
    held.round = Some(places.round);
    let ra_cuts = ra.cuts.len();
    let (ra, rb) = (
        ra.placed(&places, 0, band)?,
        rb.placed(&places, ra_cuts, band)?,
    );
    let mut read = Vec::with_capacity(places.stops.len());
    for piece in 0..places.stops.len() {
        let covers = [
            ra.at((a, fa, PairSide::First), &places, piece, band),
            rb.at((b, fb, PairSide::Second), &places, piece, band),
        ];
        if let [Ok(Cover::Rides(x)), Ok(Cover::Rides(y))] = covers
            && x != y
        {
            held.pieces.push((places.stretch(piece), x));
        }
        read.extend(Piece::of(covers));
    }
    if let Some(departure) = of_pieces(read)? {
        return Ok((departure, held));
    }
    let (mut opposite, mut same) = (false, false);
    // No stretch in common: the faces may still meet at a POINT of
    // the rim where both END, their riding edges abutting there
    // (a half-wall and the half-cap across the rim's vertex). Each
    // face ends at the rim right beside that point, so their
    // traversals there compare the two banks locally.
    for x in &ra.rides {
        for y in &rb.rides {
            let at = if x.to == y.from {
                x.to
            } else if x.from == y.to {
                x.from
            } else {
                continue;
            };
            if x.sign == y.sign {
                same = true;
            } else {
                opposite = true;
                held.pieces
                    .push((Stretch::Point(places.stops[at].at), x.sign));
            }
        }
    }
    let departure = match (opposite, same) {
        (false, false) => Departure::Untouched,
        (true, true) => Departure::Mixed,
        (true, false) => Departure::Opposite,
        (false, true) => Departure::Same,
    };
    Ok((departure, held))
}

/// What the two faces do over one piece of the rim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    /// One of them does not hold it: no part of the touch.
    Off,
    /// Both end on it, and leave it on opposite sides.
    Opposite,
    /// Both end on it, and leave it on one side.
    Same,
    /// The rim runs through the inside of one of them there.
    NoEdge,
    /// One of them ends on it from both sides.
    BothWays,
    /// Whether one of them holds it is not read.
    Unread,
}

impl Piece {
    /// What the two faces' covers of one piece say of it: one reading, or
    /// each refusal. A face that does not hold it leaves it no part of the
    /// touch whatever the other reads, but for a fault, which is one
    /// anywhere.
    fn of(covers: [Result<Cover, RimUnread>; 2]) -> Vec<Result<Self, RimUnread>> {
        let off = covers
            .iter()
            .any(|cover| matches!(cover, Ok(Cover::Contains(false))));
        let kind = match covers {
            [Ok(a), Ok(b)] => Self::of_both(a, b),
            covers => {
                let mut refused: Vec<_> = covers
                    .into_iter()
                    .filter_map(Result::err)
                    .filter(|why| !off || why.standing().is_err())
                    .map(Err)
                    .collect();
                if off {
                    refused.push(Ok(Self::Off));
                }
                return refused;
            }
        };
        vec![Ok(kind)]
    }

    fn of_both(a: Cover, b: Cover) -> Self {
        match (a, b) {
            (Cover::Contains(false), _) | (_, Cover::Contains(false)) => Self::Off,
            (Cover::Unread, _) | (_, Cover::Unread) => Self::Unread,
            (Cover::RidesBothWays, _) | (_, Cover::RidesBothWays) => Self::BothWays,
            (Cover::Rides(x), Cover::Rides(y)) if x == y => Self::Same,
            (Cover::Rides(_), Cover::Rides(_)) => Self::Opposite,
            (Cover::Contains(true), _) | (_, Cover::Contains(true)) => Self::NoEdge,
        }
    }
}

/// **What the pieces say of the whole touch**, in an order of kinds and not
/// of pieces; `None` where no piece is part of it.
///
/// - A fault is one wherever it is.
/// - [`Piece::NoEdge`] anywhere is [`Departure::NoEdge`]: the rim runs
///   through the inside of a face there, and nothing read or left open
///   elsewhere makes it an edge of the face at that place.
/// - Two pieces, or one, that fit no one claim are [`Departure::Mixed`], by
///   the same argument.
/// - Any other answer is of every piece, so one left open refuses, and one
///   past a limit is [`Departure::Unread`].
///
/// An answer given past a piece left open leaves that piece's escalation
/// live on the record: a box that leaves it open where a member decides it
/// holds another record than that member, and its cue is to split.
///
/// # Errors
///
/// The ranked refusal of the pieces left open
/// ([`geom_core::ladder::Evidence`]).
fn of_pieces(
    read: impl IntoIterator<Item = Result<Piece, RimUnread>>,
) -> Result<Option<Departure>, RimUnread> {
    let mut seen = Vec::new();
    let mut open = geom_core::ladder::Evidence::default();
    for piece in read {
        match piece {
            Ok(piece) => seen.push(piece),
            Err(why) => open.keep_or_abort(why.standing(), why)?,
        }
    }
    let any = |piece: Piece| seen.contains(&piece);
    if any(Piece::NoEdge) {
        return Ok(Some(Departure::NoEdge));
    }
    let (opposite, same) = (any(Piece::Opposite), any(Piece::Same));
    if any(Piece::BothWays) || (opposite && same) {
        return Ok(Some(Departure::Mixed));
    }
    if let Some(why) = open.refusal() {
        return Err(why);
    }
    Ok(if any(Piece::Unread) {
        Some(Departure::Unread)
    } else if opposite {
        Some(Departure::Opposite)
    } else if same {
        Some(Departure::Same)
    } else {
        None
    })
}

/// **Where two faces leaving a rim on opposite sides touch along it**
/// ([`touch`]): each stretch of it ([`Stretch`]), and the sign A's riding
/// half-edge runs it with against the rim's tangent. B's runs it the other
/// way.
#[derive(Clone, Debug)]
pub(crate) struct Touch<T: Real> {
    /// What the stretches' angles are read round; `None` where no touch was
    /// read.
    round: Option<RimStart<T>>,
    pieces: Vec<(Stretch<T>, geom_core::Sign)>,
}

/// One stretch of a touch along a rim.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Stretch<T: Real> {
    /// All the way round, with no end of its own.
    Whole,
    /// From one place to another, in the rim's own sense.
    Between(Stop<T>, Stop<T>),
    /// A place where the two faces' riding edges abut.
    Point(Point3<T>),
}

/// A place on a rim: its point, and its angle from a [`RimStart`]'s zero.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stop<T: Real> {
    at: Point3<T>,
    angle: T,
}

impl<T: Real> Touch<T> {
    /// A touch of these stretches of `rim`, for the rows that read one: each
    /// from an angle of the rim's own frame to another, the first one's
    /// start ahead of the rest.
    #[cfg(test)]
    pub(crate) fn between(rim: Rim<T>, stretches: &[(T, T, geom_core::Sign)]) -> Self {
        let Some(&(zero, ..)) = stretches.first() else {
            return Self::default();
        };
        let stop = |s: T| Stop {
            at: rim.point_at(s),
            angle: s - zero,
        };
        Self {
            round: Some(RimStart::from(rim, rim.point_at(zero))),
            pieces: stretches
                .iter()
                .map(|&(lo, hi, sign)| (Stretch::Between(stop(lo), stop(hi)), sign))
                .collect(),
        }
    }

    /// A touch of this one stretch.
    #[cfg(test)]
    pub(crate) fn of(rim: Rim<T>, stretch: Stretch<T>, sign: geom_core::Sign) -> Self {
        let zero = match stretch {
            Stretch::Point(at) => at,
            Stretch::Between(from, _) => from.at,
            Stretch::Whole => rim.point_at(T::zero()),
        };
        Self {
            round: Some(RimStart::from(rim, zero)),
            pieces: vec![(stretch, sign)],
        }
    }
}

impl<T: Real> Default for Touch<T> {
    fn default() -> Self {
        Self {
            round: None,
            pieces: Vec::new(),
        }
    }
}

/// Where an end on a rim lies against the touch there ([`Touch::holds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OnTouch {
    /// Off every stretch of it.
    Off,
    /// On a stretch: A rides it with `sign` there. `stops` where the end
    /// is within the band of where the touch stops (a stretch's end no
    /// other stretch carries on, or a touch that is a point).
    Inside {
        /// The sign A rides the stretch with.
        sign: geom_core::Sign,
        /// The end is where the touch stops.
        stops: bool,
    },
    /// On two stretches ridden opposite ways, where they meet.
    Opposed,
}

impl<T: Decide> Touch<T> {
    /// **Where `p`, a point decided on the rim, lies against the touch**:
    /// where a stretch starts or stops (`TouchExtentRead::AtStop`, their
    /// gap), inside one (`TouchExtentRead::InExtent`, by their order round
    /// the rim), or off it.
    ///
    /// # Errors
    ///
    /// The first reading of those not decided.
    pub(crate) fn holds(
        &self,
        p: Point3<T>,
        band: Band,
    ) -> Result<OnTouch, Escalation<TouchExtentRead>> {
        use geom_core::Sign::{Negative, Zero};
        let Some(round) = &self.round else {
            return Ok(OnTouch::Off);
        };
        let p = Rim::of_circle(&round.circle).nearest(p);
        let is = |q: Point3<T>| {
            let gap = Margin::norm3(p - q);
            crate::validate::decide(TouchExtentRead::AtStop, gap, band).map(|sign| sign == Zero)
        };
        // Of no meaning at the zero, and read nowhere near it.
        let angle = round.angle(p);
        let before = |s: T, t: T| {
            geom_core::k_stats::param_order(TouchExtentRead::InExtent, s, t)
                .map(|sign| sign == Negative)
        };
        let (mut inside, mut starts, mut stops) = (Vec::new(), Vec::new(), Vec::new());
        let mut point = false;
        for &(stretch, rides) in &self.pieces {
            match stretch {
                Stretch::Whole => inside.push(rides),
                Stretch::Point(at) => {
                    if is(at)? {
                        starts.push(rides);
                        point = true;
                    }
                }
                Stretch::Between(lo, hi) => {
                    if is(lo.at)? {
                        starts.push(rides);
                    } else if is(hi.at)? {
                        stops.push(rides);
                    } else {
                        // Clear of both its ends. A point at the zero, or in
                        // band of it, is then in no stretch: the zero is a
                        // cut, so inside none, and past the band from every
                        // other.
                        let off_zero = match is(round.zero) {
                            Ok(at_zero) => !at_zero,
                            Err(_) => false,
                        };
                        if off_zero && before(lo.angle, angle)? && before(angle, hi.angle)? {
                            inside.push(rides);
                        }
                    }
                }
            }
        }
        let Some(sign) = inside.first().or(starts.first()).or(stops.first()).copied() else {
            return Ok(OnTouch::Off);
        };
        if !inside
            .iter()
            .chain(&starts)
            .chain(&stops)
            .all(|&s| s == sign)
        {
            return Ok(OnTouch::Opposed);
        }
        // An end where one stretch stops and the next starts is inside the
        // touch; one where only a start or only a stop holds it, or a
        // touch that is a point, is where the touch stops.
        let carried = !inside.is_empty() || (!starts.is_empty() && !stops.is_empty() && !point);
        Ok(OnTouch::Inside {
            sign,
            stops: !carried,
        })
    }
}

/// **A rim read round from one of its own points**, the zero. The order of
/// places on a circle is cyclic, and needs no zero of the circle's frame: a
/// point clear of the zero has its angle on the branch about half a turn
/// from it ([`geom::Azimuth::about`]), whose cut is at the zero, where the
/// point is not. So its angle is in `(0, τ)`, over an enclosure as at a
/// point. A point at the zero has no angle to read: that it is there is the
/// reader's own decision, on their gap.
#[derive(Clone, Copy, Debug)]
struct RimStart<T: Real> {
    /// The rim's circle with its seam at the zero.
    circle: geom::Circle<T>,
    zero: Point3<T>,
}

impl<T: Real> RimStart<T> {
    fn from(rim: Rim<T>, zero: Point3<T>) -> Self {
        Self {
            circle: rim.seamed_at(zero),
            zero,
        }
    }

    /// The rim's point at `angle` from the zero, in the rim's own sense.
    fn point_at(&self, angle: T) -> Point3<T> {
        geom::Conic::point_at(&self.circle, angle)
    }

    /// The angle from the zero of `p`, a point on the rim and clear of the
    /// zero.
    fn angle(&self, p: Point3<T>) -> T {
        geom::Conic::azimuth(&self.circle, p).about(geom::Quarter(2))
    }
}

/// **The places a rim is cut at**, in order round it from the first cut:
/// two cuts decided at one point are one place, so there are no two whose
/// order a reading could leave open, but for an enclosure too wide to tell.
/// The zero is the first cut of the list it is handed, so which it is
/// rests on no reading. Between a place and the next is a piece, the last
/// one closing the turn.
struct CutOrder<T: Real> {
    round: RimStart<T>,
    stops: Vec<Stop<T>>,
    /// The place each cut is at.
    of_cut: Vec<usize>,
}

impl<T: Decide> CutOrder<T> {
    /// The places of `cuts`, points decided on `rim`; one, anywhere on the
    /// rim, where it is not cut at all. Each cut is read at the rim's point
    /// nearest it ([`Rim::nearest`]): how far off the rim it stands, within
    /// the zero, is nothing of where along it.
    ///
    /// # Errors
    ///
    /// Whether two cuts are one place ([`RimWedgeRead::CoverPlace`]), or
    /// which of two places comes first ([`RimWedgeRead::CoverOrder`]), left
    /// undecided.
    fn over(rim: Rim<T>, cuts: &[Point3<T>], band: Band) -> Result<Self, Escalation<RimWedgeRead>> {
        // The places in the order they are first met, and the one each cut is
        // at. Every two cuts are read against each other, so that what is
        // read rests on no order of theirs.
        let cuts: Vec<_> = cuts.iter().map(|&p| rim.nearest(p)).collect();
        let mut found: Vec<Point3<T>> = Vec::new();
        let mut at_found: Vec<usize> = Vec::with_capacity(cuts.len());
        for (i, &p) in cuts.iter().enumerate() {
            let mut at = None;
            for (&q, &there) in cuts[..i].iter().zip(&at_found) {
                let gap = Margin::norm3(p - q);
                // question-mark: not-a-search — every two cuts are read.
                if crate::validate::decide(RimWedgeRead::CoverPlace, gap, band)?
                    == geom_core::Sign::Zero
                {
                    at.get_or_insert(there);
                }
            }
            at_found.push(at.unwrap_or_else(|| {
                found.push(p);
                found.len() - 1
            }));
        }
        if found.is_empty() {
            found.push(rim.point_at(T::zero()));
        }
        let round = RimStart::from(rim, found[0]);
        let angles: Vec<T> = core::iter::once(T::zero())
            .chain(found[1..].iter().map(|&p| round.angle(p)))
            .collect();
        // The zero is first; the rest by their angles, exactly: two places
        // are apart, so the band has nothing to say of which comes first.
        let mut order = vec![0];
        for i in 1..found.len() {
            let mut to = order.len();
            for (k, &j) in order.iter().enumerate().skip(1) {
                if geom_core::k_stats::param_order(RimWedgeRead::CoverOrder, angles[i], angles[j])?
                    == geom_core::Sign::Negative
                {
                    to = k;
                    break;
                }
            }
            order.insert(to, i);
        }
        let mut place = vec![0; found.len()];
        for (k, &i) in order.iter().enumerate() {
            place[i] = k;
        }
        Ok(Self {
            round,
            stops: order
                .iter()
                .map(|&i| Stop {
                    at: found[i],
                    angle: angles[i],
                })
                .collect(),
            of_cut: at_found.into_iter().map(|i| place[i]).collect(),
        })
    }
}

impl<T: Real> CutOrder<T> {
    /// The piece from a place to the next.
    fn stretch(&self, piece: usize) -> Stretch<T> {
        let from = self.stops[piece];
        match self.stops.get(piece + 1) {
            Some(&to) => Stretch::Between(from, to),
            None if piece == 0 => Stretch::Whole,
            // The last piece ends at the zero, a turn on.
            None => Stretch::Between(
                from,
                Stop {
                    at: self.stops[0].at,
                    angle: geom::conic_period::<T>().length(),
                },
            ),
        }
    }

    /// The rim's point halfway along a piece.
    fn halfway(&self, piece: usize) -> Point3<T> {
        let from = self.stops[piece].angle;
        let to = self
            .stops
            .get(piece + 1)
            .map_or_else(|| geom::conic_period::<T>().length(), |to| to.angle);
        self.round.point_at(geom::mid_param(from, to))
    }
}

/// What one face does at a piece of the rim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cover {
    /// A riding edge covers the piece, run with this sign.
    Rides(geom_core::Sign),
    /// Riding edges cover it run BOTH ways.
    RidesBothWays,
    /// No riding edge covers it; the face contains the piece or not.
    Contains(bool),
    /// No riding edge covers it, and the face's read does not place the
    /// piece (its midpoint on the face's boundary, or at an arc's end
    /// its corners disagree with).
    Unread,
}

/// Where one face meets a rim: points of it, in no order yet
/// ([`FaceOnRim::placed`]).
struct FaceOnRim<T: Real> {
    rides: Vec<Ride<T>>,
    /// Every point where the face's membership can change.
    cuts: Vec<Point3<T>>,
}

/// An edge that rides the rim, in the rim's own sense.
struct Ride<T: Real> {
    /// The cuts it starts and stops at.
    from: usize,
    to: usize,
    /// The turn it runs.
    turn: T,
    /// The way its half-edge runs against the rim's tangent.
    sign: geom_core::Sign,
}

/// A [`Ride`] from place to place.
struct Placed {
    from: usize,
    to: usize,
    /// It starts and stops at one place, having gone all the way round.
    whole: bool,
    sign: geom_core::Sign,
}

impl Placed {
    /// Whether it runs over `piece`, one of `pieces` round the rim.
    fn covers(&self, piece: usize, pieces: usize) -> bool {
        let on = |place: usize| (place + pieces - self.from) % pieces;
        self.whole || on(piece) < on(self.to)
    }
}

/// Where one face rides a rim, from place to place.
struct Rides {
    rides: Vec<Placed>,
}

impl<T: Decide> FaceOnRim<T> {
    /// The rides at the places they start and stop at, this face's cuts
    /// those of the list `places` was made of from `first` on.
    ///
    /// # Errors
    ///
    /// Whether an edge that ends where it starts goes round
    /// ([`RimWedgeRead::CoverTurn`]), in band.
    fn placed(
        self,
        places: &CutOrder<T>,
        first: usize,
        band: Band,
    ) -> Result<Rides, Escalation<RimWedgeRead>> {
        let half = geom::conic_period::<T>().length() * T::from_f64(0.5);
        let mut rides = Vec::with_capacity(self.rides.len());
        for ride in self.rides {
            let [from, to] = [ride.from, ride.to].map(|cut| places.of_cut[first + cut]);
            // Either it is no longer than a place, or it leaves out no more
            // than one.
            let past_half = Margin::of((ride.turn - half) * places.round.circle.radius());
            // question-mark: not-a-search — every ride is placed.
            let whole = from == to
                && crate::validate::decide(RimWedgeRead::CoverTurn, past_half, band)?
                    == geom_core::Sign::Positive;
            rides.push(Placed {
                from,
                to,
                whole,
                sign: ride.sign,
            });
        }
        Ok(Rides { rides })
    }
}

impl Rides {
    /// What the face does over a piece: the riding edges that run over it,
    /// every one of them, else whether the face holds the piece's midpoint.
    fn at<T: geom_brep::ScalarLanes>(
        &self,
        face: (&Body<T>, FaceKey, PairSide),
        places: &CutOrder<T>,
        piece: usize,
        band: Band,
    ) -> Result<Cover, RimUnread> {
        let mut signs = self
            .rides
            .iter()
            .filter(|ride| ride.covers(piece, places.stops.len()))
            .map(|ride| ride.sign);
        Ok(match signs.next() {
            Some(sign) if signs.all(|other| other == sign) => Cover::Rides(sign),
            Some(_) => Cover::RidesBothWays,
            None => match contains(face, places.halfway(piece), band)? {
                Some(inside) => Cover::Contains(inside),
                None => Cover::Unread,
            },
        })
    }
}

/// Whether the face holds `p`, a piece's midpoint on its carrier, as
/// the held placement reads it ([`placement_on_carrier`]): `In` is
/// `true`, `Out` is `false`, and a point the read does not place is
/// `None`. The rim was decided one with the face's boundary carrier
/// (a decision on the carriers' data, not a construction, and no margin
/// of the point itself is in hand), so the midpoint is settled there
/// ([`crate::held::Held::settled`]) and no on-plane margin is decided
/// again. A reading definitely off a curved face's carrier (a planar
/// face's placement never says so) contradicts that decision, a fault.
///
/// **A midpoint on the face's boundary is not placed.** The cut walk
/// puts every point where the face's boundary meets the rim at a cut,
/// so between two cuts the face holds the whole piece or none of it, and
/// a boundary reading at the midpoint is the door and the walk parting:
/// a boundary edge within the band of the rim without meeting it (an
/// arc tangent to it at a cut, a corner that barely turns off it), or,
/// where the run's `K` is under two, a cut within the band of the
/// midpoint. Neither says the rim runs through the face's interior,
/// nor that it misses the face.
fn contains<T: geom_brep::ScalarLanes>(
    (body, face, side): (&Body<T>, FaceKey, PairSide),
    p: Point3<T>,
    band: Band,
) -> Result<Option<bool>, RimUnread> {
    let held = crate::held::Held::settled(p);
    let read = match placement_on_carrier(body, face, held, band).map(|(at, _, _)| at) {
        Ok(read) => read,
        // The boundary pass placed the point at an arc's end and clear of
        // its corners, two definite readings no verdict reconciles at this
        // band: the read does not place the point, as it does not place a
        // boundary curve outside its envelope.
        Err(ContainError::ArcEndClearOfCorners(_)) => return Ok(None),
        Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
        Err(e) => return Err(RimUnread::of_door(side, e)),
    };
    match read {
        CurvedPlacement::Trim(Some(FaceContainment::In)) => Ok(Some(true)),
        CurvedPlacement::Trim(Some(FaceContainment::Out)) => Ok(Some(false)),
        // The midpoint lies on the rim, which runs on the face's
        // carrier: a reading definitely off the carrier contradicts that
        // construction, a fault rather than a reading in band.
        CurvedPlacement::OffCarrier => Err(RimUnread::Fault(
            "rim wedge: a piece's midpoint on the rim read definitely off its face's carrier",
        )),
        CurvedPlacement::Trim(Some(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_))) => {
            Ok(None)
        }
        CurvedPlacement::Trim(None) => Err(RimUnread::Unplaced {
            side,
            why: Unplaced::Trim,
        }),
    }
}

/// The face's reach along `rim`: where its edges ride it, and every
/// place one meets it; `None` where a meeting is not read ([`crossings`]).
///
/// The edges are read against the circle the face itself ends on, where it
/// has one: that circle lies in the face's plane, and the rim may lean out.
///
/// # Errors
///
/// As [`crossings`], and any other reading in band.
fn reach_as<T: geom::StoresFoot>(
    body: &Body<T>,
    face: FaceKey,
    rim: Rim<T>,
    band: Band,
) -> Result<Option<FaceOnRim<T>>, RimUnread> {
    let mut out = FaceOnRim {
        rides: Vec::new(),
        cuts: Vec::new(),
    };
    let mut others = Vec::new();
    let mut own = None;
    for (he, curve) in face_boundary_arcs(body, face) {
        if !rides(curve, rim, band)? {
            others.push(curve);
            continue;
        }
        own = own.or_else(|| rim_of(curve.carrier()));
        let (t0, t1) = curve.params();
        let mid = geom::mid_param(t0, t1);
        let p = curve.carrier().eval(mid);
        let along = curve.carrier().deriv(mid) * if he { T::one() } else { -T::one() };
        let tangent = rim.axis().get().cross(p - rim.center());
        let cos = along.dot(tangent) / (along.norm() * tangent.norm());
        // A riding edge runs the rim one way or the other: a
        // traversal decided square to it has no direction to read.
        // question-mark: not-a-search — reach reads every arc's traversal.
        let sign: geom_core::Sign =
            crate::validate::decide_nonzero(RimWedgeRead::RimTraversal, Margin::of(cos), band)?
                .into();
        // Its ends are on the rim, as all of it is: two cuts, in the rim's
        // own sense from where the edge's own sense says it starts.
        let ends = [t0, t1].map(|t| curve.carrier().eval(t));
        let first = out.cuts.len();
        out.cuts.extend(ends);
        let (from, to) = match curve_sense(curve, rim, band)? {
            geom_core::Sign::Negative => (first + 1, first),
            _ => (first, first + 1),
        };
        out.rides.push(Ride {
            from,
            to,
            turn: t1 - t0,
            sign,
        });
    }
    let own = own.unwrap_or(rim);
    for curve in others {
        let (carrier, params) = (curve.carrier(), curve.params());
        for t in [params.0, params.1] {
            let p = carrier.eval(t);
            // question-mark: not-a-search — reach reads every arc's traversal.
            if on_rim(own, p, band)? {
                out.cuts.push(p);
            }
        }
        // question-mark: not-a-search — reach reads every arc's traversal.
        let Some(points) = crossings(carrier, params, own, band)? else {
            return Ok(None);
        };
        out.cuts.extend(points);
    }
    Ok(Some(out))
}

/// The sense in which a circle edge's PARAMETER runs about the rim's
/// axis: `Positive` with it, `Negative` against.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn curve_sense<T: Decide>(
    curve: &geom_brep::EdgeCurve<T>,
    rim: Rim<T>,
    band: Band,
) -> Result<geom_core::Sign, Escalation<RimWedgeRead>> {
    match curve.carrier() {
        geom::Curve3::Circle(the_circle) => {
            let frame = the_circle.frame();
            let axis = frame.axis();
            crate::validate::decide(
                RimWedgeRead::RimAxisSense,
                Margin::of(axis.dot(rim.axis().get())),
                band,
            )
        }
        _ => Ok(geom_core::Sign::Positive),
    }
}

/// Whether `p` lies on `rim`, as any point is read on a carrier
/// ([`geom::Curve3::on_carrier`]): the test the departures read
/// placements by, and a junction's readers ask to know a site or an
/// edge's end is on the rim the junction was certified over.
///
/// # Errors
///
/// The reading's own refusal, which each caller raises under the question
/// it asked.
pub(crate) fn on_rim<T: geom::StoresFoot>(
    rim: Rim<T>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, geom::CarrierRefusal> {
    let on = rim.circle().on_carrier(p, T::zero(), band)?;
    Ok(matches!(on, geom::OnCarrier::On { .. }))
}

/// Whether `circle` is `rim`, decided on the identity ladder the rim
/// itself was found by ([`same_circle`]): the junction's reader asks it
/// of the edge behind a sector bound, which rides the rim only where it
/// IS the rim's edge. The rim is `A`'s circle and the tilt is levered from
/// the first circle's centre, so the reading of `B`'s own circle here is
/// the glue's to second order: the two levers differ by at most the
/// centres' gap, which moves the tilt by its product with the angle.
///
/// # Errors
///
/// The identity's [`Escalation`] in band.
pub(crate) fn circle_is_rim<T: Decide>(
    circle: geom::Circle<T>,
    rim: Rim<T>,
    band: Band,
) -> Result<bool, Escalation<RimWedgeRead>> {
    let Some(of) = rim_of(&geom::Curve3::Circle(circle)) else {
        return Ok(false);
    };
    Ok(same_circle(of, rim, band)?.is_some())
}

/// **Where an edge, `carrier` over `params`, meets the rim strictly inside
/// itself**, as any two edges' meetings are read
/// ([`crate::census::meet_unlogged_past`]), the rim a span of its whole turn:
/// `None` where the reader reached a limit of its own
/// ([`geom_brep::curve_pair::MeetKind::Unread`]). Where it leaves the
/// question open and the two are shown to stand apart everywhere, they do not
/// meet.
///
/// A meeting at an end of the edge is left to its reader: an end on the
/// rim is read by its own distance ([`on_rim`]). A second meeting that the
/// edge reaches from its end without leaving the zero is reported as the
/// end's, and needs no cut of its own: the stretch between is on the face's
/// boundary within the band. One at the rim's seam, which ends nothing on
/// it, is a point of the edge like any other.
///
/// An edge can run along the rim for a stretch and be no part of its circle
/// ([`geom_brep::curve_pair::Meetings::shared`], a spline): the ends of the
/// stretch are its meetings, and the stretch between two of them is a piece
/// whose midpoint is on the face's boundary, which [`contains`] places
/// nowhere.
///
/// # Errors
///
/// A meeting in band ([`RimUnread::ReaderInBand`]), and a fault of the reader.
fn crossings<T: geom::StoresFoot>(
    carrier: &geom::Curve3<T>,
    params: (T, T),
    rim: Rim<T>,
    band: Band,
) -> Result<Option<Vec<Point3<T>>>, RimUnread> {
    use geom_brep::curve_pair::{Hit, MeetKind, Meeting, Span};
    let whole = rim.circle();
    let (met, open) = crate::census::meet_unlogged_past(
        &Span::new(carrier, params),
        &Span::new(&whole, Locus::<T>::period()),
        Some((&[], Some(rim.axis().get()))),
        crate::census::MeetingAsked::Whole,
        band,
    );
    if let Some(fault) = open {
        return match fault.kind() {
            MeetKind::Escalated(diag) | MeetKind::Touch(diag) => {
                Err(RimUnread::ReaderInBand(ReaderMargin { diag }))
            }
            MeetKind::Unread(_) => Ok(None),
            MeetKind::Fault { what } => Err(RimUnread::Fault(what)),
        };
    }
    let Ok(met) = met else {
        return Ok(Some(Vec::new()));
    };
    let inside = |m: &Meeting<T>| match m.on_a {
        Hit::On { .. } => Some(m.point),
        Hit::End(_) => None,
    };
    let all = met.points.iter().chain(&*met.beside);
    Ok(Some(all.filter_map(inside).collect()))
}

/// Whether a boundary curve rides `rim`: a circle decided the rim's own.
pub(crate) fn rides<T: Decide>(
    curve: &geom_brep::EdgeCurve<T>,
    rim: Rim<T>,
    band: Band,
) -> Result<bool, Escalation<RimWedgeRead>> {
    match curve.carrier() {
        geom::Curve3::Circle(circle) => {
            same_circle(Rim::of_circle(circle), rim, band).map(|one| one.is_some())
        }
        _ => Ok(false),
    }
}

/// Each boundary half-edge of `face` with a certified curve: whether it
/// is its edge's `he_plus` (so runs the curve forward), and the curve.
/// Empty for a face key that no longer resolves.
///
/// # Panics
///
/// Where a record past `face` does not resolve or a loop walk does not
/// close (D2 row 4): its loops, a lone vertex's point, their members,
/// each member's edge and curve. A torn curve is not null scaffolding.
/// The links hold at rest and, mid-operation, by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
pub(crate) fn face_boundary_arcs<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Vec<(bool, &geom_brep::EdgeCurve<T>)> {
    let mut out = Vec::new();
    let Some(f) = body.face(face) else {
        return out;
    };
    for member in f.boundary() {
        // loop-discard: unaudited — no arm that asks the same question of the same pair is named
        let crate::live::BoundaryMember::Edge { he, edge, .. } = member else {
            continue;
        };
        if let Some(c) = edge.certified() {
            out.push((edge.record().he_plus == he, c));
        }
    }
    out
}

/// The circle carriers of a face's boundary edges.
fn face_boundary_circles<T: geom_core::SpanLocate>(body: &Body<T>, face: FaceKey) -> Vec<Rim<T>> {
    face_boundary_arcs(body, face)
        .into_iter()
        .filter_map(|(_, c)| rim_of(c.carrier()))
        .collect()
}

/// A circle carrier as a [`Rim`], the circle itself; none for any
/// other carrier.
fn rim_of<T: Real>(carrier: &geom::Curve3<T>) -> Option<Rim<T>> {
    carrier.as_circle().map(Rim::of_circle)
}

/// **Whether every edge `face` has on `rim` is a convex crease of
/// `face`'s own body**: the operand's material wedge there below π
/// ([`geom_brep::Convexity::Convex`], decided at every station of the
/// edge's own fold, [`crate::edge_wedge()`], under
/// `geom_brep::WedgeRead::Sign`). The junction's certificate that a face
/// leaving the rim along this face's backward direction lies outside
/// this operand's material (`boolean::junction_of`).
///
/// `false` where the face has no edge on the rim, where an edge's circle
/// is not decided the rim or not decided another, where an edge on the
/// rim carries no certified curve, and where its wedge is anything but a
/// convex crease all along it: a concave or smooth edge, a mixed one, one
/// in band. It answers only "certified convex"; every other reading is
/// the door's to read as it would without the junction.
pub(crate) fn rim_edges_convex<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    rim: Rim<T>,
    band: Band,
) -> bool {
    let Some(f) = body.face(face) else {
        return false;
    };
    let mut on_rim = 0usize;
    for member in f.boundary() {
        // loop-discard: audited — a lone-vertex loop holds no edge, so it has none on the rim for
        // the certificate to read; the rim itself was found among the face's edges (shared_rim),
        // and an edge the walk meets that carries no certified curve answers false rather than
        // passing over
        let crate::live::BoundaryMember::Edge { edge, .. } = member else {
            continue;
        };
        let Some(curve) = edge.certified() else {
            return false;
        };
        let Some(circle) = rim_of(curve.carrier()) else {
            continue;
        };
        match same_circle(circle, rim, band) {
            Ok(Some(_)) => {}
            Ok(None) => continue,
            Err(_) => return false,
        }
        on_rim += 1;
        if !matches!(
            crate::edge_wedge(body, edge.key(), band),
            Some(geom_brep::WedgeVerdict::Crease {
                convexity: geom_brep::Convexity::Convex,
                ..
            })
        ) {
            return false;
        }
    }
    on_rim > 0
}

/// The rim's schedule: the certification schedule's sample count, as
/// phases round the closed circle (checked non-zero when compiled).
// work-bound: unspendable — every station is read, and where a mixed rim is seen turns on how many
const RIM_PHASES: core::num::NonZeroU32 = match core::num::NonZeroU32::new(geom_brep::CERT_SAMPLES)
{
    Some(n) => n,
    None => panic!("the certification schedule has samples"),
};

/// **The routing itself**: the wedge the two faces' material subtends
/// across the rim, read by the whole-edge fold
/// ([`geom_brep::edge_wedge_over_as`]) at stations around the circle — the
/// same fold tier 3's check 4 reads an edge by, so a new wedge row cannot
/// reach one and miss the other. The routing reads the class and never
/// the side, so the crease's sign and the end are recorded as checks
/// ([`geom_brep::edge_wedge_over_as`] at [`geom_core::k_stats::Role::Check`]):
/// another sign there can only refuse.
///
/// The fold reads the class at every station before anything material:
/// a sphere cut by a plane at 53° has aligned normals at its rim, and a
/// pairing read there would call a corner a seam. Its verdicts route one
/// for one:
///
/// - a crease ⇒ [`RimRouting::Transverse`], whatever its sign. The walk
///   is the circle's ([`geom_brep::WedgeWalk::around_circle`]), which is
///   neither face's: a skew direction would escalate, but this one runs
///   along the rim, so the sign decides, and decides the circle's
///   orientation rather than the faces'. It is never read as convex or
///   concave here; what the rim reads of it is only whether it holds all
///   the way round, which reversing the circle cannot change;
/// - the π seam, either bend ⇒ [`RimRouting::Seam`]; the two ends ⇒
///   [`RimRouting::Cusp`], which the boolean routes alike; the lamina ⇒
///   [`RimRouting::Lamina`];
/// - stations that disagree, about the class, the sign, the pairing or
///   the end ⇒ [`RimRouting::Mixed`], naming them by phase: a rim that
///   is a corner in one place and a tangency in another is not one
///   contact;
/// - an escalation ⇒ its diagnostics, verbatim.
///
/// A spline face is read off its chart's jet at each station's chart
/// parameters on its own image of the rim (`images`, plus's first,
/// [`rim_image`]), as check 4 reads one beside an edge; one given no
/// image, or read off a regular chart point nowhere, is
/// [`RimRouting::ChartUnread`], as is every limit of a face's reading
/// ([`geom_brep::WedgeRung::is_chart_limit`]).
///
/// The samples are the certification schedule's
/// (`geom_brep::CERT_SAMPLES`), taken at uniform phase around the CLOSED
/// rim from its own `u_ref`. **That schedule differs from tier 3's on
/// purpose**: an edge is an open arc whose endpoints are vertices
/// already classified by other rules, so the validator samples its
/// interior (`geom_brep::WedgeWalk::along_edge`); a rim is a closed circle
/// with no endpoint to exclude, so every sample is interior to it.
///
/// `reach` is the lever arm the wedge's margins are metered at — the
/// two faces' extent ([`fn@crate::wedge_reach`]), as every reader of the
/// wedge between an edge's faces levers it. `plus` and `minus` carry the
/// two faces' `Face::sense` BITS, which the fold turns the normals by
/// itself.
///
/// # Errors
///
/// The wedge's escalation, its rung kept.
pub(crate) fn classify_shared_rim<T: Decide>(
    plus: geom_brep::SideFace<'_, T>,
    minus: geom_brep::SideFace<'_, T>,
    rim: Rim<T>,
    images: [Option<geom_brep::SideImage<T>>; 2],
    lane: Option<impl geom_brep::NurbsLaneOf<T>>,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Result<RimRouting, geom_brep::WedgeEscalation> {
    let circle = rim.circle();
    let [image_plus, image_minus] = images;
    let walk = geom_brep::WedgeWalk::around_circle(plus, minus, &circle, RIM_PHASES)
        .on_charts(image_plus, image_minus)
        .bounded_by(lane);
    use geom_brep::WedgeVerdict as V;
    match geom_brep::rim_routing_wedge(&walk, reach, band) {
        V::Crease { .. } => Ok(RimRouting::Transverse),
        V::Seam { .. } => Ok(RimRouting::Seam),
        V::End { end, .. } => Ok(RimRouting::Cusp(end)),
        V::Lamina => Ok(RimRouting::Lamina),
        V::Mixed(stations) => Ok(RimRouting::Mixed(stations)),
        V::InBand(escalation) if escalation.rung().is_chart_limit() => Ok(RimRouting::ChartUnread),
        V::InBand(escalation) => Err(escalation),
    }
}

/// **A spline face's image of a rim it ends on**
/// ([`geom_brep::SideImage::along`]): the stored pcurve of the face's one
/// edge riding the rim, a closed edge that goes all the way round, read
/// at each station's parameter on that edge's own circle. `None` for an
/// analytic face, which reads no image, and where the face rides the rim
/// on no edge, on more than one, on one that is not closed, or on one
/// whose image neither is stored nor derives
/// ([`crate::edge_wedge::spline_image`]), and where an edge of the face
/// carries no certified curve or does not decide whether it rides the
/// rim: that edge could be the one riding it, so no image is picked past
/// it. A spline face then reads [`RimRouting::ChartUnread`].
pub(crate) fn rim_image<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    rim: Rim<T>,
    band: Band,
) -> Option<geom_brep::SideImage<T>> {
    let view = body.face(face)?;
    view.surface().ok()?.spline_chart()?;
    let mut riding = None;
    for member in view.boundary() {
        // loop-discard: audited — a lone-vertex loop holds no edge, so it cannot ride the rim; the
        // image is the face's one closed edge riding it, and a face that rides it on no edge reads
        // no image, so the station escalates at its normal rather than passing over
        let crate::live::BoundaryMember::Edge { he, edge, .. } = member else {
            continue;
        };
        let curve = edge.certified()?;
        if rides(curve, rim, band).ok()? {
            if riding.is_some() {
                return None;
            }
            riding = Some((he, curve));
        }
    }
    let (he, curve) = riding?;
    let start = body.half_edges.get(he)?.start;
    (body.half_edge_end(he)? == start).then_some(())?;
    let (t0, t1) = curve.params();
    Some(geom_brep::SideImage::along(
        curve.carrier().clone(),
        (t0, t1),
        crate::edge_wedge::spline_image(body, he, band)?,
    ))
}

/// A rim's diameter, the reach its wedge rows lever at: twice its
/// circle's reach from its centre.
#[cfg(test)]
fn rim_diameter(rim: Rim<f64>) -> geom_core::Lever<f64> {
    let circle = geom::Curve3::circle(
        rim.center(),
        rim.axis().get(),
        geom_core::Size::fixture(rim.radius()),
        rim.u_ref(),
    );
    geom_brep::ExtentBall::of_covered(circle.cover().as_ref().ok()).twice_lever_from(rim.center())
}

#[cfg(test)]
mod cut_fuzz;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod cover_rows {
    use super::*;
    use geom_core::Tol;

    /// **A rim's circle is on the frame the rim holds**, bit for bit: an
    /// oblique frame, whose re-squaring from its own centre, axis and seam
    /// moves its bits (asserted, so the row keeps its reach), held by a
    /// rim ([`Rim::of_circle`]), comes back from [`Rim::circle`] unmoved.
    #[test]
    fn a_rims_circle_keeps_the_frame_the_rim_holds() {
        let held = geom::Frame::of_motion(&geom_core::RigidMotion::squared(
            Point3::new(0.3, -1.7, 2.9),
            Vec3::new(0.37, -0.81, 0.45),
            Vec3::new(0.93, 0.29, -0.11),
        ));
        let bits = |f: geom::Frame<f64>| {
            let (o, w, u) = (f.origin(), f.axis(), f.u_ref());
            [o.x, o.y, o.z, w.x, w.y, w.z, u.x, u.y, u.z].map(f64::to_bits)
        };
        let re_squared = geom::Curve3::circle(
            held.origin(),
            held.axis(),
            geom_core::Size::fixture(1.3),
            held.u_ref(),
        )
        .frame()
        .unwrap();
        assert_ne!(
            bits(re_squared),
            bits(held),
            "the fixture re-squares to its own bits"
        );
        let geom::Curve3::Circle(circle) =
            Rim::of_circle(&geom::Circle::new(held, geom_core::Size::fixture(1.3))).circle()
        else {
            panic!("a rim's circle is a circle");
        };
        assert_eq!(bits(circle.frame()), bits(held));
        assert_eq!(circle.radius(), 1.3);
    }

    /// **A face that runs one stretch of the rim both ways is mixed.**
    /// The two half-edges of one edge on the rim (a chart seam, a
    /// bridge) both cover the piece, with opposite traversals; the
    /// first one found must not stand for the face. No body puts such a
    /// face on a seam's rim through the operations, so the rides are
    /// stated here, round a unit rim cut in four, with the face's own
    /// containment never asked (a riding edge answers first).
    #[test]
    fn a_stretch_ridden_both_ways_reads_mixed() {
        use geom_core::Sign::{Negative, Positive};
        let band = Band::linear(Tol::witness()).unwrap();
        let body: Body<f64> =
            crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        let rim = unit_rim();
        let cuts = [0.0, 1.0, 2.0, 3.0].map(|s| rim.point_at(s));
        let places = CutOrder::over(rim, &cuts, band).unwrap();
        let at = |rides: &[(usize, usize, geom_core::Sign)]| {
            let rides = rides.iter().map(|&(from, to, sign)| Placed {
                from,
                to,
                whole: false,
                sign,
            });
            Rides {
                rides: rides.collect(),
            }
            .at((&body, face, PairSide::First), &places, 1, band)
            .unwrap()
        };
        assert_eq!(at(&[(1, 2, Positive)]), Cover::Rides(Positive));
        assert_eq!(
            at(&[(1, 2, Positive), (1, 2, Negative)]),
            Cover::RidesBothWays
        );
        assert_eq!(
            at(&[(1, 2, Positive), (0, 3, Positive)]),
            Cover::Rides(Positive),
            "two edges one way are one side"
        );
        assert_eq!(
            at(&[(3, 2, Negative)]),
            Cover::Rides(Negative),
            "one across the zero"
        );
    }

    /// The unit circle about `z`.
    pub(super) fn unit_rim<T: Real>() -> Rim<T> {
        Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(T::one()),
        ))
    }

    /// **Cuts at one place, and two in band of each other, from every cut**:
    /// one at the rim's seam, one given twice, one within the zero of
    /// another, and one in the gap past it, which refuses.
    #[test]
    fn cuts_at_one_place_are_one_and_two_in_band_refuse() {
        let band = Band::linear(Tol::witness()).unwrap();
        let rim = unit_rim::<f64>();
        for (last, places) in [
            (2.0, Some(3)),
            (2.0 + 0.5 * band.zero(), Some(3)),
            (-0.5 * band.zero(), Some(3)),
            (2.0 + 0.5 * band.escalate(), None),
            (-0.5 * band.escalate(), None),
        ] {
            let mut cuts = [0.0, 2.0, 4.0, last].map(|s| rim.point_at(s));
            for _ in 0..cuts.len() {
                cuts.rotate_left(1);
                let got = CutOrder::over(rim, &cuts, band).map(|order| order.stops.len());
                match places {
                    Some(places) => assert_eq!(got.unwrap(), places, "{last}"),
                    None => assert_eq!(
                        got.unwrap_err().decision(),
                        RimWedgeRead::CoverPlace,
                        "{last}"
                    ),
                }
            }
        }
    }

    /// **An edge that ends where it starts goes all the way round or
    /// nowhere**: a whole circle rides every piece, and an arc within the
    /// zero rides none.
    #[test]
    fn a_ride_back_to_its_start_is_a_whole_turn_or_none() {
        let band = Band::linear(Tol::witness()).unwrap();
        let rim = unit_rim::<f64>();
        for (turn, covers) in [(core::f64::consts::TAU, true), (0.5 * band.zero(), false)] {
            let cuts = [
                rim.point_at(1.0),
                rim.point_at(1.0 + turn),
                rim.point_at(4.0),
            ];
            let places = CutOrder::over(rim, &cuts, band).unwrap();
            let face = FaceOnRim {
                rides: vec![Ride {
                    from: 0,
                    to: 1,
                    turn,
                    sign: geom_core::Sign::Positive,
                }],
                cuts: cuts.to_vec(),
            };
            let rides = face.placed(&places, 0, band).unwrap().rides;
            for piece in 0..2 {
                assert_eq!(
                    rides[0].covers(piece, 2),
                    covers,
                    "turn {turn}, piece {piece}"
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod redfirst {
    use super::*;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn circle(center: [f64; 3], axis: [f64; 3], radius: f64) -> Rim<f64> {
        Rim::of_circle(&geom::Circle::new(
            geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                Point3::from_array(center),
                geom_core::UnitVec3::squared(Vec3::from_array(axis)),
                Vec3::new(1.0, 0.0, 0.0),
            )),
            geom_core::Size::fixture(radius),
        ))
    }

    /// The rim-identity comparison ([`same_circle`]), driven directly
    /// on two circles — the three-outcome ε row every one of its
    /// margins owes, stated in BAND UNITS so it means the same thing at
    /// every ε the matrix runs. `shared_rim` reads circles off face
    /// boundaries, which no unit fixture in this crate can mint.
    fn rim_identity(
        ra: &Rim<f64>,
        rb: &Rim<f64>,
        band: Band,
    ) -> Result<bool, Escalation<RimWedgeRead>> {
        same_circle(*ra, *rb, band).map(|one| one.is_some())
    }

    /// Whether three points of `c`, a third of a turn apart, each lie on
    /// `rim`, by a height and a radial defect spelled out here: the other
    /// way to ask whether `c` is `rim`, three points fixing a circle.
    fn three_points_on(c: &Rim<f64>, rim: &Rim<f64>, band: Band) -> bool {
        (0..3).all(|k| {
            let p = c.point_at(f64::from(k) * core::f64::consts::TAU / 3.0);
            let (w, axis) = (p - rim.center(), rim.axis().get());
            let height = w.dot(axis);
            let radial = (w - axis * height).norm() - rim.radius();
            height.hypot(radial) <= band.zero()
        })
    }

    /// **Whether an edge's circle is the rim is the glue's own identity**
    /// ([`circle_is_rim`]). Three sampled points on the rim say the same of
    /// a circle that is the rim, of one half a zero off it in any one
    /// datum, and of one past the band. They part from it within the band,
    /// both ways: a circle the glue took for the rim, its radius and its
    /// centre each 0.9 zeros off, has a sample 1.8 zeros off; and one whose
    /// centre is 1.1 zeros off, which the glue does not decide, has every
    /// sample within the zero where the offset falls between them.
    #[test]
    fn a_circle_is_the_rim_by_the_identity_the_glue_found_it_by() {
        let b = band();
        let z = b.zero();
        let rim = circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
        let read = |c: Rim<f64>| {
            let is = circle_is_rim(c.circle, rim, b);
            (is == Ok(true), three_points_on(&c, &rim, b), is.is_err())
        };
        let moved = |x: f64, y: f64, h: f64| circle([x, y, h], [0.0, 0.0, 1.0], 1.0);
        let wider = |by: f64| circle([0.0; 3], [0.0, 0.0, 1.0], 1.0 + by);
        let tilted = |by: f64| circle([0.0; 3], [0.0, by.sin(), by.cos()], 1.0);
        for (zeros, one) in [(0.0, true), (0.5, true), (40.0, false)] {
            let by = zeros * z;
            for (what, c) in [
                ("wider", wider(by)),
                ("narrower", wider(-by)),
                ("moved in its plane", moved(0.6 * by, 0.8 * by, 0.0)),
                ("moved along its axis", moved(0.0, 0.0, by)),
                ("tilted", tilted(by)),
            ] {
                assert_eq!(read(c), (one, one, false), "{what} by {zeros} zeros");
            }
        }
        let turned_over = circle([0.0; 3], [0.0, 0.0, -1.0], 1.0);
        assert_eq!(read(turned_over), (true, true, false), "turned over");
        let both = circle([0.9 * z, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0 + 0.9 * z);
        assert_eq!(read(both), (true, false, false), "two data at 0.9 zeros");
        let (sin, cos) = core::f64::consts::FRAC_PI_6.sin_cos();
        let between = moved(1.1 * z * cos, 1.1 * z * sin, 0.0);
        assert_eq!(read(between), (false, true, true), "a centre 1.1 zeros off");
    }

    /// **MIN-3, the swallowed escalation.** A radius perturbed INTO the
    /// band is the sliver case: it must escalate typed naming the
    /// predicate, never read as "not this pair", which is what a
    /// definitely-different radius reads as. Three outcomes, one datum.
    #[test]
    fn rim_radius_epsilon_row_three_outcomes() {
        let b = band();
        let base = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.06);
        assert!(rim_identity(&base, &base, b).unwrap(), "exact: one rim");
        let in_band = circle(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.06 + (b.zero() + b.escalate()) * 0.5,
        );
        match rim_identity(&base, &in_band, b) {
            Err(d) => assert_eq!(d.decision(), RimWedgeRead::Radius),
            Ok(v) => panic!("in-band must escalate, not answer {v}"),
        }
        let definite = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.06 + b.escalate() * 1e6);
        assert!(
            !rim_identity(&base, &definite, b).unwrap(),
            "definite: not this pair"
        );
    }

    /// The centre datum's own three outcomes.
    #[test]
    fn rim_center_epsilon_row_three_outcomes() {
        let b = band();
        let base = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.06);
        let in_band = circle(
            [(b.zero() + b.escalate()) * 0.5, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            5.06,
        );
        match rim_identity(&base, &in_band, b) {
            Err(d) => assert_eq!(d.decision(), RimWedgeRead::Center),
            Ok(v) => panic!("in-band must escalate, not answer {v}"),
        }
        let definite = circle([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.06);
        assert!(!rim_identity(&base, &definite, b).unwrap());
    }

    /// **MIN-2, the lever arm.** The angular datum is metered at the
    /// rim's own diameter, so the SAME tilt answers differently on a
    /// small rim and a large one — which is the whole content of
    /// "levered at the consumption extent". A literal unit arm would
    /// give one answer for both.
    #[test]
    fn rim_axis_tilt_is_decided_at_the_rims_own_diameter() {
        let b = band();
        // A tilt sub-band over a 0.12 m rim and definite over a 2000 km
        // one, stated in band units.
        let tilt = b.zero() * 0.5;
        let small = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.06);
        let small_tilted = circle([0.0, 0.0, 0.0], [tilt, 0.0, 1.0], 0.06);
        assert!(
            rim_identity(&small, &small_tilted, b).unwrap(),
            "at a 0.12 m rim the tilt is below the band"
        );
        let big = circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0e6);
        let big_tilted = circle([0.0, 0.0, 0.0], [tilt, 0.0, 1.0], 1.0e6);
        assert!(
            !matches!(rim_identity(&big, &big_tilted, b), Ok(true)),
            "the same tilt over a 2000 km rim is not the same circle"
        );
    }

    /// **The tilt is levered at the two circles' union, not their
    /// radii's sum.** Two unit circles about one centre, their axes
    /// tilted `0.75·z` radians apart: the union's reach from the centre
    /// is the radius, so the tilt reads `0.75·z` and the circles are one.
    /// The sum of the radii reads it `1.5·z`, past the zero. The same
    /// pair a kilometre from the world origin reads alike: the lever is
    /// read from the centre the centre datum pins, not from anywhere
    /// else. Red where the arm is the radii's sum, or read from the
    /// origin.
    #[test]
    fn rim_axis_tilt_is_levered_at_the_circles_union_from_their_centre() {
        let b = band();
        let tilt = 0.75 * b.zero();
        for at in [[0.0, 0.0, 0.0], [1.0e3, 0.0, 0.0]] {
            let one = circle(at, [0.0, 0.0, 1.0], 1.0);
            let tilted = circle(at, [tilt, 0.0, 1.0], 1.0);
            assert!(
                rim_identity(&one, &tilted, b).unwrap(),
                "about {at:?}: a tilt of 0.75 z over a unit circle is one rim"
            );
        }
    }

    /// **The two sense words route the same geometry to different
    /// arms**, which is what makes the door's `sense` parameters
    /// load-bearing rather than decoration. The unit sphere about the
    /// origin and the coaxial unit cylinder are tangent all along the
    /// equator. With both chart normals kept, the two outward normals
    /// agree: one material side, the π seam. Reverse the cylinder and
    /// they oppose — the sphere's material is inside it, the
    /// cylinder's is outside — so together they fill everything except
    /// the crescent between the two sheets, which is the wedge-2π
    /// knife slit.
    #[test]
    fn the_two_senses_route_a_tangent_rim_to_different_arms() {
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let equator = Rim::of_circle(&geom::Circle::new(
            geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                Point3::origin(),
                geom_core::UnitVec3::exact_z(),
                Vec3::new(1.0, 0.0, 0.0),
            )),
            geom_core::Size::fixture(1.0),
        ));
        let same = classify_shared_rim(
            geom_brep::SideFace {
                surface: &sphere,
                sense: geom_brep::FaceSense::ALONG,
            },
            geom_brep::SideFace {
                surface: &cylinder,
                sense: geom_brep::FaceSense::ALONG,
            },
            equator,
            [None, None],
            None::<geom_core::NoLane>,
            geom_brep::ReachBounds::exact(rim_diameter(equator)),
            band(),
        )
        .expect("the equator tangency routes");
        let opposed = classify_shared_rim(
            geom_brep::SideFace {
                surface: &sphere,
                sense: geom_brep::FaceSense::ALONG,
            },
            geom_brep::SideFace {
                surface: &cylinder,
                sense: geom_brep::FaceSense::AGAINST,
            },
            equator,
            [None, None],
            None::<geom_core::NoLane>,
            geom_brep::ReachBounds::exact(rim_diameter(equator)),
            band(),
        )
        .expect("and so does its reversed reading");
        assert_eq!(
            same,
            RimRouting::Seam,
            "aligned material sides are the seam"
        );
        assert_eq!(
            opposed,
            RimRouting::Cusp(geom_brep::WedgeEnd::Slit),
            "the crescent between the sheets is the void, so the material is the slit"
        );
        assert_ne!(
            same, opposed,
            "anti-vacuity: a door that ignored its sense bits would answer the same twice"
        );
    }

    /// RED-FIRST (MAJ-1): a unit sphere cut by z = 0.6 is a DEFINITE
    /// 53-degree crossing, not a tangency. The routing must not call
    /// it a seam.
    #[test]
    fn a_transverse_rim_is_not_a_seam() {
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.6),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                Point3::new(0.0, 0.0, 0.6),
                geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                Vec3::new(1.0, 0.0, 0.0),
            )),
            geom_core::Size::fixture(0.8),
        ));
        let got = classify_shared_rim(
            geom_brep::SideFace {
                surface: &sphere,
                sense: geom_brep::FaceSense::ALONG,
            },
            geom_brep::SideFace {
                surface: &plane,
                sense: geom_brep::FaceSense::ALONG,
            },
            rim,
            [None, None],
            None::<geom_core::NoLane>,
            geom_brep::ReachBounds::exact(rim_diameter(rim)),
            band(),
        );
        println!("transverse rim answers {got:?}");
        assert!(
            !matches!(got, Ok(RimRouting::Seam)),
            "a definite 53-degree crossing is not a smooth seam: {got:?}"
        );
        let flipped = classify_shared_rim(
            geom_brep::SideFace {
                surface: &sphere,
                sense: geom_brep::FaceSense::ALONG,
            },
            geom_brep::SideFace {
                surface: &plane,
                sense: geom_brep::FaceSense::AGAINST,
            },
            rim,
            [None, None],
            None::<geom_core::NoLane>,
            geom_brep::ReachBounds::exact(rim_diameter(rim)),
            band(),
        );
        println!("transverse rim, reversed sense, answers {flipped:?}");
        assert!(
            !matches!(flipped, Ok(RimRouting::Cusp(_))),
            "reversing a face sense cannot turn a crossing into a cusp: {flipped:?}"
        );
    }
}

/// R2 review probes for MATE-7a (PR #1477). Not the unit's rows —
/// reviewer measurements of what the routing answers on inputs the
/// unit's own fixtures do not cover.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod r2_probes {
    use super::*;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn sphere() -> geom::Surface<f64> {
        geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    fn cut_plane(sign: f64) -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.6),
                Vec3::new(0.0, 0.0, sign),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    fn cut_rim() -> Rim<f64> {
        Rim::of_circle(&geom::Circle::new(
            geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                Point3::new(0.0, 0.0, 0.6),
                geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                Vec3::new(1.0, 0.0, 0.0),
            )),
            geom_core::Size::fixture(0.8),
        ))
    }

    /// **The tangency screen, at R2's own fixture.** `validate`'s
    /// check-4 material arm — whose fold this module imports — is
    /// entered only after `classify_dihedral` reports every interior
    /// sample definitely `Smooth`. R2 found `classify_shared_rim`
    /// running that fold with no such precondition, so a rim where the
    /// two surfaces genuinely CROSS was classified anyway: the unit
    /// sphere and the plane `z = 0.6`, meeting at a definite 53
    /// degrees, came back `Seam`.
    ///
    /// **INVERTED at the fix pass**, which is what this row is for. It
    /// was written to demonstrate the defect and asserted the defect's
    /// output; the screen now runs, so the same fixture answers
    /// `Transverse` and the row asserts THAT. The fixture, the numbers
    /// and the argument are R2's; only the expected value moved, and it
    /// moved because the code was fixed rather than because the row was
    /// weakened — a `Seam` here would red it again.
    #[test]
    fn r2_a_plainly_transverse_rim_is_not_classified_as_a_seam() {
        let got = classify_shared_rim(
            geom_brep::SideFace {
                surface: &sphere(),
                sense: geom_brep::FaceSense::ALONG,
            },
            geom_brep::SideFace {
                surface: &cut_plane(1.0),
                sense: geom_brep::FaceSense::ALONG,
            },
            cut_rim(),
            [None, None],
            None::<geom_core::NoLane>,
            geom_brep::ReachBounds::exact(rim_diameter(cut_rim())),
            band(),
        );
        println!("[r2] transverse sphere/plane rim routes to {got:?}");
        assert_eq!(
            got.expect("the routing answers rather than escalating"),
            RimRouting::Transverse,
            "a definite 53-degree crossing is a genuine corner, not a wedge-pi seam"
        );
    }

    /// R2's sharper half: the same crossing with the plane's stored
    /// normal REVERSED used to be sent to the OTHER unbuilt arm, so
    /// which arm a transverse rim earned depended on a stored sign
    /// rather than on the geometry.
    ///
    /// **INVERTED for the same reason, and this is the stronger claim
    /// of the two**: transversality is a first-order fact and a face
    /// sense cannot touch it, so both orientations must now give the
    /// SAME answer. Asserted as an equality between the two runs rather
    /// than as two separate expectations, so a future routing that made
    /// them differ again reds here however it did it.
    #[test]
    fn r2_the_same_crossing_cannot_flip_arm_with_the_stored_normal() {
        let up = classify_shared_rim(
            geom_brep::SideFace {
                surface: &sphere(),
                sense: geom_brep::FaceSense::ALONG,
            },
            geom_brep::SideFace {
                surface: &cut_plane(1.0),
                sense: geom_brep::FaceSense::ALONG,
            },
            cut_rim(),
            [None, None],
            None::<geom_core::NoLane>,
            geom_brep::ReachBounds::exact(rim_diameter(cut_rim())),
            band(),
        );
        let down = classify_shared_rim(
            geom_brep::SideFace {
                surface: &sphere(),
                sense: geom_brep::FaceSense::ALONG,
            },
            geom_brep::SideFace {
                surface: &cut_plane(-1.0),
                sense: geom_brep::FaceSense::ALONG,
            },
            cut_rim(),
            [None, None],
            None::<geom_core::NoLane>,
            geom_brep::ReachBounds::exact(rim_diameter(cut_rim())),
            band(),
        );
        println!("[r2] normal up routes to {up:?}; normal down routes to {down:?}");
        assert_eq!(
            up.expect("the routing answers"),
            down.expect("the routing answers"),
            "a stored sign cannot change a first-order verdict"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod arc_end_rows {
    use super::*;
    use crate::test_support_fixtures::{half_disc_cap, prism_z};
    use geom_core::{Tol, Vec3};

    /// The point the band `(ε, 1.25ε)` reads at the half-disc cap's arc
    /// end and clear of its corner: outside the circle and along it, each
    /// by `0.95ε`, so `≈ 1.34ε` from the corner and as far from the chord.
    fn beside_the_arc_end(end: Point3<f64>, zero: f64) -> Point3<f64> {
        end + Vec3::new(-0.95 * zero, 0.95 * zero, 0.0)
    }

    /// **A touch piece at an arc's end its corners disagree with is not
    /// read**: the boundary pass places the point at the end and clear of
    /// the corner, so `contains` has no verdict, and the seam cover
    /// refuses the claim as outside its envelope
    /// ([`Departure::Unread`], the claim's `unsupported`) rather
    /// than reading the piece as the face's interior (`NoEdge`, a decided
    /// contradiction downstream).
    ///
    /// - At `contains`, the finding's arm on a half-disc cap the public
    ///   operators built: an end off both corners, read at a band finer
    ///   than the run's.
    /// - The band's own parting (`K = 1.25`) no longer parts the end from
    ///   its corner: the boundary reading puts a point at the end only on
    ///   its raw chord, the distance the vertex pass reads to the corner.
    ///   The point beside the end escalates at `contains` on the end's
    ///   straddle (`geom_brep::SpanRead::EndStraddle`), and so does the touch
    ///   piece through `departures`: a unit rim along `x` at the point,
    ///   which crosses the cap's arc just past it, and a block's top in
    ///   the cap's plane whose left edge stands the same distance before
    ///   it, so the point is the midpoint of the piece between.
    /// - Where the block runs on past the crossing, the rim is inside both
    ///   faces there and no edge of either, which answers whatever the piece
    ///   at the arc's end is; its escalation stays live on the record.
    #[test]
    fn a_touch_at_an_arc_end_clear_of_its_corners_is_not_read() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let off = zero / 2.0;
        let (body, cap, end) = half_disc_cap(off, tol);
        let fine = Band::new(off / 50.0, off / 5.0).unwrap();
        assert!(
            matches!(
                crate::contain::contfp(&body, cap, Vec3::unit_z(), end, fine),
                Err(crate::contain::ContainError::ArcEndClearOfCorners(ref g)) if g.off_corner()
            ),
            "the end lies off both corners at the finer band"
        );
        assert_eq!(
            contains((&body, cap, PairSide::First), end, fine),
            Ok(None),
            "off its corner"
        );
        let (body, cap, end) = half_disc_cap(0.0, tol);
        let q = beside_the_arc_end(end, zero);
        let narrow = Band::new(zero, 1.25 * zero).unwrap();
        let is_straddle =
            |d: &Indeterminate| d.predicate == Some(geom_brep::SpanRead::EndStraddle.erased());
        assert!(
            matches!(
                contains((&body, cap, PairSide::First), q, narrow),
                Err(RimUnread::ReaderInBand(ref r)) if is_straddle(&r.reading())
            ),
            "the band's parting escalates: {:?}",
            contains((&body, cap, PairSide::First), q, narrow)
        );
        // The rim, flat here, crosses the unit circle at `x = -sqrt(1 - y²)`, `delta`
        // past the point; the block's left edge stands `delta` before it.
        let delta = -(1.0 - q.y * q.y).sqrt() - q.x;
        let h = 0.1;
        let (left, cross) = (q.x - delta, q.x + delta);
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(q + Vec3::unit_y(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        ));
        let read = |right: &[(f64, f64)]| {
            let mut outline = vec![(left, q.y + h), (left, q.y - h)];
            outline.extend(right);
            let block = prism_z::<f64>(&outline, -1.0, 0.0, tol);
            departures(&body, cap, &block.body, block.top_face, rim, narrow)
        };
        // Notched back to the crossing: the piece at the arc's end is all of
        // the rim that both faces may hold.
        let got = read(&[(cross + h, q.y - h), (cross, q.y), (cross + h, q.y + h)]);
        assert!(
            matches!(got, Err(RimUnread::ReaderInBand(ref r)) if is_straddle(&r.reading())),
            "the touch piece at the arc's end escalates: {got:?}"
        );
        // Running on past it, with the rim inside both faces and an edge of
        // neither: that is so whatever the piece at the arc's end is. What
        // that piece left open stays open on the record.
        let bracket = geom_core::k_stats::Bracket::open();
        let got = read(&[(cross + h, q.y - h), (cross + h, q.y + h)]);
        let open = bracket.finish().escalations;
        assert_eq!(got, Ok(Departure::NoEdge), "past the arc's end");
        assert_eq!(open.len(), 1, "{open:?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod coplanar_circle_rows {
    use super::*;
    use geom_core::{Size, Tol, Vec3};

    /// **A small circle that leans keeps both crossings, whichever of the
    /// two is the rim**: an arc of a circle of radius 1 against a rim of
    /// radius `5 µm` standing on it, and the small circle's arc against the
    /// large one's rim. The small circle lies in the large one's plane to
    /// within the zero at every lean here, though the large one swings far
    /// out of the small one's.
    #[test]
    fn a_leaning_small_circle_keeps_both_crossings_in_either_role() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let circle = |at: Point3<f64>, lean: f64, r: f64| {
            let (s, c) = lean.sin_cos();
            geom::Circle::new(
                geom::Frame::new(at, Vec3::new(s, 0.0, c), Vec3::new(c, 0.0, -s)),
                Size::fixture(r),
            )
        };
        let edge = |k: geom::Circle<f64>, (t0, t1): (f64, f64), reach: f64| {
            let carrier = geom::Curve3::Circle(k);
            let spec = geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(carrier.clone()),
                t0,
                t1,
            )
            .unwrap();
            geom_brep::EdgeCurve::certify(
                spec,
                carrier.eval(t0),
                carrier.eval(t1),
                |_| Err(crate::SurfaceMiss::Stale),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(reach)),
                band,
                geom_brep::NurbsLane::certified(),
            )
            .unwrap_or_else(|e| panic!("the arc certifies: {e:?}"))
        };
        for lean in [0.0, 1e-9, 1e-8, 1e-6, 5e-5, 1.8e-4, -1.8e-4] {
            let large = circle(Point3::origin(), 0.0, 1.0);
            let small = circle(Point3::new(1.0, 0.0, 0.0), lean, 5e-6);
            for (on, rim, what) in [
                (edge(large, (-0.02, 0.03), 1.0), small, "the small rim"),
                (edge(small, (0.1, 6.1), 5e-6), large, "the large rim"),
            ] {
                let got = crossings(on.carrier(), on.params(), Rim::of_circle(&rim), band)
                    .unwrap_or_else(|e| panic!("lean {lean:e}, on {what}: {e:?}"))
                    .unwrap_or_else(|| panic!("lean {lean:e}, on {what}: not read"));
                assert_eq!(got.len(), 2, "lean {lean:e}, on {what}: {got:?}");
            }
        }
    }

    /// **An edge that crosses the rim at its seam has a cut there**: the
    /// rim's own parameter ends at the angle zero, and nothing on the rim
    /// does. A line and an arc through the seam, each from well inside the
    /// rim to well outside it.
    #[test]
    fn an_edge_across_the_rims_seam_is_cut_there() {
        let band = Band::linear(Tol::witness()).unwrap();
        let seam = Point3::new(1.0, 0.0, 0.0);
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(1.0),
        ));
        let line = geom::Curve3::Line(geom::Line {
            origin: seam,
            dir: UnitVec3::exact_x(),
        });
        let arc = geom::Curve3::circle(
            Point3::new(1.0, 2.0, 0.0),
            Vec3::unit_z(),
            Size::fixture(2.0),
            -Vec3::unit_y(),
        );
        for (edge, what) in [(line, "a line"), (arc, "an arc")] {
            let got = crossings(&edge, (-0.25, 0.5), rim, band)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"))
                .unwrap_or_else(|| panic!("{what}: not read"));
            assert!(
                matches!(got[..], [q] if (q - seam).norm() <= band.zero()),
                "{what}: {got:?}"
            );
        }
    }

    /// **An edge that stands apart from the rim has no cut, whatever the rest
    /// of its curve does**: part of an ellipse inside the rim. The whole
    /// ellipse comes within ten zeros of the rim at each end of its long axis,
    /// where the meeting reader refuses the two; the edge stops 7 mm short of
    /// the one and 27 mm short of the other.
    #[test]
    fn an_ellipse_apart_from_the_rim_is_not_left_unread() {
        use geom_brep::curve_pair::{Span, meet};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(0.1),
        ));
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(-1e-8, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(0.1),
            Size::fixture(0.05),
        ));
        let span = (0.5, 3.0);
        assert!(
            meet(
                &Span::new(&ellipse, Locus::<f64>::period()),
                &Span::new(&rim.circle(), Locus::<f64>::period()),
                band
            )
            .is_err(),
            "the reader refuses the whole curves, or the edge's part is no part of the question"
        );
        let got = crossings(&ellipse, span, rim, band);
        assert!(matches!(&got, Ok(Some(cuts)) if cuts.is_empty()), "{got:?}");
    }

    /// **A short arc of a large circle keeps both crossings with a small
    /// coplanar rim**: an arc of radius 100 about `z` against a rim of
    /// radius `1.37e-4` centred on the large circle, both crossings
    /// strictly inside the arc. The textbook foot and half-chord
    /// (`x = (d² + R² − r²)/2d`, `y² = R² − x²`) would place each off the
    /// rim by up to about `u·R²/r`: here a few ε, inside the band.
    #[test]
    fn a_large_arc_keeps_both_crossings_with_a_small_coplanar_rim() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (big, small) = (100.0_f64, 1.37e-4_f64);
        let theta = 0.93_f64;
        let carrier = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            Size::fixture(big),
            Vec3::unit_x(),
        );
        let (t0, t1) = (theta - 0.02, theta + 0.03);
        let spec = geom_brep::EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(carrier.clone()),
            t0,
            t1,
        )
        .unwrap();
        let edge = geom_brep::EdgeCurve::certify(
            spec,
            carrier.eval(t0),
            carrier.eval(t1),
            |_| Err(crate::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(big)),
            band,
            geom_brep::NurbsLane::certified(),
        )
        .unwrap_or_else(|e| panic!("the arc certifies: {e:?}"));
        let centre = carrier.eval(theta);
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                centre,
                UnitVec3::exact_z(),
                Vec3::unit_x(),
            )),
            Size::fixture(small),
        ));
        let got = crossings(edge.carrier(), edge.params(), rim, band)
            .expect("the crossings decide")
            .expect("a circle edge's crossings are solved");
        assert_eq!(got.len(), 2, "both crossings are kept: {got:?}");
        for q in got {
            let on_rim = ((q - centre).norm() - small).abs();
            let on_arc = ((q - Point3::origin()).norm() - big).abs();
            assert!(
                on_rim <= band.zero() && on_arc <= band.zero(),
                "{q:?} lies on both circles: off the rim {on_rim:e}, off the arc {on_arc:e}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod boundary_midpoint_rows {
    use super::*;
    use crate::contain::ContainRead;
    use crate::test_support_fixtures::{Prism, arc_cap, prism_z};
    use geom_core::{Tol, Vec3};

    /// A block in the plane `z = 0` (its top face there) over the polygon
    /// `corners`, counterclockwise about `+z`.
    fn block(corners: &[Point3<f64>], tol: Tol) -> Prism<f64> {
        let profile: Vec<(f64, f64)> = corners.iter().map(|p| (p.x, p.y)).collect();
        prism_z::<f64>(&profile, -1.0, 0.0, tol)
    }

    /// The unit rim about `z`.
    fn unit_rim() -> Rim<f64> {
        Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        ))
    }

    /// A cap in the rim's plane that rides it from `lo` to `hi`.
    fn riding(rim: Rim<f64>, (lo, hi): (f64, f64), tol: Tol) -> (Body<f64>, FaceKey) {
        arc_cap(rim.circle(), (lo, hi), Vec3::zero(), tol)
    }

    /// Where along the unit rim the rows stand, as angles.
    const POSES: [f64; 3] = [core::f64::consts::FRAC_PI_2, 1.0, 2.3];

    /// The gap between a touch piece's midpoint and the face boundary
    /// that does not meet it, in units of the run's zero: on the
    /// boundary, in the band, and clear of it.
    const GAPS: [f64; 3] = [0.25, 3.0, 20.0];

    /// What the seam cover answers at each of [`GAPS`]: the piece not
    /// placed, the door's own escalation naming `predicate`, and the
    /// geometry's answer `clear`.
    fn assert_rows(
        got: [Result<Departure, RimUnread>; 3],
        predicate: geom_core::Predicate,
        clear: Departure,
        what: &str,
    ) {
        assert_eq!(
            got[0],
            Ok(Departure::Unread),
            "{what}: a midpoint on the boundary is not placed, never `NoEdge`"
        );
        assert!(
            matches!(got[1], Err(RimUnread::ReaderInBand(r)) if r.reading().predicate == Some(predicate)),
            "{what}: a midpoint in the band escalates on `{predicate}`, got {:?}",
            got[1]
        );
        assert_eq!(
            got[2],
            Ok(clear),
            "{what}: a midpoint clear of the boundary"
        );
    }

    /// **A touch piece whose midpoint the face's door reads on its
    /// boundary is not placed**: a block on the far side of the rim, with
    /// a corner on it at `alpha` and the edge from there along the rim's
    /// tangent, against a cap that rides the rim past the corner by `β`.
    /// The edge stands `β²/8` from the piece's midpoint and meets the rim
    /// at the corner alone. Clear of the band the pair is `Untouched`.
    /// A midpoint on the edge is not the face's interior, where the read
    /// is `NoEdge`.
    #[test]
    fn a_midpoint_on_a_straight_edge_is_not_placed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let rim = unit_rim();
        for alpha in POSES {
            let n = Vec3::new(alpha.cos(), alpha.sin(), 0.0);
            let t = Vec3::new(-alpha.sin(), alpha.cos(), 0.0);
            let at = |u: f64, v: f64| Point3::origin() + n * (1.0 + v) + t * u;
            let beside = block(
                &[at(0.0, 0.0), at(0.0, 0.5), at(0.5, 0.5), at(0.5, 0.0)],
                tol,
            );
            let got = GAPS.map(|gap| {
                let beta = (8.0 * gap * band.zero()).sqrt();
                let (b, fb) = riding(rim, (alpha - 1.0, alpha + beta), tol);
                departures(&beside.body, beside.top_face, &b, fb, rim, band)
            });
            assert_rows(
                got,
                ContainRead::Edge.erased(),
                Departure::Untouched,
                &format!("alpha {alpha}"),
            );
        }
    }

    /// **An edge's end in band of the rim refuses as the edge's own**: a
    /// block beside the rim with a corner near it is cut at the corner
    /// where that is on the rim and not where it is clear, and in between
    /// the reading is of a point on the rim's circle, which asks whether the
    /// edge meets the rim ([`RimUnread::ReaderInBand`]) and not whether the
    /// two faces end on one.
    #[test]
    fn a_corner_in_band_of_the_rim_refuses_as_its_edges() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for alpha in POSES {
            let n = Vec3::new(alpha.cos(), alpha.sin(), 0.0);
            let t = Vec3::new(-alpha.sin(), alpha.cos(), 0.0);
            let at = |u: f64, v: f64| Point3::origin() + n * (1.0 + v) + t * u;
            let got = GAPS.map(|gap| {
                let near = gap * band.zero();
                let corners = [at(0.0, near), at(-0.5, 0.5), at(0.0, 1.0), at(0.5, 0.5)];
                let beside = block(&corners, tol);
                reach_as(&beside.body, beside.top_face, unit_rim(), band)
                    .map(|reach| reach.expect("the meetings are read").cuts.is_empty())
            });
            assert_eq!(got[0], Ok(false), "alpha {alpha}: cut at the corner");
            assert!(
                matches!(got[1], Err(RimUnread::ReaderInBand(r))
                    if r.reading().predicate == Some(geom::CarrierRead::Gap.erased())),
                "alpha {alpha}: {:?}",
                got[1]
            );
            assert_eq!(got[2], Ok(true), "alpha {alpha}: clear of the rim");
        }
    }

    /// **A midpoint within the band of a cut is not placed either**, at a
    /// `K` under two (`(zero, 1.25·zero)`): two caps ride the rim up to
    /// the piece's start, where one leaves it and the other runs on
    /// `1.5·zero`. The piece decides positive, its midpoint `0.75·zero`
    /// from each end, so it is inside neither ride and both doors read it
    /// at a corner. At the run's `K` the piece is in the band and the walk
    /// escalates on whether its two ends are one place.
    #[test]
    fn a_midpoint_at_a_corner_is_not_placed() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let narrow = Band::new(zero, 1.25 * zero).unwrap();
        let d = 1.5 * zero;
        let rim = unit_rim();
        for alpha in POSES {
            let (a, fa) = riding(rim, (alpha - 1.0, alpha), tol);
            let (b, fb) = riding(rim, (alpha - 1.0, alpha + d), tol);
            let mid = rim.point_at(alpha + d / 2.0);
            for (body, face, which) in [(&a, fa, "A"), (&b, fb, "B")] {
                assert!(
                    matches!(
                        crate::contain::contfp(body, face, Vec3::unit_z(), mid, narrow),
                        Ok(crate::contain::FaceContainment::OnVertex(_))
                    ),
                    "alpha {alpha}: {which}'s door reads the midpoint at its corner"
                );
                assert_eq!(
                    contains((body, face, PairSide::First), mid, narrow),
                    Ok(None),
                    "alpha {alpha}: {which}"
                );
            }
            assert_eq!(
                departures(&a, fa, &b, fb, rim, narrow),
                Ok(Departure::Unread),
                "alpha {alpha}: the corner piece is not placed, never `NoEdge`"
            );
            let run = departures(&a, fa, &b, fb, rim, Band::linear(tol).unwrap());
            assert!(
                matches!(
                    run,
                    Err(RimUnread::InBand(r))
                        if r.decision() == RimWedgeRead::CoverPlace
                ),
                "alpha {alpha}: at the run's K the piece escalates, got {run:?}"
            );
        }
    }

    /// **The same beside an arc**: a cap on the unit circle rides it from
    /// `alpha - 1` to `alpha + δ`; a cap on a circle of radius `1/2`
    /// tangent to it from inside at `alpha` meets it only there, `β²/2`
    /// from the rim at `β = δ/2` past the tangent point. Clear of the
    /// band the pair is `Untouched`.
    #[test]
    fn a_boundary_midpoint_on_a_rim_is_not_placed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let rim = unit_rim();
        for alpha in [0.3, 2.0, 4.0] {
            let e = Vec3::new(alpha.cos(), alpha.sin(), 0.0);
            let small = geom::Curve3::circle(
                Point3::origin() + e * 0.5,
                Vec3::unit_z(),
                geom_core::Size::fixture(0.5),
                e,
            );
            let (a, fa) = arc_cap(small, (-1.0, 1.0), Vec3::new(0.0, 0.0, 0.0), tol);
            let got = GAPS.map(|gap| {
                let beta = (2.0 * gap * zero).sqrt();
                let (b, fb) = riding(rim, (alpha - 1.0, alpha + 2.0 * beta), tol);
                departures(&a, fa, &b, fb, rim, band)
            });
            assert_rows(
                got,
                geom::CarrierRead::Gap.erased(),
                Departure::Untouched,
                &format!("tangent circle, alpha {alpha}"),
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod first_cut_rows {
    use super::*;
    use crate::test_support_fixtures::{arc_cap, prism_z};
    use geom_core::{Tol, k_stats};

    /// The face's reach with its cuts listed from the `k`th on.
    fn from_cut<T: Real>(mut reach: FaceOnRim<T>, k: usize) -> FaceOnRim<T> {
        let n = reach.cuts.len();
        reach.cuts.rotate_left(k);
        for ride in &mut reach.rides {
            ride.from = (ride.from + n - k) % n;
            ride.to = (ride.to + n - k) % n;
        }
        reach
    }

    /// Two caps on arcs of the unit circle, the second's about `z` or
    /// against it, or a cap and a block with these corners.
    #[derive(Debug)]
    pub(super) enum Pose {
        Arcs((f64, f64), f64, (f64, f64)),
        Block((f64, f64), [(f64, f64); 4]),
    }

    /// What a touch answers and what it leaves on the record, the two faces
    /// in the order `flipped` says and the first one's cuts from its `k`th
    /// on; `None` where a face's edges are not read against the rim, or it
    /// has no such cut.
    pub(super) type Read = (
        Result<(Departure, usize), &'static str>,
        usize,
        Vec<k_stats::Verdict>,
    );
    pub(super) fn read<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        pose: &Pose,
        flipped: bool,
        k: usize,
        band: Band,
    ) -> Option<Read> {
        let tol = Tol::witness();
        let circle = |sense: f64| {
            geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z() * T::from_f64(sense),
                geom_core::Size::fixture(T::one()),
                Vec3::unit_x(),
            )
        };
        let cap = |sense, (lo, hi): (f64, f64)| {
            let span = (T::from_f64(lo), T::from_f64(hi));
            arc_cap(circle(sense), span, Vec3::zero(), tol)
        };
        let (one, other) = match pose {
            Pose::Arcs(one, sense, other) => (cap(1.0, *one), cap(*sense, *other)),
            Pose::Block(one, corners) => {
                let block = prism_z::<T>(corners, -1.0, 0.0, tol);
                (cap(1.0, *one), (block.body, block.top_face))
            }
        };
        let (x, y) = if flipped { (other, one) } else { (one, other) };
        let rim = Rim::of_circle(circle(1.0).as_circle().unwrap());
        let reach = |(body, face): &(Body<T>, FaceKey)| reach_as(body, *face, rim, band);
        let (Ok(Some(rx)), Ok(Some(ry))) = (reach(&x), reach(&y)) else {
            return None;
        };
        (k < rx.cuts.len().max(1)).then_some(())?;
        let bracket = k_stats::Bracket::open();
        let got = touch_of([(&x.0, x.1, from_cut(rx, k)), (&y.0, y.1, ry)], rim, band);
        let log = bracket.finish();
        let got = got
            .map(|(departure, touch)| (departure, touch.pieces.len()))
            .map_err(|_| "refused");
        Some((got, log.escalations.len(), log.verdicts))
    }

    /// **Each kind of touch, written out**, read from every cut of the first
    /// face, in both orders of the faces, and at `Interval`: the answer, and
    /// that the enclosure leaves nothing open and holds the member's record.
    #[test]
    fn each_kind_of_touch_reads_alike_from_every_cut_and_in_both_lanes() {
        let band = Band::linear(Tol::witness()).unwrap();
        let block = |r: [f64; 4]| {
            let at = |t: f64, r: f64| (r * t.cos(), r * t.sin());
            [at(0.3, r[0]), at(1.8, r[1]), at(3.3, r[2]), at(4.8, r[3])]
        };
        for (pose, want) in [
            (
                Pose::Arcs((0.3, 2.0), -1.0, (-3.0, -1.0)),
                Departure::Opposite,
            ),
            (Pose::Arcs((0.3, 2.0), 1.0, (1.0, 3.0)), Departure::Same),
            (
                Pose::Arcs((0.3, 2.0), 1.0, (3.0, 4.0)),
                Departure::Untouched,
            ),
            // Abutting at a point.
            (
                Pose::Arcs((0.3, 2.0), -1.0, (-3.0, -2.0)),
                Departure::Opposite,
            ),
            (Pose::Arcs((0.3, 2.0), 1.0, (2.0, 3.0)), Departure::Same),
            (Pose::Block((0.3, 5.0), block([2.0; 4])), Departure::NoEdge),
        ] {
            for flipped in [false, true] {
                let mut cuts = 0;
                while let Some((got, open, _)) = read::<f64>(&pose, flipped, cuts, band) {
                    let got = got.map(|(departure, _)| departure);
                    assert_eq!((got, open), (Ok(want), 0), "{pose:?}, from cut {cuts}");
                    cuts += 1;
                }
                assert!(cuts > 0, "{pose:?}, {flipped}: read from no cut");
                let boxed = read::<geom_core::Interval>(&pose, flipped, 0, band);
                assert_eq!(boxed, read::<f64>(&pose, flipped, 0, band), "{pose:?}");
            }
        }
        // Two ends in band of each other refuse, from whichever.
        let near = 2.0 + 3.0 * band.zero();
        let pose = Pose::Arcs((0.3, 2.0), 1.0, (near, 3.0));
        for cut in 0..2 {
            let (got, open, _) = read::<f64>(&pose, false, cut, band).unwrap();
            assert_eq!((got, open), (Err("refused"), 1), "from cut {cut}");
        }
    }

    /// **Two cuts at one place of the rim are one, off it to opposite
    /// sides**, each by most of the zero: along the radius, and along the
    /// axis. As points they stand in band of each other.
    #[test]
    fn cuts_off_the_rim_to_opposite_sides_are_at_one_place() {
        let band = Band::linear(Tol::witness()).unwrap();
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
        ));
        let at = rim.point_at(0.7);
        for way in [at - Point3::origin(), Vec3::unit_z()] {
            let off = way * (0.9 * band.zero());
            let pair = [at + off, at - off];
            let gap = (pair[0] - pair[1]).norm();
            assert!(gap > band.zero() && gap < band.escalate(), "{gap:e}");
            let places = CutOrder::over(rim, &pair, band).unwrap();
            assert_eq!(places.of_cut, [0, 0]);
            let touch = Touch::between(rim, &[(0.7, 2.0, geom_core::Sign::Positive)]);
            for p in pair {
                assert!(
                    matches!(
                        touch.holds(p, band),
                        Ok(OnTouch::Inside { stops: true, .. })
                    ),
                    "{p:?}"
                );
            }
        }
    }

    /// **Where the rim is read round from is no place of a touch that does
    /// not stop there**: a point at that zero, or in band of it, is inside a
    /// touch all the way round, and off a stretch that stands clear of it. In
    /// both lanes: over an enclosure a point at the zero has no angle.
    #[test]
    fn a_point_near_the_zero_reads_by_the_touch_alone() {
        fn at<T: Decide>(angle: f64, whole: bool, band: Band) -> OnTouch {
            let rim = super::cover_rows::unit_rim::<T>();
            let stop = |s: f64| Stop {
                at: rim.point_at(T::from_f64(s)),
                angle: T::from_f64(s),
            };
            let stretch = if whole {
                Stretch::Whole
            } else {
                Stretch::Between(stop(1.0), stop(2.0))
            };
            let touch = Touch {
                round: Some(RimStart::from(rim, rim.point_at(T::zero()))),
                pieces: vec![(stretch, geom_core::Sign::Positive)],
            };
            touch.holds(rim.point_at(T::from_f64(angle)), band).unwrap()
        }
        let band = Band::linear(Tol::witness()).unwrap();
        let all_round = OnTouch::Inside {
            sign: geom_core::Sign::Positive,
            stops: false,
        };
        for angle in [0.0, 3.0 * band.zero(), -3.0 * band.zero()] {
            for (whole, want) in [(true, all_round), (false, OnTouch::Off)] {
                assert_eq!(at::<f64>(angle, whole, band), want, "{angle}");
                let boxed = at::<geom_core::Interval>(angle, whole, band);
                assert_eq!(boxed, want, "{angle}, over an enclosure");
            }
        }
    }

    /// **A piece one face does not hold is no part of the touch, whatever
    /// the other leaves open**, and a fault of the other's is one.
    #[test]
    fn a_piece_off_one_face_is_off_beside_one_left_open() {
        let band = Band::linear(Tol::witness()).unwrap();
        let mid = Margin::of(f64::midpoint(band.zero(), band.escalate()));
        let open = || {
            Err(RimUnread::from(
                crate::validate::decide(RimWedgeRead::CoverPlace, mid, band).unwrap_err(),
            ))
        };
        let off = || Ok(Cover::Contains(false));
        let fault = || Err(RimUnread::Fault("a fault"));
        assert_eq!(Piece::of([off(), open()]), [Ok(Piece::Off)]);
        assert_eq!(Piece::of([open(), off()]), [Ok(Piece::Off)]);
        assert_eq!(
            of_pieces(Piece::of([off(), fault()])),
            Err(RimUnread::Fault("a fault"))
        );
        assert_eq!(
            Piece::of([open(), open()]),
            [open().map(|_| Piece::Off), open().map(|_| Piece::Off)]
        );
    }

    /// **What the pieces say of the touch rests on their kinds and on no
    /// order of theirs** ([`of_pieces`]): a face with no edge at one piece
    /// answers past every other kind and past one left open, two pieces that
    /// fit no one claim answer past the rest, one left open refuses any
    /// other answer, and a fault is one wherever it is. Each list in every
    /// order.
    #[test]
    fn the_kinds_of_pieces_answer_in_any_order() {
        use Piece::{BothWays, NoEdge, Off, Opposite, Same, Unread};
        let band = Band::linear(Tol::witness()).unwrap();
        let mid = Margin::of(f64::midpoint(band.zero(), band.escalate()));
        let open = || {
            Err(RimUnread::from(
                crate::validate::decide(RimWedgeRead::CoverPlace, mid, band).unwrap_err(),
            ))
        };
        let fault = || Err(RimUnread::Fault("a fault"));
        type Reads = Vec<Result<Piece, RimUnread>>;
        type Says = Result<Option<Departure>, RimUnread>;
        let all: [(Reads, Says); 9] = [
            (
                vec![Ok(NoEdge), Ok(BothWays), Ok(Unread), open()],
                Ok(Some(Departure::NoEdge)),
            ),
            (
                vec![Ok(BothWays), Ok(Same), Ok(Unread), open()],
                Ok(Some(Departure::Mixed)),
            ),
            (
                vec![Ok(Opposite), Ok(Same), Ok(Unread), open()],
                Ok(Some(Departure::Mixed)),
            ),
            (vec![Ok(Opposite), Ok(Unread), open()], open().map(|_| None)),
            (
                vec![Ok(Opposite), Ok(Unread), Ok(Off)],
                Ok(Some(Departure::Unread)),
            ),
            (
                vec![Ok(Opposite), Ok(Off), Ok(Opposite)],
                Ok(Some(Departure::Opposite)),
            ),
            (vec![Ok(Same), Ok(Off)], Ok(Some(Departure::Same))),
            (vec![Ok(Off), Ok(Off)], Ok(None)),
            (
                vec![Ok(NoEdge), open(), fault()],
                Err(RimUnread::Fault("a fault")),
            ),
        ];
        for (pieces, want) in all {
            let mut orders = vec![Vec::new()];
            for i in 0..pieces.len() {
                orders = orders
                    .into_iter()
                    .flat_map(|order: Vec<usize>| {
                        (0..=i).map(move |at| {
                            let mut order = order.clone();
                            order.insert(at, i);
                            order
                        })
                    })
                    .collect();
            }
            for order in orders {
                let read = order.iter().map(|&i| pieces[i].clone());
                assert_eq!(of_pieces(read), want, "{order:?} of {pieces:?}");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod unplaced_rows {
    use super::*;
    use crate::construction::MevSite;
    use crate::test_support_fixtures::prism_z;
    use geom_core::Tol;

    /// **A lone-vertex ring leaves a face's piece read**: two unit
    /// blocks' tops share the plane `z = 0`, and one top carries a ring
    /// that is a lone vertex, which bounds no area. A rim inside both
    /// tops reads as it does across two plain tops, as the
    /// first face of the pair or the second. Red where that top's door
    /// refused the piece's midpoint as a lone loop.
    #[test]
    fn a_lone_ring_leaves_a_faces_piece_read() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let unit = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let plain = prism_z::<f64>(&unit, -1.0, 0.0, tol);
        let mut ringed = prism_z::<f64>(&unit, -1.0, 0.0, tol);
        let top = ringed.top_face;
        let outer = ringed.body.get_face(top).expect("the top").outer;
        let crate::entity::LoopBoundary::Cycle { first } =
            ringed.body.get_loop(outer).expect("its outline").boundary
        else {
            panic!("the top's outline is a cycle")
        };
        let strut = ringed
            .body
            .mev_line(
                MevSite::Fan {
                    he1: first,
                    he2: first,
                },
                Point3::new(0.75, 0.75, 0.0),
                tol,
            )
            .unwrap();
        ringed.body.kemr(strut.he_plus, strut.he_minus).unwrap();
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::new(Point3::new(0.5, 0.5, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(0.25),
        ));
        for (side, got) in [
            (
                PairSide::First,
                departures(&ringed.body, top, &plain.body, plain.top_face, rim, band),
            ),
            (
                PairSide::Second,
                departures(&plain.body, plain.top_face, &ringed.body, top, rim, band),
            ),
        ] {
            let bare = departures(
                &plain.body,
                plain.top_face,
                &plain.body,
                plain.top_face,
                rim,
                band,
            );
            assert!(
                matches!(
                    (&got, &bare),
                    (Ok(Departure::NoEdge), Ok(Departure::NoEdge))
                ),
                "the ringed top on the {side:?} side reads as the plain one: {got:?}, {bare:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod unbuilt_kind_rows {
    use super::*;
    use geom_core::{Point3, Tol, Vec3};

    /// **A rim beside a spheroid is a face not read**, on either side: a
    /// gap of the kernel's, as a spline face's is, and not a contact in
    /// band. The plane through the equator crosses the sphere that holds
    /// the same rim, so the pair is one the routing reads. Red where the
    /// rungs that are a limit are listed here and not asked of the rung.
    #[test]
    fn a_rim_beside_a_spheroid_is_a_face_not_read() {
        let tol = Tol::witness();
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let plane = geom::Surface::Plane { frame };
        let sphere = geom::Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(1.0, tol),
        };
        let spheroid = geom::Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::fixture(1.0, 0.5, tol),
        };
        let circle = geom::Circle::new(frame, geom_core::Size::fixture(1.0));
        let route = |a, b| {
            let side = |surface| geom_brep::SideFace {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            };
            classify_shared_rim(
                side(a),
                side(b),
                rim_of(&geom::Curve3::Circle(circle)).expect("a circle is a rim"),
                [None, None],
                None::<geom_core::NoLane>,
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(2.0)),
                Band::linear(tol).expect("a band"),
            )
        };
        assert!(matches!(route(&sphere, &plane), Ok(RimRouting::Transverse)));
        for (a, b) in [(&spheroid, &plane), (&plane, &spheroid)] {
            let got = route(a, b);
            assert!(matches!(got, Ok(RimRouting::ChartUnread)), "{got:?}");
        }
    }
}
