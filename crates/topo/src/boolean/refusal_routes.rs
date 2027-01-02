//! **What a Boolean refusal says for the decision that raised it**
//! (D4 ¶1 (i)): each decision is a closed type set where the refusal is
//! raised or wrapped, so its sentence is an exhaustive match, composed
//! here.
//!
//! - [`BooleanDecision`]: which decision `BooleanError::Escalated`
//!   escalated on, set at the site that wraps the escalation, or by the
//!   reading itself where its family names its question ([`OneQuestion`],
//!   [`CoincidenceQuestion`]).
//!   [`BooleanDecision::written`] composes the whole sentence from the
//!   decision and its verdict: a coincidence between the two solids its
//!   subject ([`Coincide::subject`]) and its own ending from its own
//!   pass set, led by the declaration where one read ahead of it would
//!   settle it; a decision on a size the user may intend its subject,
//!   its own lever and, on an in-band margin on a side it passes on, the
//!   tolerance that decides it
//!   (`geom_brep::recourse::SizedDecision`); a decision whose margin is
//!   no size the user chose, or a family the escalation does not tell
//!   apart, its subject and its lever alone; a residual or a kernel
//!   self-check its subject and the defect ending
//!   (`geom_brep::recourse::Unsized`). A decision with a decided
//!   refusal of its own ends it from the same table: the pierce curvature's
//!   (`BooleanError::CurvedSectorSideUnsupported`) [`PIERCE_CURVATURE`]
//!   and the maximal-faces gate's (`BooleanError::CoplanarNeighbours`)
//!   [`crate::merge_faces::NEIGHBOUR_OFFSET`], as their escalations do.
//!
//! A coincidence is a decision each wrap site states, naming which
//! question it asks ([`Coincide`]; the reading names it where its family
//! is a [`CoincidenceQuestion`]) and carrying what the door read of
//! the pair's declaration ahead of it ([`DeclarationRead`]), which only
//! the declared-pairs lookup mints as settling: the refusal offers a
//! declaration only where one read ahead would settle the question.

use geom_brep::recourse::{
    LeverOnly, Reading, RefusedArm, RefusedSide, SizedDecision, SizedPass, Unsized,
};
use geom_brep::{LeverEscalation, LeverRung};
use geom_core::{Band, Indeterminate};

use crate::Escalation;
use crate::boolean::ContainDecision;

use crate::contact::GlueClass;

use crate::face_normal::NormalDecision;
use crate::merge_faces::NEIGHBOUR_LEVER;
use geom_brep::PlaneRung;
pub use geom_brep::curve_face::line_quadric::WallRung;
pub use geom_brep::edge_crossing::CrossingDecision;
pub use geom_brep::sector_shape::SectorRung;

/// The proximity lever as a literal, for `concat!`: the move a
/// coincidence every verdict of which passes names.
macro_rules! proximity_lever {
    () => {
        "move the parts so they clearly meet or clearly stand apart there"
    };
}

/// [`LeverArm::TangentLocus`]'s lever.
const LOCUS_LENGTH_LEVER: &str =
    "make the faces touch along a clearly longer line, or move the parts clearly apart";

/// [`BooleanDecision::CylinderAxes`]'s subject, the sentence the carrier
/// ladder's own axis rung (`geom_brep::CarrierEqRead::CylAxisParallel`) reads in too.
pub(in crate::boolean) const CYLINDER_AXES_PARALLEL: &str =
    "whether two cylinders' axes are parallel";

/// [`BooleanDecision::ScrewStand`]'s subject.
const SCREW_STAND: &str = "how a face stands to a screw's wall";

/// The corner edge-length lever as a literal, for `concat!`
/// ([`CORNER_EDGES`]).
macro_rules! corner_edges {
    () => {
        "make the edges at the corner where the two faces meet span clearly more than the tolerance"
    };
}

/// [`BooleanDecision::CurveMeeting`]'s subject.
const CURVE_MEETING: &str =
    "where an edge on a curved face's carrier meets a curve of that face's boundary";

/// [`BooleanDecision::CurveMeeting`]'s levers: the two curves come from
/// two cuts of the carrier, which one construction makes one.
const CURVE_MEETING_LEVER: &str = "make the two cuts of the curved face one construction, or \
                                   move the parts so the edge clearly crosses that curve or \
                                   clearly parts from it";

/// [`BooleanDecision::BoundaryMeeting`]'s subject.
const BOUNDARY_MEETING: &str = "where an edge meets a curve of a curved face's boundary";

/// [`BooleanDecision::BoundaryMeeting`]'s lever: the edge is off the
/// face's carrier, so no shared construction makes the two curves one.
const BOUNDARY_MEETING_LEVER: &str =
    "move the parts so the edge clearly crosses that curve or clearly parts from it";

/// Which decision a Boolean escalation came from, set at the site that
/// wraps the escalation, or by the reading itself where its family asks
/// one question (`OneQuestion`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumDiscriminants))]
#[cfg_attr(
    test,
    strum_discriminants(name(BooleanDecisionKind), vis(pub(in crate::boolean)), derive(strum::EnumIter))
)]
pub enum BooleanDecision {
    /// Whether parts of the two solids coincide, which question the site
    /// asks ([`Coincide`], whose pass set is its own), and what its door
    /// read of the pair's declaration ahead of the question: the refusal
    /// offers a declaration only where that read says one would settle
    /// it ([`DeclarationRead::Settles`]), and otherwise names the
    /// question's own lever and, where it passes on a nonzero sign, the
    /// tolerance the margin gives.
    Coincidence(Coincide, DeclarationRead),
    /// Whether two neighbouring faces of one operand lie on one plane,
    /// as the maximal-faces gate asks it of a rung of the plane ladder
    /// (F7). Declarations name pairs across the operands, so none
    /// settles it.
    Neighbours(PlaneRung),
    /// A corner's own shape (`sector_shape`'s rungs).
    Corner(SectorRung),
    /// Whether a pierce point lies on the curved face it pierces, so
    /// the face's normal can be read there. The point is a vertex of
    /// the piercing solid that the contact sweep already placed on that
    /// face, so this is a residual re-asking a decision taken upstream.
    PierceOnFace,
    /// Whether a point lies inside a face, on its boundary, or outside
    /// it (`ContainError::Escalated`): the walk's own decision where the
    /// refusal carries it, and how its reading stood. `None` is a rung
    /// the escalation does not name (the solid door's, the sphere
    /// region's, a cone face's nappe read).
    Containment {
        /// The walk's decision, where the escalation carries one.
        decision: Option<ContainDecision>,
        /// How its refused reading stood.
        escalation: Escalation,
    },
    /// Where a crossing lands along its edge.
    Crossing(CrossingDecision),
    /// Whether an end of an edge of one solid lies on a face of the other,
    /// read on the edge's own curve there
    /// ([`geom_brep::curve_face::CrossWhy::End`]): the question the sweep
    /// asks of the vertex there ([`EndAtFace::question`]), whose words and
    /// ending it takes, and which is asked again of the curve because a
    /// vertex stands within the tolerance of its edges and not on them.
    EdgeEnd(EndAtFace),
    /// A reading the result's gate took of a pair the operation recorded
    /// (`[topology.tiers]`'s confirmation, [`crate::CensusEscalation`]):
    /// the census's own decision. Asked of the result, after every
    /// declaration was spent, so none is read.
    Census(crate::CensusDecision),
    /// Whether two vertices coincide: a vertex of one solid with one of
    /// the other, asked of an edge end on a curved face, or two pierces
    /// of one face, asked of a kept face's pinch. A coincidence both
    /// verdicts of which pass, and which no face-pair declaration names.
    VertexOnVertex,
    /// Whether a split point lies on the curve it was placed on: a
    /// residual on a point the kernel placed.
    SplitPointOnCurve,
    /// Which way a loop of a face turns (`crate::loop_winding::turn`), and
    /// why that is not read. An edge it names is one of the body that the
    /// operation was working on, which no caller holds: the keys tell a
    /// repeat of the refusal from another, and resolve in no body returned.
    LoopTurn(crate::LoopTurnWhy),
    /// Whether a length to measure an angle over is positive, at a gate
    /// that meters a reading by it.
    LeverArm(LeverArm),
    /// Where a straight edge crosses a cylinder wall: a rung of the line
    /// × wall quadratic.
    WallRoots(WallRung),
    /// Whether the axes of a cylinder face of each solid are parallel,
    /// so the walls meet in rulings: the sine between the axes levered
    /// across the region the pair's own faces can share, read by its window
    /// along each axis (`geom_brep::CcDecision::Parallel`, the pair's pose
    /// on its section value).
    CylinderAxes,
    /// How a face stands to a screw's wall of the other solid: whether it
    /// keeps clear of it, whether it is a plane square to the axis, and
    /// whether that plane is at an end of the wall
    /// (`geom_brep::screw_stand::ScrewStandRead`).
    ScrewStand,
    /// How many times a straight edge crosses a torus: the certified
    /// count of the line × torus quartic's real roots.
    TorusRoots,
    /// How many times an arc crosses a torus: the circle × torus lane's
    /// certified roots (`circle_torus`), whose rungs are a plane-height
    /// depth, contour residuals and sides, a coaxial tilt and offset, and
    /// the quartic's own rows.
    ArcTorusRoots,
    /// Where an edge on a curved face's carrier meets a curve of that
    /// face's boundary: the curve-pair reading in band (`carrier_cross`),
    /// an escalation of the meeting table or a root finder's touch.
    CurveMeeting,
    /// Where an edge NOT on a curved face's carrier (covered against it,
    /// or against a spline face) meets a curve of that face's boundary:
    /// the same reading in band, told without the carrier.
    BoundaryMeeting,
    /// Where a straight edge crosses a sphere: the line × sphere
    /// quadratic's discriminant (`curve_face::line_quadric::line_sphere_roots`,
    /// `geom_brep::EdgeFacePose::Disc`).
    SphereRoots,
    /// Where an arc crosses a sphere: the conic × quadric door's rows
    /// (`conic_quadric`) — on a circle, or an ellipse whose second
    /// harmonic is in the zero band, its first-harmonic arm's extremes
    /// (`geom_brep::EdgeFacePose::Extreme`), read for a constant
    /// residual and for either end of the range; otherwise the
    /// half-angle quartic's rows.
    ArcSphereRoots,
    /// Where a straight edge crosses a spheroid: the depth of the line
    /// below the tangent plane beside it, and a touch's distance from the
    /// spheroid (`geom_brep::curve_face::pose`'s `line_spheroid_read`,
    /// `geom_brep::EdgeFacePose::Disc` and `SpheroidGraze`).
    SpheroidRoots,
    /// Where an arc crosses a spheroid.
    ArcSpheroidRoots,
    /// Where an arc crosses a cylinder wall: the conic × quadric door's
    /// certified roots (`conic_quadric`), by the same two arms — the
    /// first-harmonic arm's extremes on a circle square to the wall's
    /// axis or an ellipse whose projection off it is a circle, otherwise
    /// the half-angle quartic's rows.
    ArcCylinderRoots,
    /// Where an edge ends on a rim its face and a face of the other
    /// operand both end on (a smooth junction): the order of its touch
    /// with the other face's carrier there, the window past it, or whether
    /// anything of the edge is left past that window, which is in band where
    /// an arc runs a few zeros past a quarter turn
    /// (`geom_brep::curve_face::end_root`).
    JunctionEndOrder,
    /// Whether an edge's end lies on a junction's rim, inside the stretch
    /// the two faces were joined over.
    JunctionEndOnRim,
    /// Whether an edge leaving a junction's rim stands on its own face's
    /// side of it beyond the band, over the stretch past its end where
    /// the other face's surface may meet it.
    JunctionEndSide,
    /// Where a straight edge crosses a cone: the line × cone quadratic's
    /// rungs (`curve_face::line_quadric`) — its leading coefficient, its
    /// discriminant read as the depth its vertex reaches, and each
    /// root's slack.
    ConeRoots,
    /// Where an arc crosses a cone: the conic × quadric door's cone arm
    /// (`conic_quadric`), by the wall's two arms on the cone's quadric
    /// form.
    ArcConeRoots,
    /// Whether an edge leaves a curved face steeply enough, against the
    /// face's own bend, to read which side of it the edge goes.
    PierceCurvature,
    /// Whether an arc that leaves a corner along a plane face bends off
    /// it clearly enough to read which side it goes: the margin is a
    /// lower bound on how far the arc's bend carries it off the plane,
    /// less the residue its tangent's first-order reading leaves, and a
    /// definitely positive one passes. A spiric arc's bend carries no
    /// bound, so its margin never passes.
    ConicBend,
    /// Whether two directions at a corner, read parallel, point the same
    /// way or opposite ways (`GermOrderRead::Sense`, the star's one sense reading): the cosine levered at the
    /// corner's arm, `|cos| ≈ 1` once parallelism read zero, so what it
    /// measures is the arm, and either definite sign passes. A decided
    /// zero refuses with its decided margin, as the in-band arm does.
    DirectionSense,
    /// Which side of a face a corner's bisector leaves on, between two
    /// edges of the corner definitely on one side of it
    /// (`ReclassifyRead::BisectorSide`): either definite side passes, and a
    /// reading in the zero band, reachable only where the band's ratio
    /// is 2 or less, refuses rather than read the wrong side.
    BisectorSide,
    /// Whether the two faces at a seam edge of the result cross there or
    /// touch tangentially (`geom_brep::WedgeRead::Wedge`, as the result's seam
    /// re-description reads it): every definite verdict passes (a crease
    /// on a positive margin, a smooth join on zero). Asked of the result,
    /// after every declaration was spent, so none is read.
    SeamWedge,
    /// Whether the two faces touching along a seam of the result curve
    /// apart there or share their curvature (`geom_brep::WedgeRead::SecondOrder`, the
    /// must-carry rule's second-order reading at a station of a smooth
    /// seam): both definite verdicts pass (the intrinsic tangency on a
    /// positive margin, the conventional description on zero). Asked of
    /// the result, after every declaration was spent, so none is read.
    SeamJet,
    /// Whether two straight edges lie on one line along a length
    /// (`census::collinear_overlaps`): the turn between them, the gap
    /// between their lines, and the order and overlap of their ends
    /// along it; or, of two edges on different plane records, how far one
    /// stands off the other's line where their overlap ends. Asked of the
    /// result at the result gate of every op, of the part ∖ reverts
    /// with nothing joined afterwards (the solid whole, or a cavity), of a
    /// sliver's line before its two edges are merged
    /// (`slit::merge_slivers`), and of two edges of one operand that bound
    /// the kept part over a dropped face (`fate::border_fates`).
    /// Every definite verdict passes the reading, on
    /// sets that differ by rung, so the lever alone is named; and it
    /// names only the move that builds, the edges clearly apart, since
    /// two edges clearly on one line go on to have their wedges read
    /// (`BooleanDecision::CoincidentWedges`), or refuse the reversal
    /// ([`crate::RevertError`]).
    LineEdges,
    /// The order along an edge of the result that lies in a face along
    /// part of its length (`slit::divide`) of the points it is divided
    /// at, where it crosses the face's boundary, and of each vertex a
    /// record rests on it or on a boundary edge it crosses: two
    /// crossings against each other, or a resting vertex against a
    /// crossing. The edges are the operands', so moving the geometry
    /// reaches it. A Zero reading puts two of the points at one, which
    /// the division does not build and refuses
    /// ([`crate::EdgeInFaceGap::AtACrossing`]), so the lever names the
    /// move that builds, the points clearly apart.
    PartingOrder,
    /// Which side of a closed edge of the result, a conic lying inside a
    /// face it divides, the disc it parts off the face lies on
    /// (`slit::disc_loop`): the face's left of the edge against the way
    /// to the conic's centre on a plane, and on a curved face against the
    /// side of the conic's plane its outline lies on, each a signed
    /// length. The conic and the face are the operands', so moving the
    /// geometry reaches it; a Zero reading refuses
    /// ([`crate::EdgeInFaceGap::DiscSide`]), so the lever names the move
    /// that builds: the edge clearly larger than the tolerance and the
    /// outline clearly off its plane.
    ClosedDisc,
    /// Which pass of a face's loops through a vertex they pass more than
    /// once an edge lying in the face leaves into, asked by the parting
    /// (`slit::pass_into`): the sine of the way the edge leaves the vertex
    /// against each pass's way out and way back, levered by the edge's
    /// reach. The edge and the face are the operands', so moving the
    /// geometry reaches it; a Zero reading refuses
    /// ([`crate::EdgeInFaceGap::Shared`]), so the lever names the move
    /// that builds: the edge leaving the vertex clearly across the face's
    /// edges there.
    RiderPass,
    /// Whether the material the result's edges along one line or curve bound
    /// overlaps there, asked at the result gate of every op of each pair
    /// of the result's edges on one line (`census::line_wedges`) or one
    /// curve (`census::curved_wedges`): each
    /// edge's face sheets and an interior direction, and whether a sheet
    /// or interior direction of one lies strictly inside another. The
    /// faces meeting on the line are the operands', their surfaces
    /// carried unchanged, so the reading is of the input and moving the
    /// geometry reaches it; its rungs pass on different sets, so the
    /// lever alone is named. It names only the move that builds, the faces clearly
    /// parting, since wedges that clearly overlap refuse
    /// ([`crate::BooleanError::CoincidentWedges`]).
    CoincidentWedges,
    /// Whether an edge of the result lies on both faces it bounds: its
    /// line chord's residual against one of the two faces' surfaces, at
    /// the attachment gate that certifies its description
    /// ([`crate::merge_faces::edge_on_faces_reading`]), or a section
    /// chord's end against its vertex where the join mints it, on a
    /// carrier that resolves the end ([`crate::JoinError::SectionEndEscalated`]).
    /// A residual
    /// passes only at zero, so no tolerance is its recourse. Its ends are
    /// vertices an earlier reading placed on the faces they meet, so a
    /// carrier read in band of a face says that an edge or a vertex of
    /// one solid lies within the band of a face of the other and not
    /// clearly on it. At the band's edge which way the reading falls
    /// depends on the edge's orientation: certification bounds the
    /// carrier, not its vertices, and a chord's carrier reads its start
    /// as its own origin and its end as `carrier(t₁)`, one rounding off
    /// the vertex.
    /// Asked after the operands' coincidences were read, so no
    /// declaration is read.
    EdgeOnFaces,
    /// A question the curved-extent scan asks of a sphere face, which
    /// takes no declarations.
    Sphere(SphereQuestion),
    /// A check of the kernel's own construction: a margin an earlier
    /// decision fixed, re-read, or a quantity that cannot honestly be
    /// negative. Its definite refusals are the kernel's, and so is its
    /// escalation.
    SelfCheck(SelfCheck),
}

/// **An edge's end, by the vertex it stands at, against a face**
/// ([`BooleanDecision::EdgeEnd`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndAtFace {
    /// The solid the edge is of.
    pub operand: super::Operand,
    /// The vertex at that end of the edge.
    pub vertex: crate::entity::VertexKey,
    /// The face, of the other solid.
    pub face: crate::entity::FaceKey,
    /// The reading the sweep takes of the vertex against that face, which
    /// the face chooses.
    pub read: super::VertexFaceRead,
}

impl EndAtFace {
    /// The coincidence asked of the vertex, and so of the end.
    #[must_use]
    pub const fn question(self) -> Coincide {
        self.read.question()
    }
}

/// **What a coincidence's door read of the face pair's declaration
/// ahead of the question**, and so whether a declaration would change
/// the verdict (D4 ¶1 (i)). Only [`GluedPairs::read`] mints
/// [`DeclarationRead::Settles`]: it looks the pair up, and settles only
/// a question a declaration of a class the door admits there would
/// change ([`Coincide::settled_by`]). Only it offers a declaration.
///
/// [`GluedPairs::read`]: super::GluedPairs::read
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationRead {
    /// The door looked the pair up and found no declaration, and a
    /// declaration of the class [`Settling`] names, which the door
    /// admits for this pair, would settle the question.
    Settles(Settling),
    /// The door looked the pair up and found it declared under this
    /// class, and the question refused all the same: the declaration is
    /// spent there, and no second one is offered.
    Spent(GlueClass),
    /// No declaration read ahead of the question settles it: the site
    /// takes no declarations, or the door found none and admits no class
    /// that would change the verdict.
    Moot,
}

/// The class whose declaration would settle a coincidence its door
/// found undeclared, and the question the door read it for: the proof
/// that [`DeclarationRead::Settles`] came from the declared-pairs
/// lookup. Its fields are private to this module, so no other site can
/// state it, and a read carried to another question settles nothing
/// there ([`BooleanDecision::Coincidence`] renders it unsettled).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settling {
    class: GlueClass,
    question: Coincide,
}

impl Settling {
    /// The coincidence a declaration of which would settle the
    /// question: the one-carrier class the door admitted.
    #[must_use]
    pub const fn class(self) -> GlueClass {
        self.class
    }

    /// The question the lookup found it settles.
    #[must_use]
    pub const fn question(self) -> Coincide {
        self.question
    }
}

impl<T: crate::props::AtRestPolicy> super::GluedPairs<T> {
    /// **What a door read of the declaration ahead of `question`**,
    /// looked up for the face pairs it asks about, in order: the first
    /// declared pair's class is [`DeclarationRead::Spent`] (the question
    /// refused a declared pair); where none is declared, the question is
    /// settled by the first class in `admitted` (the classes the door
    /// admits for this pair's geometry) whose declaration would change
    /// its verdict ([`Coincide::settled_by`]), and otherwise
    /// [`DeclarationRead::Moot`].
    pub(in crate::boolean) fn read(
        &self,
        pairs: &[(
            super::Operand,
            crate::entity::FaceKey,
            super::Operand,
            crate::entity::FaceKey,
        )],
        question: Coincide,
        admitted: &[GlueClass],
    ) -> DeclarationRead {
        let settling = || {
            admitted
                .iter()
                .copied()
                .find(|&class| question.settled_by(class))
                .map(|class| DeclarationRead::Settles(Settling { class, question }))
        };
        match self.declared_read(pairs) {
            DeclarationRead::Moot => settling().unwrap_or(DeclarationRead::Moot),
            read => read,
        }
    }

    /// [`Self::read`] at a door that admits no class: the first declared
    /// pair's class, or nothing. No declaration settles a question there,
    /// so what it read is one for every question, and the site names none.
    pub(super) fn declared_read(
        &self,
        pairs: &[(
            super::Operand,
            crate::entity::FaceKey,
            super::Operand,
            crate::entity::FaceKey,
        )],
    ) -> DeclarationRead {
        pairs
            .iter()
            .find_map(|&(o1, f1, o2, f2)| self.class_of(o1, f1, o2, f2))
            .map_or(DeclarationRead::Moot, DeclarationRead::Spent)
    }
}

/// **Which coincidence between the two solids a wrap site asks about**:
/// the argument a site states when its escalation is a coincidence, the
/// subject its refusal opens on ([`Coincide::subject`]), and its own
/// pass set, which decides its ending.
///
/// Each question's pass set is what its deciding code does with each
/// verdict, predicate by predicate: a sign passes where the code goes on
/// to an answer on it, and does not where it refuses at once, or where it
/// fixes the next question's verdict to a refusal. Sites whose code
/// passes on different sets ask different questions. A norm that reads
/// definitely negative is poison, not a verdict, and is the kernel's
/// ([`SelfCheck`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub enum Coincide {
    /// Whether a vertex of one solid lies on a plane face of the other,
    /// where every side passes. The sweep refuses at the first vertex it
    /// reads in band, before it has read the others, and a smaller
    /// tolerance brings the vertices it read in the zero band into the
    /// band, so no margin it carries binds the operation
    /// (the lever alone).
    VertexOnFace,
    /// Whether a vertex of one solid on the plane of a face of the other
    /// lies on the section that plane cuts in a curved face at the vertex
    /// (`vertex_section`), where every side passes. Refused at the first
    /// vertex read in band, as [`Coincide::VertexOnFace`] is (the lever
    /// alone).
    VertexOnSection,
    /// Whether an end of a straight edge of one solid lies on a curved
    /// face of the other: every side passes, a vertex definitely inside
    /// the face going on to the exact wall roots.
    VertexOnCurvedFace,
    /// Whether a vertex of one solid lies on a curved face of the other
    /// that it is declared to touch: on it passes, and clear of it
    /// passes only beside an end the face records; a vertex definitely
    /// inside it is a crossing the declared-cover arm refuses.
    VertexOnCoveredFace,
    /// Whether an edge of one solid lies in, grazes or misses the
    /// plane of a face of the other: every verdict passes.
    EdgeOnPlane,
    /// Whether a straight edge of one solid clears a curved face of the
    /// other or lies on it: every verdict passes (a clear one at once,
    /// the rest to the exact wall roots).
    EdgeOnCurvedFace,
    /// Whether an arc of one solid lies on a curved face of the other
    /// that it is declared to touch: on it or clear of it passes.
    ArcOnCoveredFace,
    /// Which side of a face of the other solid a corner's edge leaves
    /// on: every side passes.
    SectorSide,
    /// Which way a face of one solid curves away from a face of the
    /// other that it touches tangentially, along a corner's edge: the
    /// second-order side of a declared-`Tangent` pair, every side of
    /// which passes.
    TangentSide,
    /// How two corners of the two solids overlap where they meet: a
    /// direction within a sector, two sectors' faces parallel, their
    /// bounds in line, the order of a strut's germs, where a flank about
    /// a shared edge lies against the other solid's faces there. Every
    /// verdict passes.
    ///
    /// Every site (`within`, the strut order, `pair_search`, the
    /// directions' overlap, the pierce germ line, the edge-edge line cone's
    /// parity arc) passes `Moot` or a read minted with no class admitted,
    /// which the lookup never mints `Settles` from.
    Sectors,
    /// Whether two plane faces of the two solids, meeting at a shared
    /// vertex, cross resolvably there: their normals' cross levered at the
    /// shorter of the two corners' arms (`fan::meeting`'s
    /// `FanRead::Parallel`), a magnitude, where only a definite tilt
    /// passes. A pair the glue door glued reads its record and never asks
    /// it; an unglued pair read parallel there is no coplanar lump, which
    /// speaks for the faces' whole spans, but a refusal. Making the pose
    /// answer is SECTOR's
    /// `a-vertex-pair-near-coincidence-refuses-where-its-long-edges-decide`.
    CornerCrossing,
    /// Whether a corner of one solid whose bounds read on a plane face of
    /// the other, a pair the glue door did not glue, leaves that plane:
    /// the bound's own first-order side reading, signed, where either
    /// definite side passes and a Zero, or a side the reading's slack
    /// hides, does not (`recl`'s flanks and line cones, `vtxfac`'s
    /// pierce).
    CornerBound,
    /// Whether an edge of one solid runs along an edge of the other
    /// (`SectorPairRead::EdgesCollinear`, a norm): along it passes, and so does a
    /// clear angle.
    EdgeOnEdge,
    /// Whether plane faces of the two solids along an edge they share
    /// overlap or only touch (`LinkRead::Wedge`, the membership tie): where
    /// one solid's flank lies in the plane of the other's, its distance
    /// from the common line in that plane, drawn in to the other flank's
    /// reach, so what it measures is the corner's shorter edge; either
    /// definite sign passes and a decided zero refuses as the in-band arm
    /// does ([`CORNER_SENSE`]). No declaration settles it:
    /// the door refuses `Tangent` on two planes, and `Rest` changes
    /// nothing here.
    FlankSense,
    /// The membership tie where a flanking face is curved: either
    /// definite sense goes on to the curved flank, which the Boolean
    /// cannot yet meet (`CurvedBooleanUnsupported`), so no verdict
    /// passes the operation.
    CurvedFlankSense,
    /// Where two faces of the two solids touch tangentially, asked at
    /// the glue door's tangency check: its rungs pass on different sets,
    /// and the escalation does not say which refused.
    TangentLocus,
    /// Whether a face of each solid ends on one circle, asked at the glue
    /// door's tangency check: one circle goes on to the tangency table
    /// and the rim's routing, and none leaves the pair unglued
    /// ([`RIM_LEVER`]).
    Rim,
    /// Whether an edge of a face meets the circle that a face of each solid
    /// ends on, asked at the glue door of what the two faces' touch along
    /// it is cut by: one that crosses goes on, and so does one that stands
    /// clear ([`RIM_EDGE_LEVER`]).
    RimEdge,
    /// Whether a declared contact holds along its witness: the contact
    /// table's rows pass on different sets.
    Contact,
    /// Where the surfaces of a face of each solid meet (a section's
    /// pose): the pose rows pass on different sets.
    Section,
    /// How the sections' ends pair up where the two solids meet: every
    /// verdict of the chord, facing and nearest-end rows passes.
    Join,
}

impl Coincide {
    /// The coincidence, as a clause with no colon or dash of its own:
    /// the subject of every refusal that asks it.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::VertexOnFace | Self::VertexOnCurvedFace | Self::VertexOnCoveredFace => {
                "whether a vertex of one solid lies on a face of the other"
            }
            Self::VertexOnSection => {
                "whether a vertex of one solid on the plane of a face of the other lies on the \
                 section that plane cuts in a face at the vertex"
            }
            Self::EdgeOnPlane => {
                "whether an edge of one solid lies in, grazes or misses the plane of a face \
                 of the other"
            }
            Self::EdgeOnCurvedFace => {
                "whether an edge of one solid clears a curved face of the other or lies on it"
            }
            Self::ArcOnCoveredFace => {
                "whether an arc of one solid lies on a curved face of the other or clears it"
            }
            Self::SectorSide => "which side of a face of the other solid a corner's edge leaves on",
            Self::TangentSide => {
                "which way a face of one solid curves away from a face of the other that it \
                 touches"
            }
            Self::Sectors => "how two corners of the two solids overlap where they meet",
            Self::CornerCrossing => {
                "whether a face of each solid crosses the other where their corners meet"
            }
            Self::CornerBound => {
                "whether a corner of one solid lying on a face of the other leaves its plane"
            }
            Self::EdgeOnEdge => "whether an edge of one solid runs along an edge of the other",
            Self::FlankSense | Self::CurvedFlankSense => {
                "whether faces of the two solids along an edge they share overlap or only touch"
            }
            Self::TangentLocus => "where two faces of the two solids touch tangentially",
            Self::Rim => "whether a face of each solid ends on one circle",
            Self::RimEdge => {
                "whether an edge of one of the two faces meets the circle they both end on"
            }
            Self::Contact => "whether a recorded contact holds along its witness",
            Self::Section => "where the surfaces of a face of each solid meet",
            Self::Join => "how the sections' ends pair up where the two solids meet",
        }
    }

    /// Whether a declaration of `class`, where the door admits it, would
    /// change this question's verdict: the one statement
    /// [`GluedPairs::read`](super::GluedPairs::read) settles by.
    ///
    /// - [`Coincide::Sectors`]: a one-carrier pair's lump is its record's,
    ///   a `Tangent` pair's descends to the second order
    ///   (`sectors::tangent_lump`), and a `Junction` pair's reads its rim
    ///   bound on and every other bound outside the other operand, on the
    ///   junction's certificate (`sectors::junction_lump`).
    ///
    /// Every other question refuses a declared pair as it refuses an
    /// undeclared one, or meets no declaration its door verifies.
    #[must_use]
    pub const fn settled_by(self, class: GlueClass) -> bool {
        use GlueClass::{Continuation, Junction, Rest, Tangent};
        match (self, class) {
            (Self::Sectors, Rest | Tangent | Continuation | Junction) => true,
            (
                Self::VertexOnFace
                | Self::VertexOnSection
                | Self::VertexOnCurvedFace
                | Self::VertexOnCoveredFace
                | Self::EdgeOnPlane
                | Self::EdgeOnCurvedFace
                | Self::ArcOnCoveredFace
                | Self::SectorSide
                | Self::TangentSide
                | Self::CornerCrossing
                | Self::CornerBound
                | Self::EdgeOnEdge
                | Self::FlankSense
                | Self::CurvedFlankSense
                | Self::TangentLocus
                | Self::Rim
                | Self::RimEdge
                | Self::Contact
                | Self::Section
                | Self::Join,
                Rest | Tangent | Continuation | Junction,
            ) => false,
        }
    }

    /// The question's ending where no declaration settles it: its lever,
    /// and, on a side its pass set holds a nonzero sign of, the tolerance
    /// an in-band margin gives.
    const fn ending(self) -> Ending {
        match self {
            Self::Rim => Ending::Lever(RIM_LEVER),
            Self::RimEdge => Ending::Lever(RIM_EDGE_LEVER),
            Self::VertexOnFace | Self::VertexOnSection => Ending::Lever(proximity_lever!()),
            Self::EdgeOnPlane | Self::SectorSide | Self::Sectors | Self::Join => {
                Ending::Sized(proximity(SizedPass::AnySign))
            }
            // The two edges' directions' cross, a norm levered at the
            // arm: collinear passes, and so does a clear angle.
            Self::EdgeOnEdge => Ending::Sized(proximity(SizedPass::NonNegative)),
            Self::CornerCrossing => Ending::Sized(CORNER_CROSSING),
            Self::CornerBound => Ending::Sized(CORNER_BOUND),
            Self::EdgeOnCurvedFace | Self::VertexOnCurvedFace => Ending::Sized(CURVED_CLEARANCE),
            Self::VertexOnCoveredFace => Ending::Lever(COVERED_VERTEX_LEVER),
            Self::ArcOnCoveredFace => Ending::Lever(COVERED_ARC_LEVER),
            Self::TangentSide => Ending::Sized(TANGENT_SIDE),
            Self::FlankSense => Ending::Sized(FLANK_SENSE),
            Self::CurvedFlankSense => Ending::Lever(CURVED_FLANK_LEVER),
            Self::TangentLocus => Ending::Lever(TANGENT_LOCUS_LEVER),
            Self::Contact | Self::Section => Ending::Lever(proximity_lever!()),
        }
    }

    /// The question's ending where a declaration read ahead of it would
    /// settle it: the declaration, then the question's own ending.
    const fn settled(self) -> Ending {
        match self {
            Self::Sectors => Ending::Sized(SizedDecision {
                lever: proximity_lever!(),
                ..proximity(SizedPass::AnySign)
            }),
            // No declaration settles these (`settled_by`), so no read
            // settles them either: their own ending.
            Self::VertexOnFace
            | Self::VertexOnSection
            | Self::VertexOnCurvedFace
            | Self::VertexOnCoveredFace
            | Self::EdgeOnPlane
            | Self::EdgeOnCurvedFace
            | Self::ArcOnCoveredFace
            | Self::SectorSide
            | Self::TangentSide
            | Self::CornerCrossing
            | Self::CornerBound
            | Self::EdgeOnEdge
            | Self::FlankSense
            | Self::CurvedFlankSense
            | Self::TangentLocus
            | Self::Rim
            | Self::RimEdge
            | Self::Contact
            | Self::Section
            | Self::Join => self.ending(),
        }
    }
}

/// **A same-direction parallelism reading** ([`super::sectors::parallel_same_as`]):
/// the name its levered sine is decided under. Each reading's one home:
/// the sites that read it pass it, and [`super::decision_words`] states
/// its words, its question's.
#[derive(Clone, Copy, Debug)]
pub(super) struct Parallelism {
    pub predicate: super::sectors::SectorPairRead,
}

/// Two bound directions of one vertex's sectors, read along one ray.
pub(super) const BOUNDS_PARALLEL: Parallelism = Parallelism {
    predicate: crate::boolean::sectors::SectorPairRead::BoundsParallel,
};

/// Two directions mentioned at one site, read along one ray: an edge of
/// one solid along an edge of the other.
pub(super) const RAY_COLLINEAR: Parallelism = Parallelism {
    predicate: crate::boolean::sectors::SectorPairRead::EdgesCollinear,
};

/// Every [`Parallelism`] reading.
pub(super) const PARALLELISMS: [Parallelism; 2] = [BOUNDS_PARALLEL, RAY_COLLINEAR];

/// A coincidence whose geometry lever is to make the parts clearly meet
/// or clearly stand apart, passing on `passes`: an in-band gap on a side
/// it passes on is a size a smaller tolerance decides.
const fn proximity(passes: SizedPass) -> SizedDecision {
    SizedDecision {
        lever: proximity_lever!(),
        size: "gap",
        passes,
        side: RefusedSide::Lever,
        no_size: None,
    }
}

/// Two plane faces meeting at a corner ([`Coincide::CornerCrossing`]):
/// only a definite tilt between them goes on, and a smaller tolerance
/// decides an in-band or Zero tilt definite.
const CORNER_CROSSING: SizedDecision = SizedDecision {
    lever: "move the parts so the two faces clearly cross at that corner",
    size: "rise",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// A corner lying on a plane face of the other solid
/// ([`Coincide::CornerBound`]): either definite side of its bound goes
/// on.
const CORNER_BOUND: SizedDecision = SizedDecision {
    lever: "move the parts so the corner's edges clearly leave the other face's plane",
    size: "rise",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Where two faces touch tangentially ([`Coincide::TangentLocus`]): a
/// clear line, or clearly none, goes on.
const TANGENT_LOCUS_LEVER: &str =
    "move the parts so the two faces clearly touch along one line, or clearly do not";

/// Whether the faces of a pair end on one circle ([`Coincide::Rim`]):
/// either clear reading goes on, so the move is to make it clear.
const RIM_LEVER: &str = "move the parts so the two faces clearly end on one circle, or clearly \
                         do not";

/// Whether an edge of a face meets the circle a pair ends on
/// ([`Coincide::RimEdge`]): either clear reading goes on.
const RIM_EDGE_LEVER: &str = "reshape the part so that edge clearly crosses the circle, or \
                              clearly stands off it";

/// A curved flank's membership tie ([`Coincide::CurvedFlankSense`]):
/// either sense goes on to the curved flank, which the Boolean cannot
/// yet meet (`CurvedBooleanUnsupported`), so the move that passes is
/// the one that takes the curved face off that edge.
const CURVED_FLANK_LEVER: &str =
    "reshape the parts so the faces along that edge are planes that only touch there";

/// A vertex against a curved face it is declared to touch
/// ([`Coincide::VertexOnCoveredFace`]): the face's implicit residual at
/// the vertex. On the face passes; clear of it passes only where the
/// arc's other end is recorded on the face, and a vertex moved clearly
/// clear of the face it is declared to touch contradicts the
/// declaration at the door, so the lever is the side the declaration
/// holds on.
const COVERED_VERTEX_LEVER: &str = "move the parts so the vertex lies clearly on that face";

/// A straight edge, or an end of one, against a curved face
/// ([`Coincide::EdgeOnCurvedFace`], [`Coincide::VertexOnCurvedFace`]).
/// Every side passes the question; a positive margin is a gap a smaller
/// tolerance decides clear, and a negative one goes on to the exact
/// wall roots, whose discriminant is the depth the edge's line reaches
/// inside the wall (`WallRoots`), the length this margin reads on the
/// other side, so a smaller tolerance is offered on both.
const CURVED_CLEARANCE: SizedDecision = proximity(SizedPass::NonZero);

/// A covered arc against the curved face it is declared to touch
/// ([`Coincide::ArcOnCoveredFace`]): passes on zero (the declared-cover
/// arm reads its ends) and positive (clear), the gap its own face's
/// declared contact says is not there: an
/// arc moved clearly clear of it contradicts the declaration, so the
/// lever is the side the declaration holds on.
const COVERED_ARC_LEVER: &str = "move the parts so the arc lies clearly on that face";

/// The second-order side of a declared-`Tangent` pair
/// ([`Coincide::TangentSide`]): the faces' relative bend over the
/// corner's arm, which passes on either side and on zero (the
/// direction rides the tangency locus).
const TANGENT_SIDE: SizedDecision = SizedDecision {
    lever: "make one face clearly curve away from the other where they touch, or make both \
            curve alike there",
    size: "difference in bend",
    passes: SizedPass::AnySign,
    side: RefusedSide::Lever,
    no_size: None,
};

/// [`BooleanDecision::LineEdges`]' lever.
const LINE_EDGES_LEVER: &str = geom_core::move_lever!(
    "so the straight edges along that line clearly \
                                stand apart"
);

/// [`BooleanDecision::PartingOrder`]'s lever.
const PARTING_ORDER_LEVER: &str = geom_core::move_lever!(
    "so the points where that edge crosses the \
                                   face's boundary, and the vertices resting on it, lie clearly \
                                   apart"
);

/// [`BooleanDecision::RiderPass`]'s lever.
const RIDER_PASS_LEVER: &str = geom_core::move_lever!(
    "so each edge lying in a face leaves a vertex \
                                 the face's loops pass more than once clearly across the face's \
                                 edges there"
);

/// [`BooleanDecision::ClosedDisc`]'s lever.
const CLOSED_DISC_LEVER: &str = geom_core::move_lever!(
    "so each closed edge lying in a face is clearly \
                                 larger than the tolerance and the face's outline lies clearly off \
                                 its plane"
);

/// [`BooleanDecision::CoincidentWedges`]' lever.
const COINCIDENT_WEDGES_LEVER: &str = geom_core::move_lever!(
    "so the faces meeting along it clearly \
                                 part there"
);

/// Whether the faces at a seam edge cross or touch tangentially
/// ([`BooleanDecision::SeamWedge`]): the sine of their angle over the
/// folded lever arm, a crease on a positive margin and a smooth join on
/// zero. The margin is a norm over a length, so no negative one is read.
pub(super) const SEAM_WEDGE: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!(
        "so the faces at that seam meet either clearly creased or clearly \
            smooth"
    ),
    size: "fold across the seam",
    passes: SizedPass::NonNegative,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Whether the faces touching along a seam curve apart or share their
/// curvature ([`BooleanDecision::SeamJet`]): the sagitta their relative
/// bend subtends over the folded lever arm, a determinate tangency on a
/// positive margin and an under-determined one on zero. The margin is a
/// magnitude, so no negative one is read.
const SEAM_JET: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!(
        "so the faces touching along that seam either clearly curve apart \
            there or clearly share their curvature"
    ),
    size: "curvature difference across the seam",
    passes: SizedPass::NonNegative,
    side: RefusedSide::Lever,
    no_size: None,
};

/// **The sense of two directions read parallel at a corner**: a
/// cosine of unit directions levered at the corner's arm, `≈ ±arm`, so
/// what it measures is the arm, and either definite sign passes. One
/// decision wherever it is read: two bound directions at a corner
/// ([`BooleanDecision::DirectionSense`]), and two flanks along a shared
/// edge ([`Coincide::FlankSense`]).
pub(in crate::boolean) const CORNER_SENSE: SizedDecision = SizedDecision {
    lever: CORNER_EDGES,
    size: "length of the corner's shorter edge",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The membership tie on plane flanks ([`Coincide::FlankSense`]): either
/// sense passes the tie, but flanks that overlap lie on one plane, which
/// the door then glues as one carrier where its margins decide them
/// one, so a smaller tolerance is offered on the side where they only
/// touch.
const FLANK_SENSE: SizedDecision = SizedDecision {
    passes: SizedPass::Negative,
    ..CORNER_SENSE
};

/// The one move that lengthens the arm a corner's reading is metered
/// over: shared by every decision whose margin, once its direction has
/// read, measures that arm ([`LeverArm`]'s corner gates,
/// [`CORNER_SENSE`], [`BooleanDecision::BisectorSide`]).
pub(in crate::boolean) const CORNER_EDGES: &str = corner_edges!();

/// **Which question the curved-extent scan asks of a sphere face**
/// ([`BooleanDecision::Sphere`]). The scan takes no declarations; each
/// question's pass set is its own, and each decided refusal ends as its
/// escalation does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub enum SphereQuestion {
    /// Whether the sphere crosses a plane face's carrier or clears it
    /// (`BooleanOpsRead::SphereExtentGap`, `r − |s|`): either definite side
    /// passes. A decided zero, a tangency, passes where the section
    /// certificate places the touch off one of the faces, and refuses
    /// with its margin otherwise. An in-band margin refuses with its
    /// margin: the certificate reads the same margin as undecided
    /// (R-tan).
    AgainstPlane,
    /// Whether two spheres stand apart (`BooleanOpsRead::SphereSphereGap`): a
    /// positive gap passes, and a negative one goes on to
    /// [`SphereQuestion::Nested`]. A decided zero, spheres touching
    /// from outside, passes where the section certificate places the
    /// touch off one of the faces, and refuses with its margin
    /// otherwise; an in-band gap refuses with its margin, as at
    /// [`SphereQuestion::AgainstPlane`].
    Apart,
    /// Whether the smaller of two overlapping spheres lies strictly
    /// inside the larger (`BooleanOpsRead::SphereSphereNested`): a positive
    /// clearance passes, and so do a negative one and a decided zero
    /// whose two spheres' faces the section certificate certifies apart.
    /// A crossing whose circle lies inside both faces cuts both
    /// spheres in, and a decided zero touching on both faces refuses
    /// (`BooleanError::SpheresMeet` is its decided refusal).
    Nested,
    /// Where the meridian cut through a sphere face's section
    /// circle meets the face's boundary (`bool_sphere_cut_*`): the
    /// meridian's placement, its roots on each boundary arc, and their
    /// order along it. Its arms pass on different sets (a root at an
    /// arc's end is a vertex of the cut, one inside it splits the arc).
    CutIn,
}

impl SphereQuestion {
    /// What the scan decides, as a clause with no colon or dash of its
    /// own.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::AgainstPlane => {
                "whether a sphere or a spheroid of one solid crosses the plane of a face of the other"
            }
            Self::Apart => "whether a sphere of each solid stands clear of the other",
            Self::Nested => "whether the smaller of two spheres lies strictly inside the larger",
            Self::CutIn => {
                "where a cut through the loop a plane cuts on a sphere or spheroid face meets that \
                 face's boundary"
            }
        }
    }

    /// The question's ending on every arm, its decided refusal's too.
    const fn ending(self) -> Ending {
        match self {
            Self::AgainstPlane => Ending::Sized(SPHERE_AGAINST_PLANE),
            Self::Apart | Self::Nested => Ending::Sized(SPHERES),
            Self::CutIn => Ending::Lever(CUT_LEVER),
        }
    }
}

/// A sphere against a plane face's carrier
/// ([`SphereQuestion::AgainstPlane`]): either definite side passes.
const SPHERE_AGAINST_PLANE: SizedDecision = SizedDecision {
    lever: "move the parts so the round face clearly crosses that plane or clearly clears it",
    size: "gap",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Two spheres of the two solids ([`SphereQuestion::Apart`],
/// [`SphereQuestion::Nested`]): a pair clearly apart or clearly nested
/// passes on the carriers, and a crossing pair passes when its faces
/// are certified apart. The scan runs only where no edge crosses a
/// face, so two sphere faces that meet there share nothing the join's
/// sphere-pair arm can run a chord along; the lever names the moves
/// that settle the carriers.
pub(in crate::boolean) const SPHERES: SizedDecision = SizedDecision {
    lever: "move the spheres so they clearly stand apart, or so one lies clearly inside the other",
    size: "clearance",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The lever of [`SphereQuestion::CutIn`]: the circle's place on the
/// face, and the plane's lean off the face's meridian through it.
const CUT_LEVER: &str = "move the parts so the plane's loop on the round face lies well away from \
                         that face's edges and poles, or turn the plane off the face's meridian \
                         through the loop";

/// The curved-extent scan's lever where its enclosures cannot certify
/// the operands (`BooleanError::FallbackExtentUnsupported`, and the
/// escape-parallel question that leads to one of its arms).
pub(in crate::boolean) const EXTENT_LEVER: &str =
    "move them so their boundaries cross, or so their curved faces stand further apart";

/// The Boolean's refusal of a loop whose turn is not read.
pub(super) fn loop_turn_refused(unread: crate::LoopTurnUnread) -> super::BooleanError {
    AskedReading::new(BooleanDecision::LoopTurn(unread.why), unread.gap).raise()
}

/// **Which of the kernel's own checks escalated**
/// ([`BooleanDecision::SelfCheck`]): each re-reads a margin an earlier
/// decision fixed, or reads a quantity that cannot honestly be negative,
/// so its definite refusal is a broken invariant and its escalation the
/// same story.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub enum SelfCheck {
    /// Whether a crossing record's two faces cross along a line
    /// (`germ_line` at `insert::germ_dir`): the pair was sent down
    /// the crossing path because this same margin read definitely
    /// positive upstream (`sectors::pair_search`'s `fan::meeting`, under
    /// `FanRead::Parallel` or `FanRead::SheetsParallel`), and a zero one is a
    /// `ClassificationInvariant`. (`vtxfac::pierce_germ_dir` reads its
    /// margin at another arm than the transition reading that sent it,
    /// so its in-band arm is the corners' overlap undecided.)
    GermLine,
    /// Whether two planes are parallel over an extent whose lever arm
    /// reads negative (`geom_brep::PlaneRung::Norm`): the parallelism
    /// margin decided a sign a norm cannot take. No caller's extent
    /// reads negative, so no declaration or move of the parts reads it.
    Normals,
    /// Which way a ring run on a curved face turns, read by a path to its
    /// chord (`chord_join::path_island_winding`).
    RingWinding,
    /// Which way a one-vertex seam edge runs against its partner
    /// (`ZipRead::Sense`, `zip::one_vertex_sense`): the two
    /// halves leave one point along one closed curve, or one arc between
    /// two rays of a node, so a tangent or a span too short to read, or
    /// a reading in band, is a degenerate seam.
    SeamSense,
}

impl SelfCheck {
    /// What the check decides, as a clause with no colon or dash of its
    /// own.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::GermLine => "whether two faces meeting at a corner cross along a line",
            Self::Normals => {
                "whether two planes are parallel over an extent whose lever arm reads negative"
            }
            Self::RingWinding => "which way a ring run of the section winds",
            Self::SeamSense => "which way a seam that closes at one vertex runs",
        }
    }
}

/// **Which gate meters a reading over a lever arm** whose arm rung
/// escalated ([`BooleanDecision::LeverArm`]): the arm is a length the
/// gate measures the reading's angle over, and it passes only on a
/// definitely positive one.
///
/// Not [`SectorRung::Arm`], though both ask whether a length at a corner
/// is positive: that rung is the corner's own shape, its angle measured
/// over its shorter edge before any other solid is read, and it shares
/// its lever with the corner's straightness rung. These gates meter a
/// reading against a face of the other solid, over the reach of the
/// bound they read, which for a curved edge is its extent rather than
/// the corner's arm, so a corner whose shape passed can still refuse
/// here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub enum LeverArm {
    /// `geom_brep::EntersRead::EntersArm` at a pierce sector's side code: the
    /// reach of the bound it reads (a curved edge's extent, or the
    /// sector's arm), quoted at the departure from the face it meters
    /// over that reach, which is what a smaller tolerance has to decide.
    SectorSide,
    /// `geom_brep::EntersRead::SectorOrder2Arm` at a declared-tangent sector pair:
    /// the sector's arm.
    SectorCurving,
    /// `geom_brep::WedgeRead::Arm` at a seam edge the result re-describes: the fold
    /// of the edge's extent and its faces' radii of curvature, quoted at
    /// the wedge it meters over that fold (`geom_brep`'s `at_wedge`).
    Seam,
    /// `geom_brep::WedgeRead::AlignmentLever` at a tangency's witness: the extent of
    /// the line two faces touch along, the lever their outward normals'
    /// alignment is metered over, which reads every pair square where the
    /// line has no length.
    TangentLocus,
}

impl LeverArm {
    /// Every gate, for the readers that pair each with its reading (the
    /// executed-offer harness's one-decision pairs, `test_support`).
    pub const ALL: [Self; 4] = [
        Self::SectorSide,
        Self::SectorCurving,
        Self::Seam,
        Self::TangentLocus,
    ];

    /// The decision the gate meters, with what its door read of the
    /// declaration: the reading whose question a smaller tolerance that
    /// decides the arm leaves, so the gate and it are one decision to a
    /// user re-running at the tolerance offered.
    #[must_use]
    pub const fn reading(self, read: DeclarationRead) -> BooleanDecision {
        match self {
            Self::SectorSide => BooleanDecision::Coincidence(Coincide::SectorSide, read),
            Self::SectorCurving => BooleanDecision::Coincidence(Coincide::TangentSide, read),
            Self::Seam => BooleanDecision::SeamWedge,
            Self::TangentLocus => BooleanDecision::Coincidence(Coincide::Contact, read),
        }
    }

    /// What the gate decides, as a clause with no colon or dash of its
    /// own.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::SectorSide => {
                "whether an edge at a corner is long enough to read which side of a face it \
                 leaves on"
            }
            Self::SectorCurving => {
                "whether a corner's edges are long enough to read which way a face curves there"
            }
            Self::Seam => concat!("whether a seam edge is ", geom_brep::dihedral_arm_clause!()),
            Self::TangentLocus => {
                "whether two faces of the two solids touch along a line long enough to read their \
                 sides"
            }
        }
    }

    /// The gate's lever and the size its arm measures.
    const fn ending(self) -> Ending {
        match self {
            Self::SectorSide => sized(CORNER_EDGES, "edge's length or rise", SizedPass::Positive),
            Self::SectorCurving => sized(CORNER_EDGES, "edge length", SizedPass::Positive),
            // The dihedral's own arm, as every door that reads it ends it.
            Self::Seam => Ending::Sized(geom_brep::DIHEDRAL_ARM),
            // A line of no length reads every pair square whatever the
            // tolerance, so none is offered.
            Self::TangentLocus => Ending::Lever(LOCUS_LENGTH_LEVER),
        }
    }
}

/// Whether an edge leaves a curved face steeply enough to read its side
/// ([`BooleanDecision::PierceCurvature`]): the margin is the edge's
/// first-order departure from the face's tangent plane less the
/// sagitta the face bends through over the same length, and a
/// definitely positive one passes. Its decided refusal
/// (`BooleanError::CurvedSectorSideUnsupported`) ends here too.
pub(in crate::boolean) const PIERCE_CURVATURE: SizedDecision = SizedDecision {
    lever: "make the edge leave the face more steeply, or make the face curve less sharply there",
    size: "departure beyond the bend",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Whether an arc that leaves a corner along a plane face bends off it
/// clearly enough to read its side ([`BooleanDecision::ConicBend`]): the
/// margin is the least lift the arc's bend gives it off the plane, less
/// the residue of its tangent's first-order reading, and a definitely
/// positive one passes. Only a circle or an ellipse can bend off more
/// sharply; a spiric arc's way through is the angle.
pub(in crate::boolean) const CONIC_BEND: SizedDecision = SizedDecision {
    lever: "tilt the arc off the face, or bend a circular or elliptic arc more sharply",
    size: "lift beyond the residue",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// How one decision's escalation ends.
#[derive(Clone, Copy)]
enum Ending {
    /// A decision on a size the user may intend.
    Sized(SizedDecision),
    /// The lever alone ([`LeverOnly`]): no margin of the decision gives
    /// a tolerance to tighten below — it passes on no length the user
    /// chose, on different sets by arm or rung, only at zero, never, or
    /// on a reading no smaller
    /// tolerance binds, as each row's own words say.
    Lever(&'static str),
    /// A decision with no size the user chose.
    Unsized(Unsized),
    /// A containment walk's decision, and how its reading stood: it ends
    /// in the decision's own lever (`ContainDecision::lever_ending`). The
    /// Boolean asks the walk of many points, and a smaller tolerance moves
    /// the others' readings into the band as it decides this one, so no
    /// margin the refusal carries binds the operation, and no tolerance is
    /// offered: the walk's one table still gives the lever.
    Placement(ContainDecision, Escalation),
    /// A census reading of the result: the census's own recourse for
    /// its finding ([`crate::CensusEscalation::recourse`]).
    Census(crate::CensusDecision),
}

impl Ending {
    /// The ending's sentence on the escalation `diag`, at the Boolean
    /// that built the geometry.
    fn recourse(self, diag: &Indeterminate) -> String {
        let arm = RefusedArm::Undecided(diag);
        match self {
            // reads-at: build — the ending is read at the Boolean that built the geometry
            Self::Sized(decision) => decision.recourse(arm, Reading::Build),
            // reads-at: build — the ending is read at the Boolean that built the geometry
            Self::Lever(lever) => LeverOnly { lever }.recourse(arm, Reading::Build),
            // reads-at: build — the ending is read at the Boolean that built the geometry
            Self::Unsized(decision) => decision.recourse(arm, Reading::Build),
            Self::Placement(decision, escalation) => decision.lever_ending(escalation, diag),
            Self::Census(decision) => crate::CensusEscalation {
                decision,
                cause: *diag,
            }
            .recourse()
            .into_owned(),
        }
    }
}

/// A corner's own shape: its arm and its straightness, the two rungs
/// of [`SectorRung`], which one move answers.
const CORNER_LEVER: &str = "reshape that corner so its edges span clearly more than the tolerance and are clearly not in line";

/// A sized decision's table row at a build, where the stored arm is
/// never read.
const fn sized(lever: &'static str, size: &'static str, passes: SizedPass) -> Ending {
    Ending::Sized(SizedDecision {
        lever,
        size,
        passes,
        side: RefusedSide::Lever,
        no_size: None,
    })
}

/// **A family of readings that each ask one question, whatever the
/// site.** An undecided one raises with `?` (`From<geom_core::Escalation<D>>`
/// for [`super::BooleanError`]), under the question its own key names.
/// A family has no such map where a reading's question also rests on what
/// the site knows (the declaration it read, the face it stands on), or
/// where a reading is never raised.
pub(super) trait OneQuestion: geom_core::decision::Decision {
    /// The question an undecided reading is raised under.
    fn question(self) -> BooleanDecision;
}

/// **A family of readings whose questions are coincidences of the two
/// solids**: which coincidence is the reading's own, and what the site
/// read of the pair's declaration ahead of it is the site's to hand over
/// ([`super::BooleanError::with_read`]). Such a family is no
/// [`OneQuestion`]: a `?` would drop the read.
pub(super) trait CoincidenceQuestion: geom_core::decision::Decision {
    /// The coincidence an undecided reading is raised under.
    fn coincidence(self) -> Coincide;
}

/// **A lower door's undecided margin the Boolean asks one coincidence
/// of**, whichever reading left it: the margin is the door's own type,
/// which only that door builds, so it is the fact the question is asked
/// on. A door the Boolean asks two questions of has no such map.
pub(super) trait MarginQuestion: core::ops::Deref<Target = Indeterminate> {
    /// The coincidence the margin is raised under.
    fn coincidence(&self) -> Coincide;
}

/// **A question and the undecided reading it is asked of**, as
/// [`BooleanError::Escalated`](super::BooleanError::Escalated) and
/// [`BooleanError::CurvedPierceEscalated`](super::BooleanError::CurvedPierceEscalated)
/// hold it. Only the maps of this module pair the two, each a total function of what a lower door or a pass
/// of the Boolean refused with, so a site that holds one can say where the
/// refusal stands and not which question it asks. The refusals of a
/// crossing reading hold their reading erased, and what fills them is the
/// code that refuses: the question follows from the variant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AskedReading {
    decision: BooleanDecision,
    diag: Indeterminate,
}

impl core::ops::Deref for AskedReading {
    type Target = Indeterminate;

    fn deref(&self) -> &Indeterminate {
        &self.diag
    }
}

impl AskedReading {
    const fn new(decision: BooleanDecision, diag: Indeterminate) -> Self {
        Self { decision, diag }
    }

    const fn on_edge(diag: Indeterminate) -> Self {
        Self::new(BooleanDecision::Crossing(CrossingDecision::OnEdge), diag)
    }

    /// How a screw's wall stands to a face ([`geom_brep::screw_stand`]).
    pub(super) const fn of_screw_stand(diag: Indeterminate) -> Self {
        Self::new(BooleanDecision::ScrewStand, diag)
    }

    /// The question.
    #[must_use]
    pub const fn decision(&self) -> BooleanDecision {
        self.decision
    }

    /// The end of an edge the question is asked of, where it names one.
    pub(super) const fn edge_end(&self) -> Option<&EndAtFace> {
        match &self.decision {
            BooleanDecision::EdgeEnd(end) => Some(end),
            _ => None,
        }
    }

    /// [`Self::edge_end`], for its keys to be read back to the operand's own.
    pub(super) const fn edge_end_mut(&mut self) -> Option<&mut EndAtFace> {
        match &mut self.decision {
            BooleanDecision::EdgeEnd(end) => Some(end),
            _ => None,
        }
    }

    /// The reading that came out in band.
    #[must_use]
    pub const fn reading(&self) -> Indeterminate {
        self.diag
    }

    /// A question and a reading paired by hand, for a row that compares or
    /// renders a refusal without running the operation that raises it.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) const fn fixture(decision: BooleanDecision, diag: Indeterminate) -> Self {
        Self::new(decision, diag)
    }

    /// The refusal, naming no edge.
    pub(super) const fn raise(self) -> super::BooleanError {
        super::BooleanError::Escalated(self)
    }

    /// The refusal, at the edge of `operand` and the other's face it was
    /// read on.
    pub(super) const fn at(
        self,
        operand: super::Operand,
        face: crate::FaceKey,
        edge: crate::EdgeKey,
    ) -> super::BooleanError {
        super::BooleanError::CurvedPierceEscalated {
            operand,
            face,
            edge,
            asked: self,
        }
    }

    /// A reading of a family that asks one question.
    pub(super) fn of<D: OneQuestion>(escalation: geom_core::Escalation<D>) -> Self {
        Self::new(escalation.decision().question(), escalation.erased())
    }

    /// A reading of a family that asks which coincidence by its reading,
    /// with what the site read of the declaration; `None` where the site
    /// takes none.
    pub(super) fn of_read<D: CoincidenceQuestion>(
        escalation: geom_core::Escalation<D>,
        read: Option<DeclarationRead>,
    ) -> Self {
        Self::new(
            BooleanDecision::Coincidence(
                escalation.decision().coincidence(),
                read.unwrap_or(DeclarationRead::Moot),
            ),
            escalation.erased(),
        )
    }

    /// A margin of a door the Boolean asks one coincidence of.
    pub(super) fn of_margin<M: MarginQuestion>(margin: M, read: DeclarationRead) -> Self {
        Self::new(
            BooleanDecision::Coincidence(margin.coincidence(), read),
            *margin,
        )
    }

    /// A crossing the storing door read in band: where it lands on its
    /// edge. `None` for every refusal with no reading.
    pub(super) const fn of_store(why: &geom_brep::curve_face::StoreRefusal) -> Option<Self> {
        use geom_brep::curve_face::StoreRefusal;
        use geom_core::solved::Unadmitted;
        match why {
            StoreRefusal::Unadmitted(Unadmitted::Undecided(diag))
            | StoreRefusal::FlatSlope(Some(diag))
            | StoreRefusal::Unbracketed(Some(diag)) => Some(Self::on_edge(*diag)),
            StoreRefusal::Unadmitted(
                Unadmitted::Off { .. } | Unadmitted::Outside { .. } | Unadmitted::Unbounded { .. },
            )
            | StoreRefusal::FlatSlope(None)
            | StoreRefusal::Unbracketed(None)
            | StoreRefusal::NoFoot
            | StoreRefusal::NotBuilt { .. }
            | StoreRefusal::Desync => None,
        }
    }

    /// A window of a spline's answer read in band, by a rung or by the
    /// method: where the crossing lands on its edge, or where the end the
    /// window turns on stands.
    pub(super) fn of_spline_window(
        why: &geom_brep::curve_face::CrossWhy,
        named: super::reduce::EdgeEnds,
    ) -> Option<Self> {
        Self::of_plane_end(why, named).or_else(|| why.diag().map(Self::on_edge))
    }

    /// An end of an edge read in the band's gap of a face: where that vertex
    /// stands, and `crossing`'s question at an end that is no vertex's.
    fn of_end(
        (named, end): (super::reduce::EdgeEnds, geom_brep::curve_pair::SpanEnd),
        diag: Indeterminate,
        crossing: BooleanDecision,
    ) -> Self {
        Self::new(
            named.at(end).map_or(crossing, BooleanDecision::EdgeEnd),
            diag,
        )
    }

    /// An end's window against a plane face, or a spline's against any: with
    /// no vertex there, where the crossing lands on its edge. `None` for a
    /// window that is no end's.
    pub(super) fn of_plane_end(
        why: &geom_brep::curve_face::CrossWhy,
        named: super::reduce::EdgeEnds,
    ) -> Option<Self> {
        Self::of_window_end(
            why,
            named,
            BooleanDecision::Crossing(CrossingDecision::OnEdge),
        )
    }

    fn of_window_end(
        why: &geom_brep::curve_face::CrossWhy,
        named: super::reduce::EdgeEnds,
        crossing: BooleanDecision,
    ) -> Option<Self> {
        use geom_brep::curve_face::CrossWhy;
        match why {
            CrossWhy::End { end, diag, .. } => Some(Self::of_end((named, *end), *diag, crossing)),
            CrossWhy::Pose(_) | CrossWhy::Method { .. } => None,
        }
    }

    /// A line's or a conic's end in the band's gap against a curved face:
    /// with no vertex there, the pair's roots. `None` for a window that is no
    /// end's.
    pub(super) fn of_wall_end(
        why: &geom_brep::curve_face::CrossWhy,
        named: super::reduce::EdgeEnds,
        (line, on): (bool, geom::SurfaceKind),
    ) -> Option<Self> {
        Self::of_window_end(why, named, roots(line, on, None))
    }

    /// A line's or a conic's method read in band against a plane: a sign,
    /// where the crossing lands on its edge; a touch, two crossings' order.
    pub(super) const fn of_plane_method(kind: geom_brep::curve_pair::MeetKind) -> Option<Self> {
        use geom_brep::curve_pair::MeetKind;
        match kind {
            MeetKind::Escalated(diag) => Some(Self::on_edge(diag)),
            MeetKind::Touch(diag) => Some(Self::new(
                BooleanDecision::Crossing(CrossingDecision::Order),
                diag,
            )),
            MeetKind::Unread(_) | MeetKind::Fault { .. } => None,
        }
    }

    /// A pose rung in band of an edge against a plane face: whether the
    /// edge lies in the plane, with what the site read of the declaration.
    pub(super) const fn of_plane_pose(
        margin: geom_brep::curve_face::PoseMargin,
        read: DeclarationRead,
    ) -> Self {
        Self::new(
            BooleanDecision::of_plane_coincidence(read),
            margin.reading(),
        )
    }

    /// A pose rung in band of an edge against a node's plane, which stands
    /// for a curved face: whether the edge lies on that face.
    pub(super) const fn of_node_plane_pose(
        margin: geom_brep::curve_face::PoseMargin,
        read: DeclarationRead,
    ) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::EdgeOnCurvedFace, read),
            margin.reading(),
        )
    }

    /// A pose rung in band of a carrier read against a face it may lie on:
    /// the edge on a plane, or on a curved face.
    pub(super) const fn of_lying_pose(
        margin: geom_brep::curve_face::PoseMargin,
        on: geom::SurfaceKind,
    ) -> Self {
        let which = match on {
            geom::SurfaceKind::Plane => Coincide::EdgeOnPlane,
            geom::SurfaceKind::Cylinder
            | geom::SurfaceKind::EllipticCylinder
            | geom::SurfaceKind::Cone
            | geom::SurfaceKind::Sphere
            | geom::SurfaceKind::Spheroid
            | geom::SurfaceKind::Torus
            | geom::SurfaceKind::Spindle
            | geom::SurfaceKind::Nurbs
            | geom::SurfaceKind::Approx => Coincide::EdgeOnCurvedFace,
        };
        Self::new(
            BooleanDecision::Coincidence(which, DeclarationRead::Moot),
            margin.reading(),
        )
    }

    /// A pose rung in band of a line or a conic against a curved face: the
    /// pair's roots, by the rung.
    pub(super) const fn of_wall_pose(
        margin: geom_brep::curve_face::PoseMargin,
        rung: geom_brep::curve_face::PoseRung,
        (line, on): (bool, geom::SurfaceKind),
    ) -> Self {
        Self::new(roots(line, on, Some(rung)), margin.reading())
    }

    /// A line's or a conic's method read in band against a curved face: the
    /// pair's roots, a sign and a touch alike.
    pub(super) const fn of_wall_method(
        kind: geom_brep::curve_pair::MeetKind,
        (line, on): (bool, geom::SurfaceKind),
    ) -> Option<Self> {
        use geom_brep::curve_pair::MeetKind;
        match kind {
            MeetKind::Escalated(diag) | MeetKind::Touch(diag) => {
                Some(Self::new(roots(line, on, None), diag))
            }
            MeetKind::Unread(_) | MeetKind::Fault { .. } => None,
        }
    }

    /// A crossing's nappe in band of a cone's apex: the line's roots against
    /// the cone, or the arc's.
    pub(super) fn of_wall_nappe(
        escalation: geom_core::Escalation<crate::ConeNappeRead>,
        line: bool,
    ) -> Self {
        Self::new(
            roots(line, geom::SurfaceKind::Cone, None),
            escalation.erased(),
        )
    }

    /// A spline crossing's nappe in band of a cone's apex: its roots against
    /// the cone.
    pub(super) fn of_spline_nappe(escalation: geom_core::Escalation<crate::ConeNappeRead>) -> Self {
        Self::new(BooleanDecision::ConeRoots, escalation.erased())
    }

    /// A crossing beside a plane face's trim, or a spline's beside any,
    /// read in band: where it lands on its edge, or where the end it turns
    /// on stands.
    pub(super) fn of_trim(
        why: super::face_reading::TrimWhy,
        named: super::reduce::EdgeEnds,
    ) -> Result<Self, super::TrimUnread> {
        use super::face_reading::TrimWhy;
        match why {
            TrimWhy::InBand(diag) => Ok(Self::on_edge(diag)),
            TrimWhy::End(end, diag) => Ok(Self::of_end(
                (named, end),
                diag,
                BooleanDecision::Crossing(CrossingDecision::OnEdge),
            )),
            TrimWhy::Unread(trim) => Err(trim),
        }
    }

    /// A line's or a conic's crossing beside a curved face's trim, read in
    /// band: its meeting with the boundary, or where the end it turns on
    /// stands.
    pub(super) fn of_wall_trim(
        why: super::face_reading::TrimWhy,
        named: super::reduce::EdgeEnds,
    ) -> Result<Self, super::TrimUnread> {
        use super::face_reading::TrimWhy;
        match why {
            TrimWhy::InBand(diag) => Ok(Self::new(BooleanDecision::BoundaryMeeting, diag)),
            TrimWhy::End(end, diag) => Ok(Self::of_end(
                (named, end),
                diag,
                BooleanDecision::BoundaryMeeting,
            )),
            TrimWhy::Unread(trim) => Err(trim),
        }
    }

    /// A line's or a spline's meeting with a spline face read in band:
    /// where it lands on its edge.
    pub(super) const fn of_spline_face(
        why: &geom_brep::curve_face::spline_face::SplineFaceRefusal,
    ) -> Option<Self> {
        use geom_brep::curve_face::spline_face::SplineFaceRefusal;
        match why {
            SplineFaceRefusal::Escalated(diag) => Some(Self::on_edge(*diag)),
            SplineFaceRefusal::Unsettled(_)
            | SplineFaceRefusal::Unread(_)
            | SplineFaceRefusal::Fault(_) => None,
        }
    }

    /// Where on an edge its touch with a glued curve is, read in band over a
    /// box ([`geom_brep::curve_pair::own_meeting`]).
    pub(super) const fn of_touch_place(diag: Indeterminate) -> Self {
        Self::on_edge(diag)
    }

    /// Two edges' meeting read in band where one is divided: where it lands
    /// on its edge, a sign and a touch alike.
    pub(super) const fn of_division(kind: geom_brep::curve_pair::MeetKind) -> Option<Self> {
        use geom_brep::curve_pair::MeetKind;
        match kind {
            MeetKind::Escalated(diag) | MeetKind::Touch(diag) => Some(Self::on_edge(diag)),
            MeetKind::Unread(_) | MeetKind::Fault { .. } => None,
        }
    }

    /// A point's place on an edge being divided, read in band: where the
    /// crossing lands on it. `None` where a spline's walk could not run.
    pub(super) fn of_division_point(refusal: &geom_brep::curve_pair::SpanRefusal) -> Option<Self> {
        refusal.refused().escalation().ok().map(Self::on_edge)
    }

    /// An edge's meeting with a curved face's boundary read in band. An
    /// edge on the face's carrier and a boundary curve are two cuts of one
    /// surface; an edge off it only meets that curve.
    pub(super) const fn of_boundary_meeting(
        kind: geom_brep::curve_pair::MeetKind,
        on_carrier: bool,
    ) -> Option<Self> {
        use geom_brep::curve_pair::MeetKind;
        let decision = if on_carrier {
            BooleanDecision::CurveMeeting
        } else {
            BooleanDecision::BoundaryMeeting
        };
        match kind {
            MeetKind::Escalated(diag) | MeetKind::Touch(diag) => Some(Self::new(decision, diag)),
            MeetKind::Unread(_) | MeetKind::Fault { .. } => None,
        }
    }

    /// Two edges that may be two halves of one cut, their meeting read in
    /// band: two cuts of one surface, a sign and a touch alike.
    pub(super) const fn of_one_cut(kind: geom_brep::curve_pair::MeetKind) -> Option<Self> {
        Self::of_boundary_meeting(kind, true)
    }

    /// Whether two such halves end together, in band: the same question,
    /// whichever reading of the meeting left it.
    pub(super) fn of_one_cuts_end(
        undecided: geom_core::Escalation<geom_brep::curve_pair::MeetRead>,
    ) -> Self {
        Self::new(BooleanDecision::CurveMeeting, undecided.erased())
    }

    /// A touch of an edge and a curved face's boundary, held until the
    /// caller's frontier stands: two cuts of the face's surface, on its
    /// carrier or not.
    pub(super) const fn of_boundary_touch(kind: geom_brep::curve_pair::MeetKind) -> Option<Self> {
        Self::of_boundary_meeting(kind, true)
    }

    /// A boundary vertex's place on an edge read in band
    /// (`BoundaryRefusal::Escalated`): where the edge's crossing lands on
    /// it. `None` for a refused meeting, which
    /// [`Self::of_boundary_meeting`] asks.
    pub(super) const fn of_boundary_vertex(
        why: &geom_brep::curve_face::BoundaryRefusal,
    ) -> Option<Self> {
        use geom_brep::curve_face::BoundaryRefusal;
        match why {
            BoundaryRefusal::Escalated(diag) => Some(Self::on_edge(*diag)),
            BoundaryRefusal::Met(_) => None,
        }
    }

    /// A containment read refused in band, under the question the door
    /// names. `None` for every refusal with no reading.
    pub(super) const fn of_contain(why: &crate::contain::ContainError) -> Option<Self> {
        use crate::contain::ContainError;
        match why {
            ContainError::Escalated {
                decision,
                escalation,
                diag,
            } => Some(Self::new(
                BooleanDecision::Containment {
                    decision: *decision,
                    escalation: *escalation,
                },
                *diag,
            )),
            ContainError::RayExhausted(_)
            | ContainError::StaleFace(_)
            | ContainError::EmptyLoop(_)
            | ContainError::LoopUnreadable(_)
            | ContainError::Curved(_)
            | ContainError::Uncrossable(_)
            | ContainError::ArcEndClearOfCorners(_) => None,
        }
    }

    /// A cone face's nappe refused in band: a containment question no door
    /// names. `None` for every refusal with no reading.
    pub(super) const fn of_face_nappe<T: geom_core::Real>(
        why: &crate::offset_nappe::NappeRefusal<T>,
    ) -> Option<Self> {
        use crate::offset_nappe::NappeRefusal;
        match why {
            NappeRefusal::Escalated(diag) => {
                Some(Self::new(BooleanDecision::CONTAINMENT_UNNAMED, *diag))
            }
            NappeRefusal::Stale | NappeRefusal::Straddles { .. } => None,
        }
    }

    /// A face's outward normal refused in band, under the normal's own
    /// decision. `None` for every refusal with no reading.
    pub(super) const fn of_normal(why: &crate::face_normal::NormalAtError) -> Option<Self> {
        use crate::face_normal::NormalAtError;
        match why {
            NormalAtError::Escalated { decision, diag } => {
                Some(Self::new(BooleanDecision::of_normal(*decision), *diag))
            }
            NormalAtError::OffSurface
            | NormalAtError::AtConeApex { .. }
            | NormalAtError::SplineCrease { .. }
            | NormalAtError::SplineIrregular { .. } => None,
        }
    }

    /// A sector's corner refused in band by a rung, under that rung.
    /// `None` for a chord that is not read.
    pub(super) const fn of_sector_rung(why: &geom_brep::sector_shape::SectorFault) -> Option<Self> {
        use geom_brep::sector_shape::SectorFault;
        match why {
            SectorFault::Rung { rung, diag } => {
                Some(Self::new(BooleanDecision::Corner(*rung), *diag))
            }
            SectorFault::NonFiniteChord | SectorFault::UnderflowedChord => None,
        }
    }

    /// A plane-identity rung in band between neighbours of one operand.
    /// `None` for a pair whose coincidence no rung of the ladder read.
    #[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
    pub(super) const fn of_carrier_eq(why: &geom_brep::CarrierEqError) -> Option<Self> {
        match why {
            geom_brep::CarrierEqError::Escalated { rung, diag } => {
                Some(Self::new(BooleanDecision::of_plane_rung(*rung), *diag))
            }
            geom_brep::CarrierEqError::Undecided { .. } => None,
        }
    }

    /// A refusal its site matched as one that holds a reading. The map of
    /// it answers for every variant, so a site and its map that part are a
    /// defect, named here.
    pub(super) const fn held(asked: Option<Self>) -> super::BooleanError {
        match asked {
            Some(asked) => asked.raise(),
            None => super::BooleanError::ClassificationInvariant {
                what: "a refusal matched as one in band holds no reading",
            },
        }
    }

    /// A covered arc's pose rung in band: whether the arc lies on the face
    /// it is declared to touch.
    pub(super) const fn of_covered_pose(
        margin: geom_brep::curve_face::PoseMargin,
        read: DeclarationRead,
    ) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::ArcOnCoveredFace, read),
            margin.reading(),
        )
    }

    /// A vertex of an arc chain read in band of the circle the chain runs
    /// on: whether the edge lies on the curved face. `None` for a walk only
    /// a spline takes.
    pub(super) fn of_chain_vertex(refusal: geom::CarrierRefusal) -> Option<Self> {
        let diag = refusal.escalation().ok()?;
        Some(Self::new(
            BooleanDecision::Coincidence(Coincide::EdgeOnCurvedFace, DeclarationRead::Moot),
            diag,
        ))
    }

    /// A junction's end read in band of the rim's circle: whether it is on
    /// it. `None` for a walk only a spline takes.
    pub(super) fn of_rim_end(refusal: geom::CarrierRefusal) -> Option<Self> {
        let diag = refusal.escalation().ok()?;
        Some(Self::new(BooleanDecision::JunctionEndOnRim, diag))
    }

    /// A split point read in band of the curve it was placed on. `None`
    /// for a walk only a spline takes.
    pub(super) fn of_split_point(refusal: geom::CarrierRefusal) -> Option<Self> {
        let diag = refusal.escalation().ok()?;
        Some(Self::new(BooleanDecision::SplitPointOnCurve, diag))
    }

    /// The wedges along a line, a lower door's margin in band.
    pub(super) fn of_line_wedges(margin: crate::census::WedgeMargin) -> Self {
        Self::new(BooleanDecision::CoincidentWedges, margin.reading())
    }

    /// Two straight edges' overlap on one line, in band: whether they lie
    /// on it, whichever of the census's readings left it.
    pub(super) const fn of_collinear(margin: &crate::census::CollinearMargin) -> Self {
        Self::new(BooleanDecision::LineEdges, margin.reading())
    }

    /// An edge its describer read in band of one of its faces. `None` for
    /// every refusal that is not that reading.
    pub(super) const fn of_off_face(why: &crate::merge_faces::DescribeRefusal) -> Option<Self> {
        use crate::merge_faces::DescribeRefusal;
        match why {
            DescribeRefusal::OffFace { diag, .. } => {
                Some(Self::new(BooleanDecision::EdgeOnFaces, *diag))
            }
            DescribeRefusal::Failed { .. }
            | DescribeRefusal::Undecided { .. }
            | DescribeRefusal::Mixed { .. } => None,
        }
    }

    /// A seam's must-carry reading undecided: its arm, its wedge or its
    /// bend. `Err` for a span no bound carries and for a kind not read yet,
    /// limits of the kernel.
    pub(super) const fn of_seam(
        escalation: &geom_brep::MustCarryEscalation,
    ) -> Result<Self, Indeterminate> {
        use geom_brep::MustCarryRung;
        let diag = escalation.diag();
        let decision = match escalation.rung() {
            MustCarryRung::Arm => {
                BooleanDecision::of_lever(LeverArm::Seam, DeclarationRead::Moot, LeverRung::Arm)
            }
            MustCarryRung::Wedge => {
                BooleanDecision::of_lever(LeverArm::Seam, DeclarationRead::Moot, LeverRung::Reading)
            }
            MustCarryRung::Bend => BooleanDecision::SeamJet,
            MustCarryRung::Span => return Err(diag),
        };
        Ok(Self::new(decision, diag))
    }

    const fn of_lever(gate: LeverArm, read: DeclarationRead, escalation: LeverEscalation) -> Self {
        Self::new(
            BooleanDecision::of_lever(gate, read, escalation.rung()),
            escalation.diag(),
        )
    }

    /// An edge's departure from a face, read over its corner's arm.
    pub(super) const fn of_departure(escalation: LeverEscalation) -> Self {
        Self::of_lever(LeverArm::SectorSide, DeclarationRead::Moot, escalation)
    }

    /// Which way a face curves from another along a corner's edge, read
    /// over the edge.
    pub(super) const fn of_curving(escalation: LeverEscalation, read: DeclarationRead) -> Self {
        Self::of_lever(LeverArm::SectorCurving, read, escalation)
    }

    /// The kept run of a glued tangency in band: the side one face curves
    /// to there. `None` for every run that is not.
    pub(super) const fn of_glued_run<T: geom_core::Real>(
        run: &super::GluedRun<T>,
        read: DeclarationRead,
    ) -> Option<Self> {
        use super::GluedRun;
        match run {
            GluedRun::InBand(diag) => Some(Self::tangent_side(*diag, read)),
            GluedRun::Sides(_) | GluedRun::NoLength | GluedRun::Unread => None,
        }
    }

    /// One side's run beside a tangent locus in band: the side one face
    /// curves to there. `None` for every arm that is not.
    pub(super) const fn of_side_arm<T: geom_core::Real>(
        arm: &super::sectors::SideArm<T>,
        read: DeclarationRead,
    ) -> Option<Self> {
        use super::sectors::SideArm;
        match arm {
            SideArm::InBand(diag) => Some(Self::tangent_side(*diag, read)),
            SideArm::Beside { .. } | SideArm::Zero | SideArm::Unread => None,
        }
    }

    const fn tangent_side(diag: Indeterminate, read: DeclarationRead) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::TangentSide, read),
            diag,
        )
    }

    /// A touch along a locus that the contact table left in band: an
    /// extent with no length is the lever's, and every other reading the
    /// contact's.
    pub(super) fn of_touch(in_band: crate::contact::TangentInBand, read: DeclarationRead) -> Self {
        use crate::contact::TangentInBand;
        let decision = match in_band {
            TangentInBand::Read(why) => {
                BooleanDecision::Coincidence(why.decision().coincidence(), read)
            }
            TangentInBand::NoLength(_) => {
                BooleanDecision::of_lever(LeverArm::TangentLocus, read, LeverRung::Arm)
            }
            TangentInBand::Lower(_) => BooleanDecision::Coincidence(Coincide::Contact, read),
        };
        Self::new(decision, in_band.diag())
    }

    /// The circle two coaxial surfaces share, its section in band: where
    /// the two faces touch.
    pub(super) fn of_coaxial_circle(
        margin: geom_brep::SectionMargin,
        read: DeclarationRead,
    ) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::TangentLocus, read),
            margin.reading(),
        )
    }

    /// A point read in band of a junction's rim: whether the two faces meet
    /// there along it. `None` for a walk only a spline takes.
    pub(super) fn of_rim_point(
        refusal: geom::CarrierRefusal,
        read: DeclarationRead,
    ) -> Option<Self> {
        let diag = refusal.escalation().ok()?;
        Some(Self::new(
            BooleanDecision::Coincidence(Coincide::Rim, read),
            diag,
        ))
    }

    /// A line through a cone's apex, the apex's place on its span read in
    /// band: where the crossing lands on its edge. `None` where the reading
    /// is an end's own, which refuses as the span's window.
    pub(super) const fn of_apex_root(gap: &geom_brep::curve_pair::RootGap) -> Option<Self> {
        use geom_brep::curve_pair::RootGap;
        match gap {
            RootGap::Root(diag) => Some(Self::on_edge(*diag)),
            RootGap::End(..) => None,
        }
    }

    /// Another reader's margin a rim's departures could not decide: whether
    /// an edge lies on the rim.
    pub(super) fn of_rim_reader(
        margin: crate::rim_wedge::ReaderMargin,
        read: DeclarationRead,
    ) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::RimEdge, read),
            margin.reading(),
        )
    }

    /// The wedge two faces make along a rim, in band.
    pub(super) fn of_rim_wedge(why: &geom_brep::WedgeEscalation, read: DeclarationRead) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::Rim, read),
            why.diag(),
        )
    }

    /// A tangent locus read in band of a face's boundary. `None` for every
    /// refusal with no reading.
    pub(super) const fn of_locus_boundary(
        why: &geom_brep::curve_face::BoundaryRefusal,
        read: DeclarationRead,
    ) -> Option<Self> {
        use geom_brep::curve_face::BoundaryRefusal;
        use geom_brep::curve_pair::MeetKind;
        match why {
            BoundaryRefusal::Escalated(diag)
            | BoundaryRefusal::Met(MeetKind::Escalated(diag) | MeetKind::Touch(diag)) => {
                Some(Self::new(
                    BooleanDecision::Coincidence(Coincide::TangentLocus, read),
                    *diag,
                ))
            }
            BoundaryRefusal::Met(MeetKind::Unread(_) | MeetKind::Fault { .. }) => None,
        }
    }

    /// Where two faces' surfaces meet, their section in band: the pose, or
    /// two cylinders' axes.
    pub(super) fn of_section(margin: &geom_brep::SectionMargin) -> Self {
        match margin.about() {
            geom_brep::SectionQuestion::AxesParallel => {
                Self::new(BooleanDecision::CylinderAxes, margin.reading())
            }
            geom_brep::SectionQuestion::Pose => Self::section(margin.reading()),
        }
    }

    const fn section(diag: Indeterminate) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::Section, DeclarationRead::Moot),
            diag,
        )
    }

    /// Where two faces' surfaces meet, their section's carry in band.
    pub(super) fn of_section_carry(margin: &geom_brep::CarryMargin) -> Self {
        Self::section(margin.reading())
    }

    /// Where two faces' surfaces meet, a point read in band of it.
    pub(super) fn of_section_site(margin: &geom_brep::SiteMargin) -> Self {
        Self::section(margin.reading())
    }

    /// How two sections' ends pair up, a foot on the section in band.
    pub(super) fn of_join_site(margin: &geom_brep::SiteMargin) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::Join, DeclarationRead::Moot),
            margin.reading(),
        )
    }

    /// Which way a germ leaves a cone's apex node, in band.
    pub(super) fn of_apex_node(margin: &geom_brep::SiteMargin) -> Self {
        Self::sectors(margin.reading())
    }

    const fn sectors(diag: Indeterminate) -> Self {
        Self::new(
            BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot),
            diag,
        )
    }

    /// Two germs tied along one tangent, their order in band. `None` for a
    /// germ whose bend does not read.
    pub(super) fn of_tied_germs(why: &geom_brep::TiedGermsError) -> Option<Self> {
        match why {
            geom_brep::TiedGermsError::Lever(escalation) => Some(Self::sectors(escalation.diag())),
            geom_brep::TiedGermsError::Singular => None,
        }
    }

    /// The ruling a plane through a cone's apex cuts in a corner, in band.
    /// `None` where the table and the walk disagree.
    pub(super) const fn of_apex_ruling(why: &crate::chord_join::ApexRulingFault) -> Option<Self> {
        use crate::chord_join::ApexRulingFault;
        match why {
            ApexRulingFault::Escalated(diag) => Some(Self::sectors(*diag)),
            ApexRulingFault::Disagrees(_) => None,
        }
    }

    /// A plane's section through a cone's apex, in band, where two corners
    /// meet there. `None` for a refusal that is not the section's margin.
    pub(super) const fn of_apex_section(why: &crate::chord_join::JoinError) -> Option<Self> {
        match why {
            crate::chord_join::JoinError::Escalated { diag, .. } => Some(Self::sectors(*diag)),
            _ => None,
        }
    }

    /// A chord's end in band of its face's plane: the result's edge on its
    /// faces. `None` for every refusal that is the join's own.
    pub(super) const fn of_section_end(why: &crate::chord_join::JoinError) -> Option<Self> {
        match why {
            crate::chord_join::JoinError::SectionEndEscalated {
                reading: crate::chord_join::SectionEndReading::OnPlane,
                diag,
                ..
            } => Some(Self::new(BooleanDecision::EdgeOnFaces, *diag)),
            _ => None,
        }
    }

    /// A ring run's winding in band: the kernel's own check.
    pub(super) const fn of_ring_run(margin: &crate::chord_join::WindingMargin) -> Self {
        Self::new(
            BooleanDecision::SelfCheck(SelfCheck::RingWinding),
            margin.reading(),
        )
    }

    /// A cut-in's section in band.
    pub(super) fn of_cut_in_section(margin: &geom_brep::SectionMargin) -> Self {
        Self::cut_in(margin.reading())
    }

    /// A cut-in's section, its carry in band.
    pub(super) fn of_cut_in_carry(margin: &geom_brep::CarryMargin) -> Self {
        Self::cut_in(margin.reading())
    }

    const fn cut_in(diag: Indeterminate) -> Self {
        Self::new(BooleanDecision::Sphere(super::SphereQuestion::CutIn), diag)
    }

    /// A cut-in's meridian, its sphere's seam in band. `None` for a
    /// meridian that is a point.
    pub(super) const fn of_cut_in_seam(
        why: &geom_brep::curve_pair::on_surface::FamilyRefusal,
    ) -> Option<Self> {
        use geom_brep::curve_pair::on_surface::FamilyRefusal;
        match why {
            FamilyRefusal::Escalated { diag, .. } => Some(Self::cut_in(*diag)),
            FamilyRefusal::NoSuchFamily(_)
            | FamilyRefusal::PointCircle { .. }
            | FamilyRefusal::NoFrame { .. }
            | FamilyRefusal::Size { .. } => None,
        }
    }

    /// Which half of a cut-in's meridian a point is on, in band: the
    /// reading `OnSurface`'s section leaves, which it holds erased.
    pub(super) const fn of_cut_in_half(diag: Indeterminate) -> Self {
        Self::cut_in(diag)
    }

    /// A boundary arc's crossing of a cut-in's meridian plane, a window of
    /// it in band. `None` for a window no margin reads.
    pub(super) const fn of_cut_in_crossing(why: &geom_brep::curve_face::CrossWhy) -> Option<Self> {
        use geom_brep::curve_face::{CrossWhy, PoseRefusal};
        use geom_brep::curve_pair::MeetFault;
        match why {
            CrossWhy::Pose(PoseRefusal::InBand { diag, .. }) => Some(Self::cut_in(diag.reading())),
            CrossWhy::Method {
                fault: MeetFault::Escalated(diag) | MeetFault::Touch(diag),
                ..
            }
            | CrossWhy::End { diag, .. } => Some(Self::cut_in(*diag)),
            CrossWhy::Pose(
                PoseRefusal::Meter { .. }
                | PoseRefusal::Unbuilt(_)
                | PoseRefusal::KernelLimit(_)
                | PoseRefusal::Fault(_),
            )
            | CrossWhy::Method {
                fault:
                    MeetFault::Unsettled(_)
                    | MeetFault::Unwalked(_)
                    | MeetFault::Unsupported { .. }
                    | MeetFault::SurfaceUnread { .. }
                    | MeetFault::Contradiction { .. }
                    | MeetFault::Desync,
                ..
            } => None,
        }
    }

    /// The seam of a cut-in's arc, its direction in band. `None` for one
    /// with no direction.
    pub(super) const fn of_cut_in_arc(why: &geom_core::UnitVec3Error) -> Option<Self> {
        use geom_core::UnitVec3Error;
        match why {
            UnitVec3Error::Escalated(diag) => Some(Self::cut_in(*diag)),
            UnitVec3Error::Degenerate
            | UnitVec3Error::NonFiniteLength
            | UnitVec3Error::UnderflowedLength => None,
        }
    }

    /// A piece of a cut sphere face read in band of the cut. `None` for
    /// every refusal with no reading.
    pub(super) const fn of_cut_in_piece(
        why: &crate::solid_contain::PointInSolidError,
    ) -> Option<Self> {
        match why {
            crate::solid_contain::PointInSolidError::Escalated { diag, .. } => {
                Some(Self::cut_in(*diag))
            }
            _ => None,
        }
    }

    /// A piece of a cut sphere face, its region's walk in band of the cut.
    /// `None` for every refusal with no reading.
    pub(super) const fn of_cut_in_region(why: &crate::region::RegionRefusal) -> Option<Self> {
        use crate::region::RegionRefusal;
        match why {
            RegionRefusal::Escalated(diag) => Some(Self::cut_in(*diag)),
            RegionRefusal::RayExhausted
            | RegionRefusal::WoundPastPeriod
            | RegionRefusal::Unreadable(_)
            | RegionRefusal::CrossingUnread { .. } => None,
        }
    }

    /// A vertex of a cut sphere face's boundary, in band of a pole of its
    /// chart as the cut is closed (`slit::at_a_pole`).
    pub(super) const fn of_cut_at_a_pole(diag: Indeterminate) -> Self {
        Self::cut_in(diag)
    }

    /// A hole of a sphere face, its side of the cut read in band
    /// ([`crate::chord_join::ChordJoiner::home_after_cut`]). `None` for every
    /// refusal with no reading.
    pub(super) const fn of_cut_in_hole(why: &crate::chord_join::JoinError) -> Option<Self> {
        match why {
            crate::chord_join::JoinError::Escalated { diag, .. } => Some(Self::cut_in(*diag)),
            _ => None,
        }
    }

    /// A corner whose bound ties with the plane of the other solid's face,
    /// of a pair the glue door did not glue: whatever made the tie
    /// ([`crate::bound_side::TiedBy`]) is refused as the reading that left
    /// no side.
    pub(super) fn of_corner_tie(on: super::sectors::OnReading, band: Band) -> Self {
        use crate::bound_side::{Hidden, TiedBy};
        let diag = match on.by {
            TiedBy::Slack(Hidden::Moved(diag)) => diag,
            TiedBy::Slack(Hidden::Across { lower, upper }) => geom_core::k_stats::straddle(
                super::BooleanSiteRead::CornerSideSlackStraddle,
                lower,
                upper,
                band,
            )
            .erased(),
            TiedBy::Band | TiedBy::Charge => geom_core::k_stats::gate_rejection(
                geom_core::Handed(on.predicate),
                on.decided,
                band,
                SizedPass::NonZero,
            ),
        };
        Self::new(
            BooleanDecision::Coincidence(Coincide::CornerBound, DeclarationRead::Moot),
            diag,
        )
    }

    /// A bisector read On between two bounds on one side, refused as the
    /// gate that asks for the sign it lacks: the nonzero gate where the band
    /// decided a zero, and the gate that admits only a zero where a slack
    /// made the tie.
    pub(super) fn of_bisector(on: super::sectors::OnReading, band: Band) -> Self {
        let passes = match on.decided.sign {
            geom_core::Sign::Zero => SizedPass::NonZero,
            _ => SizedPass::Zero,
        };
        Self::new(
            BooleanDecision::BisectorSide,
            geom_core::k_stats::gate_rejection(
                geom_core::Handed(on.predicate),
                on.decided,
                band,
                passes,
            ),
        )
    }

    /// A vertex's corner bound in band of the plane a section is cut in
    /// (`VertexRefusal::Side`). `None` for every other refusal, which the
    /// site raises by its own.
    pub(super) const fn of_section_bound<N: geom_core::Decision>(
        why: &crate::vertex_section::VertexRefusal<N>,
    ) -> Option<Self> {
        use crate::vertex_section::VertexRefusal;
        match why {
            VertexRefusal::Side {
                why: crate::bound_side::Unread::InBand(diag),
                ..
            } => Some(Self::new(
                BooleanDecision::Coincidence(Coincide::SectorSide, DeclarationRead::Moot),
                *diag,
            )),
            VertexRefusal::Side {
                why: crate::bound_side::Unread::EndsOff(_),
                ..
            }
            | VertexRefusal::Offset(_)
            | VertexRefusal::Section(_)
            | VertexRefusal::Tangent { .. }
            | VertexRefusal::TangencyUndecided(_)
            | VertexRefusal::Reach { .. }
            | VertexRefusal::Walk(_)
            | VertexRefusal::Star(_)
            | VertexRefusal::Plane(_) => None,
        }
    }

    /// The census's refusal of a finished result, under its own decision.
    pub(super) const fn of_census(escalation: crate::CensusEscalation) -> Self {
        Self::new(
            BooleanDecision::Census(escalation.decision),
            escalation.cause,
        )
    }

    /// A line cone's reading in band: its representative on a flank's
    /// plane asks the two flanks' sense, plane or curved, with what the
    /// site read of their pair; its side of a sheet, that side; the parity
    /// arc, how the corners overlap. `None` for a cone with no reading in
    /// band ([`crate::link::Unread::escalation_as`]).
    pub(super) fn of_line_cone<V: geom_core::Decide>(
        cause: &crate::link::Unread<V>,
        band: Band,
        flanks: Option<(Flanks, DeclarationRead)>,
    ) -> Option<Self> {
        use crate::link::Unread;
        let decision = match (cause, flanks) {
            (Unread::Place { .. }, Some((flanks, read))) => {
                BooleanDecision::Coincidence(flanks.sense(), read)
            }
            (Unread::Place { .. }, None) | (Unread::Side { .. }, _) => {
                BooleanDecision::Coincidence(Coincide::SectorSide, DeclarationRead::Moot)
            }
            (Unread::Arc { .. }, _) => {
                BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot)
            }
            (Unread::NoReference | Unread::ReferenceInBand, _) => return None,
        };
        cause
            .escalation_as(band)
            .map(|diag| Self::new(decision, diag))
    }

    /// A line cone's reading of a sheet whose glued touch does not decide
    /// it, in band: the side one face curves to there. `None` as for
    /// [`Self::of_line_cone`].
    pub(super) fn of_abstained<V: geom_core::Decide>(
        cause: &crate::link::Unread<V>,
        band: Band,
        read: DeclarationRead,
    ) -> Option<Self> {
        cause
            .escalation_as(band)
            .map(|diag| Self::tangent_side(diag, read))
    }

    /// A junction's end-root door read in band: which side of its rim the
    /// edge leaves by. `None` for a refusal with no reading.
    pub(super) const fn of_end_root(
        why: &geom_brep::curve_face::end_root::EndRootRefusal,
    ) -> Option<Self> {
        use geom_brep::curve_face::end_root::EndRootRefusal;
        match why {
            EndRootRefusal::Order(diag)
            | EndRootRefusal::Spread(Some(diag))
            | EndRootRefusal::Window(Some(diag)) => {
                Some(Self::new(BooleanDecision::JunctionEndOrder, *diag))
            }
            EndRootRefusal::LiesOn
            | EndRootRefusal::NoLane
            | EndRootRefusal::Spread(None)
            | EndRootRefusal::Window(None) => None,
        }
    }
}

/// **Two flanks along a shared edge**, one of each solid: both plane, or
/// one curved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Flanks {
    /// Both faces are planes.
    Plane,
    /// One is curved.
    Curved,
}

impl Flanks {
    /// The coincidence their sense is asked under, and their pair's
    /// declaration looked up by.
    pub(super) const fn sense(self) -> Coincide {
        match self {
            Self::Plane => Coincide::FlankSense,
            Self::Curved => Coincide::CurvedFlankSense,
        }
    }
}

/// The roots question of a line or a conic against a surface. A wall's
/// parallel rung is the wall's own.
const fn roots(
    line: bool,
    on: geom::SurfaceKind,
    rung: Option<geom_brep::curve_face::PoseRung>,
) -> BooleanDecision {
    use geom::SurfaceKind;
    use geom_brep::curve_face::PoseRung;
    match (line, on) {
        (true, SurfaceKind::Cylinder | SurfaceKind::EllipticCylinder) => {
            BooleanDecision::WallRoots(if matches!(rung, Some(PoseRung::AxisParallel)) {
                WallRung::AxisParallel
            } else {
                WallRung::Discriminant
            })
        }
        (true, SurfaceKind::Sphere) => BooleanDecision::SphereRoots,
        (true, SurfaceKind::Spheroid) => BooleanDecision::SpheroidRoots,
        (true, SurfaceKind::Torus) => BooleanDecision::TorusRoots,
        (true, SurfaceKind::Cone) => BooleanDecision::ConeRoots,
        (false, SurfaceKind::Sphere) => BooleanDecision::ArcSphereRoots,
        (false, SurfaceKind::Cylinder | SurfaceKind::EllipticCylinder) => {
            BooleanDecision::ArcCylinderRoots
        }
        (false, SurfaceKind::Spheroid) => BooleanDecision::ArcSpheroidRoots,
        (false, SurfaceKind::Torus) => BooleanDecision::ArcTorusRoots,
        (false, SurfaceKind::Cone) => BooleanDecision::ArcConeRoots,
        // No closed form's roots: the question without a kind's name.
        (
            _,
            SurfaceKind::Plane | SurfaceKind::Spindle | SurfaceKind::Nurbs | SurfaceKind::Approx,
        ) => BooleanDecision::CurveMeeting,
    }
}

impl MarginQuestion for geom_brep::LocusMargin {
    fn coincidence(&self) -> Coincide {
        Coincide::TangentLocus
    }
}

impl BooleanDecision {
    /// The decision a pierce point's face normal escalated on.
    pub(in crate::boolean) const fn of_normal(decision: NormalDecision) -> Self {
        match decision {
            NormalDecision::OnSurface => Self::PierceOnFace,
        }
    }

    /// The decision a plane-identity rung escalated on, between
    /// neighbours of one operand (F7, the plane ladder's one door that
    /// refuses on it): both rungs ask the maximal-faces question. A norm
    /// read definitely negative is a negative lever arm, the kernel's
    /// own defect, which no move of the parts reads.
    #[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
    pub(in crate::boolean) const fn of_plane_rung(rung: PlaneRung) -> Self {
        match rung {
            PlaneRung::Norm => Self::SelfCheck(SelfCheck::Normals),
            rung => Self::Neighbours(rung),
        }
    }

    /// The decision the planar lane escalates an edge's coincidence with a
    /// face's plane on (a pose rung read in band against the plane: a
    /// straight edge running along it, a curved one's plane parallel to it
    /// at an offset in band or its belly grazing it), with what the door read
    /// of the declaration ahead of it.
    pub(in crate::boolean) const fn of_plane_coincidence(read: DeclarationRead) -> Self {
        Self::Coincidence(Coincide::EdgeOnPlane, read)
    }

    /// The decision a lever-armed reading escalated on at `gate`: its arm
    /// rung is the gate's own length, and its reading is the decision the
    /// gate meters ([`LeverArm::reading`]), with what its door read of the
    /// declaration.
    pub(in crate::boolean) const fn of_lever(
        gate: LeverArm,
        read: DeclarationRead,
        rung: LeverRung,
    ) -> Self {
        match rung {
            LeverRung::Arm => Self::LeverArm(gate),
            LeverRung::Reading => gate.reading(read),
        }
    }

    /// A containment escalation that names no rung of the walk.
    pub(in crate::boolean) const CONTAINMENT_UNNAMED: Self = Self::Containment {
        decision: None,
        escalation: Escalation::Margin,
    };

    /// What the decision decides, as a clause with no colon or dash of
    /// its own.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Coincidence(which, _) => which.subject(),
            Self::Neighbours(_) => "whether two neighbouring faces of one operand lie on one plane",
            Self::Corner(rung) => rung.subject(),
            Self::PierceOnFace => {
                "whether a point lies on a curved face, so the face's normal can be read there"
            }
            Self::Containment { .. } => {
                "whether a point lies inside a face, on its boundary, or outside it"
            }
            Self::Crossing(decision) => decision.subject(),
            Self::EdgeEnd(end) => end.question().subject(),
            Self::VertexOnVertex => "whether two vertices coincide",
            Self::SplitPointOnCurve => "whether a split point lies on the curve it was placed on",
            Self::LoopTurn(why) => why.subject(),
            Self::LeverArm(gate) => gate.subject(),
            Self::WallRoots(WallRung::AxisParallel) => {
                "whether an edge runs parallel to a cylinder's axis"
            }
            Self::WallRoots(WallRung::Discriminant) => {
                "whether an edge crosses a cylinder wall, grazes it or misses it"
            }
            Self::CylinderAxes => CYLINDER_AXES_PARALLEL,
            Self::ScrewStand => SCREW_STAND,
            Self::TorusRoots => "how many times an edge crosses a torus",
            Self::ArcTorusRoots => "how many times an arc crosses a torus",
            Self::CurveMeeting => CURVE_MEETING,
            Self::BoundaryMeeting => BOUNDARY_MEETING,
            Self::SphereRoots => "whether an edge crosses a sphere, grazes it or misses it",
            Self::ArcSphereRoots => "whether an arc crosses a sphere, grazes it or misses it",
            Self::SpheroidRoots => "whether an edge crosses a spheroid, grazes it or misses it",
            Self::ArcSpheroidRoots => "whether an arc crosses a spheroid, grazes it or misses it",
            Self::ArcCylinderRoots => {
                "whether an arc crosses a cylinder wall, grazes it or misses it"
            }
            Self::JunctionEndOrder => {
                "how an edge ending on a smooth seam's rim parts from the other face's surface \
                 past that end"
            }
            Self::JunctionEndOnRim => {
                "whether an edge ends on the rim where its face joins the other smoothly"
            }
            Self::JunctionEndSide => {
                "whether an edge leaving a smooth seam's rim leaves it steeply enough to stay off \
                 the other face"
            }
            Self::ConeRoots => "whether an edge crosses a cone, grazes it or misses it",
            Self::ArcConeRoots => "whether an arc crosses a cone, grazes it or misses it",
            Self::PierceCurvature => {
                "whether an edge leaves a curved face steeply enough against its bend to read \
                 which side it goes"
            }
            Self::ConicBend => {
                "whether an arc leaving a corner along a face bends off it clearly enough to read \
                 which side it goes"
            }
            Self::DirectionSense => {
                "whether two parallel directions at a corner point the same way or opposite ways"
            }
            Self::BisectorSide => "which side of a face a corner's bisector leaves on",
            Self::SeamWedge => {
                "whether the two faces at a seam edge cross there or touch tangentially"
            }
            Self::SeamJet => {
                "whether the two faces touching along a seam edge curve apart there or share \
                 their curvature"
            }
            Self::LineEdges => "whether two straight edges lie on one line along a length",
            Self::PartingOrder => {
                "the order of the points an edge running past a face is divided at"
            }
            Self::ClosedDisc => {
                "which side of a closed edge lying in a face the disc it bounds lies on"
            }
            Self::RiderPass => {
                "which pass of a face's loops through a vertex an edge lying in the face leaves into"
            }
            Self::CoincidentWedges => {
                "whether the material that the result's edges along one line or curve bound overlaps \
                 there"
            }
            Self::EdgeOnFaces => {
                crate::merge_faces::edge_on_faces_subject!("an edge of the result")
            }
            Self::Sphere(question) => question.subject(),
            Self::SelfCheck(check) => check.subject(),
            Self::Census(decision) => decision.subject(),
        }
    }

    /// How the decision's escalation ends: from what it passes on. A
    /// coincidence a declaration read ahead would settle ends in the
    /// declaration first ([`Coincide::settled`]), on a margin it could
    /// read; a poisoned one no declaration reads, and a read the lookup
    /// minted for another question settles nothing here, so each ends as
    /// the question does unsettled.
    fn ending(self, diag: &Indeterminate) -> Ending {
        match self {
            Self::Coincidence(which, DeclarationRead::Settles(settling))
                if settling.question == which && !diag.margin.is_invalid() =>
            {
                which.settled()
            }
            // Overlapping plane flanks lie on one plane, which the door
            // then asks to be one face: a declared one-carrier pair's
            // (`Rest` or a continuation) is the one face it verified, so
            // both senses pass there.
            Self::Coincidence(
                Coincide::FlankSense,
                DeclarationRead::Spent(GlueClass::Rest | GlueClass::Continuation),
            ) => Ending::Sized(CORNER_SENSE),
            Self::Coincidence(which, _) => which.ending(),
            // The ladder's angle rung, which the gate no longer asks: it
            // reads a bend by the claims over each face's region, which
            // answer one plane, two, or in band, and in band is
            // `CoplanarNeighbours`, offered on the claims' own margin. So
            // no tolerance is offered on this arm.
            Self::Neighbours(PlaneRung::Parallel) => Ending::Lever(NEIGHBOUR_LEVER),
            // Asked only once the angle read flat over the extent; either
            // definite orientation then leaves the faces coplanar, which
            // the gate refuses, so no sign of this margin passes and no
            // tolerance decides it passing.
            Self::Neighbours(PlaneRung::Orientation) => Ending::Lever(NEIGHBOUR_LEVER),
            // A norm read negative, which `of_plane_rung` routes to the
            // kernel's own check at every door.
            Self::Neighbours(PlaneRung::Norm) => Ending::Unsized(Unsized::Defect),
            // The arm passes on a positive length.
            Self::Corner(SectorRung::Arm) => {
                sized(CORNER_LEVER, "edge length", SizedPass::Positive)
            }
            // The margin is cos θ levered by the shorter edge: that
            // edge's projection onto the other, a length. A straight
            // corner passes on a negative one (`sector_shape` gates it with
            // `decide_negative`); a sector bounded twice by
            // one edge passes on any definite one.
            Self::Corner(SectorRung::Straight { full_circle }) => sized(
                CORNER_LEVER,
                "projection of one of the corner's edges onto the other",
                if full_circle {
                    SizedPass::AnySign
                } else {
                    SizedPass::Negative
                },
            ),
            // Each passes only at zero, and its definite sibling (a
            // point definitely off) is a broken classification
            // invariant.
            Self::PierceOnFace | Self::SplitPointOnCurve => Ending::Unsized(Unsized::Defect),
            // The walk's decision ends as it gives itself, the one table
            // every containment refusal reads (`contain::placement_ending`).
            Self::Containment {
                decision: Some(decision),
                escalation,
            } => Ending::Placement(decision, escalation),
            // The escalation does not carry which rung refused, and the
            // rungs pass on different sets (the carrier rung is a residual
            // where the caller placed the point on the surface; the period
            // rung refuses a negative margin), so no one margin gives a
            // tolerance to tighten below.
            Self::Containment { decision: None, .. } => {
                Ending::Lever(crate::boolean::placement_lever(None))
            }
            Self::Crossing(decision) => Ending::Sized(decision.sized()),
            Self::EdgeEnd(end) => end.question().ending(),
            // Both definite verdicts pass (the vertices meet, or lie
            // apart); a negative distance is not a verdict.
            Self::VertexOnVertex => sized(
                "move the parts so their vertices clearly meet or lie clearly apart",
                "distance between the vertices",
                SizedPass::NonNegative,
            ),
            // A smaller tolerance reads this loop and may bring another
            // reading of the operation into the band.
            Self::LoopTurn(crate::LoopTurnWhy::Together(_)) => {
                Ending::Lever(crate::loop_winding::turn::TURN_GAP.lever)
            }
            Self::LoopTurn(crate::LoopTurnWhy::Thin) => {
                Ending::Lever(crate::loop_winding::turn::THIN_LEVER)
            }
            // The operation built the loop.
            Self::LoopTurn(crate::LoopTurnWhy::Crosses) => Ending::Unsized(Unsized::Defect),
            // The arm passes on a positive length, and a zero-band one
            // is a size a smaller tolerance decides positive
            // (`geom_brep::enters`'s arm gate carries its margin).
            Self::LeverArm(gate) => gate.ending(),
            // The margin is the edge's drift off its distance from the
            // axis over its own length. A positive one has roots to find;
            // a zero one is a constant residual, which every edge-sweep
            // arm refuses at the frontier.
            Self::WallRoots(WallRung::AxisParallel) => sized(
                "turn the edge clearly away from the direction of the cylinder's axis",
                "edge's drift off the cylinder's axis",
                SizedPass::Positive,
            ),
            // Only a zero passes, along the rulings: a definite tilt goes
            // on to other escalations and then to the skew and
            // meeting-axes frontiers, so the lever names the parallel
            // side alone and no smaller tolerance decides it passing.
            // The margin is the axes' drift across the region the pair's own
            // faces can share, which a turn moves.
            Self::CylinderAxes => {
                Ending::Lever("turn one part so the two cylinders' axes are clearly parallel")
            }
            // A clear face passes, and a plane square to the axis at an
            // end or clearly inside; a lean or a crossing refuses at the
            // gate. The margins are lengths, but of three questions with
            // different passes.
            Self::ScrewStand => Ending::Lever(
                "make the face square to the screw's axis, at or clearly off an end of its wall, or \
                 round that axis and clearly wider or thinner than the crest and root, or clear of \
                 the wall",
            ),
            // Two roots pass at every arm; a miss passes where both ends
            // are off the wall and refuses where one is on it (a miss
            // cannot hold a zero endpoint); a zero is a tangency, refused
            // at the frontier. The margin is the depth the edge's line
            // reaches inside the wall, a length.
            Self::WallRoots(WallRung::Discriminant) => Ending::Lever(
                "move the parts so the edge clearly crosses the wall or clearly misses it",
            ),
            // Every rung of the quartic ladder asks whether the count is
            // certain, and a definite sign of each reads it; a zero-band
            // sign leaves it uncertain, refused at the frontier. The
            // margins are the resolvent's signs metered over the lever,
            // no size the user chose: clause-(i) debt, #214.
            Self::TorusRoots => Ending::Lever(
                "move the parts so the edge clearly crosses the torus or clearly misses it",
            ),
            // The lane's rungs pass on different sets (the plane-height
            // depth passes positive, a contour side either sign, the
            // quartic's rows a definite sign each) and in different units
            // (some are lengths, the quartic's rows are not), and the
            // escalation names its predicate only, so no one margin gives
            // a tolerance to tighten below.
            Self::ArcTorusRoots => Ending::Lever(
                "move the parts so the arc clearly crosses the torus or clearly misses it",
            ),
            // The readings are the meeting table's (a residual at a walk's
            // cut, a pose's swing, an end's gap off a carrier), no size
            // the user drew, so no tolerance is offered.
            Self::CurveMeeting => Ending::Lever(CURVE_MEETING_LEVER),
            // The same readings, of an edge off the carrier: moving the
            // parts is the lever, as for the other gap-sign escalations.
            Self::BoundaryMeeting => Ending::Lever(BOUNDARY_MEETING_LEVER),
            // As the wall's discriminant: two roots pass, a miss passes
            // where both ends are off the sphere, and a zero is a
            // tangency, refused at the frontier.
            Self::SphereRoots => Ending::Lever(
                "move the parts so the edge clearly crosses the sphere or clearly misses it",
            ),
            // One predicate reads three extremes that pass on different
            // sets (a coaxial residual's zero is the constant case, the
            // near end passes positive, the far end negative), and the
            // escalation does not say which refused.
            Self::ArcSphereRoots => Ending::Lever(
                "move the parts so the arc clearly crosses the sphere or clearly misses it",
            ),
            // As the sphere's, on the readings of the spheroid's image.
            Self::SpheroidRoots => Ending::Lever(
                "move the parts so the edge clearly crosses the spheroid or clearly misses it",
            ),
            Self::ArcSpheroidRoots => Ending::Lever(
                "move the parts so the arc clearly crosses the spheroid or clearly misses it",
            ),
            // The two lanes' rungs together: the extremes' sets, and the
            // quartic's rows, which are not all lengths.
            Self::ArcCylinderRoots => Ending::Lever(
                "move the parts so the arc clearly crosses the cylinder or clearly misses it",
            ),
            // The order's coefficients, the window's far end and what is left
            // of the edge past it pass on different sets, and the escalation
            // does not say which refused.
            Self::JunctionEndOrder => Ending::Lever(
                "make the edge a little longer or shorter, or turn the parts so it does not end \
                 where the two faces curve alike across the rim",
            ),
            // The end's distance from the rim and its place along the
            // touch pass on different sets.
            Self::JunctionEndOnRim => Ending::Lever(
                "build the edge so it ends exactly on the rim, or clearly away from it",
            ),
            Self::JunctionEndSide => {
                Ending::Lever("turn the parts so the edge leaves the rim more steeply")
            }
            // The lead and the depth pass on different sets (a zero lead
            // is a ruling the lane does not answer), and the escalation
            // does not say which refused.
            Self::ConeRoots => Ending::Lever(
                "move the parts so the edge clearly crosses the cone or clearly misses it",
            ),
            // The wall's two arms' rungs, on the cone's form.
            Self::ArcConeRoots => Ending::Lever(
                "move the parts so the arc clearly crosses the cone or clearly misses it",
            ),
            Self::PierceCurvature => Ending::Sized(PIERCE_CURVATURE),
            Self::ConicBend => Ending::Sized(CONIC_BEND),
            Self::DirectionSense => Ending::Sized(CORNER_SENSE),
            // Its escalation carries the zero band's own enclosure, not a
            // measured margin; a longer arm lengthens every reading of the
            // corner.
            Self::BisectorSide => Ending::Lever(CORNER_EDGES),
            Self::SeamWedge => Ending::Sized(SEAM_WEDGE),
            Self::SeamJet => Ending::Sized(SEAM_JET),
            Self::LineEdges => Ending::Lever(LINE_EDGES_LEVER),
            Self::PartingOrder => Ending::Lever(PARTING_ORDER_LEVER),
            Self::ClosedDisc => Ending::Lever(CLOSED_DISC_LEVER),
            Self::RiderPass => Ending::Lever(RIDER_PASS_LEVER),
            Self::CoincidentWedges => Ending::Lever(COINCIDENT_WEDGES_LEVER),
            Self::EdgeOnFaces => Ending::Lever(crate::merge_faces::EDGE_ON_FACES_LEVER),
            Self::Sphere(question) => question.ending(),
            // The walk's decision ends as the Boolean's own containment
            // escalation does, offering no tolerance (`Ending::Placement`).
            Self::Census(crate::CensusDecision::Containment {
                decision,
                escalation,
            }) => Self::Containment {
                decision,
                escalation,
            }
            .ending(diag),
            Self::Census(decision) => Ending::Census(decision),
            // A broken invariant, as the check's definite refusal says.
            Self::SelfCheck(_) => Ending::Unsized(Unsized::Defect),
        }
    }

    /// **The sentence an escalation of this decision says**: the
    /// subject, the payload and, where its holder is read at a door, the
    /// one ending the verdict gives; the payload alone where it is read
    /// at none (the holder's `Display`). The ending is the Boolean's
    /// whichever door reads the holder: only a build reports this
    /// decision.
    pub(in crate::boolean) fn written(
        self,
        diag: &Indeterminate,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> impl core::fmt::Display + '_ {
        let ending = at.map(|_| self.recourse(diag));
        let subject = self.subject();
        core::fmt::from_fn(move |f| {
            write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(diag, subject, ending.clone())
            )
        })
    }

    /// The one ending the verdict gives at `diag`, with no subject.
    pub(in crate::boolean) fn recourse(self, diag: &Indeterminate) -> String {
        self.ending(diag).recourse(diag)
    }
}

#[cfg(test)]
#[path = "offer_rows.rs"]
mod offer_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(in crate::boolean) mod tests {
    use super::*;
    use crate::boolean::{BooleanError, Operand, PoisonedDatum};
    use crate::contain::ContainRead;
    use crate::entity::{EdgeKey, VertexKey};
    use crate::euler::EulerOpError;
    use geom_brep::curve_face::{CrossWhy, PoseRefusal, PoseRung};
    use geom_brep::curve_pair::MeetFault;
    use geom_brep::recourse::Classified;
    use geom_brep::sector_shape::SectorRungKind;
    use geom_core::{
        Band, KERNEL_DEFECT_ENDING, MarginDiag, Point3, Tol, UNREADABLE_MARGIN_NOTE, Vec3,
    };
    use strum::IntoEnumIterator as _;
    use test_utils::refusal::{recourse_markers, stage_prefixes, subjectless_escalations};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band forms")
    }

    /// **The straightness margin's sign is the recourse's polarity.** A
    /// corner whose bounds are too short to read decides `geom_brep::SectorRead::Straight`
    /// in band; the Boolean's ending offers a tighter tolerance exactly
    /// when a tighter one would decide the corner PASSING — a negative
    /// `cos θ`, a straight corner — and nothing on the spike side, where
    /// no tolerance makes it pass. Flipping the metered sign here reds
    /// this row while the ending table still reads `Negative`.
    #[test]
    fn a_straight_corner_offers_to_tighten_and_a_spike_does_not() {
        // At the least ε the straight corner's offer is withheld (its
        // ending says no tolerance decides it); the rung rows still run.
        let tightens = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_straight_corner_offers_to_tighten_and_a_spike_does_not",
        );
        // Arm just past the escalation band, so `sin θ` and `cos θ` at
        // 45° off either axis both land in band.
        let arm = 1.2 * crate::sector_shape::tests::band().escalate();
        let next = Vec3::new(arm, 0.0, 0.0);
        for (theta_deg, offers) in [(135.0_f64, true), (45.0, false)] {
            let theta = theta_deg.to_radians();
            let own = Vec3::new(arm * theta.cos(), arm * theta.sin(), 0.0);
            let Err(geom_brep::sector_shape::SectorFault::Rung { rung, diag }) =
                crate::sector_shape::tests::shape(own, next, false)
            else {
                panic!("{theta_deg}°: an in-band corner is a rung refusal");
            };
            assert_eq!(
                rung,
                SectorRung::Straight { full_circle: false },
                "{theta_deg}°"
            );
            let text = BooleanDecision::Corner(rung)
                .written(&diag, Some(geom_brep::recourse::Reading::Build.into()))
                .to_string();
            assert_eq!(
                text.contains("tighten the tolerance"),
                offers && tightens,
                "{theta_deg}°: {text}"
            );
        }
    }

    /// **The maximal-faces gate and the merge door end two neighbours'
    /// readings on the same words**, whichever rung is undecided. Red where
    /// one of the two gives a rung another ending.
    #[test]
    fn two_neighbours_end_alike_at_the_gate_and_at_the_merge() {
        use geom_brep::recourse::Reading;
        for (rung, margin) in PlaneRung::iter().flat_map(|r| [(r, 2.0e-6), (r, f64::NAN)]) {
            let diag = diag_of(MarginDiag::value(margin));
            assert_eq!(
                BooleanDecision::Neighbours(rung).recourse(&diag),
                crate::MergeDecision::Neighbours(rung).ending(&diag, Reading::Build.into()),
                "{rung:?} at {margin}"
            );
        }
    }

    /// **A straddle `contfp` carries through `rim_wedge`'s cover** (its
    /// containment refusal read as the bare diagnostic) ends where a
    /// margin that was read ends: the rim's and the tangent locus's lever
    /// alone, where the poisoned margin it carried before the enclosure
    /// added the unreadable-margin note.
    #[test]
    fn a_straddle_through_the_rim_cover_ends_in_the_lever_alone() {
        use crate::contact::GlueClass;
        use geom_core::{SettledSign, Sign};
        let band = band();
        let straddle = geom_core::k_stats::straddle(
            ContainRead::ArcStraddle,
            SettledSign {
                sign: Sign::Zero,
                margin: MarginDiag::value(0.5 * band.zero()),
            },
            SettledSign {
                sign: Sign::Positive,
                margin: MarginDiag::value(3.0 * band.escalate()),
            },
            band,
        );
        let poisoned = Indeterminate {
            margin: MarginDiag::INVALID,
            ..straddle.erased()
        };
        let said = |site, read, diag| {
            BooleanError::escalated_on(BooleanDecision::Coincidence(site, read), diag)
                .render(geom_brep::recourse::Reading::Build)
        };
        let tangent = DeclarationRead::Spent(GlueClass::Tangent);
        for site in [Coincide::Rim, Coincide::RimEdge, Coincide::TangentLocus] {
            let (after, before) = (
                said(site, tangent, straddle.erased()),
                said(site, tangent, poisoned),
            );
            assert!(!after.contains(UNREADABLE_MARGIN_NOTE), "{site:?}: {after}");
            assert!(
                before.contains(UNREADABLE_MARGIN_NOTE),
                "{site:?}: {before}"
            );
            assert_eq!(
                after.rsplit_once("Recourse: ").map(|(_, r)| r),
                before
                    .rsplit_once("Recourse: ")
                    .and_then(|(_, r)| r.split_once("; ").map(|(lever, _)| lever)),
                "{site:?}: the same lever"
            );
        }
    }

    fn diag_of(margin: MarginDiag) -> Indeterminate {
        Indeterminate {
            margin,
            band: band(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        }
    }

    /// The point margin `diag` carries, for this row's arithmetic.
    fn point_margin(diag: &Indeterminate) -> f64 {
        diag.margin
            .diagnostic_f64_for_error_text()
            .value()
            .expect("a point margin")
    }

    /// What [`offered_below`] reads where the decision offers on
    /// `margin`: the run band's offer for it, none at or below `EPS_MIN`
    /// ([`Band::offer_deciding`]).
    fn offer_at(margin: Option<f64>) -> Option<Option<f64>> {
        margin.and_then(|m| band().offer_deciding(m)).map(Some)
    }

    /// The tolerance an ending offers to tighten below, where it offers
    /// one; `Some(None)` for an offer that names no value.
    fn offered_below(text: &str) -> Option<Option<f64>> {
        let (_, tail) = text.split_once("tighten the tolerance")?;
        Some(
            tail.strip_prefix(" below ")
                .and_then(|v| v.strip_suffix(" m"))
                .and_then(|v| v.parse::<f64>().ok()),
        )
    }

    /// The refusal-shape guard's three checks on one rendered text:
    /// exactly one recourse, a subject for every escalation payload,
    /// and no stage prefix other than the `filed` ones.
    fn short_of_the_guard(text: &str, filed: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        match recourse_markers(text) {
            1 => {}
            n => out.push(format!("{n} recourses, not one")),
        }
        for clause in subjectless_escalations(text) {
            out.push(format!("an escalation with no subject ({clause:?})"));
        }
        for prefix in stage_prefixes(text, &[]) {
            if !filed.iter().any(|f| prefix.starts_with(f)) {
                out.push(format!("the stage prefix {prefix:?}"));
            }
        }
        out
    }

    const NEIGHBOURS: &str = "whether two neighbouring faces of one operand lie on one plane";
    const NEIGHBOUR_ENDING: &str = "Recourse: merge the two faces into one \
                                    (merge_coplanar_faces), or tilt one to meet at a clear angle \
                                    along an edge spanning clearly more than the tolerance";

    const CROSSING_LEVER_ENDING: &str =
        "Recourse: move the geometry so the crossing lands clearly away from the edge's ends";

    const WALL_LEVER: &str =
        "Recourse: move the parts so the edge clearly crosses the wall or clearly misses it";
    const PIERCE_LEVER: &str = "Recourse: make the edge leave the face more steeply, or make the \
         face curve less sharply there";

    /// The split door's own clause, a stage for a subject, filed with
    /// its owner: `work/hone/reach-refusals-short-of-the-shape-guard.md`.
    const SPLIT_DOOR_FILED: &str = "inserting the plane crossing on edge";

    /// **`split_edge`'s in-band interiority reads whole at every door
    /// that forwards it**, on a real raise: the split and the Boolean
    /// here (the blend's door is `sweep`'s, and its row is there). The
    /// subject is the decision; the one recourse is the lever every
    /// splitting door has and, the decision passing on a positive
    /// margin, the tolerance below which that margin is decided
    /// passing. No door is offered a declaration.
    #[test]
    fn the_split_param_escalation_reads_whole_at_every_splitting_door() {
        let raise = || {
            let cube = crate::test_support_fixtures::declined_cube::<f64>(Tol::witness());
            let mut body = cube.body;
            let edge = cube.mevs[0].edge;
            let b = band();
            let err = body
                .split_edge(edge, (b.zero() + b.escalate()) * 0.5, Tol::witness())
                .unwrap_err();
            let EulerOpError::SplitParamEscalated { diag, .. } = err else {
                panic!("the band-midpoint split escalates: {err:?}");
            };
            (err, point_margin(&diag))
        };
        let edge = EdgeKey::default();
        let (operator, margin) = raise();
        assert!(margin > 0.0, "the midpoint margin is positive: {margin:e}");
        let rendered = [
            (
                "the operator",
                operator.render(geom_brep::recourse::Reading::Build),
            ),
            (
                "the split",
                crate::engine_pair_fixtures::split_insertion_words(edge, raise().0),
            ),
            (
                "the Boolean",
                BooleanError::CrossingInsertion {
                    operand: Operand::A,
                    edge,
                    source: raise().0,
                }
                .render(geom_brep::recourse::Reading::Build),
            ),
        ];
        for (door, text) in rendered {
            let problems = short_of_the_guard(&text, &[SPLIT_DOOR_FILED]);
            assert!(problems.is_empty(), "{door}: {problems:?}: {text}");
            assert!(
                text.contains(
                    "whether a crossing lands strictly inside its edge is undecided: margin "
                ) && text.contains(CROSSING_LEVER_ENDING)
                    && !text.contains("declare"),
                "{door} states the decision and the lever it has, and no declaration: {text}"
            );
            assert_eq!(
                offered_below(&text),
                offer_at(Some(margin)),
                "{door} offers the tolerance the margin gives: {text}"
            );
        }
    }

    /// **Every decision, by construction.** The top-level variants come
    /// from the compiler (`BooleanDecisionKind::iter`), and each kind's
    /// concrete decisions from a match that must name every kind, over
    /// the nested rungs' own compiler-derived lists: a new decision, or
    /// a new rung under one, is a compile error or a new row here, never
    /// a silent pass.
    pub(super) fn every_decision() -> Vec<BooleanDecision> {
        BooleanDecisionKind::iter()
            .flat_map(|kind| match kind {
                BooleanDecisionKind::Coincidence => Coincide::iter()
                    .flat_map(|which| {
                        every_read(which).map(move |read| BooleanDecision::Coincidence(which, read))
                    })
                    .collect(),
                BooleanDecisionKind::Neighbours => {
                    PlaneRung::iter().map(BooleanDecision::Neighbours).collect()
                }
                BooleanDecisionKind::Corner => SectorRungKind::iter()
                    .flat_map(|rung| match rung {
                        SectorRungKind::Arm => vec![SectorRung::Arm],
                        SectorRungKind::Straight => [false, true]
                            .map(|full_circle| SectorRung::Straight { full_circle })
                            .to_vec(),
                    })
                    .map(BooleanDecision::Corner)
                    .collect(),
                BooleanDecisionKind::PierceOnFace => vec![BooleanDecision::PierceOnFace],
                BooleanDecisionKind::Containment => crate::boolean::CONTAINMENT_RAISED
                    .map(|(decision, escalation)| BooleanDecision::Containment {
                        decision,
                        escalation,
                    })
                    .to_vec(),
                BooleanDecisionKind::Crossing => CrossingDecision::iter()
                    .map(BooleanDecision::Crossing)
                    .collect(),
                BooleanDecisionKind::EdgeEnd => {
                    <crate::VertexFaceRead as geom_core::decision::Decision>::ALL
                        .iter()
                        .map(|&read| {
                            BooleanDecision::EdgeEnd(super::EndAtFace {
                                operand: Operand::A,
                                vertex: VertexKey::default(),
                                face: crate::entity::FaceKey::default(),
                                read,
                            })
                        })
                        .collect()
                }
                BooleanDecisionKind::VertexOnVertex => vec![BooleanDecision::VertexOnVertex],
                BooleanDecisionKind::SplitPointOnCurve => {
                    vec![BooleanDecision::SplitPointOnCurve]
                }
                BooleanDecisionKind::LoopTurn => {
                    let edges = [
                        crate::LoopTurnEdge::Edge(EdgeKey::default()),
                        crate::LoopTurnEdge::Closing,
                    ];
                    [
                        crate::LoopTurnWhy::Together(edges),
                        crate::LoopTurnWhy::Thin,
                        crate::LoopTurnWhy::Crosses,
                    ]
                    .map(BooleanDecision::LoopTurn)
                    .to_vec()
                }
                BooleanDecisionKind::Census => [
                    crate::CensusDecision::Touch {
                        a: crate::EntityId::Edge(EdgeKey::default()),
                        b: crate::EntityId::Face(crate::entity::FaceKey::default()),
                    },
                    crate::CensusDecision::FacesTouch,
                    crate::CensusDecision::RegionsOverlap,
                ]
                .into_iter()
                .chain(
                    crate::boolean::CONTAINMENT_RAISED.map(|(decision, escalation)| {
                        crate::CensusDecision::Containment {
                            decision,
                            escalation,
                        }
                    }),
                )
                .map(BooleanDecision::Census)
                .collect(),
                BooleanDecisionKind::LeverArm => {
                    LeverArm::iter().map(BooleanDecision::LeverArm).collect()
                }
                BooleanDecisionKind::WallRoots => {
                    WallRung::iter().map(BooleanDecision::WallRoots).collect()
                }
                BooleanDecisionKind::CylinderAxes => vec![BooleanDecision::CylinderAxes],
                BooleanDecisionKind::ScrewStand => vec![BooleanDecision::ScrewStand],
                BooleanDecisionKind::TorusRoots => vec![BooleanDecision::TorusRoots],
                BooleanDecisionKind::ArcTorusRoots => vec![BooleanDecision::ArcTorusRoots],
                BooleanDecisionKind::CurveMeeting => vec![BooleanDecision::CurveMeeting],
                BooleanDecisionKind::BoundaryMeeting => vec![BooleanDecision::BoundaryMeeting],
                BooleanDecisionKind::SphereRoots => vec![BooleanDecision::SphereRoots],
                BooleanDecisionKind::ArcSphereRoots => vec![BooleanDecision::ArcSphereRoots],
                BooleanDecisionKind::SpheroidRoots => vec![BooleanDecision::SpheroidRoots],
                BooleanDecisionKind::ArcSpheroidRoots => vec![BooleanDecision::ArcSpheroidRoots],
                BooleanDecisionKind::ArcCylinderRoots => vec![BooleanDecision::ArcCylinderRoots],
                BooleanDecisionKind::JunctionEndOrder => vec![BooleanDecision::JunctionEndOrder],
                BooleanDecisionKind::JunctionEndOnRim => vec![BooleanDecision::JunctionEndOnRim],
                BooleanDecisionKind::JunctionEndSide => vec![BooleanDecision::JunctionEndSide],
                BooleanDecisionKind::ConeRoots => vec![BooleanDecision::ConeRoots],
                BooleanDecisionKind::ArcConeRoots => vec![BooleanDecision::ArcConeRoots],
                BooleanDecisionKind::PierceCurvature => vec![BooleanDecision::PierceCurvature],
                BooleanDecisionKind::ConicBend => vec![BooleanDecision::ConicBend],
                BooleanDecisionKind::DirectionSense => vec![BooleanDecision::DirectionSense],
                BooleanDecisionKind::BisectorSide => vec![BooleanDecision::BisectorSide],
                BooleanDecisionKind::SeamWedge => vec![BooleanDecision::SeamWedge],
                BooleanDecisionKind::SeamJet => vec![BooleanDecision::SeamJet],
                BooleanDecisionKind::LineEdges => vec![BooleanDecision::LineEdges],
                BooleanDecisionKind::PartingOrder => vec![BooleanDecision::PartingOrder],
                BooleanDecisionKind::ClosedDisc => vec![BooleanDecision::ClosedDisc],
                BooleanDecisionKind::RiderPass => vec![BooleanDecision::RiderPass],
                BooleanDecisionKind::CoincidentWedges => vec![BooleanDecision::CoincidentWedges],
                BooleanDecisionKind::EdgeOnFaces => vec![BooleanDecision::EdgeOnFaces],
                BooleanDecisionKind::Sphere => SphereQuestion::iter()
                    .map(BooleanDecision::Sphere)
                    .collect(),
                BooleanDecisionKind::SelfCheck => {
                    SelfCheck::iter().map(BooleanDecision::SelfCheck).collect()
                }
            })
            .collect()
    }

    /// Every read a door can hand `which`, each minted by the one
    /// constructor ([`crate::boolean::GluedPairs::read`]): the pair
    /// declared under each class ([`GlueClass::ALL`]), and undeclared
    /// with each class admitted, and with none.
    fn every_read(which: Coincide) -> impl Iterator<Item = DeclarationRead> + Clone {
        use crate::boolean::{Glue, GluedPair, GluedPairs};
        let face = crate::entity::FaceKey::default();
        let pair = [(Operand::A, face, Operand::B, face)];
        let declared = |class: Option<GlueClass>| {
            let decls = Glue {
                pairs: class
                    .map(|class| vec![GluedPair::new(face, face, class)])
                    .unwrap_or_default(),
                ..Glue::none()
            };
            GluedPairs::<f64>::of_one_carrier(&decls, Default::default())
        };
        let mut reads = vec![declared(None).read(&pair, which, &[])];
        for &class in GlueClass::ALL {
            reads.push(declared(Some(class)).read(&pair, which, GlueClass::ALL));
            reads.push(declared(None).read(&pair, which, &[class]));
        }
        reads.dedup();
        reads.into_iter()
    }

    /// How a decision's escalation must end, written independently of
    /// the table.
    enum Ending {
        /// The lever, and the pass set the table must state, from which
        /// the margins a smaller tolerance decides passing follow.
        Sized(&'static str, SizedPass),
        /// The lever alone, on every margin.
        Lever(&'static str),
        /// The defect ending.
        Defect,
        /// The containment walk's decision's own lever, which its rows in
        /// `contain` pin independently, and no tolerance.
        Placement(ContainDecision, Escalation),
        /// The census's own subject and recourse for its finding, which
        /// `finish`'s and `validate`'s rows pin independently.
        Census(crate::CensusDecision),
    }

    /// Each coincidence's subject, as a literal.
    fn coincide_subject(which: Coincide) -> &'static str {
        match which {
            Coincide::VertexOnFace
            | Coincide::VertexOnCurvedFace
            | Coincide::VertexOnCoveredFace => {
                "whether a vertex of one solid lies on a face of the other"
            }
            Coincide::VertexOnSection => {
                "whether a vertex of one solid on the plane of a face of the other lies on the \
                 section that plane cuts in a face at the vertex"
            }
            Coincide::EdgeOnPlane => {
                "whether an edge of one solid lies in, grazes or misses the plane of a face \
                 of the other"
            }
            Coincide::EdgeOnCurvedFace => {
                "whether an edge of one solid clears a curved face of the other or lies on it"
            }
            Coincide::ArcOnCoveredFace => {
                "whether an arc of one solid lies on a curved face of the other or clears it"
            }
            Coincide::SectorSide => {
                "which side of a face of the other solid a corner's edge leaves on"
            }
            Coincide::TangentSide => {
                "which way a face of one solid curves away from a face of the other that it \
                 touches"
            }
            Coincide::Sectors => "how two corners of the two solids overlap where they meet",
            Coincide::CornerCrossing => {
                "whether a face of each solid crosses the other where their corners meet"
            }
            Coincide::CornerBound => {
                "whether a corner of one solid lying on a face of the other leaves its plane"
            }
            Coincide::EdgeOnEdge => "whether an edge of one solid runs along an edge of the other",
            Coincide::FlankSense | Coincide::CurvedFlankSense => {
                "whether faces of the two solids along an edge they share overlap or only touch"
            }
            Coincide::TangentLocus => "where two faces of the two solids touch tangentially",
            Coincide::Rim => "whether a face of each solid ends on one circle",
            Coincide::RimEdge => {
                "whether an edge of one of the two faces meets the circle they both end on"
            }
            Coincide::Contact => "whether a recorded contact holds along its witness",
            Coincide::Section => "where the surfaces of a face of each solid meet",
            Coincide::Join => "how the sections' ends pair up where the two solids meet",
        }
    }

    /// Each coincidence's own ending where no declaration settles it,
    /// as literals: every question stated on its own, its pass set the
    /// one its deciding code has.
    fn coincide_ending(which: Coincide) -> Ending {
        const MEET: &str =
            "Recourse: move the parts so they clearly meet or clearly stand apart there";
        match which {
            // Refused at the first vertex read in band, the rest unread.
            Coincide::VertexOnFace | Coincide::VertexOnSection => Ending::Lever(MEET),
            // Clear of the face passes only beside an end the face
            // records, and contradicts the declaration elsewhere.
            Coincide::VertexOnCoveredFace => {
                Ending::Lever("Recourse: move the parts so the vertex lies clearly on that face")
            }
            Coincide::EdgeOnPlane => Ending::Sized(MEET, SizedPass::AnySign),
            // A negative margin goes on to the wall roots, whose depth a
            // smaller tolerance decides too: both sides are offered.
            Coincide::EdgeOnCurvedFace | Coincide::VertexOnCurvedFace => {
                Ending::Sized(MEET, SizedPass::NonZero)
            }
            // A clear arc is a gap its face's declared contact says is
            // not there.
            Coincide::ArcOnCoveredFace => {
                Ending::Lever("Recourse: move the parts so the arc lies clearly on that face")
            }
            Coincide::SectorSide => Ending::Sized(MEET, SizedPass::AnySign),
            Coincide::TangentSide => Ending::Sized(
                "Recourse: make one face clearly curve away from the other where they touch, or \
                 make both curve alike there",
                SizedPass::AnySign,
            ),
            Coincide::Sectors => Ending::Sized(MEET, SizedPass::AnySign),
            Coincide::CornerCrossing => Ending::Sized(
                "Recourse: move the parts so the two faces clearly cross at that corner",
                SizedPass::Positive,
            ),
            Coincide::CornerBound => Ending::Sized(
                "Recourse: move the parts so the corner's edges clearly leave the other face's \
                 plane",
                SizedPass::NonZero,
            ),
            Coincide::EdgeOnEdge => Ending::Sized(MEET, SizedPass::NonNegative),
            // Overlapping plane flanks go on to the undeclared coplanar
            // pair's refusal: the offer is the touching side's alone.
            Coincide::FlankSense => Ending::Sized(LONGER, SizedPass::Negative),
            // Either sense goes on to a curved flank the Boolean cannot
            // yet meet.
            Coincide::CurvedFlankSense => Ending::Lever(
                "Recourse: reshape the parts so the faces along that edge are planes that only \
                 touch there",
            ),
            Coincide::TangentLocus => Ending::Lever(
                "Recourse: move the parts so the two faces clearly touch along one line, or \
                 clearly do not",
            ),
            Coincide::Rim => Ending::Lever(
                "Recourse: move the parts so the two faces clearly end on one circle, or clearly \
                 do not",
            ),
            Coincide::RimEdge => Ending::Lever(
                "Recourse: reshape the part so that edge clearly crosses the circle, or clearly \
                 stands off it",
            ),
            Coincide::Contact => Ending::Lever(MEET),
            Coincide::Section => Ending::Lever(MEET),
            Coincide::Join => Ending::Sized(MEET, SizedPass::AnySign),
        }
    }

    /// Each settleable coincidence's ending where a declaration read
    /// ahead of it would settle it: its own lever,
    /// and the tolerance only where its own pass set holds a nonzero
    /// sign. `None` for a question no declaration settles.
    fn coincide_settled(which: Coincide) -> Option<Ending> {
        match which {
            Coincide::Sectors => Some(Ending::Sized(
                "Recourse: move the parts so they clearly meet or clearly stand apart there",
                SizedPass::AnySign,
            )),
            Coincide::VertexOnFace
            | Coincide::VertexOnSection
            | Coincide::VertexOnCurvedFace
            | Coincide::VertexOnCoveredFace
            | Coincide::EdgeOnPlane
            | Coincide::EdgeOnCurvedFace
            | Coincide::ArcOnCoveredFace
            | Coincide::SectorSide
            | Coincide::TangentSide
            | Coincide::CornerCrossing
            | Coincide::CornerBound
            | Coincide::EdgeOnEdge
            | Coincide::FlankSense
            | Coincide::CurvedFlankSense
            | Coincide::TangentLocus
            | Coincide::Rim
            | Coincide::RimEdge
            | Coincide::Contact
            | Coincide::Section
            | Coincide::Join => None,
        }
    }

    const LONGER: &str = "Recourse: make the edges at the corner where the two faces meet \
                          span clearly more than the tolerance";

    /// Each decision's subject and ending, as literals: an independent
    /// statement of the words `subject` and `ending` must produce, on a
    /// margin it can read (`readable`) or a poisoned one.
    fn want(decision: BooleanDecision, readable: bool) -> (&'static str, Ending) {
        const CORNER_RECOURSE: &str = "Recourse: reshape that corner so its edges span clearly more than \
                              the tolerance and are clearly not in line";
        const STRAIGHT: &str = "whether a corner is straight or folds back on itself";
        const SPHERES: &str = "Recourse: move the spheres so they clearly stand apart, or so one \
                               lies clearly inside the other";
        const AGAINST: &str = "Recourse: move the parts so the round face clearly crosses that plane \
                               or clearly clears it";
        match decision {
            BooleanDecision::Coincidence(which, DeclarationRead::Settles(_)) if readable => (
                coincide_subject(which),
                coincide_settled(which).expect("only a settleable question is minted settled"),
            ),
            // A declared one-carrier pair's overlapping flanks are the
            // face the door verified: both senses pass.
            BooleanDecision::Coincidence(
                Coincide::FlankSense,
                DeclarationRead::Spent(GlueClass::Rest | GlueClass::Continuation),
            ) => (
                coincide_subject(Coincide::FlankSense),
                Ending::Sized(LONGER, SizedPass::NonZero),
            ),
            BooleanDecision::Coincidence(
                which,
                DeclarationRead::Settles(_) | DeclarationRead::Spent(_) | DeclarationRead::Moot,
            ) => (coincide_subject(which), coincide_ending(which)),
            BooleanDecision::DirectionSense => (
                "whether two parallel directions at a corner point the same way or opposite ways",
                Ending::Sized(LONGER, SizedPass::NonZero),
            ),
            BooleanDecision::BisectorSide => (
                "which side of a face a corner's bisector leaves on",
                Ending::Lever(LONGER),
            ),
            BooleanDecision::LeverArm(LeverArm::SectorSide) => (
                "whether an edge at a corner is long enough to read which side of a face it \
                 leaves on",
                Ending::Sized(LONGER, SizedPass::Positive),
            ),
            BooleanDecision::LeverArm(LeverArm::SectorCurving) => (
                "whether a corner's edges are long enough to read which way a face curves there",
                Ending::Sized(LONGER, SizedPass::Positive),
            ),
            BooleanDecision::LeverArm(LeverArm::TangentLocus) => (
                "whether two faces of the two solids touch along a line long enough to read their \
                 sides",
                Ending::Lever(
                    "Recourse: make the faces touch along a clearly longer line, or move the parts \
                     clearly apart",
                ),
            ),
            BooleanDecision::LeverArm(LeverArm::Seam) => (
                "whether a seam edge is between faces wide enough, for how they curve, to measure \
                 their angle",
                Ending::Sized(
                    "Recourse: move the geometry so that edge's faces clearly run farther and none \
                     curves tightly there",
                    SizedPass::Positive,
                ),
            ),
            BooleanDecision::WallRoots(WallRung::AxisParallel) => (
                "whether an edge runs parallel to a cylinder's axis",
                Ending::Sized(
                    "Recourse: turn the edge clearly away from the direction of the cylinder's \
                     axis",
                    SizedPass::Positive,
                ),
            ),
            BooleanDecision::CylinderAxes => (
                "whether two cylinders' axes are parallel",
                Ending::Lever(
                    "Recourse: turn one part so the two cylinders' axes are clearly parallel",
                ),
            ),
            BooleanDecision::ScrewStand => (
                SCREW_STAND,
                Ending::Lever(
                    "Recourse: make the face square to the screw's axis, at or clearly off an \
                     end of its wall, or round that axis and clearly wider or thinner than the \
                     crest and root, or clear of the wall",
                ),
            ),
            BooleanDecision::WallRoots(WallRung::Discriminant) => (
                "whether an edge crosses a cylinder wall, grazes it or misses it",
                Ending::Lever(WALL_LEVER),
            ),
            BooleanDecision::TorusRoots => (
                "how many times an edge crosses a torus",
                Ending::Lever(
                    "Recourse: move the parts so the edge clearly crosses the torus or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::ArcTorusRoots => (
                "how many times an arc crosses a torus",
                Ending::Lever(
                    "Recourse: move the parts so the arc clearly crosses the torus or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::CurveMeeting => (
                "where an edge on a curved face's carrier meets a curve of that face's boundary",
                Ending::Lever(
                    "Recourse: make the two cuts of the curved face one construction, or move \
                     the parts so the edge clearly crosses that curve or clearly parts from it",
                ),
            ),
            BooleanDecision::BoundaryMeeting => (
                "where an edge meets a curve of a curved face's boundary",
                Ending::Lever(
                    "Recourse: move the parts so the edge clearly crosses that curve or clearly \
                     parts from it",
                ),
            ),
            BooleanDecision::SphereRoots => (
                "whether an edge crosses a sphere, grazes it or misses it",
                Ending::Lever(
                    "Recourse: move the parts so the edge clearly crosses the sphere or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::ArcSphereRoots => (
                "whether an arc crosses a sphere, grazes it or misses it",
                Ending::Lever(
                    "Recourse: move the parts so the arc clearly crosses the sphere or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::SpheroidRoots => (
                "whether an edge crosses a spheroid, grazes it or misses it",
                Ending::Lever(
                    "Recourse: move the parts so the edge clearly crosses the spheroid or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::ArcSpheroidRoots => (
                "whether an arc crosses a spheroid, grazes it or misses it",
                Ending::Lever(
                    "Recourse: move the parts so the arc clearly crosses the spheroid or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::ArcCylinderRoots => (
                "whether an arc crosses a cylinder wall, grazes it or misses it",
                Ending::Lever(
                    "Recourse: move the parts so the arc clearly crosses the cylinder or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::JunctionEndOrder => (
                "how an edge ending on a smooth seam's rim parts from the other face's surface \
                 past that end",
                Ending::Lever(
                    "Recourse: make the edge a little longer or shorter, or turn the parts so it \
                     does not end where the two faces curve alike across the rim",
                ),
            ),
            BooleanDecision::JunctionEndOnRim => (
                "whether an edge ends on the rim where its face joins the other smoothly",
                Ending::Lever(
                    "Recourse: build the edge so it ends exactly on the rim, or clearly away from \
                     it",
                ),
            ),
            BooleanDecision::JunctionEndSide => (
                "whether an edge leaving a smooth seam's rim leaves it steeply enough to stay off \
                 the other face",
                Ending::Lever("Recourse: turn the parts so the edge leaves the rim more steeply"),
            ),
            BooleanDecision::ConeRoots => (
                "whether an edge crosses a cone, grazes it or misses it",
                Ending::Lever(
                    "Recourse: move the parts so the edge clearly crosses the cone or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::ArcConeRoots => (
                "whether an arc crosses a cone, grazes it or misses it",
                Ending::Lever(
                    "Recourse: move the parts so the arc clearly crosses the cone or clearly \
                     misses it",
                ),
            ),
            BooleanDecision::SeamWedge => (
                "whether the two faces at a seam edge cross there or touch tangentially",
                Ending::Sized(
                    "Recourse: move the geometry so the faces at that seam meet either clearly \
                     creased or clearly smooth",
                    SizedPass::NonNegative,
                ),
            ),
            BooleanDecision::SeamJet => (
                "whether the two faces touching along a seam edge curve apart there or share \
                 their curvature",
                Ending::Sized(
                    "Recourse: move the geometry so the faces touching along that seam either \
                     clearly curve apart there or clearly share their curvature",
                    SizedPass::NonNegative,
                ),
            ),
            BooleanDecision::LineEdges => (
                "whether two straight edges lie on one line along a length",
                Ending::Lever(
                    "Recourse: move the geometry so the straight edges along that line clearly \
                     stand apart",
                ),
            ),
            BooleanDecision::PartingOrder => (
                "the order of the points an edge running past a face is divided at",
                Ending::Lever(
                    "Recourse: move the geometry so the points where that edge crosses the face's \
                     boundary, and the vertices resting on it, lie clearly apart",
                ),
            ),
            BooleanDecision::ClosedDisc => (
                "which side of a closed edge lying in a face the disc it bounds lies on",
                Ending::Lever(
                    "Recourse: move the geometry so each closed edge lying in a face is clearly \
                     larger than the tolerance and the face's outline lies clearly off its plane",
                ),
            ),
            BooleanDecision::RiderPass => (
                "which pass of a face's loops through a vertex an edge lying in the face leaves into",
                Ending::Lever(
                    "Recourse: move the geometry so each edge lying in a face leaves a vertex the \
                     face's loops pass more than once clearly across the face's edges there",
                ),
            ),
            BooleanDecision::CoincidentWedges => (
                "whether the material that the result's edges along one line or curve bound overlaps \
                 there",
                Ending::Lever(
                    "Recourse: move the geometry so the faces meeting along it clearly \
                     part there",
                ),
            ),
            BooleanDecision::EdgeOnFaces => (
                "whether an edge of the result lies on both faces it bounds",
                Ending::Lever(
                    "Recourse: move the geometry so each edge and vertex that meets a face lies \
                     clearly on it or clearly off it, and an edge that ends on it leaves it at a \
                     clear angle",
                ),
            ),
            BooleanDecision::Sphere(SphereQuestion::AgainstPlane) => (
                "whether a sphere or a spheroid of one solid crosses the plane of a face of the other",
                Ending::Sized(AGAINST, SizedPass::NonZero),
            ),
            BooleanDecision::Sphere(SphereQuestion::Apart) => (
                "whether a sphere of each solid stands clear of the other",
                Ending::Sized(SPHERES, SizedPass::Positive),
            ),
            BooleanDecision::Sphere(SphereQuestion::Nested) => (
                "whether the smaller of two spheres lies strictly inside the larger",
                Ending::Sized(SPHERES, SizedPass::Positive),
            ),
            BooleanDecision::Sphere(SphereQuestion::CutIn) => (
                "where a cut through the loop a plane cuts on a sphere or spheroid face meets that \
                 face's boundary",
                Ending::Lever(
                    "Recourse: move the parts so the plane's loop on the round face lies well away \
                     from that face's edges and poles, or turn the plane off the face's meridian \
                     through the loop",
                ),
            ),
            BooleanDecision::SelfCheck(SelfCheck::GermLine) => (
                "whether two faces meeting at a corner cross along a line",
                Ending::Defect,
            ),
            BooleanDecision::SelfCheck(SelfCheck::Normals) => (
                "whether two planes are parallel over an extent whose lever arm reads negative",
                Ending::Defect,
            ),
            BooleanDecision::SelfCheck(SelfCheck::RingWinding) => {
                ("which way a ring run of the section winds", Ending::Defect)
            }
            BooleanDecision::SelfCheck(SelfCheck::SeamSense) => (
                "which way a seam that closes at one vertex runs",
                Ending::Defect,
            ),
            BooleanDecision::PierceCurvature => (
                "whether an edge leaves a curved face steeply enough against its bend to read \
                 which side it goes",
                Ending::Sized(PIERCE_LEVER, SizedPass::Positive),
            ),
            BooleanDecision::ConicBend => (
                "whether an arc leaving a corner along a face bends off it clearly enough to read \
                 which side it goes",
                Ending::Sized(
                    "Recourse: tilt the arc off the face, or bend a circular or elliptic arc \
                     more sharply",
                    SizedPass::Positive,
                ),
            ),
            BooleanDecision::Corner(SectorRung::Arm) => (
                "whether a corner's edges are long enough to measure its angle over",
                Ending::Sized(CORNER_RECOURSE, SizedPass::Positive),
            ),
            BooleanDecision::Corner(SectorRung::Straight { full_circle: false }) => (
                STRAIGHT,
                Ending::Sized(CORNER_RECOURSE, SizedPass::Negative),
            ),
            BooleanDecision::Corner(SectorRung::Straight { full_circle: true }) => {
                (STRAIGHT, Ending::Sized(CORNER_RECOURSE, SizedPass::AnySign))
            }
            BooleanDecision::PierceOnFace => (
                "whether a point lies on a curved face, so the face's normal can be read there",
                Ending::Defect,
            ),
            BooleanDecision::Neighbours(PlaneRung::Parallel | PlaneRung::Orientation) => {
                (NEIGHBOURS, Ending::Lever(NEIGHBOUR_ENDING))
            }
            BooleanDecision::Neighbours(PlaneRung::Norm) => (NEIGHBOURS, Ending::Defect),
            BooleanDecision::Containment {
                decision: Some(decision),
                escalation,
            } => (
                "whether a point lies inside a face, on its boundary, or outside it",
                Ending::Placement(decision, escalation),
            ),
            BooleanDecision::Containment { decision: None, .. } => (
                "whether a point lies inside a face, on its boundary, or outside it",
                Ending::Lever("Recourse: move the point clearly inside or outside the face"),
            ),
            BooleanDecision::Crossing(CrossingDecision::OnEdge) => (
                "whether a crossing lands strictly inside its edge",
                Ending::Sized(CROSSING_LEVER_ENDING, SizedPass::AnySign),
            ),
            BooleanDecision::Crossing(CrossingDecision::Order) => (
                "which of two crossings on an edge comes first",
                Ending::Sized(
                    "Recourse: move the geometry so the two crossings on that edge lie clearly \
                     apart",
                    SizedPass::AnySign,
                ),
            ),
            BooleanDecision::VertexOnVertex => (
                "whether two vertices coincide",
                Ending::Sized(
                    "Recourse: move the parts so their vertices clearly meet or lie clearly \
                     apart",
                    SizedPass::NonNegative,
                ),
            ),
            // Its vertex's own question, as the face chooses it.
            BooleanDecision::EdgeEnd(end) => want(
                BooleanDecision::Coincidence(
                    match end.read {
                        crate::VertexFaceRead::Plane => Coincide::VertexOnFace,
                        crate::VertexFaceRead::Curved => Coincide::VertexOnCurvedFace,
                        crate::VertexFaceRead::Covered => Coincide::VertexOnCoveredFace,
                    },
                    DeclarationRead::Moot,
                ),
                readable,
            ),
            BooleanDecision::SplitPointOnCurve => (
                "whether a split point lies on the curve it was placed on",
                Ending::Defect,
            ),
            BooleanDecision::Census(crate::CensusDecision::Containment {
                decision,
                escalation,
            }) => (
                crate::contain::placement_subject(decision),
                want(
                    BooleanDecision::Containment {
                        decision,
                        escalation,
                    },
                    readable,
                )
                .1,
            ),
            BooleanDecision::Census(decision) => (decision.subject(), Ending::Census(decision)),
            BooleanDecision::LoopTurn(crate::LoopTurnWhy::Together(_)) => (
                "which way a loop of a face turns where two of its edges come near each other",
                Ending::Lever("Recourse: move those two edges clearly apart"),
            ),
            BooleanDecision::LoopTurn(crate::LoopTurnWhy::Thin) => (
                "which way a loop of a face turns where no point inside it is found clear of \
                 its edges",
                Ending::Lever(
                    "Recourse: make the loop wider where it is thin, or tighten the tolerance",
                ),
            ),
            BooleanDecision::LoopTurn(crate::LoopTurnWhy::Crosses) => (
                "which way a loop of a face turns where it crosses itself",
                Ending::Defect,
            ),
        }
    }

    /// The margin whose tolerance decides `margin` on a side `passes`
    /// accepts, for [`offer_at`]: a point margin's own magnitude, an
    /// enclosure with both ends on one such side its nearer end's.
    fn expected_offer(margin: MarginDiag, passes: SizedPass) -> Option<f64> {
        let on = |v: f64| {
            v != 0.0
                && match passes {
                    SizedPass::Positive | SizedPass::NonNegative => v > 0.0,
                    SizedPass::Negative | SizedPass::NonPositive => v < 0.0,
                    SizedPass::NonZero | SizedPass::AnySign => true,
                    SizedPass::Zero => false,
                }
        };
        match margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(m) => on(m).then(|| m.abs()),
            geom_core::ErrorTextReading::Enclosure { lo, hi } => {
                (on(lo) && on(hi) && (lo > 0.0) == (hi > 0.0)).then(|| lo.abs().min(hi.abs()))
            }
            geom_core::ErrorTextReading::Invalid => None,
        }
    }

    /// **A lever gate's reading is derived, not listed**: `LeverArm::ALL`
    /// is every gate, so the executed-offer harness's one-decision pairs
    /// (`test_support::offer_same_decision`, from `LeverArm::reading`) are
    /// every gate's, and each gate's arm rung and reading rung route to
    /// the gate and to its reading.
    #[test]
    fn every_lever_gate_pairs_with_the_reading_it_meters() {
        assert_eq!(LeverArm::ALL.to_vec(), LeverArm::iter().collect::<Vec<_>>());
        for gate in LeverArm::ALL {
            let read = DeclarationRead::Moot;
            assert_eq!(
                BooleanDecision::of_lever(gate, read, geom_brep::LeverRung::Arm),
                BooleanDecision::LeverArm(gate)
            );
            assert_eq!(
                BooleanDecision::of_lever(gate, read, geom_brep::LeverRung::Reading),
                gate.reading(read)
            );
        }
        let same = crate::test_support::offer_same_decision;
        assert!(same("LeverArm(SectorSide)", "Coincidence(SectorSide)"));
        assert!(same("Coincidence(TangentSide)", "LeverArm(SectorCurving)"));
        assert!(same("LeverArm(Seam)", "SeamWedge"));
        assert!(same("LeverArm(TangentLocus)", "Coincidence(Contact)"));
        assert!(!same("LeverArm(Seam)", "Coincidence(SectorSide)"));
    }

    /// **`BooleanError::Escalated` ends as its decision and verdict
    /// give**, for every decision, on in-band margins of each sign (a
    /// point and an enclosure), an enclosure across zero, a signed zero,
    /// and an `INVALID` margin (the enclosure and zero rows are the
    /// review's `probe_c7_shape_guard_enclosures`):
    ///
    /// - every sentence opens on its decision's own subject, written
    ///   here as a literal, and passes the refusal-shape guard;
    /// - only a coincidence whose read settles it offers a declaration,
    ///   and only on a margin it can read;
    /// - a decision on a size names its lever and, on an in-band margin
    ///   on a side it passes on, the tolerance below which that margin is
    ///   decided passing; elsewhere no tolerance, and an `INVALID` margin
    ///   adds the unreadable-margin note;
    /// - a family the escalation does not tell apart, and a question
    ///   that passes only at zero, name their lever alone;
    /// - a residual or a kernel self-check ends as a defect and never
    ///   names the tolerance.
    #[test]
    fn every_escalation_ends_as_its_decision_and_verdict_give() {
        let b = band();
        let (z, e) = (b.zero(), b.escalate());
        let mid = (z + e) / 2.0;
        for decision in every_decision() {
            for margin in [
                MarginDiag::value(mid),
                MarginDiag::value(-mid),
                MarginDiag::enclosure(2.0 * z, 0.5 * e),
                MarginDiag::enclosure(-0.5 * e, -2.0 * z),
                MarginDiag::enclosure(-2.0 * z, 3.0 * z),
                MarginDiag::value(0.0),
                MarginDiag::value(-0.0),
                MarginDiag::INVALID,
            ] {
                let diag = diag_of(margin);
                let text = BooleanError::escalated_on(decision, diag)
                    .render(geom_brep::recourse::Reading::Build);
                let label = format!("{decision:?} at {margin}");
                let problems = short_of_the_guard(&text, &[]);
                assert!(problems.is_empty(), "{label}: {problems:?}: {text}");
                assert!(
                    !text.contains(geom_core::test_support::StandIn::Reading.key()),
                    "{label}: the routing name stays out: {text}"
                );
                let readable = !margin.is_invalid();
                assert!(
                    !text.contains("declare the"),
                    "{label}: no escalation offers a declaration: {text}"
                );
                let (subject, ending) = want(decision, readable);
                let head = format!("{subject} is undecided: {}. ", diag.payload());
                let tail = text.strip_prefix(&head);
                match ending {
                    Ending::Sized(lever, passes) => {
                        assert!(
                            matches!(decision.ending(&diag), super::Ending::Sized(d) if d.passes == passes),
                            "{label}: the pass set the table states"
                        );
                        assert!(
                            tail.is_some_and(|t| t.starts_with(lever)),
                            "{label}: its subject, then its lever: {text}"
                        );
                        assert_eq!(
                            text.ends_with(UNREADABLE_MARGIN_NOTE),
                            margin.is_invalid(),
                            "{label}: {text}"
                        );
                        assert_eq!(
                            offered_below(&text),
                            offer_at(expected_offer(margin, passes)),
                            "{label}: {text}"
                        );
                    }
                    Ending::Lever(lever) => {
                        assert!(
                            matches!(decision.ending(&diag), super::Ending::Lever(_)),
                            "{label}: the table ends it in the lever alone"
                        );
                        let want = if margin.is_invalid() {
                            format!("{lever}; {UNREADABLE_MARGIN_NOTE}")
                        } else {
                            lever.to_owned()
                        };
                        assert_eq!(tail, Some(want.as_str()), "{label}: {text}");
                    }
                    Ending::Defect => assert_eq!(
                        tail,
                        Some(KERNEL_DEFECT_ENDING),
                        "{label}: its subject, then the defect ending: {text}"
                    ),
                    Ending::Placement(d, escalation) => {
                        assert!(
                            matches!(
                                decision.ending(&diag),
                                super::Ending::Placement(pd, pe) if pd == d && pe == escalation
                            ),
                            "{label}: the walk's decision, carried"
                        );
                        assert_eq!(
                            tail,
                            Some(d.lever_ending(escalation, &diag).as_str()),
                            "{label}: {text}"
                        );
                        assert!(!text.contains("tighten"), "{label}: {text}");
                    }
                    Ending::Census(d) => {
                        assert!(
                            matches!(decision.ending(&diag), super::Ending::Census(c) if c == d),
                            "{label}: the census's decision, carried"
                        );
                        let recourse = crate::CensusEscalation {
                            decision: d,
                            cause: diag,
                        }
                        .recourse();
                        assert_eq!(tail, Some(recourse.as_ref()), "{label}: {text}");
                    }
                }
            }
        }
    }

    /// **Every escalation renders within the viewer's word budget**, in
    /// band, with a point payload and with an enclosure payload on
    /// either side of zero and across it, wrapped as the feature tree's
    /// fault line draws it (the second review's words probe, adopted):
    /// under the 75 words editor-core's `refusal_concision` holds each
    /// refusal to, for every decision and every read a door can hand
    /// it.
    #[test]
    fn every_escalation_renders_within_the_viewers_word_budget() {
        const WRAPPER: &str = "node 5 failed: the Boolean op refused:";
        let (z, e) = (band().zero(), band().escalate());
        let margins = [
            MarginDiag::value(5.500000010982831e-9),
            MarginDiag::value(-5.500000010982831e-9),
            MarginDiag::enclosure(2.000000000000001 * z, 0.5000000000000001 * e),
            MarginDiag::enclosure(-0.5000000000000001 * e, -2.000000000000001 * z),
            MarginDiag::enclosure(-2.000000000000001 * z, 3.000000000000001 * z),
        ];
        let mut over = Vec::new();
        for decision in every_decision() {
            for margin in margins {
                let diag = Indeterminate {
                    margin,
                    band: band(),
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                    terminal_sliver: false,
                };
                let text = format!(
                    "{WRAPPER} {}",
                    BooleanError::escalated_on(decision, diag)
                        .render(geom_brep::recourse::Reading::Build)
                );
                let words = text.split_whitespace().count();
                if words >= 75 {
                    over.push(format!("{decision:?} at {margin}: {words} words: {text}"));
                }
            }
        }
        assert!(over.is_empty(), "{}", over.join("\n"));
    }

    /// **A declaration is offered only where the lookup mints it**: the
    /// one constructor ([`crate::boolean::GluedPairs::read`]) settles
    /// a question only for a class the door admits and the question
    /// states it is settled by, spends a declared pair's class, and says
    /// `Moot` otherwise, over every question and class. Each settleable
    /// question's settling classes, stated here on their own.
    #[test]
    fn a_declaration_read_is_minted_by_the_lookup_alone() {
        use crate::boolean::{Glue, GluedPair, GluedPairs};
        let face = crate::entity::FaceKey::default();
        let pair = [(Operand::A, face, Operand::B, face)];
        let none = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
        let settled = |which: Coincide| -> &'static [GlueClass] {
            match which {
                Coincide::Sectors => &[
                    GlueClass::Rest,
                    GlueClass::Tangent,
                    GlueClass::Continuation,
                    GlueClass::Junction,
                ],
                Coincide::VertexOnFace
                | Coincide::VertexOnSection
                | Coincide::VertexOnCurvedFace
                | Coincide::VertexOnCoveredFace
                | Coincide::EdgeOnPlane
                | Coincide::EdgeOnCurvedFace
                | Coincide::ArcOnCoveredFace
                | Coincide::SectorSide
                | Coincide::TangentSide
                | Coincide::CornerCrossing
                | Coincide::CornerBound
                | Coincide::EdgeOnEdge
                | Coincide::FlankSense
                | Coincide::CurvedFlankSense
                | Coincide::TangentLocus
                | Coincide::Rim
                | Coincide::RimEdge
                | Coincide::Contact
                | Coincide::Section
                | Coincide::Join => &[],
            }
        };
        for which in Coincide::iter() {
            for &class in GlueClass::ALL {
                let got = none.read(&pair, which, &[class]);
                let want = if settled(which).contains(&class) {
                    DeclarationRead::Settles(Settling {
                        class,
                        question: which,
                    })
                } else {
                    DeclarationRead::Moot
                };
                assert_eq!(got, want, "{which:?} undeclared, {class:?} admitted");
                assert_eq!(
                    none.read(&pair, which, &[]),
                    DeclarationRead::Moot,
                    "{which:?}: a door that admits no class settles nothing"
                );
                let decls = Glue {
                    pairs: vec![GluedPair::new(face, face, class)],
                    ..Glue::none()
                };
                let declared = GluedPairs::<f64>::of_one_carrier(&decls, Default::default());
                assert_eq!(
                    declared.read(&pair, which, GlueClass::ALL),
                    DeclarationRead::Spent(class),
                    "{which:?} declared {class:?}: the declaration is spent"
                );
            }
        }
    }

    /// **A containment escalation on a residual rung names no
    /// tolerance**, on a real raise: a point off a cylinder wall by an
    /// in-band distance escalates the carrier rung, which passes only
    /// on the surface where the crossing layer placed the point there,
    /// so its margin is a miss, not a size. The containment family ends
    /// on its lever alone. (The review's
    /// `probe_c1_containment_residual_rung_constructed` rendered "tighten
    /// the tolerance below …" here.)
    #[test]
    fn a_containment_escalation_on_a_residual_rung_names_its_lever_alone() {
        use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet};
        let tol = Tol::witness();
        let b = band();
        let mut body: crate::body::Body<f64> = brick((10.0, 11.0), (10.0, 11.0), (0.0, 1.0), tol);
        let wall = cyl_wall_sheet(
            &mut body,
            CylFrame::canonical(1.0),
            (0.5, 2.0),
            (0.0, 1.0),
            tol,
        );
        let r = 1.0 + (b.zero() + b.escalate()) / 2.0;
        let p = Point3::new(r * 1.2_f64.cos(), r * 1.2_f64.sin(), 0.5);
        let refusal = crate::contain::curved_face_placement(&body, wall, p, b);
        let Err(crate::boolean::ContainError::Escalated {
            decision,
            escalation,
            diag,
        }) = refusal
        else {
            panic!("an in-band point off the wall escalates: {refusal:?}");
        };
        assert_eq!(diag.predicate, ContainRead::CurvedCarrier.erased());
        assert_eq!(
            decision,
            Some(crate::boolean::ContainDecision::Carrier),
            "the carrier rung names itself"
        );
        let text = BooleanError::escalated_on(
            BooleanDecision::Containment {
                decision,
                escalation,
            },
            diag,
        )
        .render(geom_brep::recourse::Reading::Build);
        assert!(
            text.ends_with(
                "Recourse: move the point exactly onto the face's surface or clearly off it"
            ) && !text.contains("tolerance below"),
            "{text}"
        );
    }

    /// **An ellipse carrier's escalation reads by door**: the section
    /// through a curved face whose minor semi-axis the carrier
    /// constructor could not decide positive says which question it
    /// hinged on, and offers the split the geometry and the tolerance
    /// alone and the Boolean its declaration too.
    #[test]
    fn an_ellipse_carrier_escalation_is_routed_by_door() {
        let b = band();
        // The frame mint's escalation (its normal's or seam's length
        // undecided in band) takes the route.
        let frame = |diag| {
            geom::EllipseInvalid::Frame(geom_core::OrthonormalizeError {
                axis: geom_core::OrthoAxis::V,
                error: geom_core::UnitVec3Error::Escalated(diag),
            })
        };
        type Carrier = fn(Indeterminate) -> geom::EllipseInvalid;
        let rows: [(geom_core::Predicate, &str, Carrier); 1] = [(
            geom::EllipseFrame::Basis.erased(),
            "whether the ellipse's frame has a basis",
            frame,
        )];
        for (predicate, subject, carrier) in rows {
            let diag = Indeterminate {
                predicate,
                ..diag_of(MarginDiag::value((b.zero() + b.escalate()) / 2.0))
            };
            let join = || crate::JoinError::Section {
                face: crate::entity::FaceKey::default(),
                source: geom_brep::SectionError::Carrier(carrier(diag)),
            };
            let split = crate::engine_pair_fixtures::split_join_words(join());
            let boolean = BooleanError::from(join()).render(geom_brep::recourse::Reading::Build);
            for text in [&split, &boolean] {
                let problems = short_of_the_guard(text, &[]);
                assert!(problems.is_empty(), "{predicate}: {problems:?}: {text}");
                assert!(
                    text.contains(&format!(
                        "{subject} is undecided for the section through a curved face: {}. ",
                        diag.payload()
                    )),
                    "{predicate}: {text}"
                );
            }
            assert!(
                split.ends_with(&format!("Recourse: {}", geom_core::COINCIDENCE_RECOURSE))
                    && !split.contains("declare"),
                "{predicate}: the split takes no declaration: {split}"
            );
            assert!(
                boolean.ends_with(&format!("Recourse: {}", geom_core::COINCIDENCE_RECOURSE)),
                "{predicate}: the Boolean takes one: {boolean}"
            );
        }
    }

    /// **The planar lane ends alike at the split and the Boolean**, rung
    /// by rung, through its one map ([`crate::boolean::reduce::plane_refused`]):
    /// a crossing rung renders the same sentence at both doors, its
    /// subject and its decision's ending; a rung that asks whether the
    /// plane coincides with the conic states its own subject at the split,
    /// with the split's levers and no declaration, and is the
    /// coincidence at the Boolean, where the sweep asks it ahead of any
    /// declaration and so offers none either.
    #[test]
    fn the_conic_root_lane_ends_alike_at_the_split_and_the_boolean() {
        let b = band();
        let diag = diag_of(MarginDiag::value((b.zero() + b.escalate()) / 2.0));
        let (pose, method) = (
            |rung| {
                let diag = geom_brep::curve_face::PoseMargin::fixture(diag);
                CrossWhy::Pose(PoseRefusal::InBand { rung, diag })
            },
            |fault| CrossWhy::Method {
                door: geom_brep::curve_face::Door::PlaneCrossing,
                fault,
            },
        );
        let faults = [
            (
                pose(PoseRung::PlaneParallel),
                "whether a curved edge's plane is parallel to the plane that cuts it",
                false,
            ),
            (
                pose(PoseRung::AxisParallel),
                "whether a straight edge runs along the plane that cuts it",
                false,
            ),
            (
                pose(PoseRung::BellyGraze),
                "whether a plane cuts a curved edge, grazes it or misses it",
                false,
            ),
            (
                method(MeetFault::Escalated(diag)),
                "whether a crossing lands strictly inside its edge",
                true,
            ),
            (
                method(MeetFault::Touch(diag)),
                "which of two crossings on an edge comes first",
                true,
            ),
        ];
        // A plane that grazes an edge by a margin in the gap has a size to
        // offer, and is no poisoned margin. Read at a band above the least,
        // where a run admits a lower tolerance.
        let grazed = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            ..diag
        };
        let sized = BooleanError::escalated_on(
            BooleanDecision::of_plane_coincidence(DeclarationRead::Moot),
            grazed,
        )
        .render(geom_brep::recourse::Reading::Build);
        assert!(
            sized.contains("if this gap is intended, tighten the tolerance below")
                && !sized.contains("unreadable"),
            "the Boolean's sized ending: {sized}"
        );
        for (why, subject, crossing) in faults {
            let fault = why;
            let split = crate::engine_pair_fixtures::split_crossing_words(why);
            let boolean = crate::boolean::reduce::plane_refused::<f64>(
                why,
                crate::boolean::reduce::EdgeEnds::unnamed(),
                |margin| AskedReading::of_plane_pose(margin, DeclarationRead::Moot),
                || panic!("{why:?}: a plane window with a margin reads as the frontier"),
            )
            .expect_err("the map refuses every window")
            .render(geom_brep::recourse::Reading::Build);
            for text in [&split, &boolean] {
                let problems = short_of_the_guard(text, &[]);
                assert!(problems.is_empty(), "{fault:?}: {problems:?}: {text}");
            }
            assert!(
                split.starts_with(&format!("{subject} is undecided: {}. ", diag.payload())),
                "{fault:?}: {split}"
            );
            match crossing {
                true => assert_eq!(split, boolean, "{fault:?}"),
                false => {
                    assert!(
                        split.ends_with(&format!("Recourse: {}", geom_core::SPLIT_PLANE_RECOURSE))
                            && !split.contains("declare"),
                        "{fault:?}: {split}"
                    );
                    assert!(
                        boolean.starts_with(
                            "whether an edge of one solid lies in, grazes or misses the \
                             plane of a face of the other is undecided: "
                        ) && !boolean.contains("declare"),
                        "{fault:?}: the sweep reads no declaration ahead of it: {boolean}"
                    );
                }
            }
        }
    }

    /// Two planes through `z = 1`, the second facing `sign` times the
    /// first's normal.
    fn planes(sign: f64) -> (geom_brep::PlaneDesc<f64>, geom_brep::PlaneDesc<f64>) {
        let plane = |n: f64| geom_brep::PlaneDesc {
            origin: Point3::new(0.0, 0.0, 1.0),
            normal: Vec3::new(0.0, 0.0, n),
        };
        (plane(1.0), plane(sign))
    }

    /// The maximal-faces gate's refusal of a split brick top whose
    /// re-described half is poisoned: it is the operand's datum, read
    /// by `predicate`, both faces the first operand's, and its text
    /// names the datum and ends in the kernel's or the file's defect.
    fn assert_the_gate_refuses_poison(
        body: &crate::body::Body<f64>,
        want: PoisonedDatum,
        predicate: geom_core::Predicate,
        clause: &str,
    ) {
        let err = super::super::reduce::gate_maximal_faces(
            body,
            Operand::A,
            band(),
            geom_core::Tol::witness(),
        )
        .expect_err("a poisoned datum is no plane apart from its neighbour");
        let text = err.render(geom_brep::recourse::Reading::Build);
        let BooleanError::PoisonedCarrierDatum { pair, datum, diag } = err else {
            panic!("{predicate}: the gate refuses the poisoned datum: {err:?}");
        };
        assert_eq!(datum, want, "{predicate}: the datum read");
        assert_eq!(diag.predicate, predicate, "{diag:?}");
        assert!(
            pair.iter().all(|&(operand, _)| operand == Operand::A),
            "{predicate}: both neighbours are the operand's: {pair:?}"
        );
        assert_eq!(
            text,
            format!(
                "{clause}, so the faces describe no shape to compare. {}",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING
            ),
            "{predicate}: poison, ended as the kernel's or the file's"
        );
    }

    /// **A neighbour whose offset datum is not finite is the operand's
    /// defect at the maximal-faces gate** (F7): the brick's split top,
    /// one half re-charted parallel through `z = +∞`. The offset decides
    /// no sign, so the gate neither passes the pair as apart nor refuses
    /// it as coplanar neighbours: the datum is poisoned, read at rest.
    #[test]
    fn the_maximal_faces_gate_refuses_an_infinite_neighbour_offset_as_poison() {
        let body = top_split_redescribed(|p0, along, _| crate::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(p0.x, p0.y, f64::INFINITY),
                Vec3::new(0.0, 0.0, 1.0),
                along,
            ),
        });
        assert_the_gate_refuses_poison(
            &body,
            PoisonedDatum::Coincidence,
            crate::CarrierPairRead::EveryPoint.erased(),
            "the coincidence of two faces of the first operand is measured on a datum that is \
             not finite",
        );
    }

    /// **A neighbour whose normal is not finite is the operand's
    /// defect at the maximal-faces gate** (F7): the brick's split top,
    /// one half re-charted on a NaN normal, the one poison a stored
    /// plane normal carries (every frame mint normalises its axis, so
    /// an infinite one is stored NaN too). The parallelism rung reads
    /// no margin, so the refusal names the poisoned normal and ends in
    /// the kernel's or the file's defect, not in an undecided question
    /// and the gate's lever, which a merge reading the same normal
    /// could not take.
    #[test]
    fn the_maximal_faces_gate_refuses_a_poisoned_neighbour_normal_as_poison() {
        let body = top_split_redescribed(|p0, along, _| crate::Surface::Plane {
            frame: geom::Frame::new(p0, Vec3::new(f64::NAN, 0.0, 1.0), along),
        });
        assert_the_gate_refuses_poison(
            &body,
            PoisonedDatum::Normal,
            geom_brep::PlaneEqRead::Orient.erased(),
            "two faces of the first operand are compared on a plane normal that is not finite",
        );
    }

    /// **The maximal-faces gate ends a near-flat pair of neighbours in
    /// its own lever, on a real raise** (F7): a brick's top face split
    /// along its diagonal, one half re-described on a plane bent about
    /// that diagonal by an angle whose sine over the diagonal lands in
    /// the ambiguity band. The face-pair door proves no claim that every
    /// point of a half lies on the other's plane, and no known point
    /// stands past the band, so the gate refuses the pair as coplanar
    /// neighbours, its text ending in the merge and the tolerance its
    /// margin gives, not the declare menu, which no declaration between
    /// two faces of one operand could settle.
    #[test]
    fn the_maximal_faces_gate_ends_near_flat_neighbours_in_its_own_lever() {
        let b = band();
        let body = top_split_redescribed(|p0, along, diagonal| {
            let theta = (b.zero() + b.escalate()) / 2.0 / diagonal;
            let up = Vec3::new(0.0, 0.0, 1.0);
            crate::Surface::Plane {
                frame: geom::Frame::new(
                    p0,
                    up * theta.cos() + along.cross(up) * theta.sin(),
                    along,
                ),
            }
        });
        let err = super::super::reduce::gate_maximal_faces(
            &body,
            Operand::A,
            b,
            geom_core::Tol::witness(),
        )
        .expect_err("the bent neighbours are too flat to call");
        let BooleanError::CoplanarNeighbours {
            offset: refused, ..
        } = err
        else {
            panic!("the gate's own refusal: {err:?}");
        };
        let text = err.render(geom_brep::recourse::Reading::Build);
        let problems = short_of_the_guard(&text, &[]);
        assert!(problems.is_empty(), "{problems:?}: {text}");
        assert!(
            text.contains(NEIGHBOUR_ENDING) && !text.contains("declare"),
            "{text}"
        );
        assert_eq!(
            offered_below(&text),
            offer_at(Some(point_margin(&refused))),
            "{text}"
        );
    }

    /// **The maximal-faces gate reads a pair over its own faces,
    /// wherever the operand stands** (F7): the split top's half tilted
    /// about the diagonal by an angle whose sweep over the ball enclosing
    /// both halves reads zero is one plane with its neighbour, on the unit
    /// prism and on the prism moved hundreds of metres across the
    /// diagonal, where the planes part by many bands at the world origin.
    #[test]
    fn the_maximal_faces_gate_reads_a_tilted_neighbour_alike_wherever_it_stands() {
        let b = band();
        for share in [0.5, 0.9] {
            let body = top_split_redescribed(|p0, along, diagonal| {
                let theta = share * b.zero() / diagonal;
                let up = Vec3::new(0.0, 0.0, 1.0);
                crate::Surface::Plane {
                    frame: geom::Frame::new(
                        p0,
                        up * theta.cos() + along.cross(up) * theta.sin(),
                        along,
                    ),
                }
            });
            for shift in [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(600.0, -400.0, 250.0),
                Vec3::new(-300.0, 0.0, 0.0),
            ] {
                let moved = crate::transform::transform_rigid(
                    &body,
                    &geom_core::RigidMotion::translation(shift).unwrap(),
                )
                .expect("a translation is rigid");
                let read = super::super::reduce::gate_maximal_faces(
                    &moved,
                    Operand::A,
                    b,
                    geom_core::Tol::witness(),
                );
                assert!(
                    matches!(read, Err(BooleanError::NonMaximalFaces { .. })),
                    "a {share} band tilt moved by {shift:?}: {read:?}"
                );
            }
        }
    }

    /// **Two neighbours one plane by each datum and not by their sum are
    /// undecided** (`[coincidence.door]`): the brick's split top, one
    /// half lifted `0.6ε` and tilted about the diagonal by `0.6ε` over
    /// the ball enclosing both halves, whose radius is the half-diagonal.
    /// The plane ladder reads each datum Zero and so one plane. The
    /// tilt lowers the re-described plane over its own half, whose
    /// points it holds within `0.6ε`, and raises it over the other,
    /// whose far corner stands `1.2ε` off it: over both faces the pair
    /// is not shown one carrier. The merge and the maximal-faces gate
    /// read the pair through the face-pair door, so both refuse it as an
    /// undecided coincidence and neither glues it.
    #[test]
    fn neighbours_one_plane_by_each_datum_and_in_band_by_their_sum_are_undecided() {
        let (b, tol) = (band(), Tol::witness());
        let up = Vec3::new(0.0, 0.0, 1.0);
        let split = |lift: f64, tilt: f64| {
            top_split_redescribed_face(move |p0, along, _| crate::Surface::Plane {
                frame: geom::Frame::new(
                    p0 + up * lift,
                    up * tilt.cos() + along.cross(up) * tilt.sin(),
                    along,
                ),
            })
        };
        let pair_of = |body: &crate::body::Body<f64>, half| {
            let other = body
                .faces()
                .filter(|&(f, _)| f != half)
                .find_map(|(f, _)| {
                    let normal = crate::face_normal::face_plane(body, f)?.normal;
                    (normal.z > 0.5).then_some(f)
                })
                .expect("the top's other half");
            [half, other]
        };
        let (flat, half) = split(0.0, 0.0);
        let [f1, f2] = pair_of(&flat, half);
        let reach = crate::carrier_pair::pair_extent(&flat, f1, &flat, f2, b)
            .expect("the split top's extent reads")
            .reach
            .radius();
        let share = 0.6 * b.zero();
        let (body, half) = split(share, share / reach);
        let [f1, f2] = pair_of(&body, half);
        let extent = crate::carrier_pair::pair_extent(&body, f1, &body, f2, b)
            .expect("the split top's extent reads");
        let plane = |f| crate::face_normal::face_plane(&body, f).expect("a planar half");
        assert_eq!(
            geom_brep::oriented_plane_eq(&plane(f1), &plane(f2), &extent.consumed(), b),
            Ok(geom_brep::CarrierRelation::SameOriented),
            "the plane ladder reads each datum Zero"
        );
        let refusal = body
            .clone()
            .merge_coplanar_faces(tol)
            .expect_err("the merge does not glue the pair");
        assert!(
            matches!(
                refusal,
                crate::merge_faces::MergeCoplanarError::Escalated {
                    decision: crate::merge_faces::MergeDecision::NeighbourCoincidence,
                    ..
                }
            ),
            "the merge's refusal: {refusal:?}"
        );
        let gate = super::super::reduce::gate_maximal_faces(&body, Operand::A, b, tol);
        assert!(
            matches!(gate, Err(BooleanError::CoplanarNeighbours { .. })),
            "the gate's refusal: {gate:?}"
        );
    }

    /// **The maximal-faces gate levers a bend at a ball holding both
    /// faces** (F7): a disc on a block's top, its circle split into arcs
    /// of 270° and 90°, the disc bent about its diameter along `x` by an
    /// angle whose sweep reads just past the zero band over the circle's
    /// diameter. Each face is held against the other's plane over its
    /// own cover: the top, wider than the disc, reads the bend in band,
    /// so the gate refuses the pair as coplanar neighbours, where the
    /// arc's chord or sagitta (1.71 r) would read it zero and call the
    /// two faces one plane.
    #[test]
    fn the_maximal_faces_gate_reads_an_arc_past_a_half_turn_at_its_diameter() {
        let (b, tol) = (band(), Tol::witness());
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        let prism = crate::test_support_fixtures::prism_z::<f64>(&square, 0.0, 1.0, tol);
        let mut body = prism.body;
        let outer = body.get_face(prism.top_face).unwrap().outer;
        let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the top face's outer loop is a cycle");
        };
        let (center, radius) = (Point3::new(1.0, 1.0, 1.0), 0.5);
        let disc =
            crate::test_support_fixtures::plant_disc_face(&mut body, first, center, radius, tol);
        body.split_edge(disc.edge, 1.5 * std::f64::consts::PI, tol)
            .expect("the circle splits at three quarters of a turn");
        let sin = 1.1 * b.zero() / (2.0 * radius);
        let (up, along) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        body.set_face_surface_unvouched_for_tests(
            disc.face,
            crate::euler::FaceSurface::New {
                surface: crate::Surface::Plane {
                    frame: geom::Frame::new(
                        center,
                        up * (1.0 - sin * sin).sqrt() + along.cross(up) * sin,
                        along,
                    ),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let err = super::super::reduce::gate_maximal_faces(
            &body,
            Operand::A,
            b,
            geom_core::Tol::witness(),
        )
        .expect_err("a bend in band refuses");
        assert!(
            matches!(err, BooleanError::CoplanarNeighbours { .. }),
            "the bend reads in band over the top: {err:?}"
        );
    }

    /// A unit prism whose top face is split along its diagonal, one half
    /// re-described on the plane `plane` gives from the diagonal's first
    /// end, its unit direction and its length. The new surface is its
    /// own key, not its neighbour's.
    pub(in crate::boolean) fn top_split_redescribed(
        plane: impl FnOnce(Point3<f64>, Vec3<f64>, f64) -> crate::Surface<f64>,
    ) -> crate::body::Body<f64> {
        top_split_redescribed_face(plane).0
    }

    /// [`top_split_redescribed`], with the re-described half's face.
    pub(in crate::boolean) fn top_split_redescribed_face(
        plane: impl FnOnce(Point3<f64>, Vec3<f64>, f64) -> crate::Surface<f64>,
    ) -> (crate::body::Body<f64>, crate::entity::FaceKey) {
        top_split_redescribed_sized(1.0, plane)
    }

    /// [`top_split_redescribed_face`] on a prism whose square and height
    /// are `side`.
    pub(in crate::boolean) fn top_split_redescribed_sized(
        side: f64,
        plane: impl FnOnce(Point3<f64>, Vec3<f64>, f64) -> crate::Surface<f64>,
    ) -> (crate::body::Body<f64>, crate::entity::FaceKey) {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
        let prism = crate::test_support_fixtures::prism_z::<f64>(&square, 0.0, side, tol);
        let mut body = prism.body;
        let outer = body.get_face(prism.top_face).expect("the top face").outer;
        let crate::LoopBoundary::Cycle { first } =
            body.get_loop(outer).expect("its outer loop").boundary
        else {
            panic!("the top face's outer loop is a cycle");
        };
        let cycle = body.loop_cycle(first).expect("the top loop walks");
        let at = |body: &crate::body::Body<f64>, he| {
            let v = body.get_half_edge(he).expect("a live half-edge").start;
            *body
                .get_point(body.get_vertex(v).expect("a live vertex").point)
                .expect("a live point")
        };
        let (p0, p1) = (at(&body, cycle[0]), at(&body, cycle[2]));
        let half = body
            .mef_chord(
                crate::euler::MefSite::Chords {
                    he1: cycle[0],
                    he2: cycle[2],
                },
                tol,
            )
            .expect("the diagonal splits the top face");
        let diagonal = (p1 - p0).norm();
        let along = (p1 - p0) * (1.0 / diagonal);
        // Lifts RechartStrandsDescriptions: the re-described half is the gate's input; its edges are not the row.
        body.set_face_surface_unvouched_for_tests(
            half.face,
            crate::euler::FaceSurface::New {
                surface: plane(p0, along, diagonal),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a face takes a plane through its diagonal");
        // The diagonal rests in the untouched half's chart, which holds
        // it exactly; left the chord's scaffold, no result keeping it
        // passes the result gate.
        let chart = body.get_face(prism.top_face).expect("the top face").surface;
        body.set_edge_curve(
            half.edge,
            geom_brep::EdgeCurveSpec::line_between(p0, p1).at_rest_in_chart(chart, false),
            tol,
        )
        .expect("the diagonal rests in the top's chart");
        (body, half.face)
    }

    /// The split top's diagonal edge: the one edge both of whose faces
    /// are planes facing up.
    fn the_diagonal(body: &crate::body::Body<f64>, half: crate::entity::FaceKey) -> EdgeKey {
        body.edges()
            .map(|(k, _)| k)
            .find(|&k| {
                let (a, b) = crate::readback::edge_sides(body, k)
                    .expect("a live edge")
                    .faces();
                a != b && (a == half || b == half) && {
                    let other = if a == half { b } else { a };
                    matches!(
                        crate::face_normal::face_plane(body, other),
                        Some(plane) if plane.normal.z > 0.5
                    )
                }
            })
            .expect("the diagonal")
    }

    /// **Check 12's band arm is present at rest**: the split top's half
    /// bent about the diagonal by an angle whose sine over the pair's
    /// reach (half the top's diagonal) lies in the middle of the band.
    /// The merge's test reads the pair undecided, so tier 3 refuses it
    /// `MergeUndecidedAtRest` at the diagonal, carrying the merge's own
    /// escalation, and the operand gate refuses it as the same reading.
    #[test]
    fn a_pair_bent_in_band_is_merge_undecided_at_rest() {
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let up = Vec3::new(0.0, 0.0, 1.0);
        let (body, half) = top_split_redescribed_face(|p0, along, diagonal| {
            let theta = mid / (diagonal / 2.0);
            crate::Surface::Plane {
                frame: geom::Frame::new(
                    p0,
                    up * theta.cos() + along.cross(up) * theta.sin(),
                    along,
                ),
            }
        });
        let edge = the_diagonal(&body, half);
        let found = crate::validate::mergeable_at_rest_errors(&body, b, geom_core::Tol::witness());
        assert!(
            matches!(
                found.as_slice(),
                [crate::ValidationError::MergeUndecidedAtRest { edge: e, refusal }]
                    if *e == edge
                        && matches!(**refusal, crate::MergeCoplanarError::Escalated { .. })
            ),
            "check 12 reads the bent pair in band: {found:?}"
        );
        assert!(
            crate::validate_geometric(&body, geom_core::Tol::witness())
                .is_err_and(|all| all.iter().any(|f| f == &found[0])),
            "and tier 3 carries it"
        );
    }

    /// **A point inside the bent half, in band off its cover, answers**:
    /// the bent half's own corner stands in band off its re-described
    /// plane, so the point the placement door decides inside the half,
    /// on that plane, stands in band off the half's cover. That gap is no
    /// evidence two readings of the face disagree: the region is the hull
    /// of the cover and the point, and the door answers the pair in band
    /// with a point inside each face known, not refused. (Tier 3 escalates
    /// that corner, `PlanarFaceEscalated`; the door reads the pair as any
    /// reader meets it, mid-operation too.) Red where a gap in band
    /// refuses ([`crate::boolean::PairUnread::InsideDisagrees`]).
    #[test]
    fn a_point_inside_the_bent_half_in_band_off_its_cover_answers() {
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let up = Vec3::new(0.0, 0.0, 1.0);
        let (body, half) = top_split_redescribed_face(|p0, along, diagonal| {
            let theta = mid / (diagonal / 2.0);
            crate::Surface::Plane {
                frame: geom::Frame::new(
                    p0,
                    up * theta.cos() + along.cross(up) * theta.sin(),
                    along,
                ),
            }
        });
        let (fa, fb) = crate::readback::edge_sides(&body, the_diagonal(&body, half))
            .expect("a live edge")
            .faces();
        let read = crate::boolean::carrier_pair_decided(&body, fa, &body, fb, b);
        assert!(
            matches!(
                read,
                Ok(Err(geom_brep::CarrierEqError::Undecided {
                    coincidence: geom_brep::CoincidenceMeasure::Undecided(_),
                    ..
                }))
            ),
            "in band, a point inside each face known: {read:?}"
        );
    }

    /// The split top, each half on a net over the whole square, the two
    /// tilted about the diagonal by equal turns either way: their far
    /// corners stand `lift` apart, each half that off the flat square its
    /// vertices lie on. One net has a knot at each of `cuts` along x.
    fn split_top_on_nets(lift: f64, cuts: &[f64]) -> (crate::body::Body<f64>, EdgeKey) {
        let (mut body, half) = top_split_redescribed_face(|p0, along, _| crate::Surface::Plane {
            frame: geom::Frame::new(p0, Vec3::new(0.0, 0.0, 1.0), along),
        });
        let edge = the_diagonal(&body, half);
        let (p, q) = crate::query::edge_ends(&body, edge);
        let [p, q] = [p, q].map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap());
        let across = (q - p).cross(Vec3::new(0.0, 0.0, 1.0));
        let net = |lift: f64, cuts: &[f64]| {
            let knots = |inner: &[f64]| {
                let k = [&[0.0, 0.0][..], inner, &[1.0, 1.0]].concat();
                geom_core::spline::KnotVector::clamped(k, 1).unwrap()
            };
            let control: Vec<_> = ([0.0].iter().chain(cuts).chain(&[1.0]))
                .flat_map(|&x| [0.0, 1.0].map(|y| Point3::new(x, y, 1.0)))
                .map(|c| c + Vec3::new(0.0, 0.0, lift * (c - p).dot(across)))
                .collect();
            let weights = vec![1.0; control.len()];
            let net = geom::NurbsSurface::new(knots(cuts), knots(&[]), control, weights);
            crate::Surface::Nurbs(std::sync::Arc::new(net.unwrap()))
        };
        let (a, b) = crate::readback::edge_sides(&body, edge).unwrap().faces();
        let other = if a == half { b } else { a };
        for (face, net) in [
            (other, net(-lift / 2.0, &[])),
            (half, net(lift / 2.0, cuts)),
        ] {
            let key = body.get_face(face).unwrap().surface;
            *body.surface_mut(key).unwrap() = net;
        }
        (body, edge)
    }

    /// **Two neighbours on splines that nothing decides refuse** the
    /// merge, tier 3 and the boolean's own gate alike
    /// (`crates/topo/README.md`, "What else tier 3 asks"). Each half of the
    /// split top lies on a net over the whole square, the two sharing the
    /// diagonal. Their far corners in band, the refusal is the decision's
    /// own margin; on one surface with a knot inserted in one net, it is a
    /// limit that names the two faces. Within ε they are one face to merge,
    /// and well past the band they are two, and stand. Red where an
    /// undecided pair passes as two faces.
    #[test]
    fn neighbours_on_undecided_nets_refuse() {
        use crate::merge_faces::{MergeCoplanarError as Merge, MergeDecision};
        let (b, tol) = (band(), Tol::witness());
        for (lift, cuts, want) in [
            (0.5 * b.zero(), &[][..], "one"),
            (5.0 * b.zero(), &[], "in band"),
            (0.0, &[0.5], "limit"),
            (0.1, &[], "two"),
        ] {
            let (body, edge) = split_top_on_nets(lift, cuts);
            let gate = super::super::reduce::gate_maximal_faces(&body, Operand::A, b, tol);
            let found = crate::validate::mergeable_at_rest_errors(&body, b, tol);
            let merged = body.clone().merge_coplanar_faces(tol);
            let word = |refusal: &Merge| match refusal {
                Merge::Escalated {
                    decision: MergeDecision::NeighbourCoincidence,
                    diag,
                } => {
                    let off = diag.margin.diagnostic_f64_for_error_text().value().unwrap();
                    assert!((off - lift).abs() < 1e-3 * lift, "{off:e} for {lift:e}");
                    "in band"
                }
                Merge::NeighbourNetsUndecided { faces, .. } => {
                    let (f, g) = crate::readback::edge_sides(&body, edge).unwrap().faces();
                    assert!(*faces == [f, g] || *faces == [g, f]);
                    "limit"
                }
                // Read one, and then asked of the diagonal, which has no
                // row on the second net here: the pair went on as one.
                Merge::ClassUnheld { refusal } if refusal.cell == crate::EntityId::Edge(edge) => {
                    "one"
                }
                other => panic!("{lift:e}: {other:?}"),
            };
            let gate = match &gate {
                Ok(()) => "two",
                Err(BooleanError::NonMaximalFaces { edge: e, .. }) if *e == edge => "one",
                Err(BooleanError::Merge(refusal)) => word(refusal.error()),
                Err(BooleanError::ClassUnheld { refusal }) => word(&Merge::ClassUnheld {
                    refusal: refusal.clone(),
                }),
                Err(other) => panic!("the gate at {lift:e}: {other:?}"),
            };
            let at_rest = match found.as_slice() {
                [] => "two",
                [crate::ValidationError::MergeableFacesAtRest { edge: e, .. }] if *e == edge => {
                    "one"
                }
                [crate::ValidationError::MergeUndecidedAtRest { edge: e, refusal }]
                    if *e == edge =>
                {
                    word(refusal)
                }
                other => panic!("tier 3 at {lift:e}: {other:?}"),
            };
            let merge = match &merged {
                Ok(out) if out.groups.is_empty() => "two",
                Ok(_) => "one",
                Err(refusal) => word(refusal),
            };
            assert_eq!([gate, at_rest, merge], [want; 3], "{lift:e} off, {cuts:?}");
        }
    }

    /// **A slit passes check 12 and the gate**: the split top's half
    /// re-described on its own plane facing down. One plane, opposed:
    /// the merge's test reads the pair as no continuation (a slit is two
    /// sides of one sheet, never one face), so check 12 finds nothing and
    /// the operand gate passes.
    #[test]
    fn a_slit_passes_check_12_and_the_gate() {
        let b = band();
        let down = Vec3::new(0.0, 0.0, -1.0);
        let body = top_split_redescribed(|p0, along, _| crate::Surface::Plane {
            frame: geom::Frame::new(p0, down, along),
        });
        assert_eq!(
            crate::validate::mergeable_at_rest_errors(&body, b, geom_core::Tol::witness()),
            [],
            "a slit is no pair the merge glues"
        );
        let gate = super::super::reduce::gate_maximal_faces(
            &body,
            Operand::A,
            b,
            geom_core::Tol::witness(),
        );
        assert!(gate.is_ok(), "the gate passes the slit: {gate:?}");
    }

    /// **Two tiny faces leave the pair undecided**, the over-acceptance
    /// guard the edge-cover lever row stood for: the reading is levered
    /// at the pair's own reach, so on a prism of side `4·m` (`m` the
    /// middle of the band) a half bent by a large angle, near 20°,
    /// reads in band, and both check 12 and the gate refuse it
    /// undecided rather than gluing it or passing it as two planes.
    #[test]
    fn two_tiny_faces_leave_a_sizable_bend_undecided() {
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let up = Vec3::new(0.0, 0.0, 1.0);
        let side = 4.0 * mid;
        let mut bend = 0.0;
        let (body, half) = top_split_redescribed_sized(side, |p0, along, diagonal| {
            bend = (mid / (diagonal / 2.0)).asin();
            crate::Surface::Plane {
                frame: geom::Frame::new(p0, up * bend.cos() + along.cross(up) * bend.sin(), along),
            }
        });
        assert!(bend > 0.3, "a sizable bend: {bend} rad");
        let edge = the_diagonal(&body, half);
        let found = crate::validate::mergeable_at_rest_errors(&body, b, geom_core::Tol::witness());
        assert!(
            matches!(
                found.as_slice(),
                [crate::ValidationError::MergeUndecidedAtRest { edge: e, .. }] if *e == edge
            ),
            "check 12 reads the tiny pair in band: {found:?}"
        );
        let err = super::super::reduce::gate_maximal_faces(
            &body,
            Operand::A,
            b,
            geom_core::Tol::witness(),
        )
        .expect_err("the gate refuses the tiny pair");
        assert!(
            !matches!(err, BooleanError::NonMaximalFaces { .. }),
            "undecided, not glued: {err:?}"
        );
    }

    /// **Two neighbouring faces of one operand an offset in band apart
    /// end in the gate's lever and offer no declaration** (F7), on real
    /// raises: the split top's half re-described on a parallel plane an
    /// in-band offset above. Declarations name pairs across the
    /// operands, so the refusal names the maximal-faces gate's lever,
    /// and offers the tolerance its margin gives. On the same plane, or
    /// an offset inside the zero band above, the margin decides one
    /// plane: a pair the merge glues, which the gate refuses as not
    /// maximal.
    #[test]
    fn coplanar_neighbours_end_in_the_gate_lever_and_offer_no_declaration() {
        let b = band();
        let up = Vec3::new(0.0, 0.0, 1.0);
        let mid = (b.zero() + b.escalate()) / 2.0;
        for offset in [0.0, 0.5 * b.zero()] {
            let body = top_split_redescribed(|p0, along, _| crate::Surface::Plane {
                frame: geom::Frame::new(p0 + up * offset, up, along),
            });
            let err = super::super::reduce::gate_maximal_faces(
                &body,
                Operand::A,
                b,
                geom_core::Tol::witness(),
            )
            .expect_err("neighbours decided on one plane are not maximal");
            assert!(
                matches!(err, BooleanError::NonMaximalFaces { .. }),
                "offset {offset:e}: a decided plane is the merge's to glue: {err:?}"
            );
        }
        let body = top_split_redescribed(|p0, along, _| crate::Surface::Plane {
            frame: geom::Frame::new(p0 + up * mid, up, along),
        });
        let err = super::super::reduce::gate_maximal_faces(
            &body,
            Operand::A,
            b,
            geom_core::Tol::witness(),
        )
        .expect_err("neighbours an offset in band apart refuse");
        let BooleanError::CoplanarNeighbours {
            operand,
            offset: refused,
            ..
        } = err
        else {
            panic!("the gate's own refusal: {err:?}");
        };
        assert_eq!(operand, Operand::A);
        let text = err.render(geom_brep::recourse::Reading::Build);
        let problems = short_of_the_guard(&text, &[]);
        assert!(problems.is_empty(), "{problems:?}: {text}");
        assert!(
            text.starts_with(&format!(
                "two neighbouring faces of the first operand lie on one plane, or nearly ({}). ",
                refused.payload()
            )) && text.contains(NEIGHBOUR_ENDING)
                && !text.contains("declare")
                && !text.contains("exactly"),
            "{text}"
        );
        let m = point_margin(&refused);
        assert_eq!(offered_below(&text), offer_at(Some(m)), "{text}");
    }

    /// **The two definite arms, and the maximal-faces gate's, pass the
    /// refusal-shape guard and offer no declaration**: the curved pierce
    /// frontier ends in the coincidence's lever without the tolerance; the
    /// pierce curvature, on both refused verdicts, names its lever, with
    /// the tolerance a zero-band margin gives.
    #[test]
    fn the_definite_arms_offer_no_declaration() {
        use crate::entity::FaceKey;
        use geom_brep::recourse::Refused;
        let b = band();
        let zero_margin = 0.5 * b.zero();
        let diag = diag_of(MarginDiag::value((b.zero() + b.escalate()) / 2.0));
        let face = FaceKey::default();
        let rows: [(&str, BooleanError, Option<f64>); 4] = [
            (
                "curved pierce",
                BooleanError::CurvedPierceUnsupported {
                    operand: Operand::A,
                    face,
                    edge: EdgeKey::default(),
                    band: b,
                    trim: None,
                },
                None,
            ),
            (
                "pierce curvature at zero",
                BooleanError::CurvedSectorSideUnsupported {
                    verdict: Refused::Zero(Classified {
                        margin: MarginDiag::value(zero_margin),
                        band: b,
                        predicate: geom_core::test_support::StandIn::Reading.erased(),
                    }),
                },
                Some(zero_margin),
            ),
            (
                "pierce curvature, negative",
                BooleanError::CurvedSectorSideUnsupported {
                    verdict: Refused::Negative {
                        margin: MarginDiag::value(-1e-3),
                    },
                },
                None,
            ),
            (
                "coplanar neighbours",
                BooleanError::CoplanarNeighbours {
                    operand: Operand::B,
                    faces: [face, face],
                    offset: diag,
                },
                Some(point_margin(&diag)),
            ),
        ];
        for (name, err, offer) in rows {
            let text = err.render(geom_brep::recourse::Reading::Build);
            let problems = short_of_the_guard(&text, &[]);
            assert!(problems.is_empty(), "{name}: {problems:?}: {text}");
            assert!(!text.contains("declare"), "{name}: {text}");
            assert_eq!(offered_below(&text), offer_at(offer), "{name}: {text}");
        }
        let pierce = BooleanError::CurvedPierceUnsupported {
            operand: Operand::A,
            face,
            edge: EdgeKey::default(),
            band: b,
            trim: None,
        }
        .render(geom_brep::recourse::Reading::Build);
        assert!(
            pierce.ends_with(geom_core::MOVE_RECOURSE),
            "the frontier's definite half keeps its in-band sibling's levers, less the \
             tolerance: {pierce}"
        );
        for verdict in [
            Refused::Zero(Classified {
                margin: MarginDiag::value(zero_margin),
                band: b,
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            }),
            Refused::Negative {
                margin: MarginDiag::value(-1e-3),
            },
        ] {
            let text = BooleanError::CurvedSectorSideUnsupported { verdict }
                .render(geom_brep::recourse::Reading::Build);
            assert!(
                text.contains(PIERCE_LEVER),
                "the definite pierce curvature tells its in-band sibling's story: {text}"
            );
        }
    }

    /// **A parallelism read over a negative arm, and the maximal-faces
    /// gate's rungs, each end where their own door can reach** (D4 ¶1
    /// (i)). Two perpendicular planes over an extent whose radius reads
    /// negative take the plane ladder's `Norm` rung (the norm gate's
    /// rejection of a negative parallelism margin): no caller's extent
    /// reads negative, so it ends as a defect at every Boolean door, with
    /// no declaration, and its sentence asks the question that stays
    /// open. The
    /// maximal-faces gate compares two faces of one operand, which no
    /// declaration names: a real in-band parallelism raise there (two
    /// neighbours bent by an in-band angle over a unit extent) and a
    /// real orientation raise (coincident neighbours over an extent in
    /// the band) end in the gate's lever, the former with the tolerance
    /// its margin gives and the latter with none, since either
    /// orientation leaves the faces coplanar.
    #[test]
    fn a_negative_arm_and_the_neighbour_gate_end_where_their_door_reaches() {
        use geom_brep::{CarrierEqError, ConsumedExtent, PlaneDesc, PlaneRung, oriented_plane_eq};
        let b = band();
        let (z, e) = (b.zero(), b.escalate());
        let (flat, _) = planes(1.0);
        let wall = PlaneDesc {
            origin: Point3::new(0.0, 0.0, 1.0),
            normal: Vec3::new(1.0, 0.0, 0.0),
        };
        let Err(CarrierEqError::Escalated {
            rung: PlaneRung::Norm,
            diag,
        }) = oriented_plane_eq(&flat, &wall, &ConsumedExtent::arm(-1.0), b)
        else {
            panic!("a negative arm takes the norm's own rung");
        };
        let text =
            BooleanError::escalated_on(BooleanDecision::of_plane_rung(PlaneRung::Norm), diag)
                .render(geom_brep::recourse::Reading::Build);
        let problems = short_of_the_guard(&text, &[]);
        assert!(problems.is_empty(), "{problems:?}: {text}");
        assert_eq!(
            text,
            format!(
                "whether two planes are parallel over an extent whose lever arm reads negative \
                 is undecided: margin -1e0 lies past the ambiguity band ({z:e}, {e:e}) — a \
                 decided sign this decision cannot use. {KERNEL_DEFECT_ENDING}"
            ),
            "a negative arm is a defect, asked as the question it leaves open"
        );
        const GATE: &str = "Recourse: merge the two faces into one (merge_coplanar_faces), \
                            or tilt one to meet at a clear angle along an edge spanning \
                            clearly more than the tolerance";
        let theta = (z + e) / 2.0;
        let bent = PlaneDesc {
            origin: Point3::new(0.0, 0.0, 1.0),
            normal: Vec3::new(theta.sin(), 0.0, theta.cos()),
        };
        for (p2, extent, rung) in [
            (bent, 1.0, PlaneRung::Parallel),
            (flat, (z + e) / 2.0, PlaneRung::Orientation),
        ] {
            let err = oriented_plane_eq(&flat, &p2, &geom_brep::ConsumedExtent::arm(extent), b)
                .expect_err("the gate's rung refuses");
            let CarrierEqError::Escalated { rung: got, diag } = err else {
                panic!("{rung:?}: an escalation: {err:?}");
            };
            assert_eq!(got, rung);
            let text = BooleanError::escalated_on(BooleanDecision::of_plane_rung(rung), diag)
                .render(geom_brep::recourse::Reading::Build);
            let problems = short_of_the_guard(&text, &[]);
            assert!(problems.is_empty(), "{rung:?}: {problems:?}: {text}");
            assert!(
                text.starts_with(
                    "whether two neighbouring faces of one operand lie on one plane is \
                     undecided: "
                ) && text.contains(GATE)
                    && !text.contains("declare"),
                "{rung:?}: {text}"
            );
            assert_eq!(offered_below(&text), None, "{rung:?}: {text}");
        }
    }

    /// Every reading of a [`OneQuestion`] family raises under the question
    /// named here, carrying its own reading.
    #[test]
    fn a_family_of_one_question_raises_under_it() {
        fn raises<D: OneQuestion>(question: BooleanDecision) {
            let b = band();
            let mid = f64::midpoint(b.zero(), b.escalate());
            for &read in D::ALL {
                let escalation = crate::validate::decide(read, geom_core::Margin::of(mid), b)
                    .expect_err("a margin inside the band");
                assert_eq!(
                    BooleanError::from(escalation).escalated(),
                    Some((question, escalation.erased())),
                    "{read:?}"
                );
            }
        }
        let sectors = BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot);
        raises::<super::super::ZipRead>(BooleanDecision::SelfCheck(SelfCheck::SeamSense));
        raises::<super::super::node::NodeRead>(sectors);
        raises::<crate::CrossingsApartRead>(BooleanDecision::VertexOnVertex);
        raises::<super::super::ops::interior_cuts::InteriorCutRead>(BooleanDecision::Sphere(
            SphereQuestion::CutIn,
        ));
        raises::<crate::FateRead>(sectors);
        raises::<crate::LineWedgeRead>(BooleanDecision::CoincidentWedges);
        raises::<geom_brep::ConicBendRead>(BooleanDecision::ConicBend);
        raises::<crate::ArcOrderRead>(BooleanDecision::Coincidence(
            Coincide::EdgeOnCurvedFace,
            DeclarationRead::Moot,
        ));
    }

    /// The insertion's readings ask how the sectors at the point coincide,
    /// but for the germ line, which the pair search has read definite: in
    /// band there, it is the kernel's own check.
    #[test]
    fn an_insertion_reading_raises_under_its_own_question() {
        use super::super::insert::InsertRead as R;
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let sectors = BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot);
        for (reading, question) in [
            (R::MovedRay, sectors),
            (R::BesideFlush, sectors),
            (R::SharedCutOrder, sectors),
            (R::GermLine, BooleanDecision::SelfCheck(SelfCheck::GermLine)),
        ] {
            let escalation = crate::validate::decide(reading, geom_core::Margin::of(mid), b)
                .expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((question, escalation.erased())),
                "{reading:?}"
            );
        }
    }

    /// The rider's readings ask six questions, each reading one: named
    /// here by the raise a site gets.
    #[test]
    fn a_rider_reading_raises_under_its_own_question() {
        use crate::SlitRead as R;
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let sectors = BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot);
        let on_curved =
            BooleanDecision::Coincidence(Coincide::EdgeOnCurvedFace, DeclarationRead::Moot);
        for (reading, question) in [
            (
                R::ClosePoleSide,
                BooleanDecision::Sphere(SphereQuestion::CutIn),
            ),
            (R::RiderOnCurved, on_curved),
            (R::RiderSpiricOffAxis, on_curved),
            (R::RiderSpiricTwoOvals, on_curved),
            (R::RiderSpiricTwoOvalsFloor, on_curved),
            (R::RiderWallSide, sectors),
            (R::RiderWallSideStraddle, sectors),
            (R::RiderWallCoplanar, sectors),
            (R::RiderWallBendAcross, sectors),
            (R::RiderWallBendAcrossStraddle, sectors),
            (R::PassAfterLeaving, BooleanDecision::RiderPass),
            (R::PassStraddle, BooleanDecision::RiderPass),
            (R::PassBendStraddle, BooleanDecision::RiderPass),
            (R::ClosedDisc, BooleanDecision::ClosedDisc),
            (R::PartingOrder, BooleanDecision::PartingOrder),
            (R::PartingOnePoint, BooleanDecision::PartingOrder),
            (R::PartingStraddle, BooleanDecision::PartingOrder),
        ] {
            let escalation = crate::validate::decide(reading, geom_core::Margin::of(mid), b)
                .expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((question, escalation.erased())),
                "{reading:?}"
            );
        }
    }

    /// Whether a direction is within a corner asks how the corners
    /// overlap, with the declaration the site read.
    #[test]
    fn a_within_reading_raises_the_sectors_coincidence() {
        use crate::WithinSectorRead as R;
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let spent = DeclarationRead::Spent(crate::contact::GlueClass::Tangent);
        for reading in [
            R::PartnerTilt,
            R::PartnerTiltStraddle,
            R::Within,
            R::WithinStraddle,
        ] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            for (read, held) in [(None, DeclarationRead::Moot), (Some(spent), spent)] {
                assert_eq!(
                    BooleanError::with_read(escalation, read).escalated(),
                    Some((
                        BooleanDecision::Coincidence(Coincide::Sectors, held),
                        escalation.erased()
                    )),
                    "{reading:?}"
                );
            }
        }
    }

    /// A corner bound's side of a face asks one of two questions, by what
    /// was read of it.
    #[test]
    fn a_bound_side_reading_raises_under_its_own_question() {
        use crate::BoundSideRead as R;
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let side = BooleanDecision::Coincidence(Coincide::SectorSide, DeclarationRead::Moot);
        for (reading, question) in [
            (R::ChordSide, side),
            (R::WitnessSide, side),
            (R::SectorSideCurved, BooleanDecision::PierceCurvature),
        ] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((question, escalation.erased())),
                "{reading:?}"
            );
        }
    }

    /// Every reading of a rim asks the rim's coincidence, with the
    /// declaration the site read; where the touch runs on it, the junction
    /// end's.
    #[test]
    fn a_rim_reading_raises_the_rims_coincidence() {
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let spent = DeclarationRead::Spent(crate::contact::GlueClass::Tangent);
        for &reading in <crate::RimWedgeRead as geom_core::decision::Decision>::ALL {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::with_read(escalation, Some(spent)).escalated(),
                Some((
                    BooleanDecision::Coincidence(Coincide::Rim, spent),
                    escalation.erased()
                )),
                "{reading:?}"
            );
        }
        let escalation = crate::validate::decide(crate::TouchExtentRead::InExtent, mid, b)
            .expect_err("a margin inside the band");
        assert_eq!(
            BooleanError::from(escalation).escalated(),
            Some((BooleanDecision::JunctionEndOnRim, escalation.erased()))
        );
    }

    /// The operation's readings of balls, vertices and a sphere's cut each
    /// ask the question named here.
    #[test]
    fn an_operation_reading_raises_under_its_own_question() {
        use crate::BooleanOpsRead as R;
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let sphere = BooleanDecision::Sphere;
        for (reading, question) in [
            (R::SphereExtentGap, sphere(SphereQuestion::AgainstPlane)),
            (R::SphereSphereGap, sphere(SphereQuestion::Apart)),
            (R::SphereSphereNested, sphere(SphereQuestion::Nested)),
            (R::SharedRecordPoints, BooleanDecision::VertexOnVertex),
            (R::CarriedMintedMeeting, BooleanDecision::VertexOnVertex),
            (R::OneVertex, BooleanDecision::VertexOnVertex),
            (R::SphereCutHitPole, sphere(SphereQuestion::CutIn)),
            (R::SphereCutVertex, sphere(SphereQuestion::CutIn)),
            (R::SphereCutArcSeam, sphere(SphereQuestion::CutIn)),
            (R::SphereCutOrder, sphere(SphereQuestion::CutIn)),
            (R::SphereCutPole, sphere(SphereQuestion::CutIn)),
            (R::SphereCutSpan, sphere(SphereQuestion::CutIn)),
        ] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((question, escalation.erased())),
                "{reading:?}"
            );
        }
    }

    /// Germs the star's order cannot tell apart ask how the sectors
    /// coincide; the sense of two directions on one line, which way they
    /// run.
    #[test]
    fn a_germ_order_reading_raises_under_its_own_question() {
        use crate::GermOrderRead as R;
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let sectors = BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot);
        for (reading, question) in [
            (R::Side, sectors),
            (R::Order, sectors),
            (R::Sense, BooleanDecision::DirectionSense),
        ] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((question, escalation.erased())),
                "{reading:?}"
            );
        }
    }

    /// A junction end's side, and two touching sheets' parting, each ask
    /// the question their own name states.
    #[test]
    fn a_junction_end_and_a_touch_raise_under_their_own_questions() {
        use crate::{JunctionRead, TouchSheetsRead};
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let side = crate::validate::decide(JunctionRead::Side, mid, b)
            .expect_err("a margin inside the band");
        assert_eq!(
            BooleanError::from(side).escalated(),
            Some((BooleanDecision::JunctionEndSide, side.erased()))
        );
        for reading in [TouchSheetsRead::Part, TouchSheetsRead::Straddle] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::with_read(escalation, None).escalated(),
                Some((
                    BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot),
                    escalation.erased()
                )),
                "{reading:?}"
            );
        }
    }

    /// A vertex's side of a face asks one of three coincidences, each
    /// reading one, and looks the declaration up under its own.
    #[test]
    fn a_vertex_face_reading_raises_under_its_own_question() {
        use crate::VertexFaceRead as R;
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let spent = DeclarationRead::Spent(crate::contact::GlueClass::Tangent);
        for (reading, which) in [
            (R::Plane, Coincide::VertexOnFace),
            (R::Curved, Coincide::VertexOnCurvedFace),
            (R::Covered, Coincide::VertexOnCoveredFace),
        ] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            let raised = BooleanError::reading(escalation, |asked| {
                assert_eq!(asked, which, "{reading:?} looks its own coincidence up");
                spent
            });
            assert_eq!(
                raised.escalated(),
                Some((
                    BooleanDecision::Coincidence(which, spent),
                    escalation.erased()
                )),
                "{reading:?}"
            );
        }
    }

    /// The vertex section's readings ask one coincidence, with the read
    /// their site hands over.
    #[test]
    fn a_vertex_section_reading_raises_under_its_own_question() {
        use crate::VertexSectionRead as R;
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let spent = DeclarationRead::Spent(crate::contact::GlueClass::Tangent);
        for reading in [R::Side, R::Sine, R::SineStraddle] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::with_read(escalation, Some(spent)).escalated(),
                Some((
                    BooleanDecision::Coincidence(Coincide::VertexOnSection, spent),
                    escalation.erased()
                )),
                "{reading:?}"
            );
        }
    }

    /// The fan's readings ask three coincidences, each reading one, and
    /// its nappe's carries the read its site hands over.
    #[test]
    fn a_fan_reading_raises_under_its_own_question() {
        use crate::FanRead as R;
        let b = band();
        let mid = geom_core::Margin::of(f64::midpoint(b.zero(), b.escalate()));
        for (reading, which) in [
            (R::Side, Coincide::Sectors),
            (R::SheetsParallel, Coincide::Sectors),
            (R::Meet, Coincide::Sectors),
            (R::Coaxial, Coincide::Sectors),
            (R::OneCone, Coincide::Sectors),
            (R::BoundsAlong, Coincide::Sectors),
            (R::Parallel, Coincide::CornerCrossing),
            (R::ShareApex, Coincide::Section),
        ] {
            let escalation =
                crate::validate::decide(reading, mid, b).expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((
                    BooleanDecision::Coincidence(which, DeclarationRead::Moot),
                    escalation.erased()
                )),
                "{reading:?}"
            );
        }
        let spent = DeclarationRead::Spent(crate::contact::GlueClass::Tangent);
        let escalation = crate::validate::decide(crate::FanNappeRead::Nappe, mid, b)
            .expect_err("a margin inside the band");
        assert_eq!(
            BooleanError::with_read(escalation, Some(spent)).escalated(),
            Some((
                BooleanDecision::Coincidence(Coincide::Sectors, spent),
                escalation.erased()
            ))
        );
    }

    /// The join's readings ask two questions, each reading one.
    #[test]
    fn a_join_reading_raises_under_its_own_question() {
        use crate::GermJoinRead as R;
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let join = BooleanDecision::Coincidence(Coincide::Join, DeclarationRead::Moot);
        for (reading, question) in [
            (R::FootSpeed, join),
            (R::Chord, join),
            (R::FootTravel, join),
            (R::LineTravel, join),
            (R::Nearest, join),
            (R::OnRuling, join),
            (R::ShareApex, join),
            (R::FootHeading, join),
            (R::FootAhead, join),
            (R::EdgeHeading, join),
            (R::Facing, join),
            (
                R::ConesShareApex,
                BooleanDecision::Coincidence(Coincide::Section, DeclarationRead::Moot),
            ),
            (
                R::ApexCoaxial,
                BooleanDecision::Coincidence(Coincide::Section, DeclarationRead::Moot),
            ),
        ] {
            let escalation = crate::validate::decide(reading, geom_core::Margin::of(mid), b)
                .expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((question, escalation.erased())),
                "{reading:?}"
            );
            if let Some(words) = crate::decision_words(reading.erased()) {
                assert_eq!(words, question.subject(), "{reading:?}");
            }
        }
    }

    /// The sector pass's readings ask four coincidences, each reading
    /// one.
    #[test]
    fn a_sector_reading_raises_under_its_own_question() {
        use crate::SectorPairRead as R;
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for (reading, which) in [
            (R::Wall, Coincide::Sectors),
            (R::RunsIntoBend, Coincide::Sectors),
            (R::CrescentAcross, Coincide::Sectors),
            (R::Crescent, Coincide::Sectors),
            (R::RunAhead, Coincide::Sectors),
            (R::CutOnRay, Coincide::Sectors),
            (R::BoundsParallel, Coincide::Sectors),
            (R::GermTiePlane, Coincide::EdgeOnPlane),
            (R::DepartureSense, Coincide::SectorSide),
            (R::FaceDeparture, Coincide::SectorSide),
            (R::FaceDepartureOneSided, Coincide::SectorSide),
            (R::WallDeparture, Coincide::Sectors),
            (R::WallDepartureOneSided, Coincide::Sectors),
            (R::EdgesCollinear, Coincide::EdgeOnEdge),
        ] {
            let escalation = crate::validate::decide(reading, geom_core::Margin::of(mid), b)
                .expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((
                    BooleanDecision::Coincidence(which, DeclarationRead::Moot),
                    escalation.erased()
                )),
                "{reading:?}"
            );
        }
    }

    /// A touch's overlap raises under its locus's coincidence, with the read
    /// its site hands over.
    #[test]
    fn a_touchs_overlap_raises_under_its_locus() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let spent = DeclarationRead::Spent(crate::contact::GlueClass::Tangent);
        let escalation = crate::validate::decide(
            crate::TouchLocusRead::LineOverlap,
            geom_core::Margin::of(mid),
            b,
        )
        .expect_err("a margin inside the band");
        assert_eq!(
            BooleanError::with_read(escalation, Some(spent)).escalated(),
            Some((
                BooleanDecision::Coincidence(Coincide::TangentLocus, spent),
                escalation.erased()
            ))
        );
    }

    /// The pierce's readings ask three questions, each reading one.
    #[test]
    fn a_pierce_reading_raises_under_its_own_question() {
        use crate::VertexGlueRead as R;
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let sectors = BooleanDecision::Coincidence(Coincide::Sectors, DeclarationRead::Moot);
        for (reading, question) in [
            (R::NodeCapLine, sectors),
            (R::NodeEdgeSector, sectors),
            (R::NodeRimWedge, sectors),
            (R::GermLine, sectors),
            (R::PierceGermLine, sectors),
            (R::NodeCapsParallel, sectors),
            (R::HeldPierceCurved, BooleanDecision::PierceCurvature),
            (
                R::HeldOnCurved,
                BooleanDecision::Coincidence(Coincide::VertexOnFace, DeclarationRead::Moot),
            ),
        ] {
            let escalation = crate::validate::decide(reading, geom_core::Margin::of(mid), b)
                .expect_err("a margin inside the band");
            assert_eq!(
                BooleanError::from(escalation).escalated(),
                Some((question, escalation.erased())),
                "{reading:?}"
            );
        }
    }

    /// A reading whose question carries the site's read of the declaration
    /// raises under its own coincidence with that read, and with none
    /// where the site takes no declaration.
    #[test]
    fn a_coincidence_reading_raises_with_the_read_its_site_hands_over() {
        use crate::FactoredCrossingRead as R;
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let spent = DeclarationRead::Spent(crate::contact::GlueClass::Tangent);
        for &reading in R::ALL {
            let which = match reading {
                R::InBisector => Coincide::EdgeOnCurvedFace,
                R::PlaneSide | R::EndOnPartner => Coincide::VertexOnCurvedFace,
            };
            let escalation = crate::validate::decide(reading, geom_core::Margin::of(mid), b)
                .expect_err("a margin inside the band");
            for (read, want) in [(Some(spent), spent), (None, DeclarationRead::Moot)] {
                assert_eq!(
                    BooleanError::with_read(escalation, read).escalated(),
                    Some((
                        BooleanDecision::Coincidence(which, want),
                        escalation.erased()
                    )),
                    "{reading:?}"
                );
            }
        }
    }

    /// The storing door's decisions (`geom_brep::certify`'s admit side and
    /// `geom_brep::curve_face::store`'s lift) have words of their own: a
    /// refusal or a flip under either never reads as a bare name.
    #[test]
    fn the_storing_doors_decisions_have_their_words() {
        for name in [
            geom_brep::StoredRootRead::ConicOn.erased(),
            geom_brep::StoredRootRead::SplineFaceOn.erased(),
            geom_brep::StoredRootRead::ConicBracket.erased(),
            geom_brep::LiftRead::Slope.erased(),
        ] {
            let words = super::super::decision_words(name);
            assert!(
                words.is_some_and(|w| w.starts_with("whether ") && !w.contains(':')),
                "{name}: {words:?}"
            );
        }
    }
}
