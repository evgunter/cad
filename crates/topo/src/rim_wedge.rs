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
use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Vec3};

use crate::contain::{ContainError, CurvedPlacement, FaceContainment, placement_on_carrier};
use crate::{Body, FaceKey};
use geom_brep::PairSide;
use geom_core::ladder::{
    Answering, Differing, IdentityLadder, Rung, climb, climb_differing, read_identity,
};

geom_core::decisions! {
    /// How two rims on one circle cover each other.
    pub enum RimWedgeRead {
        /// The two radii are one.
        Radius,
        /// The two centres are one.
        Center,
        /// The two axes are parallel.
        AxisParallel,
        /// A seam's end is on a line.
        LineCollinear,
        /// Two stretches abut.
        CoverAbut,
        /// Which of two cuts comes first.
        CoverOrder,
        /// Which side a rider leaves the seam to.
        CoverRide,
        /// A rim runs with its seam.
        RimTraversal,
        /// A line runs with its seam.
        LineTraversal,
        /// Two rims' axes point one way.
        RimAxisSense,
        /// A point is on the seam.
        CoverOnLocus,
    }
}

geom_core::decisions! {
    /// The rim's readings that no site raises: an undecided one is taken
    /// as an answer, so the family has no question.
    pub enum RimWedgeUnraisedRead {
        /// A stretch between two cuts has a length: undecided, the two cuts
        /// are one place on the locus and no stretch lies between them.
        CoverPiece,
        /// An edge crosses the seam: undecided, a candidate more, kept only
        /// where it decides on the locus and inside the edge.
        CoverCrossing,
    }
}

geom_core::decisions! {
    /// Where on a rim the touch along it runs.
    pub enum TouchExtentRead {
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
        reason = "the circle's stored centre, read by decisions (`same_circle`, the crossings, `solid_contain`, `boolean::reduce`): owed a reading through the position (work/conic/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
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
    pub(crate) fn u_ref(&self) -> Vec3<T> {
        self.circle.u_ref()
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
/// **The comparison is the identity ladder's** ([`same_circle`] reads
/// [`read_identity`], as `carrier_eq`'s curved rungs do); only the
/// subject is local. `carrier_eq` compares SURFACE carriers for a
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
    rims(a, fa, b, fb, Answering::First, band)
}

/// Whether `fa` and `fb` end on a common circle: [`shared_rim`]'s ladder
/// asked only whether a rim exists ([`Answering::Any`]).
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
    rims(a, fa, b, fb, Answering::Any, band).map(|rim| rim.is_some())
}

/// The rim ladder under the caller's `answering` ([`shared_rim`]'s docs).
fn rims<T: Decide>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    answering: Answering,
    band: Band,
) -> Result<Option<(Rim<T>, geom_core::MarginDiag)>, Escalation<RimWedgeRead>> {
    // A pair decided one answers whatever another pair read: the ladder
    // whose answer is a pair decided one.
    let bs = face_boundary_circles(b, fb);
    let pairs = face_boundary_circles(a, fa)
        .into_iter()
        .flat_map(|ra| bs.iter().map(move |&rb| (ra, rb)));
    climb(answering, pairs, |(ra, rb)| {
        Rung::of_asked(same_circle(ra, rb, band).map(|one| one.map(|margin| (ra, margin))))
    })
    .into_reading()
}

/// Whether two circles are one, on their own data at `band`: the
/// identity ladder ([`read_identity`]), so an in-band radius never hides
/// a centre decided elsewhere. Radius and centre first, angle last — the
/// two LENGTH data separate almost every non-rim pair definitely and
/// cheaply. [`shared_rim`]'s docs carry the rest. The circles' one
/// margin, where every datum decides Zero: the data's, taken jointly.
fn same_circle<T: Decide>(
    ra: Rim<T>,
    rb: Rim<T>,
    band: Band,
) -> Result<Option<geom_core::MarginDiag>, Escalation<RimWedgeRead>> {
    match read_identity(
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
    ) {
        IdentityLadder::Apart { .. } => Ok(None),
        IdentityLadder::Zero(margin) => Ok(margin),
        IdentityLadder::Undecided(diag) => Err(diag),
    }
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

/// Which way two faces leave a locus they are tangent along, over the
/// stretch where they touch ([`departures`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Departure {
    /// Wherever they touch, both faces end at the locus and leave it on
    /// opposite sides: the π wedge of a seam.
    Opposite,
    /// Wherever they touch, they leave it on the same side: a cusp.
    Same,
    /// Opposite sides along part of the touch and the same side along
    /// another, or a face whose boundary runs one stretch of the locus
    /// BOTH ways (the two half-edges of one edge, a chart seam or a
    /// bridge): no one claim fits the pair.
    Mixed,
    /// Somewhere the two faces touch along the locus, one of them has no
    /// boundary edge there: the locus runs through its interior, so the
    /// face does not END at the locus and leaves it on no one side.
    NoEdge,
    /// The two faces share no stretch of the locus, and no point of it
    /// where both END (an abutting pair is read there): the declaration
    /// meets no curve of contact.
    Untouched,
    /// A boundary edge of one face is a curve the read does not place
    /// against the locus (an ellipse, a spline), or a touch piece its
    /// boundary pass does not place (its midpoint on the face's boundary,
    /// or at an arc's end its corners disagree with): the touch is not
    /// read, and the claim is refused as outside the envelope rather
    /// than answered.
    EdgeKindUnread,
}

/// **Why [`departures`] read nothing**: a reading in band, its
/// escalation whole; a face whose containment door placed a touch
/// piece's midpoint on no margin; or a reading that contradicts the
/// construction it was asked about, a fault.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum RimUnread {
    /// A reading of this module's the band does not decide.
    InBand(Escalation<RimWedgeRead>),
    /// A margin of a face's containment door, at a piece's midpoint, the
    /// band does not decide.
    MidpointInBand(MidpointMargin),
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

/// **The margin a face's containment door could not place a touch piece's
/// midpoint by.** The door's readings are of families that ask other
/// questions elsewhere, so what fixes this one's is where it was asked: at
/// a midpoint on the rim. Its field is this module's, and only
/// [`RimUnread::of_door`] fills it, from the door's own refusal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MidpointMargin {
    diag: Indeterminate,
}

impl MidpointMargin {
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

impl From<Escalation<RimWedgeRead>> for RimUnread {
    fn from(why: Escalation<RimWedgeRead>) -> Self {
        Self::InBand(why)
    }
}

impl RimUnread {
    /// The containment door's refusal of a piece's midpoint on `side`'s
    /// face, by its standing ([`ContainError::refusal`]): a margin is a
    /// reading in band, the rest leave the piece unplaced.
    fn of_door(side: PairSide, refusal: ContainError) -> Self {
        match refusal.refusal() {
            Ok(geom_core::ladder::Refusal::Margin(diag)) => {
                Self::MidpointInBand(MidpointMargin { diag })
            }
            _ => Self::Unplaced {
                side,
                why: Unplaced::Door(refusal),
            },
        }
    }
}

/// **Which way two faces leave a locus they are tangent along, wherever
/// they TOUCH**, read from the boundary half-edges that run along it:
/// the half of the wedge a pair of operands can get wrong and a body's
/// edge cannot.
///
/// A face's interior lies to the LEFT of each of its half-edges about
/// its outward normal (outer loops counterclockwise, rings clockwise:
/// `entity`'s convention), so at a locus point the direction a face
/// leaves along is `n × t`, with `t` its boundary's direction there.
/// For two faces whose outward normals are ALIGNED along the locus,
/// which the caller has verified (the rim routing, the boolean's `route_rim`;
/// a line is read only by the unit rows here, since a line tangency
/// routes no junction), those departures
/// are opposite exactly when the two boundaries run the locus in
/// opposite directions: the sign of each riding half-edge's direction
/// against the locus's own tangent (`axis × (p − centre)` on a rim,
/// `dir` on a line).
///
/// **The read is tied to where the faces touch.** A face's edge on the
/// locus names the face's side only where the face ENDS there; an edge
/// elsewhere on the same line or circle says nothing about the stretch
/// where the two faces meet. So the locus is cut, along its own
/// parameter (the line parameter, or the rim angle), at every point
/// where either face's membership can change: the ends of each face's
/// riding edges, each face's vertices on the locus, and each point
/// where one of its other boundary edges crosses the locus. Between two
/// consecutive cuts each face either contains the locus or does not,
/// and either rides it or does not; the piece is read at its midpoint
/// (a riding edge's span, else the face's own containment door, whose
/// boundary reading there places nothing: [`Departure::EdgeKindUnread`]
/// where the other face may hold the piece). The TOUCH is the pieces
/// both faces contain. On each touch piece both faces must ride the
/// locus ([`Departure::NoEdge`] otherwise), and their traversals there
/// give the piece's departure.
///
/// **A pair meeting at a point only** is read at that point when both
/// faces END there, their riding edges abutting: a declaration over
/// face sets pairs a half-wall with the half-cap across the rim, and
/// the boolean reads that pair's cover where the four faces meet at the
/// rim's vertex, so the pair is declared and must verify. Beside the
/// point each face ends at the locus, and their traversals compare the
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
    locus: Locus<T>,
    band: Band,
) -> Result<Departure, RimUnread> {
    touch(a, fa, b, fb, locus, band).map(|(departure, _)| departure)
}

/// [`departures`], with the touch it was read over: each stretch (or
/// point) of the locus both faces end on, and the way A rides it.
///
/// # Errors
///
/// As [`departures`].
pub(crate) fn touch<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    locus: Locus<T>,
    band: Band,
) -> Result<(Departure, Touch<T>), RimUnread> {
    let mut held = Touch { pieces: Vec::new() };
    let (Some(ra), Some(rb)) = (reach_as(a, fa, locus, band)?, reach_as(b, fb, locus, band)?)
    else {
        return Ok((Departure::EdgeKindUnread, held));
    };
    let tau = geom::conic_period::<T>().length();
    let mut cuts: Vec<T> = ra.cuts.iter().chain(&rb.cuts).copied().collect();
    if let Locus::Rim(_) = locus
        && cuts.is_empty()
    {
        cuts.push(T::zero());
    }
    let scale = match locus {
        Locus::Rim(rim) => rim.radius(),
        Locus::Line(_) => T::one(),
    };
    // Ascending, by decided differences: the scalars carry no order.
    sort_params(&mut cuts, scale, band)?;
    let pieces: Vec<(T, T)> = match locus {
        Locus::Line(_) => cuts.windows(2).map(|w| (w[0], w[1])).collect(),
        Locus::Rim(_) => {
            let mut out: Vec<(T, T)> = cuts.windows(2).map(|w| (w[0], w[1])).collect();
            if let (Some(&first), Some(&last)) = (cuts.first(), cuts.last()) {
                out.push((last, first + tau));
            }
            out
        }
    };
    let (mut opposite, mut same, mut touched) = (false, false, false);
    // `First` by construction, not `Any`: the pieces are read in order,
    // the first piece whose covers settle the kind answers it, and two
    // pieces can settle different kinds (`EdgeKindUnread`, `Mixed`,
    // `NoEdge`). So a piece kept in band ahead may have been the answer,
    // and its cover reads refuse there by `?`: an earlier unreadable piece
    // blocks, which is the honest reading ([`Answering::First`]'s rule,
    // "several can"). Do not port this to `climb(Any)`: `Any`'s
    // keep-and-supersede would answer past a piece that may have settled
    // another kind.
    for (s0, s1) in pieces {
        // A piece of no length between two cuts is a point, and so is
        // one within the band of none: two cuts that close are one
        // place on the locus, and no stretch a seam claims lives
        // between them.
        if !matches!(
            crate::validate::decide(
                RimWedgeUnraisedRead::CoverPiece,
                Margin::of((s1 - s0) * scale),
                band
            ),
            Ok(geom_core::Sign::Positive)
        ) {
            continue;
        }
        let mid = geom::mid_param(s0, s1);
        // question-mark: which — the first piece whose covers settle the kind (EdgeKindUnread,
        // Mixed, NoEdge) answers, and pieces can answer different kinds (QML T4).
        let ca = ra.at((a, fa, PairSide::First), locus, mid, scale, band)?;
        // question-mark: which — the first piece whose covers settle the kind (EdgeKindUnread,
        // Mixed, NoEdge) answers, and pieces can answer different kinds (QML T4).
        let cb = rb.at((b, fb, PairSide::Second), locus, mid, scale, band)?;
        if !(ca.contains() && cb.contains()) {
            continue;
        }
        touched = true;
        match (ca, cb) {
            (Cover::Unread, _) | (_, Cover::Unread) => {
                return Ok((Departure::EdgeKindUnread, held));
            }
            (Cover::RidesBothWays, _) | (_, Cover::RidesBothWays) => {
                return Ok((Departure::Mixed, held));
            }
            (Cover::Rides(x), Cover::Rides(y)) if x == y => same = true,
            (Cover::Rides(x), Cover::Rides(_)) => {
                opposite = true;
                held.pieces.push((s0, s1, x));
            }
            _ => return Ok((Departure::NoEdge, held)),
        }
    }
    if !touched {
        // No stretch in common: the faces may still meet at a POINT of
        // the locus where both END, their riding edges abutting there
        // (a half-wall and the half-cap across the rim's vertex). Each
        // face ends at the locus right beside that point, so their
        // traversals there compare the two banks locally.
        for &(alo, ahi, sa) in &ra.rides {
            for &(blo, bhi, sb) in &rb.rides {
                // Either pair of ends at one point abuts ([`climb`],
                // [`Answering::Any`]: every end pair decided at one point
                // says the same "abut"), so one read in band refuses only
                // where the other is not decided at one point.
                // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
                let abut = climb(Answering::Any, [(ahi, blo), (alo, bhi)], |(x, y)| {
                    let gap = (locus_point(locus, x) - locus_point(locus, y)).norm();
                    Rung::asked(RimWedgeRead::CoverAbut, Margin::of(gap), band, |d| {
                        (d.sign == geom_core::Sign::Zero).then_some(x)
                    })
                })
                .into_reading()?;
                if let Some(at) = abut {
                    touched = true;
                    if sa == sb {
                        same = true;
                    } else {
                        opposite = true;
                        held.pieces.push((at, at, sa));
                    }
                }
            }
        }
    }
    let departure = match (touched, opposite, same) {
        (false, _, _) => Departure::Untouched,
        (true, true, true) => Departure::Mixed,
        (true, true, false) => Departure::Opposite,
        (true, false, _) => Departure::Same,
    };
    Ok((departure, held))
}

/// **Where two faces leaving a rim on opposite sides touch along it**
/// ([`touch`]): each stretch, `lo ≤ hi` on the rim's own angle with `lo`
/// in `[0, τ)` (a stretch across the seam runs past `τ`), or a point,
/// `lo = hi`, where the two faces' riding edges abut; and the sign A's
/// riding half-edge runs it with against the rim's tangent. B's runs it
/// the other way.
#[derive(Clone, Debug)]
pub(crate) struct Touch<T: Real> {
    pieces: Vec<(T, T, geom_core::Sign)>,
}

impl<T: Real> Touch<T> {
    /// A touch of these pieces, for the rows that read one.
    #[cfg(test)]
    pub(crate) fn of(pieces: Vec<(T, T, geom_core::Sign)>) -> Self {
        Self { pieces }
    }
}

impl<T: Real> Default for Touch<T> {
    fn default() -> Self {
        Self { pieces: Vec::new() }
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
    /// **Where `p`, a point decided on `rim`, lies against the touch**
    /// (`TouchExtentRead::InExtent`, metered along the rim): inside a
    /// stretch, where the touch stops, or off it.
    ///
    /// # Errors
    ///
    /// The first in-band reading of where a stretch starts or stops.
    pub(crate) fn holds(
        &self,
        rim: Rim<T>,
        p: Point3<T>,
        band: Band,
    ) -> Result<OnTouch, Escalation<TouchExtentRead>> {
        use geom_core::Sign::{Positive, Zero};
        let tau = geom::conic_period::<T>().length();
        let at = locus_param(Locus::Rim(rim), p);
        let meter = |m: T| {
            crate::validate::decide(
                TouchExtentRead::InExtent,
                Margin::of(m * rim.radius()),
                band,
            )
        };
        let (mut inside, mut starts, mut stops) = (Vec::new(), Vec::new(), Vec::new());
        let mut point = false;
        for &(lo, hi, rides) in &self.pieces {
            // A stretch all the way round has no end of its own.
            if meter(tau - (hi - lo))? == Zero {
                inside.push(rides);
                continue;
            }
            let past = at - lo - tau * ((at - lo) / tau).floor();
            let from_start = meter(past)?;
            let to_stop = meter(hi - lo - past)?;
            let at_start = from_start == Zero || meter(tau - past)? == Zero;
            match (at_start, from_start, to_stop) {
                (true, _, Zero) => {
                    starts.push(rides);
                    point = true;
                }
                (true, _, _) => starts.push(rides),
                (false, Positive, Zero) => stops.push(rides),
                (false, Positive, Positive) => inside.push(rides),
                _ => {}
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

/// Sort locus parameters ascending by decided differences (metered in
/// meters: `scale` is the rim's radius, one on a line). Two that decide
/// equal keep their order; the piece between them has no length and
/// the caller skips it.
///
/// # Errors
///
/// [`Escalation`] where a difference lands in the band.
fn sort_params<T: Decide>(
    params: &mut Vec<T>,
    scale: T,
    band: Band,
) -> Result<(), Escalation<RimWedgeRead>> {
    let mut out: Vec<T> = Vec::with_capacity(params.len());
    for &p in params.iter() {
        let mut at = out.len();
        for (i, &q) in out.iter().enumerate() {
            // question-mark: not-a-search — sort_params is a sort, which needs every comparison.
            if crate::validate::decide(RimWedgeRead::CoverOrder, Margin::of((p - q) * scale), band)?
                == geom_core::Sign::Negative
            {
                at = i;
                break;
            }
        }
        out.insert(at, p);
    }
    *params = out;
    Ok(())
}

/// What one face does at a piece of the locus.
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

impl Cover {
    /// Whether the face may hold the piece: every reading but a
    /// definite `Out`.
    fn contains(self) -> bool {
        !matches!(self, Self::Contains(false))
    }
}

/// Where one face meets a locus, in the locus's own parameter.
struct FaceOnLocus<T: Real> {
    /// Each riding half-edge's span (`lo ≤ hi`; on a rim `lo` in
    /// `[0, 2π)`) and its traversal sign.
    rides: Vec<(T, T, geom_core::Sign)>,
    /// Every parameter where the face's membership can change.
    cuts: Vec<T>,
}

impl<T: Decide> FaceOnLocus<T> {
    /// At locus parameter `s` (a piece's midpoint, never a cut): the
    /// riding edges covering it, every one of them, else whether the
    /// face contains the locus point there. Spans compare in meters
    /// (`scale`, as [`sort_params`]).
    fn at(
        &self,
        (body, face, side): (&Body<T>, FaceKey, PairSide),
        locus: Locus<T>,
        s: T,
        scale: T,
        band: Band,
    ) -> Result<Cover, RimUnread>
    where
        T: geom_brep::ScalarLanes,
    {
        let tau = geom::conic_period::<T>().length();
        let wraps: &[i32] = match locus {
            Locus::Rim(_) => &[-1, 0, 1],
            Locus::Line(_) => &[0],
        };
        // A ride covers the point where it is inside both ends of its
        // span. Two covering rides of opposite sign answer
        // `RidesBothWays`, a theorem whatever the other rides read, so
        // they answer past a ride kept in band (`climb_differing`); only
        // where every ride decided does one sign, or none, stand.
        let inside = |m: T| {
            crate::validate::decide(RimWedgeRead::CoverRide, Margin::of(m * scale), band)
                .map(|sign| sign == geom_core::Sign::Positive)
        };
        // A start in band is kept without reading the end. That gives up an
        // answer: where the span is no longer than the band (`hi − lo ≈
        // s − lo`), the end could read decided outside, and the ride would
        // then not cover the point. The ride is kept instead, so it can
        // refuse where its end alone would have passed it.
        let ride = |&(lo, hi, sign): &(T, T, geom_core::Sign), k: i32| {
            let s = s + tau * T::integer(k);
            // question-mark: premise — the end (`hi - s`) is read only where the start decided
            // inside, and is the rung's last read; the start's own refusal is an `and_then`, not a
            // `?`.
            let covers = inside(s - lo).and_then(|lo_in| Ok(lo_in && inside(hi - s)?));
            Rung::of_asked(covers.map(|covers| covers.then_some(sign)))
        };
        let rides = self
            .rides
            .iter()
            .flat_map(|r| wraps.iter().map(move |&k| (r, k)));
        // any-climb: pin — a_stretch_ridden_both_ways_reads_mixed
        let seen = match climb_differing(rides, |(r, k)| ride(r, k), |a, b| a != b) {
            Differing::Differ(_) => return Ok(Cover::RidesBothWays),
            Differing::Undecided(cause) => return Err(cause.into()),
            Differing::Aborted(_) => unreachable!("a ride's reading never aborts"),
            Differing::Agreed(signs) => signs.first().copied(),
        };
        Ok(match seen {
            Some(sign) => Cover::Rides(sign),
            None => match contains((body, face, side), locus_point(locus, s), band)? {
                Some(inside) => Cover::Contains(inside),
                None => Cover::Unread,
            },
        })
    }
}

/// The locus point at parameter `s`.
fn locus_point<T: Decide>(locus: Locus<T>, s: T) -> Point3<T> {
    match locus {
        Locus::Line(line) => line.at(s),
        Locus::Rim(rim) => rim.point_at(s),
    }
}

/// The locus parameter of a point on (or decided at) the locus. On a
/// rim it is reduced into `[0, τ)` up to rounding, so a point at the seam
/// reads `0` or, where its angle comes back a hair negative, a hair
/// under `τ`. The readers are invariant under which: the cuts partition
/// the rim cyclically (the last piece wraps to the first cut a turn on,
/// and a piece of no length is dropped), and a ride is looked up one
/// turn either side of the piece's midpoint. A riding arc's whole turn is
/// its own parameter span `t1 − t0`, carried as the ride's length.
fn locus_param<T: Decide>(locus: Locus<T>, p: Point3<T>) -> T {
    match locus {
        Locus::Line(line) => line.param(p),
        Locus::Rim(rim) => {
            let d = p - rim.center();
            // atan2: awaits-6443 — kindstructs/frame-azimuth-waits-on-the-frame-module
            let th = d
                .dot(rim.axis().get().cross(rim.u_ref()))
                .atan2(d.dot(rim.u_ref()));
            let tau = geom::conic_period::<T>().length();
            th - tau * (th / tau).floor()
        }
    }
}

/// Whether the face holds `p`, a piece's midpoint on its carrier, as
/// the held placement reads it ([`placement_on_carrier`]): `In` is
/// `true`, `Out` is `false`, and a point the read does not place is
/// `None`. The locus was decided one with the face's boundary carrier
/// (a decision on the carriers' data, not a construction, and no margin
/// of the point itself is in hand), so the midpoint is held in band
/// ([`crate::held::Held::in_band`]) and no on-plane margin is decided
/// again. A reading definitely off a curved face's carrier (a planar
/// face's placement never says so) contradicts that decision, a fault.
///
/// **A midpoint on the face's boundary is not placed.** The cut walk
/// puts every point where the face's boundary meets the locus at a cut,
/// so between two cuts the face holds the whole piece or none of it, and
/// a boundary reading at the midpoint is the door and the walk parting:
/// a boundary edge within the band of the locus without meeting it (an
/// arc tangent to it at a cut, a corner that barely turns off it), or,
/// where the run's `K` is under two, a cut within the band of the
/// midpoint. Neither says the locus runs through the face's interior,
/// nor that it misses the face.
fn contains<T: geom_brep::ScalarLanes>(
    (body, face, side): (&Body<T>, FaceKey, PairSide),
    p: Point3<T>,
    band: Band,
) -> Result<Option<bool>, RimUnread> {
    let held = crate::held::Held::in_band(p);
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
        // The midpoint lies on the locus, which runs on the face's
        // carrier: a reading definitely off the carrier contradicts that
        // construction, a fault rather than a reading in band.
        CurvedPlacement::OffCarrier => Err(RimUnread::Fault(
            "rim wedge: a piece's midpoint on the locus read definitely off its face's carrier",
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

/// The face's reach along `locus`; `None` when one of its boundary
/// edges is a curve the read does not place (neither a line nor a
/// circle).
fn reach_as<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    locus: Locus<T>,
    band: Band,
) -> Result<Option<FaceOnLocus<T>>, Escalation<RimWedgeRead>> {
    let mut out = FaceOnLocus {
        rides: Vec::new(),
        cuts: Vec::new(),
    };
    let tau = geom::conic_period::<T>().length();
    for (he, curve) in face_boundary_arcs(body, face) {
        let (t0, t1) = curve.params();
        let (p0, p1) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        // Each end on the locus is a cut.
        for p in [p0, p1] {
            // question-mark: not-a-search — reach reads every arc's traversal.
            if on_locus(locus, p, band)? {
                out.cuts.push(locus_param(locus, p));
            }
        }
        // question-mark: not-a-search — reach reads every arc's traversal.
        if rides(curve, locus, band)? {
            let mid = geom::mid_param(t0, t1);
            let p = curve.carrier().eval(mid);
            let along = curve.carrier().deriv(mid) * if he { T::one() } else { -T::one() };
            let tangent = match locus {
                Locus::Rim(rim) => rim.axis().get().cross(p - rim.center()),
                Locus::Line(line) => line.dir.get(),
            };
            let cos = along.dot(tangent) / (along.norm() * tangent.norm());
            let name = match locus {
                Locus::Rim(_) => RimWedgeRead::RimTraversal,
                Locus::Line(_) => RimWedgeRead::LineTraversal,
            };
            // A riding edge runs the locus one way or the other: a
            // traversal decided square to it has no direction to read.
            // question-mark: not-a-search — reach reads every arc's traversal.
            let sign: geom_core::Sign =
                crate::validate::decide_nonzero(name, Margin::of(cos), band)?.into();
            let span = match locus {
                Locus::Line(_) => {
                    let (u, w) = (locus_param(locus, p0), locus_param(locus, p1));
                    (u.min(w), u.max(w))
                }
                // The arc's span in the rim's own sense: from where the
                // traversal against the rim's tangent says it starts.
                Locus::Rim(_) => {
                    let len = t1 - t0;
                    // question-mark: not-a-search — reach reads every arc's traversal.
                    let start = match curve_sense(curve, locus, band)? {
                        geom_core::Sign::Negative => locus_param(locus, p1),
                        _ => locus_param(locus, p0),
                    };
                    let start = start - tau * (start / tau).floor();
                    (start, start + len)
                }
            };
            out.cuts.push(span.0);
            out.cuts.push(span.1 - tau * (span.1 / tau).floor());
            out.rides.push((span.0, span.1, sign));
            continue;
        }
        // A non-riding edge: where its interior crosses the locus.
        // question-mark: not-a-search — reach reads every arc's traversal.
        let Some(points) = crossings(curve, locus, band)? else {
            return Ok(None);
        };
        for q in points {
            out.cuts.push(locus_param(locus, q));
        }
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
    locus: Locus<T>,
    band: Band,
) -> Result<geom_core::Sign, Escalation<RimWedgeRead>> {
    match (locus, curve.carrier()) {
        (Locus::Rim(rim), geom::Curve3::Circle(the_circle @ geom::Circle { .. })) => {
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

/// Whether `p` lies on `rim`: the locus test the departures read
/// placements by ([`on_locus`]), for a junction's reader that must know
/// its site is on the rim the junction was certified over.
///
/// # Errors
///
/// The distance's [`Escalation`] in band.
pub(crate) fn on_rim<T: Decide>(
    rim: Rim<T>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, Escalation<RimWedgeRead>> {
    on_locus(Locus::Rim(rim), p, band)
}

/// Whether `circle` is `rim`, decided on the identity ladder the rim
/// itself was found by ([`same_circle`]): the junction's reader asks it
/// of the edge behind a sector bound, which rides the rim only where it
/// IS the rim's edge.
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

/// Whether `p` lies on the locus.
fn on_locus<T: Decide>(
    locus: Locus<T>,
    p: Point3<T>,
    band: Band,
) -> Result<bool, Escalation<RimWedgeRead>> {
    let off = match locus {
        Locus::Line(line) => line.distance(p),
        Locus::Rim(rim) => {
            let (h, rho) = geom::Line {
                origin: rim.center(),
                dir: rim.axis(),
            }
            .height_and_distance(p);
            let radial = rho - rim.radius();
            (h.powi(2) + radial.powi(2)).sqrt()
        }
    };
    Ok(
        crate::validate::decide(RimWedgeRead::CoverOnLocus, Margin::of(off), band)?
            == geom_core::Sign::Zero,
    )
}

/// The points where a line or circle edge's INTERIOR meets the locus
/// (its ends are taken as vertices); `None` for an edge of any other
/// kind, whose crossings this read does not solve. Candidates are
/// solved in closed form, then kept where they decide on the locus and
/// strictly inside the edge.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn crossings<T: Decide>(
    curve: &geom_brep::EdgeCurve<T>,
    locus: Locus<T>,
    band: Band,
) -> Result<Option<Vec<Point3<T>>>, Escalation<RimWedgeRead>> {
    let (t0, t1) = curve.params();
    let p0 = curve.carrier().eval(t0);
    // The closed forms' own branch tests are lenient in the band: a
    // datum that might be zero takes the zero branch, and one that might
    // not takes the other, both where the band cannot tell. Each
    // candidate either branch yields is then KEPT only where it decides
    // on the locus and strictly inside the edge, so a lenient branch
    // adds candidates and never a verdict.
    let read =
        |m: T| crate::validate::decide(RimWedgeUnraisedRead::CoverCrossing, Margin::of(m), band);
    let maybe_zero = |m: T| {
        !matches!(
            read(m),
            Ok(geom_core::Sign::Positive | geom_core::Sign::Negative)
        )
    };
    let maybe_nonzero = |m: T| !matches!(read(m), Ok(geom_core::Sign::Zero));
    let maybe_not_positive = |m: T| !matches!(read(m), Ok(geom_core::Sign::Positive));

    // Strictly inside an edge: a root within the band of an end is that
    // end, which is read as a vertex (a cut where it lies on the locus),
    // so the band answers "not inside" here rather than escalating. A
    // meridian tangent to the rim's plane at its end puts its double
    // root there.
    let inside = |m: T| matches!(read(m), Ok(geom_core::Sign::Positive));
    let mut candidates: Vec<Point3<T>> = Vec::new();
    match (curve.carrier(), locus) {
        (geom::Curve3::Line(_), _) => {
            let p1 = curve.carrier().eval(t1);
            let w = p1 - p0;
            match locus {
                Locus::Line(geom::Line { origin, dir }) => {
                    // The closest approach of the segment's line to the
                    // locus.
                    if maybe_nonzero(w.cross(dir.get()).norm()) {
                        candidates.push(crate::census::segment_cross_point(
                            (p0, p1),
                            (origin, origin + dir.get()),
                        ));
                    }
                }
                Locus::Rim(rim) => {
                    let nw = rim.axis().get().dot(w);
                    let h0 = rim.axis().get().dot(p0 - rim.center());
                    if maybe_nonzero(nw) {
                        candidates.push(p0 + w * (-h0 / nw));
                    }
                    if maybe_zero(nw) && maybe_zero(h0) {
                        // In the rim's plane: |p0 + λw − c|² = r².
                        let d = p0 - rim.center();
                        let (qa, qb, qc) = (
                            w.dot(w),
                            d.dot(w) * T::from_f64(2.0),
                            d.dot(d) - rim.radius().powi(2),
                        );
                        let disc = qb.powi(2) - qa * qc * T::from_f64(4.0);
                        if maybe_not_positive(-disc) {
                            let root = disc.max(T::zero()).sqrt();
                            for sgn in [-1_i32, 1] {
                                candidates.push(
                                    p0 + w
                                        * ((-qb + root * T::integer(sgn))
                                            / (qa * T::from_f64(2.0))),
                                );
                            }
                        }
                    }
                }
            }
            let len = w.norm();
            let mut kept = Vec::new();
            for q in candidates {
                let lambda = (q - p0).dot(w) / (len.powi(2));
                if inside(lambda * len)
                    && inside((T::one() - lambda) * len)
                    && on_locus(locus, q, band)?
                {
                    kept.push(q);
                }
            }
            Ok(Some(kept))
        }
        (geom::Curve3::Circle(arc), _) => {
            let (center, axis) = (arc.frame().origin(), arc.axis());
            let radius = arc.radius();
            let (ce, ae, re) = (center, axis, radius);
            let e1 = {
                let d = p0 - ce;
                d.normalize()
            };
            let e2 = ae.cross(e1);
            let at = |phi: T| {
                let (sn, cs) = phi.sin_cos();
                ce + (e1 * cs + e2 * sn) * re
            };
            match locus {
                Locus::Line(line @ geom::Line { origin, dir }) => {
                    let ad = ae.dot(dir.get());
                    if maybe_nonzero(ad) {
                        candidates.push(origin + dir.get() * (ae.dot(ce - origin) / ad));
                    }
                    if maybe_zero(ad) && maybe_zero(ae.dot(origin - ce)) {
                        let foot = line.foot(ce);
                        let h = (foot - ce).norm();
                        if maybe_not_positive(h - re) {
                            let half = (re.powi(2) - h.powi(2)).max(T::zero()).sqrt();
                            candidates.push(foot - dir.get() * half);
                            candidates.push(foot + dir.get() * half);
                        }
                    }
                }
                Locus::Rim(rim) => {
                    // n·(p(φ) − c) = A cos φ + B sin φ + C.
                    let n = rim.axis();
                    let (qa, qb, qc) = (
                        n.get().dot(e1) * re,
                        n.get().dot(e2) * re,
                        n.get().dot(ce - rim.center()),
                    );
                    let rr = (qa.powi(2) + qb.powi(2)).sqrt();
                    if maybe_nonzero(rr) {
                        let ratio = -qc / rr;
                        if maybe_not_positive(ratio.abs() - T::one()) {
                            // atan2: awaits-6443 — kindstructs/frame-azimuth-waits-on-the-frame-module
                            let alpha = qb.atan2(qa);
                            let delta = ratio.max(-T::one()).min(T::one()).acos();
                            candidates.push(at(alpha + delta));
                            candidates.push(at(alpha - delta));
                        }
                    }
                    if maybe_zero(rr) && maybe_zero(qc) {
                        // Coplanar circles: the two intersection points.
                        let d = rim.center() - ce;
                        let (ux, dist) = d.direction_and_length();
                        if maybe_nonzero(dist) {
                            let pair = geom_core::Circles::new(dist, re, rim.radius());
                            let (x, y2) = (pair.radical(), pair.half_chord_squared());
                            if maybe_not_positive(-y2) {
                                let uy = ae.cross(ux);
                                let y = y2.max(T::zero()).sqrt();
                                candidates.push(ce + ux * x + uy * y);
                                candidates.push(ce + ux * x - uy * y);
                            }
                        }
                    }
                }
            }
            // Strictly inside the arc: its angle from the start, about
            // the edge's own axis, inside the parameter span.
            let span = t1 - t0;
            // The arc's own carrier's period, its circle's.
            let tau = arc.period().length();
            let mut kept = Vec::new();
            for q in candidates {
                let d = q - ce;
                // atan2: awaits-6443 — kindstructs/frame-azimuth-waits-on-the-frame-module
                let ang = ae.dot(e1.cross(d)).atan2(e1.dot(d));
                let ang = ang - tau * (ang / tau).floor();
                if inside(ang * re) && inside((span - ang) * re) && on_locus(locus, q, band)? {
                    kept.push(q);
                }
            }
            Ok(Some(kept))
        }
        _ => Ok(None),
    }
}

/// Whether a boundary curve rides `locus`: a circle decided the rim's
/// own, or a line segment whose two ends lie on the locus line.
pub(crate) fn rides<T: Decide>(
    curve: &geom_brep::EdgeCurve<T>,
    locus: Locus<T>,
    band: Band,
) -> Result<bool, Escalation<RimWedgeRead>> {
    match (locus, curve.carrier()) {
        (Locus::Rim(rim), geom::Curve3::Circle(circle)) => {
            same_circle(Rim::of_circle(circle), rim, band).map(|one| one.is_some())
        }
        // Both ends on the line, an identity: either end decided off it
        // answers "not riding", whatever the other read
        // ([`read_identity`]).
        (Locus::Line(line), geom::Curve3::Line(_)) => {
            let (t0, t1) = curve.params();
            read_identity(
                [t0, t1].map(|t| {
                    let off = line.distance(curve.carrier().eval(t));
                    (RimWedgeRead::LineCollinear, Margin::of(off))
                }),
                band,
            )
            .holds()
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
        if rides(curve, Locus::Rim(rim), band).ok()? {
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

    /// **A face that runs one stretch of the locus both ways is mixed.**
    /// The two half-edges of one edge on the locus (a chart seam, a
    /// bridge) both cover the piece, with opposite traversals; the
    /// first one found must not stand for the face. No body puts such a
    /// face on a seam's locus through the operations, so the reach is
    /// stated here, against a line, with the face's own containment
    /// never asked (a riding edge answers first).
    #[test]
    fn a_stretch_ridden_both_ways_reads_mixed() {
        let band = Band::linear(Tol::witness()).unwrap();
        let body: Body<f64> =
            crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        let line = Locus::Line(geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        });
        let at = |rides: Vec<(f64, f64, geom_core::Sign)>| {
            FaceOnLocus {
                rides,
                cuts: Vec::new(),
            }
            .at((&body, face, PairSide::First), line, 0.5, 1.0, band)
            .unwrap()
        };
        use geom_core::Sign::{Negative, Positive};
        assert_eq!(at(vec![(0.0, 1.0, Positive)]), Cover::Rides(Positive));
        assert_eq!(
            at(vec![(0.0, 1.0, Positive), (0.0, 1.0, Negative)]),
            Cover::RidesBothWays
        );
        assert_eq!(
            at(vec![(0.0, 1.0, Positive), (0.2, 0.8, Positive)]),
            Cover::Rides(Positive),
            "two edges one way are one side"
        );
        // A ride whose end is in band of the point is kept: two decided
        // rides of opposite sign still answer mixed past it
        // (`climb_differing`), and with no difference it refuses. A
        // first-refusal loop escalated on it in both.
        let h = 0.5 * (band.zero() + band.escalate());
        let reads = |rides: Vec<(f64, f64, geom_core::Sign)>| {
            FaceOnLocus {
                rides,
                cuts: Vec::new(),
            }
            .at((&body, face, PairSide::First), line, 0.5, 1.0, band)
        };
        assert_eq!(
            reads(vec![
                (0.0, 0.5 + h, Positive),
                (0.0, 1.0, Positive),
                (0.0, 1.0, Negative)
            ])
            .unwrap(),
            Cover::RidesBothWays,
            "mixed past a ride in band"
        );
        assert!(
            reads(vec![(0.0, 0.5 + h, Positive), (0.0, 1.0, Positive)]).is_err(),
            "one sign with a ride in band refuses"
        );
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
    /// ([`Departure::EdgeKindUnread`], the claim's `unsupported`) rather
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
    ///   piece through `departures`: a line along `x` through the point,
    ///   which crosses the cap's arc just past it, and a block's top in
    ///   the cap's plane whose left edge stands the same distance before
    ///   it, so the one touch piece's midpoint is the point.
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
                Err(RimUnread::MidpointInBand(ref r)) if is_straddle(&r.reading())
            ),
            "the band's parting escalates: {:?}",
            contains((&body, cap, PairSide::First), q, narrow)
        );
        // The line crosses the unit circle at `x = -sqrt(1 - y²)`, `delta`
        // past the point; the block's left edge stands `delta` before it.
        let delta = -(1.0 - q.y * q.y).sqrt() - q.x;
        let h = 0.1;
        let block = prism_z::<f64>(
            &[
                (q.x - delta, q.y - h),
                (q.x + h, q.y - h),
                (q.x + h, q.y + h),
                (q.x - delta, q.y + h),
            ],
            -1.0,
            0.0,
            tol,
        );
        let locus = Locus::Line(geom::Line {
            origin: q,
            dir: geom_core::UnitVec3::exact_x(),
        });
        let got = departures(&body, cap, &block.body, block.top_face, locus, narrow);
        assert!(
            matches!(got, Err(RimUnread::MidpointInBand(ref r)) if is_straddle(&r.reading())),
            "the touch piece at the arc's end escalates: {got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod coplanar_circle_rows {
    use super::*;
    use geom_core::{Size, Tol, Vec3};

    /// **A short arc of a large circle keeps both crossings with a small
    /// coplanar rim**: an arc of radius 100 about `z` against a rim of
    /// radius `1.37e-4` centred on the large circle, both crossings
    /// strictly inside the arc. The textbook foot and half-chord
    /// (`x = (d² + R² − r²)/2d`, `y² = R² − x²`) place each candidate off
    /// the rim by up to about `u·R²/r`: here a few ε, inside the band, so
    /// `on_locus` escalates where the crossings are clear. On
    /// `geom_core::Circles` they sit a few ulps of `R` off both circles.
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
        let spec = geom_brep::EdgeCurveSpec::arc_of_circle(carrier.clone(), t0, t1).unwrap();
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
        let got = crossings(&edge, Locus::Rim(rim), band)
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

    /// A frame in the plane `z = 0`: the point on the unit circle at
    /// angle `theta`, the circle's tangent `t` there and its outward
    /// normal `n` (`t × n = +z`), as a map `(u, v) ↦ p + u·t + v·n`.
    fn frame(theta: f64) -> (Locus<f64>, impl Fn(f64, f64) -> Point3<f64>) {
        let p = Point3::new(theta.cos(), theta.sin(), 0.0);
        let n = Vec3::new(theta.cos(), theta.sin(), 0.0);
        let t = Vec3::new(theta.sin(), -theta.cos(), 0.0);
        (
            Locus::Line(geom::Line {
                origin: p,
                dir: geom::stated_direction(t),
            }),
            move |u, v| p + t * u + n * v,
        )
    }

    /// The tangent line's poses, as angles on the unit circle.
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
            Ok(Departure::EdgeKindUnread),
            "{what}: a midpoint on the boundary is not placed, never `NoEdge`"
        );
        assert!(
            matches!(got[1], Err(RimUnread::MidpointInBand(r)) if r.reading().predicate == Some(predicate)),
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
    /// boundary is not placed**, along a line. The other face rides the
    /// piece; the face read there does not meet the line inside it, and
    /// its door places the midpoint on an edge that comes within the band
    /// of the line without meeting it:
    ///
    /// - an ARC tangent to the line at the piece's start (the unit
    ///   circle's half-disc cap): `δ²/8` from the midpoint of a piece of
    ///   length `δ`. The cap touches the line at a point and nowhere
    ///   else, so clear of the band the pair is `Untouched`.
    /// - a CORNER that turns off the line by the slope `s = 4K·zero`: a
    ///   block rides the line up to the piece's start and leaves it
    ///   there, `s·δ/2` from the midpoint. Clear of the band the pair
    ///   meets only along the ride, on opposite banks: `Opposite`.
    ///
    /// Neither is the face's interior, where the read is `NoEdge`.
    #[test]
    fn a_boundary_midpoint_on_a_line_is_not_placed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let (cap_body, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol);
        let s = 4.0 * tol.k() * zero;
        for theta in POSES {
            let (locus, at) = frame(theta);
            let rider = |delta: f64| {
                block(
                    &[at(-1.0, 0.0), at(delta, 0.0), at(delta, 0.5), at(-1.0, 0.5)],
                    tol,
                )
            };
            let arc = GAPS.map(|gap| {
                let delta = (8.0 * gap * zero).sqrt();
                if gap < 1.0 {
                    assert_eq!(
                        contains(
                            (&cap_body, cap, PairSide::First),
                            at(delta / 2.0, 0.0),
                            band
                        ),
                        Ok(None),
                        "theta {theta}: the cap's door reads the midpoint on its arc"
                    );
                }
                let b = rider(delta);
                departures(&cap_body, cap, &b.body, b.top_face, locus, band)
            });
            assert_rows(
                arc,
                geom::CarrierRead::Gap.erased(),
                Departure::Untouched,
                &format!("tangent arc, theta {theta}"),
            );
            let corner = block(
                &[
                    at(-1.0, -1.0),
                    at(1.0, -1.0),
                    at(1.0, -s),
                    at(0.0, 0.0),
                    at(-1.0, 0.0),
                ],
                tol,
            );
            let turn = GAPS.map(|gap| {
                let delta = 2.0 * gap * zero / s;
                let b = rider(delta);
                departures(
                    &corner.body,
                    corner.top_face,
                    &b.body,
                    b.top_face,
                    locus,
                    band,
                )
            });
            // At the least ε, at theta 1, no midpoint of the shallow
            // corner is placed (`EdgeKindUnread` at every gap, the one
            // `20·zero` clear included); main's row is red at that ε as
            // well. Unread, never a wrong kind. At 1e-12 the three gaps
            // read as pinned.
            if theta == 1.0 && tol.eps() <= test_utils::least_eps() {
                assert_eq!(
                    turn,
                    [const { Ok(Departure::EdgeKindUnread) }; 3],
                    "shallow corner, theta 1, at the least ε: no midpoint placed"
                );
                continue;
            }
            assert_rows(
                turn,
                ContainRead::Edge.erased(),
                Departure::Opposite,
                &format!("shallow corner, theta {theta}"),
            );
        }
    }

    /// **A midpoint within the band of a cut is not placed either**, at a
    /// `K` under two (`(zero, 1.25·zero)`): two blocks ride the line on
    /// opposite banks up to the piece's start, where one leaves it and
    /// the other runs on `1.5·zero`. The piece decides positive, its
    /// midpoint `0.75·zero` from each end, so it is inside neither ride
    /// and both doors read it at a corner. At the run's `K` the piece is
    /// in the band and the walk escalates on its order.
    #[test]
    fn a_midpoint_at_a_corner_is_not_placed() {
        let tol = Tol::witness();
        let zero = Band::linear(tol).unwrap().zero();
        let narrow = Band::new(zero, 1.25 * zero).unwrap();
        let d = 1.5 * zero;
        for theta in POSES {
            let (locus, at) = frame(theta);
            let a = block(
                &[at(-1.0, -1.0), at(0.0, -1.0), at(0.0, 0.0), at(-1.0, 0.0)],
                tol,
            );
            let b = block(&[at(-1.0, 0.0), at(d, 0.0), at(d, 0.5), at(-1.0, 0.5)], tol);
            let mid = at(d / 2.0, 0.0);
            for (body, face, which) in [(&a.body, a.top_face, "A"), (&b.body, b.top_face, "B")] {
                assert!(
                    matches!(
                        crate::contain::contfp(body, face, Vec3::unit_z(), mid, narrow),
                        Ok(crate::contain::FaceContainment::OnVertex(_))
                    ),
                    "theta {theta}: {which}'s door reads the midpoint at its corner"
                );
                assert_eq!(
                    contains((body, face, PairSide::First), mid, narrow),
                    Ok(None),
                    "theta {theta}: {which}"
                );
            }
            assert_eq!(
                departures(&a.body, a.top_face, &b.body, b.top_face, locus, narrow),
                Ok(Departure::EdgeKindUnread),
                "theta {theta}: the corner piece is not placed, never `NoEdge`"
            );
            let run = departures(
                &a.body,
                a.top_face,
                &b.body,
                b.top_face,
                locus,
                Band::linear(tol).unwrap(),
            );
            assert!(
                matches!(
                    run,
                    Err(RimUnread::InBand(r))
                        if r.decision() == RimWedgeRead::CoverOrder
                ),
                "theta {theta}: at the run's K the piece escalates, got {run:?}"
            );
        }
    }

    /// **The same along a rim**: a cap on the unit circle rides it from
    /// `alpha - 1` to `alpha + δ`; a cap on a circle of radius `1/2`
    /// tangent to it from inside at `alpha` meets it only there, `β²/2`
    /// from the rim at `β = δ/2` past the tangent point. Clear of the
    /// band the pair is `Untouched`.
    #[test]
    fn a_boundary_midpoint_on_a_rim_is_not_placed() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let zero = band.zero();
        let rim = Rim::of_circle(&geom::Circle::new(
            geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                Point3::origin(),
                geom_core::UnitVec3::exact_z(),
                Vec3::unit_x(),
            )),
            geom_core::Size::fixture(1.0),
        ));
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
                let unit = geom::Curve3::circle(
                    rim.center(),
                    rim.axis().get(),
                    geom_core::Size::fixture(rim.radius()),
                    rim.u_ref(),
                );
                let (b, fb) = arc_cap(
                    unit,
                    (alpha - 1.0, alpha + 2.0 * beta),
                    Vec3::new(0.0, 0.0, 0.0),
                    tol,
                );
                departures(&a, fa, &b, fb, Locus::Rim(rim), band)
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
mod unplaced_rows {
    use super::*;
    use crate::construction::MevSite;
    use crate::test_support_fixtures::prism_z;
    use geom_core::Tol;

    /// **A lone-vertex ring leaves a face's piece read**: two unit
    /// blocks' tops share the plane `z = 0`, and one top carries a ring
    /// that is a lone vertex, which bounds no area. The line `y = 0.25`
    /// across both tops reads as it does across two plain tops, as the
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
        let locus = Locus::Line(geom::Line {
            origin: Point3::new(0.0, 0.25, 0.0),
            dir: geom_core::UnitVec3::exact_x(),
        });
        for (side, got) in [
            (
                PairSide::First,
                departures(&ringed.body, top, &plain.body, plain.top_face, locus, band),
            ),
            (
                PairSide::Second,
                departures(&plain.body, plain.top_face, &ringed.body, top, locus, band),
            ),
        ] {
            let bare = departures(
                &plain.body,
                plain.top_face,
                &plain.body,
                plain.top_face,
                locus,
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
