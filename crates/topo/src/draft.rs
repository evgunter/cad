//! `draft_faces`: tilting a solid's plane walls away from a pull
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
//! # What it builds
//!
//! It is one pass that changes geometry alone. A drafted wall gets a new
//! plane, the edges and vertices at it new carriers and new points, and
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
//! - A **selected wall** is a plane ([`DraftError::NotPlanar`]).
//! - A **selected wall** is no support of a blend
//!   ([`DraftError::BlendSupport`]): the draft would not move the blend.
//! - A **curved face that a drafted wall crosses**, along an edge or at a
//!   vertex, holds, and the wall's edge on it is derived as an offset
//!   derives one (`crate::offset_derive`). Where the wall at the asked
//!   angle no longer crosses it, the draft refuses
//!   ([`DraftError::LeavesNeighbour`]), as a wall soon does that all but
//!   runs smoothly into it. Where their section or a
//!   corner of it is one the kernel makes no edge of, such as a hyperbola
//!   where the edge went round a cone, or runs over a seam of it, the refusal says which
//!   ([`DraftError::NeighbourUnserved`]).
//! - A **curved face that a drafted wall runs smoothly into**, as into a
//!   fillet, is refused ([`DraftError::NeighbourTangent`]): it would have
//!   to turn with the wall.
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
//!   has passed a whole feature of its own solid without crossing it
//!   ([`DraftError::Passes`], [`DraftError::PassEachOther`]). The question is
//!   of the faces, never of the planes run on past their edges.
//!
//! # A body of several solids
//!
//! A draft acts on each solid by itself (`docs/DESIGN.md`
//! `[operations.operators]`), so each question above is asked within one
//! solid, but for the pivot line's: walls of two solids that share a surface
//! turn as one wall, and the line has to cross one of them or the span between
//! (*not yet* each solid's own:
//! `work/bypiece/whether-a-wall-drafts-depends-on-another-solids-wall-on-its-surface.md`).
//! What the draft made is read against the other solids and refuses
//! nothing ([`Drafted::made`]): a touch of a cell it changed is recorded, in
//! place of any record that such a cell held, and material it added that
//! overlaps another solid is stated (`draft/added.rs`).
//!
//! # Why the body that comes back does not cross itself
//!
//! The gate every finished body passes asks how a face's loops stand to
//! each other and nothing further, so the draft asks the rest. Four
//! readings together answer:
//!
//! 1. **no two edges of a changed face meet** away from the vertices they
//!    share, in one loop or in two. One that moved is read
//!    against itself on a flat face, and any other is the operand's, which
//!    tier 3 passed;
//! 2. **the loops nest as they have to**: every hole is inside the outer
//!    loop and outside every other hole. With 1, the face is one region
//!    of its plane, and the parity by which a line cuts it is right. How
//!    the loops of a curved face nest is the gate's own question;
//! 3. **two faces meet only in the edges and vertices they share.** Two
//!    flat faces are cut by the line their planes share, and the cuts are
//!    compared off what the faces share on that line. Taking off a shared
//!    edge hides nothing, since by 1 nothing else of either face's
//!    boundary reaches its inside. A pair with a curved face in it goes to
//!    the clearance engine, unless what the walls swept cannot reach it
//!    (`stood_apart`). A pair of faces that both hold is asked too: one of
//!    them can grow into the other where no wall touches either;
//! 4. **every two shells of a solid stand to each other as they stood.** By 3 their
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

mod added;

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
    /// What the gate read of the cells the draft changed, against the other
    /// solids, and what the material it added does to them
    /// ([`crate::MadeRead`]). A record of the body cites a row of it by its
    /// place, a draft deciding no coincidence of its own.
    pub made: crate::MadeRead,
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

/// Why planes give a drafted corner no point ([`DraftError::Corner`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerFault {
    /// No three of them meet in one point: two have become one plane, or
    /// all share a direction.
    NoPoint,
    /// Three of them meet in a point that is off one of them: the vertex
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
    /// A selected wall is not a plane.
    NotPlanar {
        /// The wall.
        wall: FaceKey,
        /// Its kind.
        kind: geom::SurfaceKind,
    },
    /// A selected wall is a support that a blend was made against, which
    /// the draft would not move with it ([`crate::ReplaceFaceError::BlendSupport`]).
    BlendSupport {
        /// The wall.
        wall: FaceKey,
        /// The blend's face.
        band: FaceKey,
    },
    /// A selected wall runs smoothly into a curved face, which would have
    /// to turn with it.
    NeighbourTangent {
        /// The wall.
        wall: FaceKey,
        /// The curved face.
        neighbour: FaceKey,
        /// The curved face's kind.
        kind: geom::SurfaceKind,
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
    /// A wall would meet a curved face along an edge, or in a corner, that
    /// this pass does not build.
    NeighbourUnserved {
        /// The wall.
        wall: FaceKey,
        /// The curved face.
        neighbour: FaceKey,
        /// The curved face's kind.
        kind: geom::SurfaceKind,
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
    /// A wall has moved past a whole feature of its solid (a pocket, a boss
    /// or a void) without crossing it, or has carried its own feature past
    /// another.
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
        /// Why the reading of two edges' meetings, or of one edge with
        /// itself, did not finish.
        why: crate::SelfMeetingUnread,
    },
    /// Whether a wall passed a whole feature could not be read.
    PassUnread {
        /// A face of the feature.
        feature: FaceKey,
        /// The containment reading's refusal.
        error: Box<crate::PointInSolidError>,
    },
    /// A touch the body records between two cells of one solid is on a face
    /// the draft changes.
    RecordedTouch {
        /// A drafted wall.
        wall: FaceKey,
        /// The cell the record names.
        cell: Cell,
    },
    /// A corner of a face the draft changes shares its point with another
    /// vertex of its solid.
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
        refusal: crate::CarryRefusal,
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
            Self::NotPlanar { wall, kind } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " is {}, and only a flat wall can be drafted. {NOT_YET_ENDING}",
                    kind.adjective()
                )
            }
            Self::BlendSupport { wall, band } => {
                f.write_str("the blend at ")?;
                f.cell(Face(*band))?;
                f.write_str(" was made against ")?;
                f.cell(Face(*wall))?;
                write!(
                    f,
                    ", and a draft does not move the blend with it. Recourse: draft the wall \
                     first, then blend"
                )
            }
            Self::NeighbourTangent {
                wall,
                neighbour,
                kind,
            } => {
                f.cell(Face(*wall))?;
                f.write_str(" runs smoothly into ")?;
                f.cell(Face(*neighbour))?;
                write!(
                    f,
                    ", which is {} and would have to turn with it. Recourse: {WALL_FIRST}",
                    kind.adjective()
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
                let recourse = match why {
                    NeighbourLimit::Scalar(_) => "draft the body at f64",
                    _ => WALL_FIRST,
                };
                write!(f, ". Recourse: {recourse}")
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
                    crate::shell::embedding_refusal_ending(refusal, Q::Interference.lever())
                )
            }
            Self::BoundaryUnread { face, why } => {
                f.write_str("whether the edges of ")?;
                f.cell(Face(*face))?;
                write!(
                    f,
                    " meet at the draft angle{}. Recourse: {}",
                    crate::validate::self_meeting_words(why),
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

/// **How a refusal's sentence says a cell** ([`DraftError::say`],
/// [`crate::ShellError::say`]): its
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
pub(crate) struct ByKey<'a, 'f>(pub(crate) &'a mut core::fmt::Formatter<'f>);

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
            | Self::NotPlanar { wall, .. }
            | Self::ParallelToNeutral { wall }
            | Self::PivotMissesWall { wall, .. }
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
            Self::BlendSupport { wall, band } => vec![Face(*wall), Face(*band)],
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
/// the line it meets `draft.neutral` in, to `draft.angle` with
/// `draft.pull` (module docs). It takes a finished body and returns one,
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
/// one outward side, and the plane they turn onto.
struct Wall<T: Real> {
    faces: Vec<FaceKey>,
    /// A point of the pivot line.
    pivot: Point3<T>,
    /// The pivot line's direction.
    along: Vec3<T>,
    /// The outward normal before.
    was: Vec3<T>,
    /// The outward normal after.
    outward: UnitVec3<T>,
    /// How far along `outward` the turn takes a point of the wall, for each
    /// unit that the point stands above the neutral plane.
    by_height: T,
    /// The plane after, oriented as the stored chart was.
    surface: geom::Surface<T>,
    /// How far the wall's far end moves, at most.
    travel: T,
}

/// A plane at a corner: its outward normal, how far it asks the corner to
/// move along that, and what tells it from another plane at the same corner.
struct Plane<T: Real> {
    key: SurfaceKey,
    /// The drafted wall it is, in the plan's list.
    wall: Option<usize>,
    normal: UnitVec3<T>,
    by: T,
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
    neighbours_crossed(body, selected, band)?;
    let walls = groups
        .into_iter()
        .map(|faces| turned(body, faces, &draft, band))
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
    let material = added::added_material((body, &staged), &plan, band, tol);
    // A draft decides no coincidence, so its gate's rows are its first.
    let made = crate::Made::of(body, &lineage, &staged, 0, material);
    let carried = carried_records(operand, (&lineage, &made), &staged, band)?;
    let crate::FinishedMade { body, read } =
        T::finish_made(crate::Built::of(staged).recording(carried), &made, tol)
            .map_err(|findings| not_finished(body, &plan, findings, band))?;
    Ok(Drafted {
        body,
        made: read,
        source,
    })
}

/// **The operand's records on the drafted body**, less each touch of two
/// solids that a changed cell is part of: the gate reads that pair again, and
/// records it where it still touches ([`crate::Made`]).
fn carried_records<T: crate::props::AtRestPolicy>(
    operand: &T::Finished,
    (lineage, made): (&crate::Lineage, &crate::Made),
    staged: &Body<T>,
    band: Band,
) -> Result<crate::ContactRecords, DraftError<T>> {
    let records = crate::FinishedBody::records(operand);
    let of = |cell| (cell, crate::census_cell_solid(staged, cell));
    let read_again = |(a, b): (Cell, Cell)| {
        let cells = made.cells.as_ref();
        cells.is_some_and(|cells| cells.reads(of(a), of(b)))
    };
    let kept: Vec<usize> = records
        .cell_pairs()
        .enumerate()
        .filter(|&(_, pair)| !read_again(pair))
        .map(|(k, _)| k)
        .collect();
    records
        .carried_through_only(&kept, 0, lineage, staged, band, T::region_lane())
        .map_err(|refusal| DraftError::Carry { refusal })
}

/// The gate's refusal of the drafted body, `body` the operand or the
/// drafted clone, which have the same cells. What the gate alone asks of a
/// curved face is named with the wall that moved there: a loop of it that
/// the wall passed, a pole or an apex that it uncovered, or a corner that it
/// moved past a pole or a seam, so that the loop's chart images part. Anything else is
/// as the gate made it.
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
                Some(DraftError::NeighbourUnserved {
                    wall: plan.uncovering(body, face, surface, point, band)?,
                    neighbour: face,
                    kind: surface.kind(),
                    why: NeighbourLimit::Uncovered,
                })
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
                Some(DraftError::NeighbourUnserved {
                    wall: wall_moving(body, &plan.walls, Cell::Edge(edge))
                        .or_else(|| wall_moving(body, &plan.walls, Cell::Face(neighbour)))?,
                    neighbour,
                    kind: body.proven_face(neighbour).expect_described().kind(),
                    why: NeighbourLimit::AcrossSeam,
                })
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

/// The selected faces grouped into walls: one surface, one outward side.
/// Every face named is live, named once and a plane, and none on the same
/// surface that touches one was left out.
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
        if kind != geom::SurfaceKind::Plane {
            return Err(DraftError::NotPlanar { wall, kind });
        }
        match groups
            .iter_mut()
            .find(|(key, sense, _)| *key == face.surface && *sense == face.sense)
        {
            Some((.., faces)) => faces.push(wall),
            None => groups.push((face.surface, face.sense, vec![wall])),
        }
    }
    let bands = body.bands_on(selected.iter().copied());
    if let Some(on) = bands.iter().find(|on| !selected.contains(&on.band)) {
        return Err(DraftError::BlendSupport {
            wall: on.support,
            band: on.band,
        });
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

/// **Every selected wall crosses the curved faces beside it.** One that
/// runs smoothly into a curved face, as a wall does into the round on its
/// edge, leaves the face when it turns, so the face would have to turn
/// too, and it holds.
///
/// The edge between two smooth faces is not named as their crossing: an
/// intersection is a corner. The one other corner is a spline face's own
/// row, which is named so whichever way the wall meets it, and there the
/// two normals are read.
fn neighbours_crossed<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    selected: &[FaceKey],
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
        if kind == geom::SurfaceKind::Plane {
            continue;
        }
        let curve = curve_of(view);
        let crosses = match curve.description() {
            D::Intersection { .. } => true,
            D::Chart(image) if curved.spline_chart().is_some() => {
                let (t0, t1) = curve.params();
                let at = image.pcurve.eval(geom::mid_param(t0, t1));
                let sine = curved
                    .normal(at.x, at.y)
                    .normalize()
                    .cross(plane_frame(body, wall).axis())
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
            return Err(DraftError::NeighbourTangent {
                wall,
                neighbour,
                kind,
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
    let covered = |&face: &FaceKey| {
        // cover-reader: two-sided — the wall's height range over the neutral plane, off its faces' covers: on a face bounded by lines and conics the cover's range is the face's own, and past a spline edge it may be wider, which serves a pivot line beside the wall and builds the same plane
        crate::cover::face_cover(body, face, band).unwrap_or_else(|_| {
            unreachable!("{face:?} is a plane face at rest, so its boundary covers it")
        })
    };
    let cover = faces
        .iter()
        .map(covered)
        .reduce(geom::cover::Cover::hull)
        .unwrap_or_else(|| unreachable!("a wall holds the face it was grouped from"));
    let (low, high) = cover.range_along(o, m);
    match decide(DraftRead::WallRise, Margin::of(high - low), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => return Err(DraftError::ParallelToNeutral { wall }),
        Err(source) => return Err(undecided(DraftQuestion::Pivot)(source.erased())),
    }
    for past in [low, -high] {
        // question-mark: not-a-search — both sides of the plane are needed, and a refusal is the wall's
        let side = decide(DraftRead::PivotGap, Margin::of(past), band)
            .map_err(|source| undecided(DraftQuestion::Pivot)(source.erased()))?;
        if side == Sign::Positive {
            return Err(DraftError::PivotMissesWall { wall, gap: past });
        }
    }

    // ---- The pivot line, and how far the wall reaches from it. ----
    let (t, slope) = n.cross(m).direction_and_length();
    // The wall's own plane, near a corner that the body holds on it to ε: a
    // line through the corner itself would shift the wall by what it is off.
    let corner = point_at(body, vertices_of(body, wall)[0]);
    let near = corner + n * n.dot(frame.origin() - corner);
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
    let angle = draft.angle.get();
    if !geom_core::is_finite_length(angle)
        || !wall_clears(
            DraftRead::AngleRange,
            T::pi() / T::integer(2) - angle.abs(),
            DraftQuestion::Angle,
        )?
    {
        return Err(DraftError::Angle { angle });
    }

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
    let axis = crate::face_normal::plane_outward_direction(record, outward);
    // The chart turns with the wall: its first axis keeps its part along
    // the pivot line, and its part square to that turns with the normal.
    let u = frame.u_ref();
    let turned_u = t * u.dot(t) + axis.get().cross(t) * u.dot(frame.axis().cross(t));
    let surface = geom::Surface::Plane {
        frame: geom::Frame::of_motion(&RigidMotion::squared_about_stated(pivot, axis, turned_u)),
    };
    // A point of the wall stands on `climb` from the pivot line, whose rise
    // over the neutral plane the wall's own rise has decided is not zero.
    let climb = t.cross(n);
    Ok(Wall {
        faces,
        pivot,
        along: t,
        was: n,
        outward,
        by_height: -(outward.get().dot(climb) / m.dot(climb)),
        surface,
        travel: (after - n).norm() * arm.length(),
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
    /// **The refusal of two edges of `face`'s boundary that meet.** The faces that meet there are the ones across them from
    /// `face`, or `face` and the one across where that is one and the same.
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
                return DraftError::NeighbourUnserved {
                    wall,
                    neighbour: face,
                    kind: staged.proven_face(face).expect_described().kind(),
                    why: NeighbourLimit::AcrossSeam,
                };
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
        // The plane of `face` as the draft leaves it, at a corner `height` over
        // the neutral plane. A plane that holds asks nothing of the corner. A
        // wall that turned asks what its turn does at that height, and so
        // nothing on the neutral plane, where the corner stays. What the corner
        // stood off the wall is no part of that: two near-parallel walls that
        // turn alike would each ask a part of it, and their sine would divide
        // the difference. So the corner's distance from the wall goes with the
        // cosine of the wall's lean, and past ε the edge's certificate refuses.
        let plane = |face: FaceKey, height: T| {
            let record = proven(&body.faces, face, EntityId::Face);
            let geom::Surface::Plane { frame } = body.proven_face(face).expect_described() else {
                unreachable!("{face:?} is at a corner whose every face was read a plane")
            };
            let wall = wall_index(face);
            let (normal, by) = wall.map_or_else(
                || {
                    let axis = frame.axis_unit();
                    let held = crate::face_normal::plane_outward_direction(record, axis);
                    (held, T::zero())
                },
                |i| {
                    let wall = &plan.walls[i];
                    (wall.outward, wall.by_height * height)
                },
            );
            Plane {
                key: record.surface,
                wall,
                normal,
                by,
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
            let here = point_at(body, vertex);
            let height = (here - neutral.origin).dot(neutral.normal.get());
            let mut planes: Vec<Plane<T>> = Vec::new();
            for &face in &faces {
                let p = plane(face, height);
                if !planes.iter().any(|q| q.key == p.key && q.wall == p.wall) {
                    planes.push(p);
                }
            }
            let arms = corner_arms(body, vertex).unwrap_or_else(|edge| {
                unreachable!("{edge:?} is an edge of a body at rest, so it has a curve")
            });
            let rows: Vec<(UnitVec3<T>, T)> = planes.iter().map(|p| (p.normal, p.by)).collect();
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

/// **What the draft derives beside the curved faces its walls cross**, by
/// the steps an offset derives an edge between a moved surface and a held
/// one with (`crate::replace_face`): the edge is the section of the two,
/// a corner is where a surface there cuts an edge there, and an edge
/// between two faces that hold keeps its carrier.
struct Beside<'b, T: Real> {
    body: &'b Body<T>,
    walls: &'b [Wall<T>],
    band: Band,
    tol: Tol,
    /// The sections of the drafted walls at the corners below.
    plans: Vec<crate::replace_face::EdgePlan<T>>,
    /// The corners, each solved.
    corners: crate::replace_face::Corners<T>,
    /// What the edges on one pair of surfaces share.
    pairs: crate::offset_derive::PairSections<T>,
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
            pairs: crate::offset_derive::PairSections::new([]),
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
        beside.pairs =
            crate::offset_derive::PairSections::new(crossing.iter().map(|(_, sides, _)| {
                sides.map(|f| proven(&body.faces, f, EntityId::Face).surface)
            }));
        for (edge, sides, ends) in crossing {
            let at = Cell::Edge(edge.key());
            let [one, other] = sides.map(|f| proven(&body.faces, f, EntityId::Face).surface);
            if one == other {
                return Err(beside.unserved(
                    at,
                    NeighbourLimit::Method(
                        "the wall is in two faces there, and no other face says where the edge \
                         between them goes",
                    ),
                ));
            }
            let plan = beside
                .section(edge, sides, ends, None)
                .map_err(|error| beside.refusal(at, error))?;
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

    /// The section that `edge` becomes, of the drafted wall on it and the
    /// face across, read over `wider` where a reading before fell short. Its
    /// ends are its corners'.
    fn section(
        &self,
        edge: crate::EdgeView<'b, T>,
        [a, b]: [FaceKey; 2],
        (start, end): (VertexKey, VertexKey),
        wider: Option<geom_brep::ExtentBall<T>>,
    ) -> Result<crate::replace_face::EdgePlan<T>, ReplaceFaceError<T>> {
        let (body, band, key) = (self.body, self.band, edge.key());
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
        let curve = curve_of(edge);
        let span = curve.params();
        // cover-reader: two-sided — the old edge's cover is the region the turned wall's pose is read over (Reach::Region), which pivots and levers the C5 arms' angular margins, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one serves a pose the edge reads in band; no cover refuses the edge typed
        let region = crate::cover::edge_cover_linked(body, edge);
        crate::replace_face::derive_edge(
            (
                (
                    key,
                    crate::edge_wedge::states_or_reads_tangent(body, key, band),
                ),
                start,
                end,
                [worn(a), worn(b)],
            ),
            (
                crate::offset_derive::Continued {
                    carrier: curve.carrier(),
                    span,
                    on: Some([wall, across].map(|f| body.proven_face(f).expect_described())),
                },
                curve.description(),
            ),
            (
                crate::replace_face::region_reach(key, region),
                crate::replace_face::ReadOver::whole_first(wider),
            ),
            (worn(wall), worn(across), surface(wall), surface(across)),
            (
                geom_brep::edge_extent_inf(curve.carrier(), span.0, span.1),
                crate::wedge_reach(body, [a, b], curve.carrier(), span, band).bounds(),
            ),
            band,
            (
                crate::offset_derive::section_marches(&self.pairs),
                (None, None),
            ),
        )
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
            .map(|plan| {
                crate::replace_face::on_loop(self.body, plan, &plans, &points, |key| {
                    let moved = self.walls.iter().find(|wall| {
                        let worn = |f| proven(&self.body.faces, f, EntityId::Face).surface;
                        wall.faces.iter().any(|&f| worn(f) == key)
                    });
                    moved.map_or_else(
                        || self.body.get_surface(key).ok(),
                        |wall| Some(&wall.surface),
                    )
                })
            })
            .collect();
        for (plan, on_loop) in plans.iter_mut().zip(&loops) {
            let again = |edge, wider| {
                let ends = crate::query::edge_ends(self.body, edge);
                let sides = crate::edge_faces(self.body, edge);
                self.section(self.body.proven_edge(edge), sides, ends, wider)
            };
            crate::replace_face::end_derived(
                plan,
                on_loop.as_ref(),
                (&points, again),
                // A wall that turns has no corner of planes alone to be laid between.
                |_| {},
                (self.band, self.tol),
                T::spline_foot(),
            )
            .map_err(|error| self.refusal(Cell::Edge(plan.edge), error))?;
            self.keeps_forward(plan.edge, &plan.spec, moved)?;
        }
        let mut out = Vec::with_capacity(plans.len());
        for mut plan in plans {
            let refused = plan.refused.take().map_or(Ok(()), Err);
            refused
                .and_then(|()| crate::replace_face::read_over_its_span(&mut plan, self.band))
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
        let (wall, neighbour) = passed_at(self.body, self.walls, edge);
        DraftError::SweptPast {
            wall,
            neighbour,
            edge,
        }
    }

    /// The pair that a refusal at `cell`, an edge or a corner, names: the
    /// curved face there, or at an end of the edge, and the wall that moved
    /// the cell ([`wall_moving`]).
    fn named_at(&self, cell: Cell) -> (FaceKey, FaceKey) {
        let body = self.body;
        let ends = match cell {
            Cell::Edge(edge) => {
                let (from, to) = crate::query::edge_ends(body, edge);
                vec![from, to]
            }
            Cell::Vertex(_) | Cell::Face(_) => Vec::new(),
        };
        let curved = (faces_at(body, cell).into_iter())
            .chain(
                ends.into_iter()
                    .flat_map(|v| body.faces_of_vertex_linked(v)),
            )
            .find(|&f| !is_flat(body, f));
        (wall_moving(body, self.walls, cell).zip(curved)).unwrap_or_else(|| {
            unreachable!("{cell:?} was derived, so a drafted wall and a curved face are at it")
        })
    }

    /// Whether every section planned on `curved` is one that its wall still
    /// makes.
    fn crosses(&self, curved: FaceKey) -> bool {
        self.plans.iter().all(|plan| {
            plan.refused.is_none() || !crate::edge_faces(self.body, plan.edge).contains(&curved)
        })
    }

    /// The open curve that the turned `wall` cuts a cone `curved` in, where it
    /// does: an edge that went round the cone is not in it, though the two
    /// still cross. It words a refusal that is made already.
    fn cut_open(&self, wall: FaceKey, curved: FaceKey) -> Option<geom_brep::OpenConic> {
        let plane = &self.wall_of(wall)?.surface;
        let cone = self.body.proven_face(curved).expect_described();
        if cone.kind() != geom::SurfaceKind::Cone {
            return None;
        }
        let edge = self.body.edge_views().find(|edge| {
            let sides = crate::edge_faces(self.body, edge.key());
            sides.contains(&wall) && sides.contains(&curved)
        })?;
        // cover-reader: cost — the old edge's region levers a reading that only words a refusal; none reads as no open curve
        let region = crate::cover::edge_cover_linked(self.body, edge).ok()?;
        let read = geom_core::k_stats::step(
            "the refusal is made, and this only words it",
            || {
                let reach = geom_brep::Reach::Region(region);
                geom_brep::plane_cone_section(plane, cone, &reach, self.band)
            },
            |_| true,
        );
        match read {
            Ok(geom_brep::PlaneConeSection::OpenConic(open)) => Some(open.conic()),
            _ => None,
        }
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
        let kind = (self.body.proven_face(neighbour)).expect_described().kind();
        DraftError::NeighbourUnserved {
            wall,
            neighbour,
            kind,
            why,
        }
    }

    /// A derivation's refusal at `cell`, as the draft's: which wall, beside
    /// which curved face. A refusal of an edge at the cell is that edge's.
    fn refusal(&self, cell: Cell, error: ReplaceFaceError<T>) -> DraftError<T> {
        use crate::offset_derive::{CornerVerdict as V, SectionVerdict as S};
        use NeighbourLimit as L;
        use ReplaceFaceError as E;
        let cell = refused_edge(&error).map_or(cell, Cell::Edge);
        let (wall, neighbour) = self.named_at(cell);
        let leaves = match self.cut_open(wall, neighbour) {
            Some(conic) => self.unserved(cell, L::Section(S::OpenConic { conic })),
            None => DraftError::LeavesNeighbour {
                wall,
                neighbour,
                shallow: self.met_shallowly(wall, neighbour),
            },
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
                crate::replace_face::MovedEdgeCause::CutOpen => self.unserved(
                    cell,
                    L::Method("the two meet there in a loop that was not followed whole"),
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
                V::ComesBack { .. } => self.unserved(
                    cell,
                    L::Method("an edge that a corner runs along comes back to where the wall was"),
                ),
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
/// (`work/demould/a-draft-that-turns-a-convex-edge-concave-refuses.md`).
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

/// **No recorded touch, and no shared point, of one solid is on a face the
/// draft changes.** Whether such a touch holds after its wall turned, or two
/// corners on one point part, is not decided here, and the interference
/// reading would take a touch that stands still on a changed face for a new
/// one. One of two solids is read again at the gate ([`carried_records`]),
/// and their corners part.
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
    let solid = |cell| crate::census_cell_solid(body, cell);
    if let Some(cell) = touches
        .find_map(|(a, b)| (solid(a) == solid(b)).then(|| [a, b].into_iter().find(changes))?)
    {
        return Err(DraftError::RecordedTouch { wall, cell });
    }
    let groups =
        crate::replace_face::group_by_point(body, body.vertices().map(|(vertex, _)| vertex));
    let of_one_solid = groups
        .iter()
        .flat_map(|group| crate::replace_face::split_by_solid(body, group));
    for group in of_one_solid.filter(|g| g.len() > 1) {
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

/// **No changed face meets another of its solid away from where they are
/// joined** ([`crate::faces_moved_apart`]).
// bounds: at-rest — 2026-12-23, the certified at-rest validator: asks the clearance verdict door of
// the staged clone; the bound is the door's own and reads no bracket
fn faces_stand_apart<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    staged: &Body<T>,
    plan: &Plan<T>,
    band: Band,
    tol: Tol,
) -> Result<(), DraftError<T>> {
    use crate::faces_moved_apart::{HowFacesMeet, Moved, Swept, Wanted};
    let moved = Moved {
        changed: &plan.changed,
        is_moved: &|f| plan.wall_of(f).is_some(),
        swept: &|f| {
            let beside = walls_moving(staged, &plan.walls, Cell::Face(f)).into_iter();
            Some(
                beside
                    .filter_map(|f| plan.wall_of(f))
                    .map(|wall| Swept {
                        was: (wall.pivot, wall.was),
                        now: (wall.pivot, wall.outward.get()),
                    })
                    .collect(),
            )
        },
        // A draft passes no pair by.
        passed: &|_| false,
        wanted: Wanted::ShownApart,
    };
    crate::faces_moved_apart::faces_moved_apart(staged, &moved, band, tol).map_err(|found| {
        let [wall, moved, other] = plan.named(staged, found.faces[0], found.faces[1]);
        match found.how {
            HowFacesMeet::Meet => DraftError::Interfere { wall, moved, other },
            HowFacesMeet::Undecided(source) => DraftError::Undecided {
                wall: Some(wall),
                question: DraftQuestion::Interference,
                source,
            },
            HowFacesMeet::Uncertified(refusal) => DraftError::InterferenceUncertified {
                wall,
                moved,
                other,
                refusal,
            },
            HowFacesMeet::NotFinished(findings) => not_finished(staged, plan, findings, band),
            HowFacesMeet::PassedUnread => unreachable!("a draft passes no pair by"),
        }
    })
}

/// **No two edges of a changed face meet away from a corner they share**:
/// each edge that moved read against every other edge of the face,
/// of its own loop or another ([`crate::edges_apart`]).
fn loops_stand_apart<T: geom_brep::ScalarLanes>(
    staged: &Body<T>,
    plan: &Plan<T>,
    band: Band,
) -> Result<(), DraftError<T>> {
    use crate::SelfMeetingUnread;
    use crate::edges_apart::{HowEdgesMeet, Met, edges_stand_apart};
    let moved = (plan.specs.iter().map(|&(e, _)| e))
        .chain(plan.held.iter().map(|&(e, ..)| e))
        .collect();
    edges_stand_apart(staged, plan.changed_walls_first(), &moved, band).map_err(|found| {
        let face = found.face;
        match found.how {
            HowEdgesMeet::Meet(Met::Two(edges)) => plan.contact(staged, face, edges),
            HowEdgesMeet::Undecided(source)
            | HowEdgesMeet::ItselfUnread(_, SelfMeetingUnread::Escalated(source)) => {
                DraftError::Undecided {
                    wall: wall_moving(staged, &plan.walls, Cell::Face(face)),
                    question: DraftQuestion::Interference,
                    source,
                }
            }
            HowEdgesMeet::Unread(_, why) => DraftError::BoundaryUnread {
                face,
                why: SelfMeetingUnread::Unread(why),
            },
            HowEdgesMeet::Meet(Met::Itself(edge)) => plan.contact(staged, face, [edge, edge]),
            HowEdgesMeet::ItselfUnread(_, why) => DraftError::BoundaryUnread { face, why },
        }
    })
}

/// Whether a wall turned over a point is left open.
struct TurnOpen;

impl<T: Decide> Wall<T> {
    /// The side of this wall's plane that `x`, a point that did not move,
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
        let sign = |n: Vec3<T>| {
            let off = Margin::of((x - self.pivot).dot(n));
            decide(DraftRead::FeatureSide, off, band).map_err(|_| TurnOpen)
        };
        geom_core::k_stats::unlogged("F75", || Ok((sign(self.was)?, sign(self.outward.get())?)))
    }

    /// Whether this wall met `curved` at `at`, a point of the edge between
    /// them before the turn, at less than the angle that it turns by.
    /// `false` where that is not decided: it words a refusal that is decided
    /// already.
    fn met_shallowly(&self, curved: &geom::Surface<T>, at: Point3<T>, band: Band) -> bool {
        let normal = geom_brep::implicit_gradient(curved, at).normalize();
        let met = self.was.cross(normal).norm();
        let turned = self.was.cross(self.outward.get()).norm();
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
    /// move: `x` is between the wall's two planes, and the wall's face,
    /// before or after, holds the point of its own plane as far along the
    /// pivot line and as far from it as `x` is. Asked of the face, since
    /// the plane run on passes what the face does not.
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
        let from = x - self.pivot;
        let along = from.dot(self.along);
        let off = from - self.along * along;
        // Each plane's direction square to the pivot line, both on one side
        // of it.
        let out = [self.was, self.outward.get()].map(|n| self.along.cross(n));
        let side = geom_core::k_stats::unlogged("F75", || sign(off.dot(out[0] + out[1])));
        match self.sides(x, band)? {
            // Off both planes, between them.
            (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive) => {}
            // On one of them, or on one side of both.
            _ => return Ok(None),
        }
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
        let at = |out: Vec3<T>| self.pivot + self.along * along + out * reach;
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

/// **Every two shells of a solid stand to each other as they stood**, where
/// the draft changes one of them. Their surfaces are apart
/// ([`faces_stand_apart`]), so either is wholly inside the other or wholly
/// outside it, and one vertex of each says which. Both are asked.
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
        solid: Option<crate::SolidKey>,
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
                solid: after.solid_of_face(face),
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
            if around.shell == of.shell
                || around.solid != of.solid
                || !(around.changed || of.changed)
            {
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
