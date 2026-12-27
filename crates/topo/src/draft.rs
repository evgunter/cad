//! `draft_faces`: tilting a solid's plane and round walls away from a pull
//! direction (`docs/DRAFT-DESIGN.md`, DR1, DR2, DR4, DR5).
//!
//! **Draft** gives each selected wall one angle with the **pull
//! direction**, the way a part leaves its mould. A wall turns about its
//! **pivot line**, the line it meets the **neutral plane** in, so the
//! section of the part by the neutral plane does not change.
//!
//! # What the angle means
//!
//! The angle is the wall's own angle with the pull after the draft, and
//! not a turn added to the lean it had. A drafted wall's outward unit
//! normal `n'` satisfies `n' · pull = sin(angle)`. So:
//!
//! - **a positive angle turns the wall's outward normal toward the
//!   pull**, and the wall can be seen from the side the part is pulled
//!   to. The same is true of every selected wall, so a part whose walls
//!   are all drafted by a positive angle leaves its mould along the pull;
//! - **on the pull's side of the neutral plane** such a wall leans into
//!   its material: the part is narrower there than its section at the
//!   neutral plane. **On the other side** it leans out of it, and the
//!   part is wider there. A box drafted from its middle narrows toward
//!   the pull all the way up;
//! - **a pocket's wall** follows the same rule. Its outward normal points
//!   into the pocket, so a positive angle opens the pocket toward the
//!   pull: wider than its section at the neutral plane on the pull's
//!   side, and narrower on the other;
//! - a negative angle is the reverse of each: an undercut;
//! - **angle zero** makes a wall parallel to the pull. On a wall that
//!   already is, it changes nothing beyond rounding.
//!
//! A wall that was parallel to the pull, with a neutral plane square to
//! it, turns by exactly the angle. A wall that leaned already turns by
//! the difference.
//! Where the neutral plane is not square to the pull, or a wall runs
//! askew of both, the wall still turns about its pivot line and still
//! ends at the angle with the pull. A wall whose pivot line leans on the
//! pull has a steepest angle it can reach, since the line stays in it,
//! and an angle past that is refused ([`DraftError::TooSteep`]).
//!
//! **A round wall**, a cylinder whose axis runs along the pull and square
//! to the neutral plane, becomes the cone about its axis through the
//! circle it meets the neutral plane in. Its angle with the pull is then
//! the one asked for all the way round. A plane that it ran smoothly into
//! runs smoothly into the cone where both are drafted, so a wall, the
//! round on its edge and the next wall are selected together.
//!
//! # What it builds
//!
//! It is one pass that changes geometry alone. A drafted wall gets a new
//! surface, the edges and vertices at it new carriers and new points, and
//! **every key survives**: a drafted face keeps its key and has no birth
//! row (DR5). Everything is decided before a clone of the body is
//! written, and the clone is finished once.
//!
//! What it does not select holds its surface. A face beside a drafted
//! wall keeps its plane or its curved surface, and its boundary slides in
//! it: a hole keeps its cylinder, and its rim becomes the section of that
//! cylinder by the turned wall.
//!
//! # What it serves, and what it refuses
//!
//! - A **selected wall** is a plane or a cylinder
//!   ([`DraftError::WallKind`]). A cylinder that leans from the pull, or
//!   that the neutral plane cuts askew, has no cone
//!   ([`DraftError::RoundLeans`]), and one that reaches where its radius
//!   comes to nothing refuses ([`DraftError::RunsOut`]).
//! - A **curved face that a drafted wall crosses**, along an edge or at a
//!   vertex, holds, and the wall's edge on it is derived as an offset
//!   derives one (`crate::offset_derive`). Where the wall at the asked
//!   angle no longer crosses it, the draft refuses
//!   ([`DraftError::LeavesNeighbour`]), as a wall soon does that all but
//!   runs smoothly into it. Where their section or a
//!   corner of it is one the kernel makes no edge of, such as a parabola
//!   on a cone, or runs over a seam of it, the refusal says which
//!   ([`DraftError::NeighbourUnserved`]).
//! - A **face that a drafted wall runs smoothly into**, as into a fillet,
//!   has to be drafted with it. One that was not selected is refused
//!   ([`DraftError::NeighbourTangent`]).
//! - A **wall split in several faces** is one wall: faces on one surface
//!   with one outward side turn together about one pivot line, and the
//!   line has to cross one of them, or the span between them. A face on
//!   that surface that was not selected holds, unless it touches one that
//!   was ([`DraftError::WallInPart`]).
//! - A **vertex of more than three faces** drafts where its planes still
//!   meet in one point, and is refused where they do not
//!   ([`DraftError::Corner`]): the vertex would have to split in two.
//!
//! # The three ways a draft goes wrong
//!
//! Each is a predicate over a length, decided before the result is
//! finished (DR2):
//!
//! - **the pivot line does not cross the wall**
//!   ([`DraftError::PivotMissesWall`]): the heights of the wall's
//!   vertices over the neutral plane do not reach zero. A neutral plane
//!   through an end of the wall crosses it;
//! - **a wall sweeps past its neighbour** ([`DraftError::SweptPast`]): an
//!   edge would be left with no length, or run or climb the other way,
//!   which is more than has to be refused (`runs_forward`);
//! - **two walls interfere**: two faces, one of them changed, meet away
//!   from where they are joined ([`DraftError::Interfere`]), or a wall
//!   has passed a whole feature without crossing it, or has carried its
//!   own solid into another ([`DraftError::Passes`],
//!   [`DraftError::PassEachOther`]). The question is of the faces, never of
//!   the planes run on past their edges.
//!
//! # Why the body that comes back does not cross itself
//!
//! The gate every finished body passes asks how a face's loops stand to
//! each other and nothing further, so the draft asks the rest. Four
//! readings together answer:
//!
//! 1. **no two edges of a changed face meet** away from the vertices they
//!    share, in one loop or in two. An edge that crosses itself, as a
//!    spline can, is not read
//!    (`work/shell/an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset.md`),
//!    and what 2 to 4 say rests on there being none;
//! 2. **the loops nest as they have to**: every hole is inside the outer
//!    loop and outside every other hole. With 1, the face is one region
//!    of its plane, and the parity by which a line cuts it is right. How
//!    the loops of a curved face nest is the gate's own question;
//! 3. **two faces meet only in the edges and vertices they share.** Two
//!    flat faces are cut by the line their planes share, and the cuts are
//!    compared off what the faces share on that line. Taking off a shared
//!    edge hides nothing, since by 1 nothing else of either face's
//!    boundary reaches its inside. A pair with a curved face in it goes to
//!    the clearance engine, unless the edges that they share leave them
//!    nowhere else to meet (`meet_in_their_edges`) or what the walls swept
//!    cannot reach it (`stood_apart`). A pair of faces that both hold is asked too: one of
//!    them can grow into the other where no wall touches either;
//! 4. **every two shells stand to each other as they stood.** By 3 their
//!    surfaces are apart, so one vertex of each says whether either is
//!    inside the other, and both are asked.
//!
//! Two faces on one plane are not cut, and need not be. Where they overlap,
//! an edge of one of them runs inside the other or along its boundary. The
//! face across that edge, or the first one off the plane going round the
//! edge's end, then meets the other face along a length they do not share,
//! which 3 reads.

use geom_brep::EdgeCurveSpec;
use geom_brep::recourse::{ReadAt, read_at};
use geom_core::k_stats::decide;
use geom_core::{
    Angle, Band, BandError, Decide, Indeterminate, Margin, NOT_YET_ENDING, Point3, Real,
    RigidMotion, Sign, Tol, UnitVec3, Vec3,
};

use crate::attach::Redescription;
use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, EntityId, FaceKey, LoopKey, ShellKey, VertexKey};
use crate::geometry::SurfaceKey;
use crate::live::proven;
use crate::offset_together::{CornerMiss, corner_arms, solve_planar_corner};
use crate::replace_face::ReplaceFaceError;

geom_core::decisions! {
    /// What a draft reads of its walls, edges and features.
    pub enum DraftRead {
        /// A wall rises over the neutral plane.
        WallRise,
        /// The neutral plane passes a wall by.
        PivotGap,
        /// The angle is below a right angle.
        AngleRange,
        /// The pivot line lets the wall reach the angle.
        AngleReach,
        /// The wall faces away from the pull's own direction.
        WallFacing,
        /// The drafted wall is clear of the neutral plane.
        WallClearOfNeutral,
        /// An edge runs forward, with a length.
        EdgeForward,
        /// Which side of a wall a feature is on.
        FeatureSide,
        /// A wall crosses a spline face beside it at an angle.
        WallCrosses,
        /// A round wall's axis runs along the pull.
        RoundAlongPull,
        /// The neutral plane is square to a round wall's axis.
        RoundAcrossNeutral,
        /// The angle moves a round wall, and which way.
        RoundTurns,
        /// A round wall keeps a radius at its ends.
        RoundRadius,
    }
}

/// **The neutral plane**: a point of it and its unit normal (DR4). A
/// draft reads the plane alone, so the normal may point either way.
#[derive(Clone, Copy, Debug)]
pub struct NeutralPlane<T: Real> {
    /// A point of the plane.
    pub origin: Point3<T>,
    /// Its unit normal.
    pub normal: UnitVec3<T>,
}

/// **What a draft asks for**: the pull direction, the neutral plane and
/// the angle (module docs, "What the angle means").
#[derive(Clone, Copy, Debug)]
pub struct Draft<T: Real> {
    /// The direction the part is pulled out of its mould in.
    pub pull: UnitVec3<T>,
    /// The plane whose section of the part stays fixed.
    pub neutral: NeutralPlane<T>,
    /// The angle each wall makes with the pull afterwards: positive
    /// turns its outward normal toward the pull.
    pub angle: Angle<T>,
}

/// What [`draft_faces`] built.
#[derive(Debug)]
pub struct Drafted<T: crate::props::AtRestPolicy> {
    /// The drafted body, finished. Every key is the operand's.
    pub body: T::Finished,
    /// The operand's geometry, which a record is carried by.
    source: crate::SourceGeometry,
}

impl<T: crate::props::AtRestPolicy> Drafted<T> {
    /// **What the draft made of each operand cell**: every one survives
    /// under its own key, and one whose geometry changed is read as
    /// changed ([`crate::Lineage::from_source`]).
    #[must_use]
    pub fn lineage(&self) -> crate::Lineage {
        crate::Lineage::new().from_source(self.source.clone())
    }
}

/// **The question a draft could not decide** ([`DraftError::Undecided`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftQuestion {
    /// Whether the angle is below a right angle.
    Angle,
    /// Whether the pivot line crosses the wall.
    Pivot,
    /// Whether the wall faces straight along the pull.
    FacesPull,
    /// Whether the wall can lean as far as the angle about its pivot line.
    Reach,
    /// Whether the drafted wall is clear of the neutral plane.
    ClearOfNeutral,
    /// Whether the planes at a corner still meet in one point.
    Corner,
    /// Whether an edge keeps a length.
    Sweep,
    /// Whether a wall runs smoothly into a curved face beside it.
    Smooth,
    /// Whether a wall still crosses a curved face beside it.
    Crosses,
    /// Whether two faces meet away from where they are joined.
    Interference,
    /// Whether a round wall stands square on the neutral plane, along the
    /// pull.
    Upright,
    /// Whether the angle moves a round wall at all.
    Turns,
    /// Whether a round wall keeps a radius to its ends.
    Radius,
}

impl DraftQuestion {
    /// The question, as the subject of a sentence.
    const fn subject(self) -> &'static str {
        match self {
            Self::Angle => "whether the draft angle is below 90 degrees",
            Self::Pivot => "whether the neutral plane crosses a wall to draft",
            Self::FacesPull => "whether a wall to draft faces straight along the pull",
            Self::Reach => "whether a wall can lean as far as the draft angle",
            Self::ClearOfNeutral => "whether a drafted wall stays clear of the neutral plane",
            Self::Corner => "whether the faces at a drafted corner still meet in one point",
            Self::Sweep => "whether an edge beside a drafted wall keeps a length",
            Self::Smooth => "whether a wall to draft runs smoothly into a curved face beside it",
            Self::Crosses => "whether a drafted wall still crosses a curved face beside it",
            Self::Interference => "whether a drafted wall stays clear of the other faces",
            Self::Upright => {
                "whether a round wall to draft runs along the pull and square to the neutral plane"
            }
            Self::Turns => "whether the draft angle moves a round wall at all",
            Self::Radius => "whether a drafted round wall keeps a radius up to its ends",
        }
    }

    /// What the user can change, the same whether the question was
    /// decided against the draft or not decided.
    const fn lever(self) -> &'static str {
        match self {
            Self::Angle => "use an angle between -90 and 90 degrees",
            Self::Pivot => "move the neutral plane so that it crosses the wall",
            Self::FacesPull => {
                "leave that wall out, or change the pull direction or the neutral plane"
            }
            Self::Reach => {
                "use an angle nearer to zero, or a neutral plane closer to square with the pull"
            }
            Self::ClearOfNeutral => {
                "use an angle nearer to zero, or a neutral plane closer to square with the pull"
            }
            Self::Corner => {
                "draft every wall at that corner or none of them, or put the neutral plane \
                 through it"
            }
            Self::Smooth => WALL_FIRST,
            Self::Upright => {
                "leave that wall out, or pull along its axis with the neutral plane square to it"
            }
            Self::Turns => "use an angle of zero, or one farther from it",
            Self::Radius => {
                "use an angle nearer to zero or a larger radius, move the neutral plane toward the \
                 narrow end, or draft the flat walls first and round their edges afterwards"
            }
            Self::Sweep | Self::Crosses | Self::Interference => {
                "use an angle nearer to zero, or move the neutral plane closer to where the walls \
                 come together"
            }
        }
    }
}

/// The way through where a wall cannot turn beside a curved face: the
/// wall is drafted while it meets only flat ones.
const WALL_FIRST: &str = "draft the wall first, and make the curved face afterwards";

/// The way through where a pair's clearance was not settled. A smaller angle
/// settles it no sooner. How the part is turned in space can, since the
/// clearance is read in boxes along the coordinate axes.
const SETTLED_ELSEWHERE: &str = "use another angle, or draft the part with the pull along a \
     coordinate axis and turn it into place afterwards";

/// **What of the selection goes for a wall to be drafted another way**
/// ([`DraftError::NeighbourUnserved`]), so that the refusal offers what
/// works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaveOut {
    /// Nothing: a flat wall drafts while it meets only flat faces, and the
    /// curved one is made afterwards.
    Nothing,
    /// The round wall, which holds as a cylinder: a turned plane cuts that in
    /// an ellipse.
    Wall,
    /// The round wall and more of the selected walls: those that run smoothly
    /// on from it, which cannot turn without it, and the round ones that
    /// cross one of these along the pull, which would meet it in no closed
    /// curve.
    WithOthers,
    /// Every selected wall: those are all that was selected.
    All,
}

impl LeaveOut {
    /// The refusal's ending.
    const fn ending(self) -> &'static str {
        match self {
            Self::Nothing => "Recourse: draft the wall first, and make the curved face afterwards",
            Self::Wall => "Recourse: leave the round wall out",
            Self::WithOthers => {
                "Recourse: leave out the round wall, every wall that runs smoothly on from it, and \
                 every other round wall that crosses one of those along the pull"
            }
            Self::All => NOT_YET_ENDING,
        }
    }
}

/// Why the edge or a corner between a drafted wall and a curved face is
/// one the draft does not build ([`DraftError::NeighbourUnserved`]).
#[derive(Clone, Debug)]
pub enum NeighbourLimit {
    /// Their section is one no edge is made of.
    Section(crate::offset_derive::SectionVerdict),
    /// The scalar of the run, which has no trace of a spline.
    Scalar(&'static str),
    /// A pole or an apex of the curved face comes out from behind the wall,
    /// and the face has no vertex there.
    Uncovered,
    /// The wall's edge runs across a seam of the curved face, or across the
    /// line between two faces on that surface, away from its corners, or a
    /// corner of it moved off one or past its end.
    AcrossSeam,
    /// Anything else the pass does not do, in its own words.
    Method(&'static str),
}

/// What of a round wall's pose gives it no cone ([`DraftError::RoundLeans`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundLean {
    /// Its axis leans from the pull.
    Axis,
    /// The neutral plane is not square to its axis.
    Neutral,
}

/// Why planes give a drafted corner no point ([`DraftError::Corner`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerFault {
    /// No three of them meet in one point: two have become one plane, or
    /// all share a direction.
    NoPoint,
    /// Three of them meet in a point that another misses: the vertex
    /// would split.
    Splits,
}

/// Why a draft was refused. Every arm that is about a wall names it.
#[derive(Debug, Clone)]
pub enum DraftError<T: Real> {
    /// The committed tolerance admits no ambiguity band.
    Band {
        /// The band constructor's refusal.
        error: BandError,
    },
    /// No wall was selected.
    NoWalls,
    /// A selected wall is not in the body.
    WallStale {
        /// The key given.
        wall: FaceKey,
    },
    /// A wall was selected twice.
    WallRepeated {
        /// The wall.
        wall: FaceKey,
    },
    /// A selected wall is neither a plane nor a cylinder.
    WallKind {
        /// The wall.
        wall: FaceKey,
        /// Its kind.
        kind: geom::SurfaceKind,
    },
    /// A selected wall runs smoothly into a face that was not selected,
    /// which would have to turn with it.
    NeighbourTangent {
        /// The wall.
        wall: FaceKey,
        /// The face beside it.
        neighbour: FaceKey,
        /// That face's kind.
        kind: geom::SurfaceKind,
        /// Whether it can be drafted with the wall.
        can_turn: bool,
    },
    /// A round wall's axis leans from the pull, or the neutral plane is
    /// not square to it, so no cone about the axis has one angle with the
    /// pull.
    RoundLeans {
        /// The wall.
        wall: FaceKey,
        /// What leans.
        lean: RoundLean,
    },
    /// A round wall reaches where its radius would come to nothing.
    RunsOut {
        /// The wall.
        wall: FaceKey,
        /// How far from the neutral plane its radius comes to nothing.
        height: T,
    },
    /// At the angle a wall no longer crosses a curved face that it met.
    LeavesNeighbour {
        /// The wall.
        wall: FaceKey,
        /// The curved face.
        neighbour: FaceKey,
        /// Whether the wall met it at less than the angle that it turns by,
        /// as a wall does that runs all but smoothly into it.
        shallow: bool,
    },
    /// A wall would meet a face beside it along an edge, or in a corner,
    /// that this pass does not build.
    NeighbourUnserved {
        /// The wall.
        wall: FaceKey,
        /// The face beside it.
        neighbour: FaceKey,
        /// That face's kind.
        kind: geom::SurfaceKind,
        /// What of the selection has to go for the rest to draft.
        leave_out: LeaveOut,
        /// What stops it.
        why: NeighbourLimit,
    },
    /// The angle is a right angle or more, or no finite number.
    Angle {
        /// The angle given, in radians.
        angle: T,
    },
    /// The wall is parallel to the neutral plane, so it has no pivot
    /// line.
    ParallelToNeutral {
        /// The wall.
        wall: FaceKey,
    },
    /// The neutral plane passes the wall by.
    PivotMissesWall {
        /// The wall.
        wall: FaceKey,
        /// How far the wall's nearest point stands from the neutral
        /// plane.
        gap: T,
    },
    /// The wall faces straight along the pull, or against it, seen along
    /// its pivot line: there is no nearer way to turn it.
    FacesPull {
        /// The wall.
        wall: FaceKey,
    },
    /// The wall's pivot line leans on the pull, and the wall holds the
    /// line, so it cannot reach the angle.
    TooSteep {
        /// The wall.
        wall: FaceKey,
        /// The sine of the steepest angle a wall through that line makes.
        steepest_sine: T,
    },
    /// At the angle the wall lies in the neutral plane, or has turned
    /// past it.
    MeetsNeutral {
        /// The wall.
        wall: FaceKey,
    },
    /// A face on a selected wall's own surface touches it and was not
    /// selected.
    WallInPart {
        /// The wall.
        wall: FaceKey,
        /// The face left out.
        left_out: FaceKey,
    },
    /// The planes at a corner of a drafted wall do not meet in one point.
    Corner {
        /// The vertex.
        vertex: VertexKey,
        /// The drafted walls at it.
        walls: Vec<FaceKey>,
        /// What the planes do instead.
        fault: CornerFault,
    },
    /// An edge would be left with no length, or run or climb the other
    /// way from the neutral plane.
    SweptPast {
        /// The drafted wall that moved the edge.
        wall: FaceKey,
        /// A face at an end of the edge: the one that the wall has passed,
        /// where the wall is at its other end.
        neighbour: FaceKey,
        /// The edge.
        edge: EdgeKey,
    },
    /// Two faces meet at the angle, away from every edge and vertex they
    /// share.
    Interfere {
        /// The drafted wall that brought them together.
        wall: FaceKey,
        /// The one that it carried: the wall itself, or a face beside it.
        moved: FaceKey,
        /// The other face.
        other: FaceKey,
    },
    /// A wall has moved past a whole feature (a pocket, a boss, a void or
    /// another solid) without crossing it, or has carried its own solid
    /// or feature past another.
    Passes {
        /// The drafted wall, where one wall is known to have done it: where
        /// several moved at once, none is.
        wall: Option<FaceKey>,
        /// A face of what it passed.
        feature: FaceKey,
    },
    /// Two shells that the draft changes have moved past each other without
    /// crossing, and which of them passed the other is not known.
    PassEachOther {
        /// A face of one, the lesser key of the two.
        shell: FaceKey,
        /// A face of the other.
        other: FaceKey,
    },
    /// Whether two faces interfere could not be certified.
    InterferenceUncertified {
        /// The drafted wall that moved one of them.
        wall: FaceKey,
        /// The one that it moved: the wall itself, or a face beside it.
        moved: FaceKey,
        /// The other face.
        other: FaceKey,
        /// The clearance engine's refusal.
        refusal: crate::clearance::EngineRefusal,
    },
    /// Whether two edges of one changed face's boundary meet could not be
    /// read.
    BoundaryUnread {
        /// The face, drafted or changed by a wall beside it.
        face: FaceKey,
        /// Why the reading of the two edges' meetings did not finish.
        why: geom_brep::curve_pair::MeetUnread,
    },
    /// Whether a wall passed a whole feature could not be read.
    PassUnread {
        /// A face of the feature.
        feature: FaceKey,
        /// The containment reading's refusal.
        error: Box<crate::PointInSolidError>,
    },
    /// A touch the body records is on a face the draft changes.
    RecordedTouch {
        /// A drafted wall.
        wall: FaceKey,
        /// The cell the record names.
        cell: Cell,
    },
    /// A corner of a face the draft changes shares its point with another
    /// vertex.
    SharedPoint {
        /// A drafted wall, at the corner where one is.
        wall: FaceKey,
        /// The corner.
        vertex: VertexKey,
        /// The vertex on the same point.
        other: VertexKey,
    },
    /// A margined decision fell in the ambiguity band.
    Undecided {
        /// A wall the question is about, where it is about one.
        wall: Option<FaceKey>,
        /// The question.
        question: DraftQuestion,
        /// The escalation.
        source: Indeterminate,
    },
    /// An edge could not be restated on its two planes.
    Restate {
        /// The edge, where the refusal is about one.
        edge: Option<EdgeKey>,
        /// The restating step's refusal.
        error: Box<ReplaceFaceError<T>>,
    },
    /// A touch the body records could not be carried onto the result.
    Carry {
        /// The carry's refusal.
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        refusal: crate::boolean::CarryRefusal,
    },
    /// The drafted body did not finish, so it was discarded.
    NotValid {
        /// What the gate found.
        findings: crate::NotFinished,
    },
}

impl<T: Real> DraftError<T> {
    /// The refusal's sentence, ended at the door `at` reads it, each cell
    /// said by its key.
    fn write(&self, f: &mut core::fmt::Formatter<'_>, at: Option<ReadAt>) -> core::fmt::Result {
        self.say(&mut ByKey(f), at)
    }

    /// **The refusal's sentence, each cell it names said by `f`**: the
    /// one text of the refusal, for a reader that has a name for a cell
    /// where the kernel has a key. A refusal of another layer that it
    /// quotes says its own cells.
    ///
    /// # Errors
    ///
    /// The writer's.
    pub fn say(&self, f: &mut impl SayCell, at: Option<ReadAt>) -> core::fmt::Result {
        use DraftQuestion as Q;
        use EntityId::{Edge, Face, Vertex};
        let length = |x: &T| geom_core::prose::computed(x, geom_core::Dimension::Length);
        match self {
            Self::Band { error } => write!(f, "{error}"),
            Self::NoWalls => write!(
                f,
                "no wall was selected to draft. Recourse: select at least one wall"
            ),
            Self::WallStale { wall } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    ", selected to draft, is not in the body. Recourse: select a face of this body"
                )
            }
            Self::WallRepeated { wall } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " was selected to draft twice. Recourse: select each wall once"
                )
            }
            Self::WallKind { wall, kind } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " is {}, and only a flat or a cylindrical wall can be drafted. {NOT_YET_ENDING}",
                    kind.adjective()
                )
            }
            Self::NeighbourTangent {
                wall,
                neighbour,
                kind,
                can_turn,
            } => {
                f.cell(Face(*wall))?;
                f.write_str(" runs smoothly into ")?;
                f.cell(Face(*neighbour))?;
                write!(
                    f,
                    ", which is {} and would have to turn with it. Recourse: {}{WALL_FIRST}",
                    kind.adjective(),
                    if *can_turn { "select it too, or " } else { "" }
                )
            }
            Self::RoundLeans { wall, lean } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " is round about an axis that {}, so no cone fits it at one angle. Recourse: {}",
                    match lean {
                        RoundLean::Axis => "leans from the pull",
                        RoundLean::Neutral => "is not square to the neutral plane",
                    },
                    Q::Upright.lever()
                )
            }
            Self::RunsOut { wall, height } => {
                f.write_str("at the draft angle the radius of ")?;
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " comes to nothing {} from the neutral plane, before the wall ends. \
                     Recourse: {}",
                    length(height),
                    Q::Radius.lever()
                )
            }
            Self::LeavesNeighbour {
                wall,
                neighbour,
                shallow: true,
            } => {
                f.cell(Face(*wall))?;
                f.write_str(" runs nearly smoothly into ")?;
                f.cell(Face(*neighbour))?;
                write!(
                    f,
                    ", at less than the angle it turns by, and no longer crosses it. Recourse: \
                     {WALL_FIRST}"
                )
            }
            Self::LeavesNeighbour {
                wall,
                neighbour,
                shallow: false,
            } => {
                f.write_str("at the draft angle ")?;
                f.cell(Face(*wall))?;
                f.write_str(" no longer crosses ")?;
                f.cell(Face(*neighbour))?;
                write!(f, " where they met. Recourse: {}", Q::Crosses.lever())
            }
            Self::NeighbourUnserved {
                wall,
                neighbour,
                kind,
                leave_out,
                why,
            } => {
                f.write_str("at the draft angle ")?;
                f.cell(Face(*wall))?;
                f.write_str(" meets ")?;
                f.cell(Face(*neighbour))?;
                write!(
                    f,
                    ", which is {}, in an edge it cannot build: ",
                    kind.adjective()
                )?;
                match why {
                    NeighbourLimit::Section(verdict) => write!(f, "{}", read_at(verdict, at))?,
                    NeighbourLimit::Scalar(scalar) => {
                        write!(f, "the {scalar} scalar of this run cannot trace a spline")?;
                    }
                    NeighbourLimit::Uncovered => {
                        f.write_str("a pole or an apex of it comes out from behind the wall")?;
                    }
                    NeighbourLimit::AcrossSeam => {
                        f.write_str(
                            "the edge, or a corner of it, would move over a seam of that surface",
                        )?;
                    }
                    NeighbourLimit::Method(what) => f.write_str(what)?,
                }
                let ending = match why {
                    NeighbourLimit::Scalar(_) => "Recourse: draft the body at f64",
                    _ => leave_out.ending(),
                };
                write!(f, ". {ending}")
            }
            Self::Angle { angle } => write!(
                f,
                "a draft angle of {} is not below 90 degrees. Recourse: {}",
                geom_core::prose::computed(angle, geom_core::Dimension::Angle),
                Q::Angle.lever()
            ),
            Self::ParallelToNeutral { wall } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " is parallel to the neutral plane, so there is no line for it to turn \
                     about. Recourse: leave that wall out, or turn the neutral plane"
                )
            }
            Self::PivotMissesWall { wall, gap } => {
                f.write_str("the neutral plane does not cross ")?;
                f.cell(Face(*wall))?;
                write!(
                    f,
                    ": it passes {} from it. Recourse: {}",
                    length(gap),
                    Q::Pivot.lever()
                )
            }
            Self::FacesPull { wall } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " faces straight along the pull, so it is not a wall to draft. Recourse: {}",
                    Q::FacesPull.lever()
                )
            }
            Self::TooSteep { wall, .. } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " turns about a line that leans on the pull, and no wall through that line \
                     reaches the draft angle. Recourse: {}",
                    Q::Reach.lever()
                )
            }
            Self::MeetsNeutral { wall } => {
                f.write_str("at the draft angle ")?;
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " would lie in the neutral plane or turn past it. Recourse: {}",
                    Q::ClearOfNeutral.lever()
                )
            }
            Self::WallInPart { wall, left_out } => {
                f.cell(Face(*left_out))?;
                f.write_str(" touches ")?;
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " on the same surface and was not selected with it, so the draft would tear \
                     them apart. Recourse: select both"
                )
            }
            Self::Corner {
                vertex,
                walls,
                fault,
            } => {
                // One wall by name: the vertex tells the others, and the
                // site cites them all.
                f.write_str("drafting ")?;
                if let Some((first, rest)) = walls.split_first() {
                    f.cell(Face(*first))?;
                    match rest.len() {
                        0 => Ok(()),
                        1 => f.write_str(" and one more wall"),
                        n => write!(f, " and {n} more walls"),
                    }?;
                }
                f.write_str(" leaves the faces at ")?;
                f.cell(Vertex(*vertex))?;
                write!(
                    f,
                    " {}. Recourse: {}",
                    match fault {
                        CornerFault::NoPoint => "with no single point in common",
                        CornerFault::Splits => {
                            "meeting in more than one point, so the vertex would split"
                        }
                    },
                    Q::Corner.lever()
                )
            }
            Self::SweptPast {
                wall,
                neighbour,
                edge,
            } => {
                f.write_str("at the draft angle ")?;
                f.cell(Edge(*edge))?;
                f.write_str(", which ")?;
                f.cell(Face(*wall))?;
                f.write_str(" moves and ")?;
                f.cell(Face(*neighbour))?;
                f.write_str(" ends,")?;
                write!(
                    f,
                    " has no length, or runs backwards. Recourse: {}",
                    Q::Sweep.lever()
                )
            }
            Self::Interfere { wall, moved, other } => {
                if wall == moved {
                    f.write_str("at the draft angle ")?;
                    f.cell(Face(*wall))?;
                    f.write_str(" runs into ")?;
                } else {
                    f.write_str("at the draft angle ")?;
                    f.cell(Face(*wall))?;
                    f.write_str(" carries ")?;
                    f.cell(Face(*moved))?;
                    f.write_str(" into ")?;
                }
                f.cell(Face(*other))?;
                write!(f, ". Recourse: {}", Q::Interference.lever())
            }
            Self::Passes { wall, feature } => {
                f.write_str("at the draft angle ")?;
                match wall {
                    Some(wall) => {
                        f.cell(Face(*wall))?;
                        f.write_str(" has")?;
                    }
                    None => f.write_str("some of the selected walls have")?,
                }
                f.write_str(" moved past the whole feature bounded by ")?;
                f.cell(Face(*feature))?;
                write!(f, ". Recourse: {}", Q::Interference.lever())
            }
            Self::PassEachOther { shell, other } => {
                f.write_str("at the draft angle the shells bounded by ")?;
                f.cell(Face(*shell))?;
                f.write_str(" and ")?;
                f.cell(Face(*other))?;
                f.write_str(" have moved past each other")?;
                write!(f, ". Recourse: {}", Q::Interference.lever())
            }
            Self::InterferenceUncertified {
                wall,
                moved,
                other,
                refusal,
            } => {
                f.write_str("whether ")?;
                f.cell(Face(*moved))?;
                f.write_str(" stays clear of ")?;
                f.cell(Face(*other))?;
                if wall != moved {
                    f.write_str(" beside ")?;
                    f.cell(Face(*wall))?;
                }
                write!(
                    f,
                    " at the draft angle could not be certified: {}. {}",
                    crate::shell::embedding_refusal_said(refusal),
                    crate::shell::embedding_refusal_ending(refusal, SETTLED_ELSEWHERE)
                )
            }
            Self::BoundaryUnread { face, why } => {
                f.write_str("whether the edges of ")?;
                f.cell(Face(*face))?;
                write!(
                    f,
                    " meet at the draft angle could not be decided: {}. Recourse: {}",
                    crate::validate::meeting_words(*why),
                    Q::Interference.lever()
                )
            }
            Self::PassUnread { feature, error } => {
                f.write_str("cannot tell whether a drafted wall passed ")?;
                f.cell(Face(*feature))?;
                write!(f, ": {}", read_at(&**error, at))
            }
            Self::RecordedTouch { wall, cell } => {
                f.write_str("the body records a touch at ")?;
                f.cell(cell.entity())?;
                f.write_str(", on a face that drafting ")?;
                f.cell(Face(*wall))?;
                write!(f, " changes. {NOT_YET_ENDING}")
            }
            Self::SharedPoint {
                wall,
                vertex,
                other,
            } => {
                f.write_str("drafting ")?;
                f.cell(Face(*wall))?;
                f.write_str(" changes a face at ")?;
                f.cell(Vertex(*vertex))?;
                f.write_str(", which shares its point with ")?;
                f.cell(Vertex(*other))?;
                write!(f, ". {NOT_YET_ENDING}")
            }
            Self::Undecided {
                question, source, ..
            } => write!(
                f,
                "{}",
                source.undecided(question.subject(), source.ending(question.lever()))
            ),
            Self::Restate { error, .. } => write!(f, "{}", read_at(&**error, at)),
            Self::Carry { refusal } => {
                write!(f, "{}", core::fmt::from_fn(|f| refusal.write_at_a_door(f)))
            }
            Self::NotValid { findings } => write!(
                f,
                "the drafted body is not a finished body, so it is discarded: {}",
                read_at(findings, at)
            ),
        }
    }
}

/// **How a refusal's sentence says a cell** ([`DraftError::say`]): its
/// kind and its key where the kernel tells it, a name of the reader's
/// where the reader has one.
pub trait SayCell: core::fmt::Write {
    /// Writes the cell, as the noun phrase it is in a sentence.
    ///
    /// # Errors
    ///
    /// The writer's.
    fn cell(&mut self, key: EntityId) -> core::fmt::Result;
}

/// Cells said by kind and key.
struct ByKey<'a, 'f>(&'a mut core::fmt::Formatter<'f>);

impl core::fmt::Write for ByKey<'_, '_> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0.write_str(s)
    }
}

impl SayCell for ByKey<'_, '_> {
    fn cell(&mut self, key: EntityId) -> core::fmt::Result {
        write!(self.0, "{key}")
    }
}

geom_brep::ended_by_write!([T: Real] DraftError<T>);

impl<T: Real> DraftError<T> {
    /// **The operand entities this refusal cites**, each once, the one
    /// it is about first: a wall before the face or the edge beside it,
    /// a corner's vertex before the walls at it. A draft has one operand
    /// and keeps every key, so each is the operand's.
    ///
    /// A feature passed by no one wall that is known ([`Self::Passes`])
    /// is cited alone: the refusal is about the draft, and no entity of
    /// its operand is that.
    ///
    /// Empty where the refusal names no entity: a refusal of the angle or
    /// of the empty selection, and the arms that carry another layer's
    /// refusal ([`Self::Carry`], [`Self::NotValid`]).
    #[must_use]
    pub fn site(&self) -> Vec<EntityId> {
        use EntityId::{Edge, Face, Vertex};
        let cited: Vec<EntityId> = match self {
            Self::Band { .. }
            | Self::NoWalls
            | Self::Angle { .. }
            | Self::Carry { .. }
            | Self::NotValid { .. } => Vec::new(),
            Self::WallStale { wall }
            | Self::WallRepeated { wall }
            | Self::WallKind { wall, .. }
            | Self::ParallelToNeutral { wall }
            | Self::PivotMissesWall { wall, .. }
            | Self::RoundLeans { wall, .. }
            | Self::RunsOut { wall, .. }
            | Self::FacesPull { wall }
            | Self::TooSteep { wall, .. }
            | Self::MeetsNeutral { wall } => vec![Face(*wall)],
            Self::NeighbourTangent {
                wall, neighbour, ..
            }
            | Self::LeavesNeighbour {
                wall, neighbour, ..
            }
            | Self::NeighbourUnserved {
                wall, neighbour, ..
            } => vec![Face(*wall), Face(*neighbour)],
            Self::WallInPart { wall, left_out } => vec![Face(*wall), Face(*left_out)],
            Self::Corner { vertex, walls, .. } => core::iter::once(Vertex(*vertex))
                .chain(walls.iter().map(|&wall| Face(wall)))
                .collect(),
            Self::SweptPast {
                wall,
                neighbour,
                edge,
            } => vec![Face(*wall), Face(*neighbour), Edge(*edge)],
            Self::Interfere { wall, moved, other }
            | Self::InterferenceUncertified {
                wall, moved, other, ..
            } => vec![Face(*wall), Face(*moved), Face(*other)],
            Self::Passes { wall, feature } => wall
                .iter()
                .chain([feature])
                .map(|&face| Face(face))
                .collect(),
            Self::PassEachOther { shell, other } => vec![Face(*shell), Face(*other)],
            Self::BoundaryUnread { face, .. } => vec![Face(*face)],
            Self::PassUnread { feature, .. } => vec![Face(*feature)],
            Self::RecordedTouch { wall, cell } => vec![Face(*wall), cell.entity()],
            Self::SharedPoint {
                wall,
                vertex,
                other,
            } => vec![Face(*wall), Vertex(*vertex), Vertex(*other)],
            Self::Undecided { wall, .. } => wall.iter().map(|&wall| Face(wall)).collect(),
            Self::Restate { edge, .. } => edge.iter().map(|&edge| Edge(edge)).collect(),
        };
        let mut site: Vec<EntityId> = Vec::with_capacity(cited.len());
        for key in cited {
            if !site.contains(&key) {
                site.push(key);
            }
        }
        site
    }
}

impl<T: Real> std::error::Error for DraftError<T> {}

/// **Drafts `walls` of `body`**: each selected plane wall turned about
/// the line it meets `draft.neutral` in, and each cylinder made the cone
/// through the circle it meets it in, to `draft.angle` with `draft.pull`
/// (module docs). It takes a finished body and returns one,
/// since the angle's sign is about the side the material is on.
///
/// # Errors
///
/// [`DraftError`], the operand untouched.
///
/// # Panics
///
/// On a kernel bug: a link of the operand that does not resolve.
// bounds: at-rest — 2026-12-23, the certified at-rest validator: the door finishes what it built and
// asks the clearance verdict door of it; reads no bracket
pub fn draft_faces<F: crate::FinishedBody>(
    body: &F,
    walls: &[FaceKey],
    draft: Draft<F::Scalar>,
    tol: Tol,
) -> Result<Drafted<F::Scalar>, DraftError<F::Scalar>>
where
    F::Scalar: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
{
    draft_faces_at(body, walls, draft, tol)
}

/// One wall as the plan holds it: the selected faces on one surface with
/// one outward side, and the surface they turn onto.
struct Wall<T: Real> {
    faces: Vec<FaceKey>,
    turn: Turn<T>,
    /// The surface after, oriented as the stored chart was.
    surface: geom::Surface<T>,
    /// How far the wall's far end moves, at most.
    travel: T,
}

/// How a wall turns.
enum Turn<T: Real> {
    Flat(Hinge<T>),
    Round(Taper<T>),
}

/// A plane wall's turn about its pivot line.
struct Hinge<T: Real> {
    /// A point of the pivot line.
    pivot: Point3<T>,
    /// The pivot line's direction.
    along: Vec3<T>,
    /// The outward normal before.
    was: Vec3<T>,
    /// The outward normal after.
    outward: UnitVec3<T>,
}

/// A cylinder wall's turn about the circle it meets the neutral plane in.
struct Taper<T: Real> {
    /// Where its axis meets the neutral plane.
    foot: Point3<T>,
    /// The pull, which its axis runs along.
    pull: Vec3<T>,
    /// Its radius at the foot.
    radius: T,
    /// One where its material is inside it, and minus one where it is
    /// outside.
    side: T,
    /// The draft angle's sine and cosine.
    sin_cos: (T, T),
}

impl<T: Real> Taper<T> {
    /// The ruling that `old`, a ruling of the cylinder, becomes: through
    /// the point of it in the neutral plane, and running the same way.
    fn ruling(&self, old: &geom::Line<T>) -> geom::Line<T> {
        let climb = old.dir.get().dot(self.pull);
        let origin = old.origin + old.dir.get() * ((self.foot - old.origin).dot(self.pull) / climb);
        let outward = (origin - self.foot).normalize() * self.side;
        let (sin, cos) = self.sin_cos;
        let up = self.pull * cos - outward * sin;
        geom::Line {
            origin,
            dir: UnitVec3::along(up * (climb / climb.abs())),
        }
    }

    /// The cone's apex, on the axis where the radius comes to nothing, and how
    /// far that is from the neutral plane. No number at an angle of zero.
    fn apex(&self) -> (Point3<T>, T) {
        let (sin, cos) = self.sin_cos;
        let run = self.radius * cos / sin;
        (self.foot + self.pull * (self.side * run), run.abs())
    }

    /// How far `x` stands outside the cylinder, and outside the cone.
    fn stands_off(&self, x: Point3<T>) -> [T; 2] {
        let from = x - self.foot;
        let height = from.dot(self.pull);
        let out = (from - self.pull * height).norm();
        let (sin, cos) = self.sin_cos;
        [
            out - self.radius,
            out - (self.radius - self.side * height * sin / cos),
        ]
    }
}

/// A plane at a corner: its outward normal and a point of it, and what
/// tells it from another plane at the same corner.
struct Plane<T: Real> {
    key: SurfaceKey,
    /// The drafted wall it is, in the plan's list.
    wall: Option<usize>,
    normal: Vec3<T>,
    at: Point3<T>,
}

/// [`draft_faces`] at its scalar: the body of the door
/// ([`crate::DraftDoor`] holds it).
// bounds: at-rest — 2026-12-23, the certified at-rest validator: the draft door at the certified
// lanes' bound
pub(crate) fn draft_faces_at<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    operand: &T::Finished,
    selected: &[FaceKey],
    draft: Draft<T>,
    tol: Tol,
) -> Result<Drafted<T>, DraftError<T>> {
    let body: &Body<T> = operand;
    let band = Band::linear(tol).map_err(|error| DraftError::Band { error })?;

    // ---- Decide: the walls, their neighbours and their new planes. ----
    let groups = selection(body, selected)?;
    neighbours_crossed(body, selected, &draft, band)?;
    let walls = groups
        .into_iter()
        .map(|faces| {
            if is_flat(body, faces[0]) {
                turned(body, faces, &draft, band)
            } else {
                tapered(body, faces, &draft, band)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let plan = Plan::of(body, walls, draft.neutral, band, tol)?;
    untouched_records(
        body,
        crate::FinishedBody::records(operand).cell_pairs(),
        &plan,
    )?;

    // ---- Mutation, on a clone. ----
    let source = crate::SourceGeometry::of(body);
    let mut staged = body.clone();
    {
        let restate = |error| DraftError::Restate {
            edge: None,
            error: Box::new(error),
        };
        let mut work = staged.begin_surgery();
        let mut charts = Vec::with_capacity(plan.walls.len());
        for wall in &plan.walls {
            let described = crate::replace_face::exact_offset(wall.faces[0], wall.surface.clone())
                .map_err(restate)?;
            charts.push(
                crate::replace_face::offset_rechart(
                    &work,
                    crate::SurfaceSlot::of(described),
                    &wall.faces,
                )
                .map_err(restate)?,
            );
        }
        let moved: Vec<(Vec<VertexKey>, Point3<T>)> =
            plan.moved.iter().map(|&(v, p)| (vec![v], p)).collect();
        crate::replace_face::move_points_then_rechart(&mut work, &moved, charts, &plan.specs, tol)
            .map_err(restate)?;
        crate::replace_face::drop_rows_at(&mut work, |v| plan.moved.iter().any(|&(w, _)| w == v));
        crate::replace_face::reanchor(&mut work, plan.held.clone(), tol).map_err(restate)?;
        work.close_gated("draft_faces")
            .map_err(|errors| not_finished(body, &plan, crate::NotFinished::new(errors), band))?;
        // The questions below read the stored rows of curved faces, so the
        // clone is completed first. It holds no record yet.
        crate::finish::fed(&mut staged, None, tol, |_| {
            Ok::<(), core::convert::Infallible>(())
        })
        .map_err(|fed| match fed {
            crate::finish::Fed::NotFinished(findings) => not_finished(body, &plan, findings, band),
            crate::finish::Fed::Read(never) => match never {},
        })?;

        // ---- Decide: the boundary does not cross itself (module docs). ----
        loops_stand_apart(&staged, &plan, band)?;
        rings_nest(body, &staged, &plan, band)?;
        faces_stand_apart(&staged, &plan, band, tol)?;
        shells_nest(body, &staged, &plan, band, tol)?;
    }

    // ---- One finish. ----
    let lineage = crate::Lineage::new().from_source(source.clone());
    let carried = crate::FinishedBody::records(operand)
        .carried_through(0, &lineage, &staged, band, T::region_lane())
        .map_err(|refusal| DraftError::Carry { refusal })?;
    let body = T::finish(crate::Built::of(staged).recording(carried), tol)
        .map_err(|findings| not_finished(body, &plan, findings, band))?;
    Ok(Drafted { body, source })
}

/// The gate's refusal of the drafted body, `body` the operand or the
/// drafted clone, which have the same cells. What the gate alone asks of a
/// curved face is named with the wall that moved there: a loop of it that
/// the wall passed, a pole or an apex that it uncovered, or a corner that it
/// moved past a pole or a seam, so that the loop's chart images part. Anything
/// else is as the gate made it.
fn not_finished<T: Decide>(
    body: &Body<T>,
    plan: &Plan<T>,
    findings: crate::NotFinished,
    band: Band,
) -> DraftError<T> {
    use crate::ValidationError as V;
    let named = findings
        .as_slice()
        .iter()
        .find_map(|finding| match *finding {
            V::ChartSingularityNotAVertex { face, point, .. } => {
                let surface = body.proven_face(face).expect_described();
                let wall = plan.uncovering(body, face, surface, point, band)?;
                let why = NeighbourLimit::Uncovered;
                Some(unserved_beside(body, &plan.walls, [wall, face], why))
            }
            V::CycleOffFaceSide { face, at, .. } if !is_flat(body, face) => {
                let mut across = body.faces_of_vertex_linked(at).into_iter();
                Some(DraftError::Passes {
                    wall: Some(
                        wall_moving(body, &plan.walls, Cell::Vertex(at))
                            .or_else(|| wall_moving(body, &plan.walls, Cell::Face(face)))?,
                    ),
                    feature: across
                        .find(|&f| f != face && plan.wall_of(f).is_none())
                        .unwrap_or(face),
                })
            }
            V::Pcurve {
                finding: crate::pcurves::PcurveMintError::LoopDiscontinuity { half_edge },
                ..
            } => {
                let edge = proven(&body.half_edges, half_edge, EntityId::HalfEdge).edge;
                let neighbour =
                    (crate::edge_faces(body, edge).into_iter()).find(|&f| !is_flat(body, f))?;
                let wall = wall_moving(body, &plan.walls, Cell::Edge(edge))
                    .or_else(|| wall_moving(body, &plan.walls, Cell::Face(neighbour)))?;
                let why = NeighbourLimit::AcrossSeam;
                Some(unserved_beside(body, &plan.walls, [wall, neighbour], why))
            }
            _ => None,
        });
    named.unwrap_or(DraftError::NotValid { findings })
}

/// **The drafted wall that moved `cell`**, the one a refusal at the cell
/// names: a wall that the cell is on or is, and otherwise one at an end of
/// the edge or a corner of the face, which is what a face or an edge that
/// holds is moved by.
fn wall_moving<T: Real>(body: &Body<T>, walls: &[Wall<T>], cell: Cell) -> Option<FaceKey> {
    walls_moving(body, walls, cell).into_iter().next()
}

/// Every wall of [`wall_moving`]'s, the first of them its own.
fn walls_moving<T: Real>(body: &Body<T>, walls: &[Wall<T>], cell: Cell) -> Vec<FaceKey> {
    let corners = match cell {
        Cell::Vertex(_) => Vec::new(),
        Cell::Edge(edge) => {
            let (from, to) = crate::query::edge_ends(body, edge);
            vec![from, to]
        }
        Cell::Face(face) => vertices_of(body, face),
    };
    let beside = corners
        .into_iter()
        .flat_map(|v| body.faces_of_vertex_linked(v));
    let mut moving = Vec::new();
    for face in faces_at(body, cell).into_iter().chain(beside) {
        if walls.iter().any(|w| w.faces.contains(&face)) && !moving.contains(&face) {
            moving.push(face);
        }
    }
    moving
}

/// The refusal of `wall` beside `neighbour`, with what of the selection has
/// to go for the rest to draft.
fn unserved_beside<T: Real>(
    body: &Body<T>,
    walls: &[Wall<T>],
    [wall, neighbour]: [FaceKey; 2],
    why: NeighbourLimit,
) -> DraftError<T> {
    let at = walls.iter().position(|w| w.faces.contains(&wall));
    let leave_out = match at {
        Some(at) if walls[at].is_round() => {
            let going = going_with(body, walls, at);
            match going.len() {
                all if all == walls.len() => LeaveOut::All,
                1 => LeaveOut::Wall,
                _ => LeaveOut::WithOthers,
            }
        }
        _ => LeaveOut::Nothing,
    };
    DraftError::NeighbourUnserved {
        wall,
        neighbour,
        kind: body.proven_face(neighbour).expect_described().kind(),
        leave_out,
        why,
    }
}

/// The walls that go with `first` where it is left out, itself among them, by
/// their places in `walls`: along a smooth edge any wall, and along a straight
/// one that is no smooth edge a round wall, whose cone would meet the wall that
/// holds in no closed curve.
fn going_with<T: Real>(body: &Body<T>, walls: &[Wall<T>], first: usize) -> Vec<usize> {
    let place = |face: FaceKey| walls.iter().position(|w| w.faces.contains(&face));
    let joined: Vec<([usize; 2], bool)> = body
        .edge_views()
        .filter_map(|edge| {
            let curve = curve_of(edge);
            let crosses = matches!(
                curve.description(),
                geom_brep::EdgeDescription::Intersection { .. }
            );
            if crosses && curve.carrier().kind() != geom::CurveKind::Line {
                return None;
            }
            let [a, b] = crate::edge_faces(body, edge.key());
            Some(([place(a)?, place(b)?], !crosses))
        })
        .collect();
    let mut going = vec![first];
    let mut next = 0;
    while let Some(&at) = going.get(next) {
        next += 1;
        for &([a, b], smooth) in &joined {
            for (from, to) in [(a, b), (b, a)] {
                if from == at && (smooth || walls[to].is_round()) && !going.contains(&to) {
                    going.push(to);
                }
            }
        }
    }
    going
}

/// The selected faces grouped into walls: one surface, one outward side.
/// Every face named is live, named once and a plane or a cylinder, and none on
/// the same surface that touches one was left out.
fn selection<T: Decide>(
    body: &Body<T>,
    selected: &[FaceKey],
) -> Result<Vec<Vec<FaceKey>>, DraftError<T>> {
    if selected.is_empty() {
        return Err(DraftError::NoWalls);
    }
    let mut groups: Vec<(SurfaceKey, geom_brep::FaceSense, Vec<FaceKey>)> = Vec::new();
    for (i, &wall) in selected.iter().enumerate() {
        let Some(face) = body.get_face(wall) else {
            return Err(DraftError::WallStale { wall });
        };
        if selected[..i].contains(&wall) {
            return Err(DraftError::WallRepeated { wall });
        }
        let kind = body.proven_face(wall).expect_described().kind();
        if !matches!(kind, geom::SurfaceKind::Plane | geom::SurfaceKind::Cylinder) {
            return Err(DraftError::WallKind { wall, kind });
        }
        match groups
            .iter_mut()
            .find(|(key, sense, _)| *key == face.surface && *sense == face.sense)
        {
            Some((.., faces)) => faces.push(wall),
            None => groups.push((face.surface, face.sense, vec![wall])),
        }
    }
    for &wall in selected {
        let key = proven(&body.faces, wall, EntityId::Face).surface;
        for vertex in vertices_of(body, wall) {
            for neighbour in body.faces_of_vertex_linked(vertex) {
                if selected.contains(&neighbour) {
                    continue;
                }
                if proven(&body.faces, neighbour, EntityId::Face).surface == key {
                    return Err(DraftError::WallInPart {
                        wall,
                        left_out: neighbour,
                    });
                }
            }
        }
    }
    Ok(groups.into_iter().map(|(.., faces)| faces).collect())
}

/// **Every selected wall crosses the faces beside it that hold.** One that
/// runs smoothly into a face, as a wall does into the round on its edge,
/// leaves the face when it turns, so the face has to turn too.
///
/// The edge between two smooth faces is not named as their crossing: an
/// intersection is a corner. The one other corner is a spline face's own
/// row, which is named so whichever way the wall meets it, and there the
/// two normals are read.
fn neighbours_crossed<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    selected: &[FaceKey],
    draft: &Draft<T>,
    band: Band,
) -> Result<(), DraftError<T>> {
    use geom_brep::EdgeDescription as D;
    for view in body.edge_views() {
        let [a, b] = crate::edge_faces(body, view.key());
        let (wall, neighbour) = if selected.contains(&a) {
            (a, b)
        } else if selected.contains(&b) {
            (b, a)
        } else {
            continue;
        };
        let curved = body.proven_face(neighbour).expect_described();
        let kind = curved.kind();
        // Two planes that meet in an edge cross, and two walls that run
        // smoothly into each other turn together.
        if selected.contains(&neighbour) || (is_flat(body, wall) && is_flat(body, neighbour)) {
            continue;
        }
        let curve = curve_of(view);
        let (t0, t1) = curve.params();
        let crosses = match curve.description() {
            D::Intersection { .. } => true,
            D::Chart(image) if curved.spline_chart().is_some() => {
                let at = image.pcurve.eval(geom::mid_param(t0, t1));
                let sine = curved
                    .normal(at.x, at.y)
                    .normalize()
                    .cross(
                        geom_brep::implicit_gradient(
                            body.proven_face(wall).expect_described(),
                            curve.carrier().mid_point(t0, t1),
                        )
                        .normalize(),
                    )
                    .norm();
                let arm = geom_brep::edge_extent_inf(curve.carrier(), t0, t1);
                let read = decide(DraftRead::WallCrosses, Margin::levered(sine, arm), band);
                read.map_err(|source| DraftError::Undecided {
                    wall: Some(wall),
                    question: DraftQuestion::Smooth,
                    source: source.erased(),
                })? == Sign::Positive
            }
            D::Chart(_) | D::OnPair { .. } | D::TangentIntersection { .. } | D::Scaffold(_) => {
                false
            }
        };
        if !crosses {
            // Whether drafting that face too is a way through.
            let can_turn = if let Some((frame, _)) = barrel(curved) {
                let arm = geom_brep::edge_extent_inf(curve.carrier(), t0, t1);
                leaning(neighbour, frame.axis(), draft, arm, band)?.is_none()
            } else {
                curved.kind() == geom::SurfaceKind::Plane
            };
            return Err(DraftError::NeighbourTangent {
                wall,
                neighbour,
                kind,
                can_turn,
            });
        }
    }
    Ok(())
}

/// The curve of an edge of a body at rest.
fn curve_of<T: Real>(edge: crate::EdgeView<'_, T>) -> &geom_brep::EdgeCurve<T> {
    let key = edge.key();
    edge.certified()
        .unwrap_or_else(|| unreachable!("{key:?} is an edge of a body at rest, so it has a curve"))
}

/// Whether `face` is a plane.
fn is_flat<T: Real>(body: &Body<T>, face: FaceKey) -> bool {
    body.proven_face(face).expect_described().kind() == geom::SurfaceKind::Plane
}

/// The vertices on `face`'s boundary, each once, loop by loop.
fn vertices_of<T: Real>(body: &Body<T>, face: FaceKey) -> Vec<VertexKey> {
    let mut out: Vec<VertexKey> = Vec::new();
    for (lp, ..) in body.proven_face(face).loops() {
        for vertex in loop_vertices(body, lp) {
            if !out.contains(&vertex) {
                out.push(vertex);
            }
        }
    }
    out
}

/// A loop's vertices: its cycle's, or the lone vertex it is.
fn loop_vertices<T: Real>(body: &Body<T>, lp: LoopKey) -> Vec<VertexKey> {
    body.loop_vertices(lp).unwrap_or_else(|| {
        unreachable!("{lp:?} bounds a face of the body, so it resolves and walks")
    })
}

/// The point `vertex` stands on.
fn point_at<T: Real>(body: &Body<T>, vertex: VertexKey) -> Point3<T> {
    body.point_of(vertex, proven(&body.vertices, vertex, EntityId::Vertex))
}

/// **A wall turned to the draft angle.**
///
/// With `t` the pivot line's direction and `q` the pull's part square to
/// `t`, of length `ρ`, every plane through the pivot line has a normal in
/// the plane of `q` and of `h`, the unit vector square to both `t` and
/// `q`, taken on the side the wall faces. The one with `n' · pull = sin α`
/// on that side is
///
/// ```text
/// n' = s · q/ρ + √(1 − s²) · h,   s = sin α / ρ
/// ```
///
/// Each margin is the sine of an angle levered by how far the wall
/// reaches from its pivot line, so it is the distance the wall's far end
/// would stand from the case the predicate excludes. A wall in several
/// faces turns as one, so the far end is the farthest of them all.
fn turned<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: Vec<FaceKey>,
    draft: &Draft<T>,
    band: Band,
) -> Result<Wall<T>, DraftError<T>> {
    let wall = faces[0];
    let record = proven(&body.faces, wall, EntityId::Face);
    let frame = plane_frame(body, wall);
    let n = crate::face_normal::plane_outward_normal(record, frame.axis()).vec();
    let (p, m, o) = (
        draft.pull.get(),
        draft.neutral.normal.get(),
        draft.neutral.origin,
    );
    let undecided = |question| {
        move |source| DraftError::Undecided {
            wall: Some(wall),
            question,
            source,
        }
    };

    // ---- The pivot line crosses the wall. ----
    let cover = wall_cover(body, &faces, band);
    let (low, high) = cover.range_along(o, m);
    match decide(DraftRead::WallRise, Margin::of(high - low), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => return Err(DraftError::ParallelToNeutral { wall }),
        Err(source) => return Err(undecided(DraftQuestion::Pivot)(source.erased())),
    }
    neutral_crosses(wall, [low, high], band)?;

    // ---- The pivot line, and how far the wall reaches from it. ----
    let (t, slope) = n.cross(m).direction_and_length();
    let near = point_at(body, vertices_of(body, wall)[0]);
    let pivot = near - (m - n * n.dot(m)) * ((near - o).dot(m) / slope.powi(2));
    // The distance to the line, and not to a point of it: a long low wall
    // does not reach far.
    let out = n.cross(t);
    let run = |dir| {
        // Exact on a face bounded by lines and conics; past a spline edge
        // a longer arm decides a definite sign of either kind sooner.
        geom_brep::extent::cover_run_from(&cover, pivot, dir)
    };
    let arm = run(out).max(run(-out));
    let wall_clears = |read: DraftRead, sine: T, question| {
        decide(read, Margin::levered(sine, arm), band)
            .map(|sign| sign == Sign::Positive)
            .map_err(|source| undecided(question)(source.erased()))
    };

    // ---- The angle is one a wall can have. ----
    angle_below_right(wall, draft, arm, band)?;

    // ---- The wall can lean that far about that line. ----
    let along = p.dot(t);
    let q = p - t * along;
    let (q, rho) = q.direction_and_length();
    let (sin, _) = draft.angle.sin_cos();
    if !wall_clears(DraftRead::AngleReach, rho - sin.abs(), DraftQuestion::Reach)? {
        return Err(DraftError::TooSteep {
            wall,
            steepest_sine: rho,
        });
    }
    let h = q.cross(t);
    let faced = n.dot(h);
    if !wall_clears(DraftRead::WallFacing, faced.abs(), DraftQuestion::FacesPull)? {
        return Err(DraftError::FacesPull { wall });
    }
    let h = h.turned_toward(n);
    let s = sin / rho;
    let after = q * s + h * ((T::one() - s) * (T::one() + s)).sqrt();

    // ---- It did not turn into the neutral plane or past it. ----
    if !wall_clears(
        DraftRead::WallClearOfNeutral,
        after.cross(m).dot(t),
        DraftQuestion::ClearOfNeutral,
    )? {
        return Err(DraftError::MeetsNeutral { wall });
    }

    let outward = UnitVec3::along(after);
    let axis = if record.sense.same_sense() {
        outward
    } else {
        outward.reversed()
    };
    // The chart turns with the wall: its first axis keeps its part along
    // the pivot line, and its part square to that turns with the normal.
    let u = frame.u_ref();
    let turned_u = t * u.dot(t) + axis.get().cross(t) * u.dot(frame.axis().cross(t));
    let surface = geom::Surface::Plane {
        frame: geom::Frame::of_motion(&RigidMotion::squared_about_stated(pivot, axis, turned_u)),
    };
    Ok(Wall {
        faces,
        turn: Turn::Flat(Hinge {
            pivot,
            along: t,
            was: n,
            outward,
        }),
        surface,
        travel: (after - n).norm() * arm.length(),
    })
}

/// The hull of a wall's faces' covers.
fn wall_cover<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
) -> geom::cover::Cover<T> {
    let covered = |&face: &FaceKey| {
        // cover-reader: two-sided — the wall's height range over the neutral plane and how far it reaches, off its faces' covers: on a face bounded by lines and conics the cover's range is the face's own, and past a spline edge it may be wider, which serves a neutral plane beside the wall and builds the same plane or the same cone, levers the leans by a longer arm, and holds a cone's radius farther out than the wall goes, which refuses more
        crate::cover::face_cover(body, face, band).unwrap_or_else(|_| {
            unreachable!("{face:?} is a wall at rest, so its boundary covers it")
        })
    };
    (faces.iter().map(covered))
        .reduce(geom::cover::Cover::hull)
        .unwrap_or_else(|| unreachable!("a wall holds the face it was grouped from"))
}

/// **The neutral plane crosses `wall`**, whose heights over it, along its own
/// normal, run from `low` to `high`.
fn neutral_crosses<T: Decide>(
    wall: FaceKey,
    [low, high]: [T; 2],
    band: Band,
) -> Result<(), DraftError<T>> {
    for past in [low, -high] {
        // question-mark: not-a-search — both sides of the plane are needed, and a refusal is the wall's
        let side = decide(DraftRead::PivotGap, Margin::of(past), band).map_err(|source| {
            DraftError::Undecided {
                wall: Some(wall),
                question: DraftQuestion::Pivot,
                source: source.erased(),
            }
        })?;
        if side == Sign::Positive {
            return Err(DraftError::PivotMissesWall { wall, gap: past });
        }
    }
    Ok(())
}

/// **The angle is below a right angle**, by more than `wall`'s far end, at
/// `arm` from where it turns, shows.
fn angle_below_right<T: Decide>(
    wall: FaceKey,
    draft: &Draft<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<(), DraftError<T>> {
    let angle = draft.angle.get();
    let short = T::pi() / T::integer(2) - angle.abs();
    if geom_core::is_finite_length(angle) {
        let below = decide(DraftRead::AngleRange, Margin::levered(short, arm), band);
        let below = below.map_err(|source| DraftError::Undecided {
            wall: Some(wall),
            question: DraftQuestion::Angle,
            source: source.erased(),
        })?;
        if below == Sign::Positive {
            return Ok(());
        }
    }
    Err(DraftError::Angle { angle })
}

/// **What of a round wall's pose gives it no cone**, if anything: its `axis`
/// leaves the pull, or the neutral plane's normal, by a length over `arm`.
fn leaning<T: Decide>(
    wall: FaceKey,
    axis: Vec3<T>,
    draft: &Draft<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<Option<RoundLean>, DraftError<T>> {
    for (read, dir, lean) in [
        (DraftRead::RoundAlongPull, draft.pull, RoundLean::Axis),
        (
            DraftRead::RoundAcrossNeutral,
            draft.neutral.normal,
            RoundLean::Neutral,
        ),
    ] {
        let sine = axis.cross(dir.get()).norm();
        let leans = decide(read, Margin::levered(sine, arm), band).map_err(|source| {
            DraftError::Undecided {
                wall: Some(wall),
                question: DraftQuestion::Upright,
                source: source.erased(),
            }
        })?;
        if leans != Sign::Zero {
            return Ok(Some(lean));
        }
    }
    Ok(None)
}

/// A cylinder's frame and radius.
fn barrel<T: geom_core::Real>(surface: &geom::Surface<T>) -> Option<(geom::Frame<T>, T)> {
    match surface {
        geom::Surface::Cylinder { frame, radius } => Some((*frame, radius.get())),
        _ => None,
    }
}

/// **A cylinder wall made the cone of the draft angle.**
///
/// At a height `z` along the pull from the neutral plane the cone's
/// radius is `r − z·tan α` where the material is inside the wall, and
/// `r + z·tan α` where it is outside, so its apex is on the axis, `r / tan α`
/// from the neutral plane. The radius is linear between the wall's ends,
/// so a radius at both ends is one all along it. An angle that moves the
/// wall by nothing leaves it the cylinder it is.
fn tapered<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: Vec<FaceKey>,
    draft: &Draft<T>,
    band: Band,
) -> Result<Wall<T>, DraftError<T>> {
    let wall = faces[0];
    let record = proven(&body.faces, wall, EntityId::Face);
    let was = body.proven_face(wall).expect_described();
    let Some((frame, radius)) = barrel(was) else {
        unreachable!(
            "{wall:?} was selected as a cylinder and is {:?}",
            was.kind()
        )
    };
    let (p, m, o) = (
        draft.pull.get(),
        draft.neutral.normal.get(),
        draft.neutral.origin,
    );
    let undecided = |question| {
        move |source: geom_core::decision::Escalation<DraftRead>| DraftError::Undecided {
            wall: Some(wall),
            question,
            source: source.erased(),
        }
    };

    // ---- The wall runs along the pull and square to the neutral plane. ----
    // Asked first, and of the wall's own length, since the heights and the
    // foot below are the wall's where it does.
    let cover = wall_cover(body, &faces, band);
    let (u, v) = (frame.u_ref(), frame.axis().cross(frame.u_ref()));
    let reach_from = |at: Point3<T>| {
        // Along the axis and across it.
        let first = geom_brep::extent::cover_run_from(&cover, at, frame.axis());
        ([-frame.axis(), u, -u, v, -v].into_iter())
            .map(|dir| geom_brep::extent::cover_run_from(&cover, at, dir))
            .fold(first, |arm, run| arm.max(run))
    };
    let own = reach_from(point_at(body, vertices_of(body, wall)[0]));
    if let Some(lean) = leaning(wall, frame.axis(), draft, own, band)? {
        return Err(DraftError::RoundLeans { wall, lean });
    }

    // ---- The neutral plane crosses the wall. ----
    let (low, high) = cover.range_along(o, m);
    neutral_crosses(wall, [low, high], band)?;
    // The pull runs the normal's way or against it.
    let way = p.dot(m);
    let (low, high) = (low * way, high * way);
    let farthest = low.abs().max(high.abs());
    let foot = frame.origin() + p * ((o - frame.origin()).dot(m) / way);
    let arm = reach_from(foot);

    // ---- The angle is one a wall can have. ----
    let angle = draft.angle.get();
    angle_below_right(wall, draft, arm, band)?;

    // ---- Its cone, and that it keeps a radius. ----
    let (sin, cos) = draft.angle.sin_cos();
    let tan = sin / cos;
    let convex = record.sense.same_sense();
    let side = if convex { T::one() } else { -T::one() };
    let turns = decide(DraftRead::RoundTurns, Margin::levered(tan, arm), band)
        .map_err(undecided(DraftQuestion::Turns))?;
    let surface = if turns == Sign::Zero {
        was.clone()
    } else {
        for height in [low, high] {
            let left = radius - side * height * tan;
            // question-mark: not-a-search — both ends are needed, and a refusal is the wall's
            if decide(DraftRead::RoundRadius, Margin::of(left), band)
                .map_err(undecided(DraftQuestion::Radius))?
                != Sign::Positive
            {
                let height = radius / tan.abs();
                return Err(DraftError::RunsOut { wall, height });
            }
        }
        // The cone opens away from its apex, over the wall, so the chart's
        // normal points away from the axis as the cylinder's does.
        let opens = if convex == (turns == Sign::Positive) {
            -p
        } else {
            p
        };
        let slope = geom::ConeSlope::new(tan.abs()).map_err(|_| DraftError::Angle { angle })?;
        geom::Surface::Cone {
            frame: geom::Frame::of_motion(&RigidMotion::squared_about_stated(
                foot + p * (side * radius / tan),
                UnitVec3::along(opens),
                frame.u_ref(),
            )),
            slope,
        }
    };
    Ok(Wall {
        faces,
        turn: Turn::Round(Taper {
            foot,
            pull: p,
            radius,
            side,
            sin_cos: (sin, cos),
        }),
        surface,
        travel: farthest * tan.abs(),
    })
}

/// The frame of `face`'s plane, which its selection read.
fn plane_frame<T: Real>(body: &Body<T>, face: FaceKey) -> geom::Frame<T> {
    match body.proven_face(face).expect_described() {
        geom::Surface::Plane { frame } => *frame,
        other => unreachable!("{face:?} was selected as a plane and is {:?}", other.kind()),
    }
}

/// **Everything the draft writes, decided**: the walls that turn, the
/// corners at them with their new points, and the edges at those.
struct Plan<T: Real> {
    walls: Vec<Wall<T>>,
    moved: Vec<(VertexKey, Point3<T>)>,
    specs: Vec<(EdgeKey, Redescription<T>)>,
    /// The edges between two faces that hold, one of them curved: each
    /// keeps its carrier, and ends where its corners now are.
    held: Vec<crate::replace_face::Reanchored<T>>,
    /// Every face whose surface or boundary the draft changes.
    changed: Vec<FaceKey>,
}

impl<T: Real> Plan<T> {
    /// The drafted wall `face` is part of.
    fn wall_of(&self, face: FaceKey) -> Option<&Wall<T>> {
        self.walls.iter().find(|w| w.faces.contains(&face))
    }

    /// **The two faces that meet, as a refusal names them**: the wall that
    /// brought them together ([`wall_moving`]), the one of them that it
    /// carried, and the other. A drafted one of the two is the wall itself.
    /// Of several walls that carried it, the one beside both is named: every
    /// wall carries the top, and a hole that runs into it only its own.
    fn named(&self, body: &Body<T>, a: FaceKey, b: FaceKey) -> [FaceKey; 3] {
        let (moved, other) = if self.wall_of(a).is_none() && self.wall_of(b).is_some() {
            (b, a)
        } else {
            (a, b)
        };
        let moving = |f| walls_moving(body, &self.walls, Cell::Face(f));
        let (by, also) = (moving(moved), moving(other));
        let both = by.iter().copied().find(|w| also.contains(w));
        let drafted = self.wall_of(moved).map(|_| by[0]);
        match (drafted.or(both).or(by.first().copied()), also.first()) {
            (Some(wall), _) => [wall, moved, other],
            (None, Some(&wall)) => [wall, other, moved],
            (None, None) => unreachable!("{a:?} or {b:?} changed, so a drafted wall is beside it"),
        }
    }

    /// The changed faces, the drafted ones first, so that a refusal names
    /// a drafted wall wherever one is at fault.
    fn changed_walls_first(&self) -> Vec<FaceKey> {
        let mut changed = self.changed.clone();
        changed.sort_by_key(|&f| self.wall_of(f).is_none());
        changed
    }
}

impl<T: Decide> Plan<T> {
    /// **The refusal of two edges of `face`'s boundary that meet.** The faces
    /// that meet there are the ones across them from `face`, or `face` and the
    /// one across where that is one and the same.
    /// Where a cell is a seam of `face`, or between two faces on its
    /// surface, nothing is across it: the wall's edge runs over the seam.
    fn contact(&self, staged: &Body<T>, face: FaceKey, [a, b]: [EdgeKey; 2]) -> DraftError<T> {
        let (a, b) = (Cell::Edge(a), Cell::Edge(b));
        let seam = |cell: Cell| matches!(cell, Cell::Edge(edge) if is_seam(staged, edge));
        if seam(a) || seam(b) {
            let running = if seam(a) { b } else { a };
            if let Some(wall) = wall_moving(staged, &self.walls, running)
                .or_else(|| wall_moving(staged, &self.walls, Cell::Face(face)))
            {
                let why = NeighbourLimit::AcrossSeam;
                return unserved_beside(staged, &self.walls, [wall, face], why);
            }
        }
        let across = |cell: Cell| {
            let mut beside = faces_at(staged, cell);
            beside.retain(|&f| f != face);
            beside.sort_by_key(|&f| self.wall_of(f).is_none());
            beside.first().copied().unwrap_or(face)
        };
        let (a, b) = match (across(a), across(b)) {
            (a, b) if a == b => (face, a),
            apart => apart,
        };
        let [wall, moved, other] = self.named(staged, a, b);
        DraftError::Interfere { wall, moved, other }
    }

    /// **The wall that uncovered the singular `point` of `face`**: the one
    /// of the walls beside the face that turned over it, or, where that is
    /// not decided for one of them alone, the first.
    fn uncovering(
        &self,
        body: &Body<T>,
        face: FaceKey,
        surface: &geom::Surface<T>,
        point: geom_brep::chart_singularity::Singularity,
        band: Band,
    ) -> Option<FaceKey> {
        let beside = walls_moving(body, &self.walls, Cell::Face(face));
        let at = geom_brep::chart_singularity::singular_points(surface)
            .into_iter()
            .find_map(|(which, at)| (which == point).then_some(at));
        let over = |f: &FaceKey| {
            let (wall, at) = (self.wall_of(*f)?, at?);
            matches!(wall.sides(at, band), Ok((was, is)) if was != is).then_some(*f)
        };
        let mut turned = beside.iter().filter_map(over);
        (turned.next())
            .filter(|_| turned.next().is_none())
            .or_else(|| beside.first().copied())
    }
}

/// Whether `edge` has one curved surface on both its sides: a seam, or the
/// line between two faces on the surface.
fn is_seam<T: Real>(body: &Body<T>, edge: EdgeKey) -> bool {
    let sides = crate::edge_faces(body, edge);
    let [a, b] = sides.map(|f| proven(&body.faces, f, EntityId::Face).surface);
    a == b && !is_flat(body, sides[0])
}

/// The faces `cell` is on, or is.
fn faces_at<T: Real>(body: &Body<T>, cell: Cell) -> Vec<FaceKey> {
    match cell {
        Cell::Vertex(v) => body.faces_of_vertex_linked(v),
        Cell::Edge(e) => crate::edge_faces(body, e).to_vec(),
        Cell::Face(f) => vec![f],
    }
}

impl<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy> Plan<T> {
    /// The plan over `walls`, or the refusal a corner or an edge makes.
    fn of(
        body: &Body<T>,
        walls: Vec<Wall<T>>,
        neutral: NeutralPlane<T>,
        band: Band,
        tol: Tol,
    ) -> Result<Self, DraftError<T>> {
        let mut plan = Self {
            walls,
            moved: Vec::new(),
            specs: Vec::new(),
            held: Vec::new(),
            changed: Vec::new(),
        };
        let wall_index = |face: FaceKey| plan.walls.iter().position(|w| w.faces.contains(&face));
        let plane = |face: FaceKey| {
            let record = proven(&body.faces, face, EntityId::Face);
            if let Some(i) = wall_index(face) {
                let Turn::Flat(hinge) = &plan.walls[i].turn else {
                    unreachable!("{face:?} is at a corner whose every face was read a plane")
                };
                return Plane {
                    key: record.surface,
                    wall: Some(i),
                    normal: hinge.outward.get(),
                    at: hinge.pivot,
                };
            }
            let geom::Surface::Plane { frame } = body.proven_face(face).expect_described() else {
                unreachable!("{face:?} is at a corner whose every face was read a plane")
            };
            Plane {
                key: record.surface,
                wall: None,
                normal: crate::face_normal::plane_outward_normal(record, frame.axis()).vec(),
                at: frame.origin(),
            }
        };

        // ---- Every corner of a drafted wall. ----
        let mut moved: Vec<(VertexKey, Point3<T>)> = Vec::new();
        // The corners at a curved face, which its section with the wall
        // and the edges that hold place.
        let mut curved: Vec<VertexKey> = Vec::new();
        for (vertex, _) in body.vertices() {
            let faces = body.faces_of_vertex_linked(vertex);
            let drafted: Vec<FaceKey> = faces
                .iter()
                .copied()
                .filter(|&f| wall_index(f).is_some())
                .collect();
            if drafted.is_empty() {
                continue;
            }
            if !faces.iter().all(|&f| is_flat(body, f)) {
                curved.push(vertex);
                continue;
            }
            let mut planes: Vec<Plane<T>> = Vec::new();
            for &face in &faces {
                let p = plane(face);
                if !planes.iter().any(|q| q.key == p.key && q.wall == p.wall) {
                    planes.push(p);
                }
            }
            let here = point_at(body, vertex);
            let arms = corner_arms(body, vertex).unwrap_or_else(|edge| {
                unreachable!("{edge:?} is an edge of a body at rest, so it has a curve")
            });
            let rows: Vec<(Vec3<T>, Point3<T>)> = planes.iter().map(|p| (p.normal, p.at)).collect();
            let point = solve_planar_corner(here, &rows, &arms, band).map_err(|miss| {
                let fault = match miss {
                    CornerMiss::TooFewPlanes | CornerMiss::Unresolved => CornerFault::NoPoint,
                    CornerMiss::NotConcurrent => CornerFault::Splits,
                    CornerMiss::Undecided(source) => {
                        return DraftError::Undecided {
                            wall: drafted.first().copied(),
                            question: DraftQuestion::Corner,
                            source,
                        };
                    }
                };
                DraftError::Corner {
                    vertex,
                    walls: drafted.clone(),
                    fault,
                }
            })?;
            moved.push((vertex, point));
        }
        let mut beside = Beside::of(body, &plan.walls, &curved, band, tol)?;
        moved.extend(beside.corners.groups.iter().map(|(v, p)| (v[0], *p)));
        let after = |v: VertexKey| {
            moved
                .iter()
                .find(|(w, _)| *w == v)
                .map_or_else(|| point_at(body, v), |&(_, p)| p)
        };

        // ---- Every edge at one of them. ----
        let mut specs = Vec::new();
        let mut changed: Vec<FaceKey> = Vec::new();
        for view in body.edge_views() {
            let edge = view.key();
            let (start, end) = crate::query::edge_ends(body, edge);
            if !moved.iter().any(|&(v, _)| v == start || v == end) {
                continue;
            }
            let [fa, fb] = crate::edge_faces(body, edge);
            for face in [fa, fb] {
                if !changed.contains(&face) {
                    changed.push(face);
                }
            }
            // An edge on a curved face is derived with its corners, or keeps
            // its carrier.
            if !is_flat(body, fa) || !is_flat(body, fb) {
                continue;
            }
            let (from, to) = (after(start), after(end));
            let old = point_at(body, end) - point_at(body, start);
            if !runs_forward(to - from, old, neutral.normal.get(), band).map_err(|source| {
                DraftError::Undecided {
                    wall: [fa, fb].into_iter().find(|&f| wall_index(f).is_some()),
                    question: DraftQuestion::Sweep,
                    source,
                }
            })? {
                let (wall, neighbour) = passed_at(body, &plan.walls, edge);
                return Err(DraftError::SweptPast {
                    wall,
                    neighbour,
                    edge,
                });
            }
            let (dir, length) = UnitVec3::chord(to - from);
            let carrier = geom::Curve3::Line(geom::Line { origin: from, dir });
            let span = (T::zero(), length);
            let side = |face: FaceKey| {
                let record = proven(&body.faces, face, EntityId::Face);
                let surface = wall_index(face).map_or_else(
                    || body.proven_face(face).expect_described().clone(),
                    |i| plan.walls[i].surface.clone(),
                );
                (record.surface, surface)
            };
            let ((ka, sa), (kb, sb)) = (side(fa), side(fb));
            let description = crate::offset_restate::re_ask_on_pair(
                edge,
                [(ka, &sa), (kb, &sb)],
                &carrier,
                span,
                crate::wedge_reach(body, [fa, fb], &carrier, span, band).bounds(),
                || Ok(None),
                band,
            )
            .map_err(|error| DraftError::Restate {
                edge: Some(edge),
                error: Box::new(error),
            })?;
            specs.push((
                edge,
                Redescription::TakesCurve(EdgeCurveSpec {
                    description,
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: span.0,
                    param_end: span.1,
                }),
            ));
        }
        specs.extend(beside.sections(&moved)?);
        plan.held = beside.held(&moved)?;
        plan.moved = moved;
        plan.specs = specs;
        plan.changed = changed;
        Ok(plan)
    }
}

/// **What the draft derives where a wall meets a face in a curve**, a flat
/// wall beside a curved face or a round one beside any, by the steps that an
/// offset derives an edge between a moved surface and a held one with
/// (`crate::replace_face`): the edge is the section of the two, a corner is
/// where a surface there cuts an edge there, and an edge between two faces
/// that hold keeps its carrier.
struct Beside<'b, T: Real> {
    body: &'b Body<T>,
    walls: &'b [Wall<T>],
    band: Band,
    tol: Tol,
    /// The sections of the drafted walls at the corners below.
    plans: Vec<crate::replace_face::EdgePlan<T>>,
    /// The corners, each solved.
    corners: crate::replace_face::Corners<T>,
}

impl<'b, T: geom_brep::ScalarLanes + crate::props::AtRestPolicy> Beside<'b, T> {
    /// The sections at `curved`, the corners of a drafted wall at a curved
    /// face, and where those corners land.
    fn of(
        body: &'b Body<T>,
        walls: &'b [Wall<T>],
        curved: &[VertexKey],
        band: Band,
        tol: Tol,
    ) -> Result<Self, DraftError<T>> {
        let mut beside = Self {
            body,
            walls,
            band,
            tol,
            plans: Vec::new(),
            corners: crate::replace_face::Corners::none(),
        };
        if curved.is_empty() {
            return Ok(beside);
        }
        let crossing: Vec<_> = (body.edge_views())
            .filter_map(|edge| {
                let ends = crate::query::edge_ends(body, edge.key());
                let sides = crate::edge_faces(body, edge.key());
                (sides.iter().any(|&f| beside.wall_of(f).is_some())
                    && (curved.contains(&ends.0) || curved.contains(&ends.1)))
                .then_some((edge, sides, ends))
            })
            .collect();
        // A section that reads no region is one for all the edges on it.
        let pairs = crate::offset_derive::PairSections::new(crossing.iter().filter_map(
            |&(_, sides, _)| {
                let [a, b] = sides.map(|f| body.proven_face(f).expect_described().kind());
                let worn = sides.map(|f| proven(&body.faces, f, EntityId::Face).surface);
                (!geom_brep::pair_section::reads_region(a, b)).then_some((worn, None))
            },
        ));
        for (edge, sides, ends) in crossing {
            let plan = beside.section(edge, sides, ends, (&pairs, &[]))?;
            beside.plans.push(plan);
        }
        for &vertex in curved {
            beside.place(vertex)?;
        }
        Ok(beside)
    }

    fn wall_of(&self, face: FaceKey) -> Option<&'b Wall<T>> {
        self.walls.iter().find(|w| w.faces.contains(&face))
    }

    /// The ruling that `edge` becomes, where it is one of a round wall and
    /// both its sides turn: the seam of the wall, or the line that the wall
    /// runs smoothly into the next one along. The section of the two cannot
    /// say where a tangency goes, and the round wall's own ruling does.
    fn ruling(
        &self,
        edge: crate::EdgeView<'b, T>,
        [a, b]: [FaceKey; 2],
        (start, end): (VertexKey, VertexKey),
    ) -> Result<Option<crate::replace_face::EdgePlan<T>>, DraftError<T>> {
        use geom_brep::{EdgeDescription as D, EdgeDescriptionSpec};
        let (body, key) = (self.body, edge.key());
        let (Some(wa), Some(wb)) = (self.wall_of(a), self.wall_of(b)) else {
            return Ok(None);
        };
        let Some(taper) = [wa, wb].into_iter().find_map(|wall| match &wall.turn {
            Turn::Round(taper) => Some(taper),
            Turn::Flat(_) => None,
        }) else {
            return Ok(None);
        };
        let curve = curve_of(edge);
        let Some(old) = curve.carrier().as_line() else {
            return Ok(None);
        };
        if matches!(curve.description(), D::Intersection { .. }) {
            return Ok(None);
        }
        let (t0, t1) = curve.params();
        let line = taper.ruling(&old);
        let along = |t| (curve.carrier().eval(t) - line.origin).dot(line.dir.get());
        let span = (along(t0), along(t1));
        let carrier = geom::Curve3::Line(line);
        let worn = |f| proven(&body.faces, f, EntityId::Face).surface;
        let sides = [worn(a), worn(b)];
        let description = if sides[0] == sides[1] {
            EdgeDescriptionSpec::Chart {
                surface: sides[0],
                image: None,
                wrap: matches!(curve.description(), D::Chart(image) if image.wrap),
                declared: None,
            }
        } else {
            crate::offset_restate::re_ask_on_pair(
                key,
                [(sides[0], &wa.surface), (sides[1], &wb.surface)],
                &carrier,
                span,
                crate::wedge_reach(body, [a, b], curve.carrier(), (t0, t1), self.band).bounds(),
                || Ok(None),
                self.band,
            )
            .map_err(|error| self.refusal(Cell::Edge(key), error))?
        };
        Ok(Some(crate::replace_face::EdgePlan::stated(
            (key, start, end, sides),
            EdgeCurveSpec {
                description,
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: span.0,
                param_end: span.1,
            },
        )))
    }

    /// The section that `edge` becomes, of the drafted wall on it and the
    /// face across. Its ends are its corners'. `corners`, where they have
    /// landed already, are held in the region that the section is read over.
    fn section(
        &self,
        edge: crate::EdgeView<'b, T>,
        [a, b]: [FaceKey; 2],
        (start, end): (VertexKey, VertexKey),
        (pairs, corners): (&crate::offset_derive::PairSections<T>, &[Point3<T>]),
    ) -> Result<crate::replace_face::EdgePlan<T>, DraftError<T>> {
        if let Some(ruling) = self.ruling(edge, [a, b], (start, end))? {
            return Ok(ruling);
        }
        let (body, band, key) = (self.body, self.band, edge.key());
        let at = Cell::Edge(key);
        let surface = |f| {
            (self.wall_of(f)).map_or_else(
                || body.proven_face(f).expect_described(),
                |wall| &wall.surface,
            )
        };
        let worn = |f| proven(&body.faces, f, EntityId::Face).surface;
        let (wall, across) = if self.wall_of(a).is_some() {
            (a, b)
        } else {
            (b, a)
        };
        if worn(wall) == worn(across) {
            return Err(self.unserved(
                at,
                NeighbourLimit::Method(
                    "the wall is in two faces there, and no other face says where the edge \
                     between them goes",
                ),
            ));
        }
        let curve = curve_of(edge);
        let span = curve.params();
        // cover-reader: two-sided — the old edge's cover is the region the turned wall's pose is read over (Reach::Region), which pivots and levers the C5 arms' angular margins, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one serves a pose the edge reads in band; no cover refuses the edge typed
        let region = crate::cover::edge_cover_linked(body, edge)
            .map(|cover| crate::replace_face::with_corners(cover, corners));
        crate::replace_face::derive_edge(
            (key, start, end, [worn(a), worn(b)]),
            (
                crate::offset_derive::Continued {
                    carrier: curve.carrier(),
                    span,
                    on: Some([wall, across].map(|f| body.proven_face(f).expect_described())),
                },
                curve.description(),
            ),
            crate::replace_face::region_reach(key, region),
            (worn(wall), worn(across), surface(wall), surface(across)),
            (
                geom_brep::edge_extent_inf(curve.carrier(), span.0, span.1),
                crate::wedge_reach(body, [a, b], curve.carrier(), span, band).bounds(),
            ),
            band,
            (crate::offset_derive::section_marches(pairs), (None, None)),
        )
        .map_err(|error| self.refusal(at, error))
    }

    /// Where the corner `vertex` lands.
    fn place(&mut self, vertex: VertexKey) -> Result<(), DraftError<T>> {
        let mut moving: Vec<crate::replace_face::MovedSurface<'_, T>> = Vec::new();
        for face in self.body.faces_of_vertex_linked(vertex) {
            let Some(wall) = self.wall_of(face) else {
                continue;
            };
            let key = proven(&self.body.faces, face, EntityId::Face).surface;
            if moving.iter().any(|m| core::ptr::eq(m.to, &wall.surface)) {
                continue;
            }
            if moving.iter().any(|m| m.key == key) {
                return Err(self.unserved(
                    Cell::Vertex(vertex),
                    NeighbourLimit::Method(
                        "two walls there face away from each other on one plane",
                    ),
                ));
            }
            moving.push(crate::replace_face::MovedSurface {
                key,
                to: &wall.surface,
                by: wall.travel,
                offset_from: None,
            });
        }
        let sections: Vec<EdgeKey> = self.plans.iter().map(|p| p.edge).collect();
        let solved = crate::replace_face::solve_corners(
            self.body,
            &self.plans,
            &sections,
            vec![vertex],
            &moving,
            self.band,
            self.tol,
            T::section_lane(),
        )
        .map_err(|error| self.refusal(Cell::Vertex(vertex), error))?;
        self.corners.and(solved);
        Ok(())
    }

    /// The sections on a curved face, ended at the corners `moved`.
    fn sections(
        &mut self,
        moved: &[(VertexKey, Point3<T>)],
    ) -> Result<Vec<(EdgeKey, Redescription<T>)>, DraftError<T>> {
        let points = moved.iter().copied().collect();
        let mut plans = core::mem::take(&mut self.plans);
        // One between two planes placed its corners, and is their chord.
        plans.retain(|plan| {
            let sides = crate::edge_faces(self.body, plan.edge);
            !sides.iter().all(|&f| is_flat(self.body, f))
        });
        let loops: Vec<_> = plans
            .iter()
            .map(|plan| crate::replace_face::on_loop(self.body, plan, &plans, &points))
            .collect();
        // One marched again marches on its own.
        let alone = crate::offset_derive::PairSections::new([]);
        for (plan, on_loop) in plans.iter_mut().zip(&loops) {
            if plan.refused.is_none()
                && let Some(corners) =
                    crate::replace_face::past_its_reading(plan, &points, self.band)
                        .map_err(|error| self.refusal(Cell::Edge(plan.edge), error))?
            {
                let edge = self.body.proven_edge(plan.edge);
                let sides = crate::edge_faces(self.body, plan.edge);
                let ends = crate::query::edge_ends(self.body, plan.edge);
                *plan = self.section(edge, sides, ends, (&alone, &corners))?;
            }
            let ended = match plan.refused.take() {
                Some(refused) => Err(refused),
                None => crate::replace_face::end_derived(
                    plan,
                    on_loop.as_ref(),
                    &points,
                    (self.band, self.tol),
                    T::spline_foot(),
                ),
            };
            ended.map_err(|error| self.refusal(Cell::Edge(plan.edge), error))?;
            self.keeps_forward(plan.edge, &plan.spec, moved)?;
        }
        let mut out = Vec::with_capacity(plans.len());
        for mut plan in plans {
            crate::replace_face::read_over_its_span(&mut plan, self.band)
                .map_err(|error| self.refusal(Cell::Edge(plan.edge), error))?;
            out.push((plan.edge, Redescription::TakesCurve(plan.spec)));
        }
        Ok(out)
    }

    /// The edges on a curved face that no drafted wall is a side of,
    /// ended at the corners `moved`.
    fn held(
        &mut self,
        moved: &[(VertexKey, Point3<T>)],
    ) -> Result<Vec<crate::replace_face::Reanchored<T>>, DraftError<T>> {
        let body = self.body;
        // Every other edge is a section, or a chord between two planes.
        let written: Vec<EdgeKey> = body
            .edges()
            .map(|(edge, _)| edge)
            .filter(|&edge| {
                let sides = crate::edge_faces(body, edge);
                sides.iter().any(|&f| self.wall_of(f).is_some())
                    || sides.iter().all(|&f| is_flat(body, f))
            })
            .collect();
        let flat = moved.iter().filter(|(v, _)| {
            let groups = &self.corners.groups;
            !groups.iter().any(|(group, _)| group.contains(v))
        });
        let flat: Vec<_> = flat.map(|&(v, p)| (vec![v], p)).collect();
        for corner in flat {
            self.corners.offsets.push(T::zero());
            self.corners.groups.push(corner);
        }
        let held = crate::replace_face::plan_reanchors(
            body,
            &written,
            &self.corners,
            self.band,
            self.tol,
            T::spline_foot(),
        )
        .map_err(|error| {
            let at = refused_edge(&error)
                .map_or_else(|| Cell::Vertex(self.corners.groups[0].0[0]), Cell::Edge);
            self.refusal(at, error)
        })?;
        for (edge, spec, _) in &held {
            self.keeps_forward(*edge, spec, moved)?;
        }
        Ok(held)
    }

    /// **The edge runs forward, with a length**: its two corners, at `moved`
    /// or where they were, have not passed each other
    /// ([`crate::replace_face::corners_in_order`]).
    fn keeps_forward(
        &self,
        edge: EdgeKey,
        spec: &EdgeCurveSpec<T>,
        moved: &[(VertexKey, Point3<T>)],
    ) -> Result<(), DraftError<T>> {
        let at = |v: VertexKey| {
            let landed = moved.iter().find(|(w, _)| *w == v);
            Some(landed.map_or_else(|| point_at(self.body, v), |&(_, p)| p))
        };
        let span = (spec.param_start, spec.param_end);
        crate::replace_face::corners_in_order(self.body, edge, (&spec.carrier, span), at, self.band)
            .map_err(|error| match error {
                ReplaceFaceError::Escalated { source } => DraftError::Undecided {
                    wall: wall_moving(self.body, self.walls, Cell::Edge(edge)),
                    question: DraftQuestion::Sweep,
                    source,
                },
                error => self.refusal(Cell::Edge(edge), error),
            })
    }

    fn passed(&self, edge: EdgeKey) -> DraftError<T> {
        if let Some(run_out) = self.runs_out(Cell::Edge(edge)) {
            return run_out;
        }
        let (wall, neighbour) = passed_at(self.body, self.walls, edge);
        DraftError::SweptPast {
            wall,
            neighbour,
            edge,
        }
    }

    /// The pair that a refusal at `cell`, an edge or a corner, names: the
    /// wall that moved the cell ([`wall_moving`]), and the face beside it
    /// there, a curved one ahead of a flat one. Of two drafted faces across
    /// an edge the round one is the wall.
    fn named_at(&self, cell: Cell) -> (FaceKey, FaceKey) {
        let body = self.body;
        let mut faces = faces_at(body, cell);
        let mut wall = wall_moving(body, self.walls, cell);
        if let Cell::Edge(edge) = cell {
            let round = |f: &FaceKey| self.wall_of(*f).is_some_and(Wall::is_round);
            let turned = faces.iter().copied().find(round);
            wall = turned.or(wall);
            // A round wall meets a flat across the edge in a curve too. A flat
            // wall does not, so it is the curved face at an end of the edge.
            if turned.is_none() {
                let (from, to) = crate::query::edge_ends(body, edge);
                for v in [from, to] {
                    faces.extend(body.faces_of_vertex_linked(v));
                }
            }
        }
        let mut beside = faces.into_iter().filter(|&f| Some(f) != wall);
        let curved = beside.clone().find(|&f| !is_flat(body, f));
        (wall.zip(curved.or_else(|| beside.next()))).unwrap_or_else(|| {
            unreachable!("{cell:?} was derived, so a drafted wall and another face are at it")
        })
    }

    /// Whether every section planned on `curved` is one that its wall still
    /// makes.
    fn crosses(&self, curved: FaceKey) -> bool {
        self.plans.iter().all(|plan| {
            plan.refused.is_none() || !crate::edge_faces(self.body, plan.edge).contains(&curved)
        })
    }

    /// Whether `wall` met `neighbour` at less than the angle it turns by,
    /// along an edge that the two share.
    fn met_shallowly(&self, wall: FaceKey, neighbour: FaceKey) -> bool {
        self.body.edge_views().any(|edge| {
            let sides = crate::edge_faces(self.body, edge.key());
            sides.contains(&wall) && sides.contains(&neighbour) && {
                let (curve, curved) = (curve_of(edge), self.body.proven_face(neighbour));
                let (t0, t1) = curve.params();
                let at = curve.carrier().eval(geom::mid_param(t0, t1));
                self.wall_of(wall)
                    .is_some_and(|w| w.met_shallowly(curved.expect_described(), at, self.band))
            }
        })
    }

    fn unserved(&self, at: Cell, why: NeighbourLimit) -> DraftError<T> {
        let (wall, neighbour) = self.named_at(at);
        unserved_beside(self.body, self.walls, [wall, neighbour], why)
    }

    /// **A round wall at `cell` whose radius comes to nothing before it ends**
    /// on a dome or a point about its own axis: its cone's apex is short of the
    /// end's tip. The wall's heights before the draft stop at the rim, so they
    /// do not say.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, refusal: the corner is refused already, and this says why"
    )]
    fn runs_out(&self, cell: Cell) -> Option<DraftError<T>> {
        let near = |length: T| {
            geom_core::k_stats::unlogged("F75", || {
                decide(DraftRead::FeatureSide, Margin::of(length), self.band)
            })
            .ok()
        };
        let around: Vec<FaceKey> = match cell {
            Cell::Edge(edge) => {
                let (from, to) = crate::query::edge_ends(self.body, edge);
                ([from, to].into_iter())
                    .flat_map(|v| self.body.faces_of_vertex_linked(v))
                    .collect()
            }
            cell => faces_at(self.body, cell),
        };
        around.iter().find_map(|&wall| {
            let Turn::Round(taper) = &self.wall_of(wall)?.turn else {
                return None;
            };
            let (apex, height) = taper.apex();
            let on = (apex - taper.foot).normalize();
            let short = |&end: &FaceKey| {
                let sense = proven(&self.body.faces, end, EntityId::Face).sense;
                let tip = match self.body.proven_face(end).expect_described() {
                    geom::Surface::Sphere { frame, radius } => {
                        let out = if sense.same_sense() { on } else { -on };
                        frame.origin() + out * radius.get()
                    }
                    geom::Surface::Cone { frame, .. } => frame.origin(),
                    _ => return false,
                };
                let from = tip - taper.foot;
                let along = from.dot(on);
                self.wall_of(end).is_none()
                    && near((from - on * along).norm()) == Some(Sign::Zero)
                    && near(along - (apex - taper.foot).dot(on)) == Some(Sign::Positive)
            };
            around
                .iter()
                .any(short)
                .then_some(DraftError::RunsOut { wall, height })
        })
    }

    /// A derivation's refusal at `cell`, as the draft's: which wall, beside
    /// which face, a flat one of a round wall's. A refusal of an edge at the
    /// cell is that edge's.
    fn refusal(&self, cell: Cell, error: ReplaceFaceError<T>) -> DraftError<T> {
        use crate::offset_derive::{CornerVerdict as V, SectionVerdict as S};
        use NeighbourLimit as L;
        use ReplaceFaceError as E;
        let cell = refused_edge(&error).map_or(cell, Cell::Edge);
        let undecided_already = matches!(
            &error,
            E::Escalated { .. }
                | E::CornerSection {
                    verdict: V::Undecided { .. } | V::Fault { .. },
                    ..
                }
        );
        if !undecided_already && let Some(run_out) = self.runs_out(cell) {
            return run_out;
        }
        let (wall, neighbour) = self.named_at(cell);
        let leaves = DraftError::LeavesNeighbour {
            wall,
            neighbour,
            shallow: self.met_shallowly(wall, neighbour),
        };
        let undecided = |source| DraftError::Undecided {
            wall: Some(wall),
            question: DraftQuestion::Crosses,
            source,
        };
        match error {
            E::Escalated { source } => undecided(source),
            E::EdgeSection { verdict, .. } => match verdict {
                S::NoBranch | S::Tangent | S::Corner { .. } => leaves,
                verdict => self.unserved(cell, L::Section(verdict)),
            },
            E::MovedEdgeOffRegion { cause, .. } => match cause {
                crate::replace_face::MovedEdgeCause::TangentDihedral => leaves,
                crate::replace_face::MovedEdgeCause::OffItsReading => self.unserved(
                    cell,
                    L::Method("the curve found where it was is not found where it now is"),
                ),
            },
            E::CornerSection { verdict, .. } => match verdict {
                // A corner leaves a seam alone where the wall still crosses
                // the face.
                V::NoRoot | V::Graze { .. } => match cell {
                    Cell::Edge(edge) if is_seam(self.body, edge) && self.crosses(neighbour) => {
                        self.unserved(cell, L::AcrossSeam)
                    }
                    _ => leaves,
                },
                V::Undecided { source } => undecided(source),
                V::Fault { what } | V::Unsupported { what } => self.unserved(cell, L::Method(what)),
                V::Unread { .. }
                | V::Unstored { .. }
                | V::PathUnread { .. }
                | V::ReturnUnread { .. } => self.unserved(
                    cell,
                    L::Method("where a corner of it lands could not be read"),
                ),
            },
            E::VertexDisagreement { vertex, .. } => DraftError::Corner {
                vertex,
                walls: (self.body.faces_of_vertex_linked(vertex).into_iter())
                    .filter(|&f| self.wall_of(f).is_some())
                    .collect(),
                fault: CornerFault::Splits,
            },
            E::ReanchorCollapse { edge, .. } | E::MovedCornersPass { edge, .. } => {
                self.passed(edge)
            }
            E::NeighborPairUnroutable { .. } | E::NeighborPoseUnroutable { .. } => self.unserved(
                cell,
                L::Method("the kernel has no curve for where the two meet"),
            ),
            E::MixedEdge { .. } => self.unserved(
                cell,
                L::Method("the two cross along a part of it and are smooth along the rest"),
            ),
            E::ReanchorPastCarrierEnd { .. } => self.unserved(
                cell,
                L::Method("a corner moves past the end of the curve of an edge at it"),
            ),
            E::NurbsLaneUnsupported { scalar, .. } => self.unserved(cell, L::Scalar(scalar)),
            error => DraftError::Restate {
                edge: match cell {
                    Cell::Edge(edge) => Some(edge),
                    _ => refused_edge(&error),
                },
                error: Box::new(error),
            },
        }
    }
}

/// The edge a refusal at a corner or of a re-anchor is about, where it is
/// about one.
fn refused_edge<T: Real>(error: &ReplaceFaceError<T>) -> Option<EdgeKey> {
    use ReplaceFaceError as E;
    match error {
        E::ReanchorCollapse { edge, .. }
        | E::ReanchorPastCarrierEnd { edge, .. }
        | E::ReanchorInconclusive { edge, .. }
        | E::NurbsLaneUnsupported { edge, .. }
        | E::CarrierLaneUnsupported { edge, .. }
        | E::CornerSection { edge, .. }
        | E::MixedEdge { edge, .. } => Some(*edge),
        _ => None,
    }
}

/// How much an edge's climb from the neutral plane weighs against its old
/// direction in [`runs_forward`]: the climb decides from a slope of about
/// a part in a million up.
const CLIMB_WEIGHT: f64 = 1_048_576.0;

/// **Whether an edge still climbs from the neutral plane as it climbed**,
/// or, level with the plane, still runs as it ran, and with a length:
/// `now` its chord after the draft and `old` its chord before.
///
/// An edge level with the plane does not turn. The edge is read along one
/// direction that is each of these where it holds: the old chord with its
/// climb weighed up. So no edge is asked whether it is level, which one
/// that climbs by a hair could not answer.
///
/// No wall turns through the neutral plane, so the line in which two
/// faces meet keeps its climb while the corner between them stays convex,
/// or stays concave, and there an edge that climbs the other way runs
/// backwards. **It refuses more than it need**: where a wall passes its
/// neighbour's plane, the corner goes from the one to the other and a
/// sound edge climbs the other way too
/// (`work/newverbs/a-draft-that-turns-a-convex-edge-concave-refuses.md`).
///
/// # Errors
///
/// The escalation of a length in the band.
fn runs_forward<T: Decide>(
    now: Vec3<T>,
    old: Vec3<T>,
    up: Vec3<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    let forward = UnitVec3::chord(old + up * (old.dot(up) * T::from_f64(CLIMB_WEIGHT))).0;
    decide(
        DraftRead::EdgeForward,
        Margin::of(now.dot(forward.get())),
        band,
    )
    .map(|sign| sign == Sign::Positive)
    .map_err(geom_core::decision::Escalation::erased)
}

/// The pair that an `edge` whose corners passed is reported with: the wall
/// that moved it ([`wall_moving`]), and the face at one of its ends that
/// came past the other, a drafted one where there is one.
fn passed_at<T: Real>(body: &Body<T>, walls: &[Wall<T>], edge: EdgeKey) -> (FaceKey, FaceKey) {
    let sides = crate::edge_faces(body, edge);
    let wall = wall_moving(body, walls, Cell::Edge(edge))
        .unwrap_or_else(|| unreachable!("{edge:?} moved, so a drafted wall is at it"));
    let (start, end) = crate::query::edge_ends(body, edge);
    let mut beyond: Vec<FaceKey> = [end, start]
        .into_iter()
        .flat_map(|v| body.faces_of_vertex_linked(v))
        .filter(|&f| f != wall && !sides.contains(&f))
        .collect();
    beyond.sort_by_key(|f| !walls.iter().any(|w| w.faces.contains(f)));
    let across = sides.into_iter().find(|&f| f != wall);
    (wall, beyond.first().copied().or(across).unwrap_or(wall))
}

/// **No recorded touch, and no shared point, is on a face the draft
/// changes.** Whether a touch holds after its wall turned, or two corners
/// on one point part, is not decided here, and the interference reading
/// would take a touch that stands still on a changed face for a new one.
fn untouched_records<T: Real>(
    body: &Body<T>,
    mut touches: impl Iterator<Item = (Cell, Cell)>,
    plan: &Plan<T>,
) -> Result<(), DraftError<T>> {
    let Some(wall) = plan.walls.first().map(|w| w.faces[0]) else {
        return Ok(());
    };
    let changes = |cell: &Cell| {
        faces_at(body, *cell)
            .iter()
            .any(|f| plan.changed.contains(f))
    };
    if let Some(cell) = touches.find_map(|(a, b)| [a, b].into_iter().find(changes)) {
        return Err(DraftError::RecordedTouch { wall, cell });
    }
    let groups =
        crate::replace_face::group_by_point(body, body.vertices().map(|(vertex, _)| vertex));
    for group in groups.iter().filter(|g| g.len() > 1) {
        if let Some(&vertex) = group.iter().find(|&&v| changes(&Cell::Vertex(v))) {
            let other = if group[0] == vertex {
                group[1]
            } else {
                group[0]
            };
            let wall = body
                .faces_of_vertex_linked(vertex)
                .into_iter()
                .find(|&f| plan.wall_of(f).is_some())
                .unwrap_or(wall);
            return Err(DraftError::SharedPoint {
                wall,
                vertex,
                other,
            });
        }
    }
    Ok(())
}

/// **No changed face meets another away from where they are joined**,
/// over the whole body: two solids that stood apart may be brought
/// together as two walls of one may.
///
/// Two planar faces are read by the shell's own reading
/// ([`crate::shell::walls_cross`]), which is right for faces whose edges
/// cross neither each other ([`loops_stand_apart`]) nor themselves. A planar
/// face and a curved one, or two curved ones, are clear where the walls moved
/// nothing near what the two have in common ([`stood_apart`]), where the two
/// can meet in the edges they share alone ([`meet_in_their_edges`]), or where their
/// loci are proved apart ([`crate::census::faces_apart`]), and are otherwise
/// asked of the clearance engine.
// bounds: at-rest — 2026-12-23, the certified at-rest validator: asks the clearance verdict door of
// the staged clone; the bound is the door's own and reads no bracket
fn faces_stand_apart<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    staged: &Body<T>,
    plan: &Plan<T>,
    band: Band,
    tol: Tol,
) -> Result<(), DraftError<T>> {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let partition = crate::offset_together::Scope::whole(staged);
    let mut faces = crate::shell::moved_walls(staged, &partition);
    // Drafted walls first, so a refusal names one wherever one interferes.
    faces.sort_by_key(|f| plan.wall_of(f.face).is_none());
    for (i, a) in faces.iter().enumerate() {
        for b in &faces[i + 1..] {
            if !(plan.changed.contains(&a.face) || plan.changed.contains(&b.face))
                || crate::shell::boxes_apart(a, b, band)
            {
                continue;
            }
            let [wall, moved, other] = plan.named(staged, a.face, b.face);
            match crate::shell::walls_cross(a, b, band) {
                Ok(None) => {}
                Ok(Some(_)) => {
                    return Err(DraftError::Interfere { wall, moved, other });
                }
                Err(source) => {
                    return Err(DraftError::Undecided {
                        wall: Some(wall),
                        question: DraftQuestion::Interference,
                        source,
                    });
                }
            }
        }
    }
    let pad = crate::boxes::sweep_pad(band);
    let mut geometric = None;
    let mut faces: Vec<FaceKey> = staged.face_views().map(|f| f.key()).collect();
    faces.sort_by_key(|&f| plan.wall_of(f).is_none());
    for (i, &face) in faces.iter().enumerate() {
        for &beside in &faces[i + 1..] {
            if !(plan.changed.contains(&face) || plan.changed.contains(&beside))
                || (is_flat(staged, face) && is_flat(staged, beside))
            {
                continue;
            }
            // Any one shows the pair clear. What the walls swept is one conic's
            // reading, and the loci are read over every loop of both faces, so
            // a plate would be read whole for each of its holes.
            if meet_in_their_edges(staged, [face, beside])
                || stood_apart(staged, plan, [face, beside], band)
                || crate::census::faces_apart((staged, face), (staged, beside), &[], pad, band)
            {
                continue;
            }
            let [wall, moved, other] = plan.named(staged, face, beside);
            let engine = |geometric: &mut Option<_>| {
                if geometric.is_none() {
                    *geometric = Some(crate::geometric(staged, tol).map_err(|findings| {
                        not_finished(staged, plan, crate::NotFinished::new(findings), band)
                    })?);
                }
                let Some(facts) = geometric else {
                    unreachable!("read just above")
                };
                let budgets = Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: PAIR_MAX_CELL_PAIRS,
                };
                match embedded(facts, vec![face, beside], band, budgets).verdict {
                    Embedding::Embedded => Ok(()),
                    Embedding::Crosses(_) => Err(DraftError::Interfere { wall, moved, other }),
                    Embedding::Refused(refusal) => Err(DraftError::InterferenceUncertified {
                        wall,
                        moved,
                        other,
                        refusal,
                    }),
                }
            };
            engine(&mut geometric)?;
        }
    }
    Ok(())
}

/// A round face between two of its rulings: a cylinder's or a cone's, whose
/// outer loop is a ruling, an arc of a closed conic, a ruling and another.
struct Patch {
    rulings: [EdgeKey; 2],
    arcs: [EdgeKey; 2],
}

/// `face` as a [`Patch`], where it is one. A line on a cylinder or a cone is
/// a ruling of it.
fn patch_of<T: Real>(body: &Body<T>, face: FaceKey) -> Option<Patch> {
    use geom::{CurveKind as C, SurfaceKind as K};
    let view = body.proven_face(face);
    if !matches!(view.expect_described().kind(), K::Cylinder | K::Cone) {
        return None;
    }
    let edges: Vec<EdgeKey> = (body.loop_halves(view.outer().0)?.into_iter())
        .map(|half| proven(&body.half_edges, half, EntityId::HalfEdge).edge)
        .collect();
    let &[a, b, c, d] = edges.as_slice() else {
        return None;
    };
    let kind = |edge| Some(body.proven_edge(edge).certified()?.carrier().kind());
    let is_line = |edge| kind(edge) == Some(C::Line);
    let is_arc = |edge| matches!(kind(edge), Some(C::Circle | C::Ellipse));
    if [a, c].into_iter().all(is_line) && [b, d].into_iter().all(is_arc) {
        Some(Patch {
            rulings: [a, c],
            arcs: [b, d],
        })
    } else if [b, d].into_iter().all(is_line) && [a, c].into_iter().all(is_arc) {
        Some(Patch {
            rulings: [b, d],
            arcs: [a, c],
        })
    } else {
        None
    }
}

/// **Whether two faces can meet nowhere but in edges they share**, by what
/// bounds a round one ([`Patch`]) and no number at all.
///
/// A plane that cuts a cylinder or a cone in a closed conic crosses each
/// ruling once, and meets the surface in that conic alone. So an arc of one
/// runs one way round, and a patch between two rulings holds points of the
/// rulings between them only. Three pairs follow:
///
/// - **a flat face and a patch that share one of its arcs** meet inside that
///   arc's conic, and of the conic the patch's rulings hold the arc alone;
/// - **a flat face and a patch that run smoothly on from each other along one
///   of its rulings** meet in that line alone, as a plane that touches a
///   cylinder or a cone does, and of the line the patch holds the ruling;
/// - **two patches of one surface that share both rulings**, as a bar's two
///   halves do, are each on the other side of them.
fn meet_in_their_edges<T: Real>(staged: &Body<T>, [a, b]: [FaceKey; 2]) -> bool {
    let beside = |edges: [EdgeKey; 2], face| {
        edges.map(|edge| crate::edge_faces(staged, edge).contains(&face))
    };
    let against_flat = |patch: &Patch, flat| {
        // An edge that is no crossing of its two faces is a smooth one
        // ([`neighbours_crossed`]).
        let touches = |edge: EdgeKey| {
            let named = curve_of(staged.proven_edge(edge)).description();
            !matches!(named, geom_brep::EdgeDescription::Intersection { .. })
                && crate::edge_faces(staged, edge).contains(&flat)
        };
        beside(patch.arcs, flat).contains(&true) || patch.rulings.into_iter().any(touches)
    };
    match (patch_of(staged, a), patch_of(staged, b)) {
        (Some(patch), Some(_)) => {
            let [one, other] = [a, b].map(|f| proven(&staged.faces, f, EntityId::Face));
            one.surface == other.surface
                && one.sense == other.sense
                && beside(patch.rulings, b) == [true; 2]
        }
        (Some(patch), None) if is_flat(staged, b) => against_flat(&patch, b),
        (None, Some(patch)) if is_flat(staged, a) => against_flat(&patch, a),
        _ => false,
    }
}

/// **Whether two faces that both hold meet only as they met**, by what the
/// walls beside them swept. A face that holds gains only points that a wall
/// turned over, which are off the wall's two planes on different sides. So
/// where all that the two can have in common is on one side of both planes
/// of every wall beside either, neither gained a point of the other, and the
/// operand is a body, so they met in no other point before. That is read of
/// the covers of what holds all they have in common:
///
/// - one of them, where it is flat, by the edges of its outer loop;
/// - the one closed conic that a plane meets a cylinder, a cone or a ball
///   in, where an edge between the two lies on it.
///
/// Two that hold are asked at all because one of them can grow into the
/// other with no wall on either
/// (`draft_rims_that_slide::a_side_that_grows_into_a_rod_refuses`,
/// `crates/sweep/tests/`).
///
/// `false` where that is not shown, and the engine is asked.
fn stood_apart<T: geom_brep::ScalarLanes>(
    staged: &Body<T>,
    plan: &Plan<T>,
    pair: [FaceKey; 2],
    band: Band,
) -> bool {
    use geom::SurfaceKind as K;
    if pair.iter().any(|&f| plan.wall_of(f).is_some()) {
        return false;
    }
    let round = |f: FaceKey| {
        matches!(
            staged.proven_face(f).expect_described().kind(),
            K::Cylinder | K::Cone | K::Sphere
        )
    };
    let flat = pair.map(|f| is_flat(staged, f));
    let conic = (flat[0] && round(pair[1]) || flat[1] && round(pair[0]))
        .then(|| {
            staged.edge_views().find_map(|edge| {
                let sides = crate::edge_faces(staged, edge.key());
                let carrier = curve_of(edge).carrier();
                let conic = matches!(
                    carrier.kind(),
                    geom::CurveKind::Circle | geom::CurveKind::Ellipse
                ) && pair.iter().all(|f| sides.contains(f));
                let turn = carrier.period().filter(|_| conic)?.length();
                // The whole conic: a bigger cover asks the engine.
                let whole = carrier.cover_over(geom::cover::ParamWindow::new(T::zero(), turn));
                whole.ok().map(|cover| vec![cover])
            })
        })
        .flatten();
    let outlines = (pair.into_iter().zip(flat))
        .filter(|(_, flat)| *flat)
        .filter_map(|(face, _)| {
            let outer = staged.proven_face(face).outer().0;
            let halves = staged.loop_halves(outer);
            halves
                .unwrap_or_else(|| unreachable!("{outer:?} bounds a face, so it walks"))
                .into_iter()
                .map(|half_edge| {
                    let edge = proven(&staged.half_edges, half_edge, EntityId::HalfEdge).edge;
                    // cover-reader: refuses — the outline, shown clear of the walls' planes: a bigger cover asks the engine
                    crate::cover::edge_cover(staged, edge).ok()
                })
                .collect::<Option<Vec<_>>>()
        });
    let beside = pair
        .map(|f| walls_moving(staged, &plan.walls, Cell::Face(f)))
        .concat();
    let walls: Vec<&Wall<T>> = beside.iter().filter_map(|&f| plan.wall_of(f)).collect();
    outlines.chain(conic).any(|held| {
        walls
            .iter()
            .all(|wall| clear_of_the_turn(&held, wall, band))
    })
}

/// Whether all of `held` is shown on one side of both planes of `wall`, the
/// plane that it had and the one that it has. `false` of a round one.
fn clear_of_the_turn<T: Decide>(
    held: &[geom::cover::Cover<T>],
    wall: &Wall<T>,
    band: Band,
) -> bool {
    // What a round wall swept is no matter of two planes.
    let Turn::Flat(hinge) = &wall.turn else {
        return false;
    };
    let within = |n: Vec3<T>| {
        held.iter().all(|cover| {
            geom_core::k_stats::one_sided(
                DraftRead::FeatureSide,
                Margin::of(-cover.support_from(hinge.pivot, n)),
                band,
                "a proof: not shown, the engine is asked of the pair whole, and a pair that is \
                 clear it does not find crossing",
            )
            .prunes(geom_core::SizedPass::Positive)
            .is_some()
        })
    };
    let (was, now) = (hinge.was, hinge.outward.get());
    (within(was) && within(now)) || (within(-was) && within(-now))
}

/// **No two edges of a changed face meet away from a corner they share**:
/// each edge that moved read against every other edge of the face,
/// of its own loop or another ([`crate::edges_apart`]).
fn loops_stand_apart<T: geom_brep::ScalarLanes>(
    staged: &Body<T>,
    plan: &Plan<T>,
    band: Band,
) -> Result<(), DraftError<T>> {
    use crate::edges_apart::{HowEdgesMeet, edges_stand_apart};
    let moved = (plan.specs.iter().map(|&(e, _)| e))
        .chain(plan.held.iter().map(|&(e, ..)| e))
        .collect();
    edges_stand_apart(staged, plan.changed_walls_first(), &moved, band).map_err(|found| {
        let face = found.face;
        match found.how {
            HowEdgesMeet::Meet => plan.contact(staged, face, found.edges),
            HowEdgesMeet::Undecided(source) => DraftError::Undecided {
                wall: wall_moving(staged, &plan.walls, Cell::Edge(found.edges[0])),
                question: DraftQuestion::Interference,
                source,
            },
            HowEdgesMeet::Unread(why) => DraftError::BoundaryUnread { face, why },
        }
    })
}

/// The cell pairs the clearance engine may read for one pair of faces: a
/// recorded run dial, and exhausting it refuses.
// work-bound: cap — refuses with the engine's `CellBudget::Pairs`
const PAIR_MAX_CELL_PAIRS: usize = 65_536;

/// Whether a wall turned over a point is left open.
struct TurnOpen;

impl<T: Real> Wall<T> {
    /// Whether the wall was a cylinder.
    fn is_round(&self) -> bool {
        matches!(self.turn, Turn::Round(_))
    }

    /// How far `x` stands off the wall's surface, before the turn and after
    /// it, outward positive.
    fn stands_off(&self, x: Point3<T>) -> [T; 2] {
        match &self.turn {
            Turn::Flat(hinge) => [hinge.was, hinge.outward.get()].map(|n| (x - hinge.pivot).dot(n)),
            Turn::Round(taper) => taper.stands_off(x),
        }
    }
}

impl<T: Decide> Wall<T> {
    /// The side of this wall's surface that `x`, a point that did not move,
    /// is on, before the turn and after it.
    ///
    /// # Errors
    ///
    /// [`TurnOpen`] where one is not decided. The reading only names a wall
    /// in a refusal that is decided already, so nothing escalates.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, refusal: the pass is decided, and this names the wall that did it"
    )]
    fn sides(&self, x: Point3<T>, band: Band) -> Result<(Sign, Sign), TurnOpen> {
        let sign =
            |off: T| decide(DraftRead::FeatureSide, Margin::of(off), band).map_err(|_| TurnOpen);
        let [was, is] = self.stands_off(x);
        geom_core::k_stats::unlogged("F75", || Ok((sign(was)?, sign(is)?)))
    }

    /// Whether this wall met `curved` at `at`, a point of the edge between
    /// them before the turn, at less than the angle that it turns by.
    /// `false` where that is not decided: it words a refusal that is decided
    /// already.
    fn met_shallowly(&self, curved: &geom::Surface<T>, at: Point3<T>, band: Band) -> bool {
        let normal = geom_brep::implicit_gradient(curved, at).normalize();
        let (was, turned) = match &self.turn {
            Turn::Flat(hinge) => (hinge.was, hinge.was.cross(hinge.outward.get()).norm()),
            Turn::Round(taper) => {
                let from = at - taper.foot;
                let out = from - taper.pull * from.dot(taper.pull);
                (out.normalize(), taper.sin_cos.0.abs())
            }
        };
        let met = was.cross(normal).norm();
        geom_core::k_stats::one_sided(
            DraftRead::WallCrosses,
            Margin::of(turned - met),
            band,
            "a proof: the refusal is made, and this only words it",
        )
        .prunes(geom_core::SizedPass::Positive)
        .is_some()
    }
}

impl<T: geom_brep::ScalarLanes> Wall<T> {
    /// The face of this wall that turned over `x`, a point that did not
    /// move: `x` is between the wall's two surfaces, and a flat wall's face,
    /// before or after, holds the point of its own plane as far along the
    /// pivot line and as far from it as `x` is. Asked of the face, since
    /// the plane run on passes what the face does not. Of a round wall that is
    /// not asked, and the answer is open.
    ///
    /// # Errors
    ///
    /// [`TurnOpen`] where that is not decided. The reading only names a wall
    /// in a refusal that is decided already, so nothing escalates.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, refusal: the pass is decided, and this names the wall that did it"
    )]
    fn turned_over(
        &self,
        before: &Body<T>,
        after: &Body<T>,
        x: Point3<T>,
        band: Band,
    ) -> Result<Option<FaceKey>, TurnOpen> {
        use crate::containment::{LoopContainment, point_in_loop};
        let sign = |length: T| decide(DraftRead::FeatureSide, Margin::of(length), band);
        match self.sides(x, band)? {
            // Off both surfaces, between them.
            (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive) => {}
            // On one of them, or on one side of both.
            _ => return Ok(None),
        }
        let hinge = match &self.turn {
            Turn::Flat(hinge) => hinge,
            // Whether the wall's face reaches `x` is not asked of a round
            // wall, so one that `x` is between the two surfaces of is open.
            Turn::Round(_) => return Err(TurnOpen),
        };
        let from = x - hinge.pivot;
        let along = from.dot(hinge.along);
        let off = from - hinge.along * along;
        // Each plane's direction square to the pivot line, both on one side
        // of it.
        let out = [hinge.was, hinge.outward.get()].map(|n| hinge.along.cross(n));
        let side = geom_core::k_stats::unlogged("F75", || sign(off.dot(out[0] + out[1])));
        // How far out along them `x` is.
        let reach = match side {
            Ok(Sign::Positive) => off.norm(),
            Ok(Sign::Negative) => -off.norm(),
            Ok(Sign::Zero) => return Ok(None),
            Err(_) => return Err(TurnOpen),
        };
        let holds = |body: &Body<T>, face: FaceKey, at: Point3<T>| {
            let view = body.proven_face(face);
            let outer = view.outer().0;
            let mut holds = Ok(true);
            for (lp, ..) in view.loops() {
                let want = if lp == outer {
                    LoopContainment::In
                } else {
                    LoopContainment::Out
                };
                match point_in_loop(body, lp, plane_frame(body, face), at, band) {
                    Ok(stands) if stands == want => {}
                    // Out of one loop's region is out of the face's,
                    // whatever another loop left open.
                    Ok(_) => return Ok(false),
                    Err(_) => holds = Err(TurnOpen),
                }
            }
            holds
        };
        let at = |out: Vec3<T>| hinge.pivot + hinge.along * along + out * reach;
        geom_core::k_stats::unlogged("F75", || {
            for &face in &self.faces {
                let was = holds(before, face, at(out[0]));
                match (was, holds(after, face, at(out[1]))) {
                    (Ok(true), _) | (_, Ok(true)) => return Ok(Some(face)),
                    (Ok(false), Ok(false)) => {}
                    (Err(open), _) | (_, Err(open)) => return Err(open),
                }
            }
            Ok(None)
        })
    }
}

impl<T: geom_brep::ScalarLanes> Plan<T> {
    /// The wall that put `vertex` on another side of something, where one
    /// is known to have: a wall that turned over it, or, where none did, for a
    /// corner that moved, the one drafted wall it is on. Where that is open for
    /// any wall, none is known to have: it may be the one.
    fn passed_by(
        &self,
        before: &Body<T>,
        after: &Body<T>,
        vertex: VertexKey,
        band: Band,
    ) -> Option<FaceKey> {
        let x = point_at(before, vertex);
        let turned: Result<Vec<_>, TurnOpen> = self
            .walls
            .iter()
            .map(|wall| wall.turned_over(before, after, x, band))
            .collect();
        turned.ok()?.into_iter().flatten().next().or_else(|| {
            let mut on = before
                .faces_of_vertex_linked(vertex)
                .into_iter()
                .filter(|&f| self.wall_of(f).is_some());
            on.next().filter(|_| on.next().is_none())
        })
    }
}

/// **The loops of every changed face nest**: each hole inside the outer
/// loop and outside the other holes. The loops stand apart
/// ([`loops_stand_apart`]), so one vertex of a hole says where all of it
/// is.
fn rings_nest<T: geom_brep::ScalarLanes>(
    before: &Body<T>,
    after: &Body<T>,
    plan: &Plan<T>,
    band: Band,
) -> Result<(), DraftError<T>> {
    use crate::containment::{LoopContainment, point_in_loop};
    for &face in &plan.changed {
        // The at-rest gate reads how the loops of a curved face nest.
        if !is_flat(after, face) {
            continue;
        }
        let (outer, _) = after.proven_face(face).outer();
        let rings: Vec<LoopKey> = after
            .proven_face(face)
            .loops()
            .map(|(lp, ..)| lp)
            .filter(|&lp| lp != outer)
            .collect();
        for &ring in &rings {
            let vertex = loop_vertices(after, ring)[0];
            let at = point_at(after, vertex);
            // A face of the feature the hole is the rim of.
            let feature = after
                .faces_of_vertex_linked(vertex)
                .into_iter()
                .find(|&f| f != face)
                .unwrap_or(face);
            let others = rings.iter().filter(|&&other| other != ring);
            let wants = core::iter::once((outer, LoopContainment::In))
                .chain(others.map(|&other| (other, LoopContainment::Out)));
            for (lp, want) in wants {
                match point_in_loop(after, lp, plane_frame(after, face), at, band) {
                    Ok(stands) if stands == want => {}
                    Ok(_) => {
                        return Err(DraftError::Passes {
                            wall: plan.passed_by(before, after, vertex, band),
                            feature,
                        });
                    }
                    Err(error) => {
                        return Err(DraftError::PassUnread {
                            feature,
                            error: Box::new(error.into()),
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

/// **Every two shells stand to each other as they stood**, where the draft
/// changes one of them. Their surfaces are apart ([`faces_stand_apart`]),
/// so either is wholly inside the other or wholly outside it, and one
/// vertex of each says which. Both are asked: a solid that moved whole into
/// another holds no vertex of it.
fn shells_nest<T: crate::props::CertifiedPolicy>(
    before: &Body<T>,
    after: &Body<T>,
    plan: &Plan<T>,
    band: Band,
    tol: Tol,
) -> Result<(), DraftError<T>> {
    /// A shell, and a face and a vertex of it.
    struct Seen {
        shell: ShellKey,
        face: FaceKey,
        vertex: VertexKey,
        changed: bool,
    }
    let shells: Vec<Seen> = after
        .shells()
        .map(|(shell, _)| {
            let of = |&(_, f): &(FaceKey, &crate::Face)| f.shell == shell;
            let (face, _) = after
                .faces()
                .find(of)
                .unwrap_or_else(|| unreachable!("{shell:?} is of a gated body, so it has a face"));
            Seen {
                shell,
                face,
                vertex: vertices_of(after, face)[0],
                changed: after
                    .faces()
                    .filter(of)
                    .any(|(f, _)| plan.changed.contains(&f)),
            }
        })
        .collect();
    for around in &shells {
        let mut faces = None;
        for of in &shells {
            if around.shell == of.shell || !(around.changed || of.changed) {
                continue;
            }
            let [was, is] = faces.get_or_insert_with(|| {
                [before, after].map(|b| crate::SolidFaces::of_shell(b, around.shell))
            });
            let stands = |faces: &crate::SolidFaces<'_, T>| {
                crate::point_in_solid_faces(faces, point_at(faces.body(), of.vertex), band, tol)
                    .map_err(|error| DraftError::PassUnread {
                        feature: of.face,
                        error: Box::new(error),
                    })
            };
            if stands(was)? != stands(is)? {
                let wall = plan.passed_by(before, after, of.vertex, band);
                // What was passed is on the other side from the wall: the
                // shell that stood still, where only one of them moved.
                let own = match wall {
                    Some(w) => proven(&after.faces, w, EntityId::Face).shell == of.shell,
                    None if around.changed && of.changed => {
                        // By their keys: the pair, and not which was asked.
                        return Err(DraftError::PassEachOther {
                            shell: around.face.min(of.face),
                            other: around.face.max(of.face),
                        });
                    }
                    None => !around.changed,
                };
                return Err(DraftError::Passes {
                    wall,
                    feature: if own { around.face } else { of.face },
                });
            }
        }
    }
    Ok(())
}
