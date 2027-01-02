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
//! wall keeps its plane, and its boundary slides in it.
//!
//! # What it serves, and what it refuses
//!
//! - A **selected wall** is a plane ([`DraftError::NotPlanar`]).
//! - A **selected wall** is no support of a blend
//!   ([`DraftError::BlendSupport`]): the draft would not move the blend.
//! - A **face that meets a drafted wall**, along an edge or at a vertex,
//!   is a plane ([`DraftError::NeighbourNotPlanar`]): the line the wall
//!   would meet a curved face in becomes a conic or a spline this pass
//!   does not derive. *Not yet*:
//!   `work/newverbs/a-wall-beside-a-curved-face-cannot-be-drafted.md`.
//!   A curved face anywhere else in the body is no obstacle: a box with a
//!   round hole through its top drafts.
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
//! each other and nothing further, so the draft asks the rest. Every face
//! it changes is flat, and four readings together answer:
//!
//! 1. **no two edges of a changed face meet** away from the vertices they
//!    share, in one loop or in two. None crosses itself: one that moved
//!    is a straight line, and any other is the operand's, which tier 3
//!    passed;
//! 2. **the loops nest as they have to**: every hole is inside the outer
//!    loop and outside every other hole. With 1, the face is one region
//!    of its plane, and the parity by which a line cuts it is right;
//! 3. **two faces meet only in the edges and vertices they share.** Two
//!    flat faces are cut by the line their planes share, and the cuts are
//!    compared off what the faces share on that line. Taking off a shared
//!    edge hides nothing, since by 1 nothing else of either face's
//!    boundary reaches its inside. A flat face and a curved one go to the
//!    clearance engine. That covers what 1 leaves out, a straight edge
//!    that meets a curved edge of its own loop: the face across the
//!    straight edge meets the curved face there;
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
    Angle, Band, BandError, Decide, Indeterminate, Lever, Margin, NOT_YET_ENDING, Point3, Real,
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
            Self::Sweep | Self::Interference => {
                "use an angle nearer to zero, or move the neutral plane closer to where the walls \
                 come together"
            }
        }
    }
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
    /// A face that meets a selected wall is not a plane.
    NeighbourNotPlanar {
        /// The wall.
        wall: FaceKey,
        /// The face that meets it.
        neighbour: FaceKey,
        /// The neighbour's kind.
        kind: geom::SurfaceKind,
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
        /// The drafted wall at the edge.
        wall: FaceKey,
        /// Another face at the edge: the one that the wall has passed,
        /// where the two stand at its two ends.
        neighbour: FaceKey,
        /// The edge.
        edge: EdgeKey,
    },
    /// Two faces meet at the angle, away from every edge and vertex they
    /// share.
    Interfere {
        /// The drafted wall, or the changed face where neither is one.
        wall: FaceKey,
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
        /// The drafted wall, or the changed face where neither is one.
        wall: FaceKey,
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
            Self::NeighbourNotPlanar {
                wall,
                neighbour,
                kind,
            } => {
                f.cell(Face(*wall))?;
                f.write_str(" meets ")?;
                f.cell(Face(*neighbour))?;
                write!(
                    f,
                    ", which is {}, and a wall drafts only where every face it meets is flat. \
                     {NOT_YET_ENDING}",
                    kind.adjective()
                )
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
                f.write_str(" and ")?;
                f.cell(Face(*neighbour))?;
                f.write_str(" meet,")?;
                write!(
                    f,
                    " has no length, or runs or climbs backwards. Recourse: {}",
                    Q::Sweep.lever()
                )
            }
            Self::Interfere { wall, other } => {
                f.write_str("at the draft angle ")?;
                f.cell(Face(*wall))?;
                f.write_str(" runs into ")?;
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
                other,
                refusal,
            } => {
                f.write_str("whether ")?;
                f.cell(Face(*wall))?;
                f.write_str(" stays clear of ")?;
                f.cell(Face(*other))?;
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
            Self::NeighbourNotPlanar {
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
            Self::Interfere { wall, other } | Self::InterferenceUncertified { wall, other, .. } => {
                vec![Face(*wall), Face(*other)]
            }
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
    let walls = selection(body, selected)?
        .into_iter()
        .map(|faces| turned(body, faces, &draft, band))
        .collect::<Result<Vec<_>, _>>()?;
    let plan = Plan::of(body, walls, draft.neutral, band)?;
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
        work.close_gated("draft_faces")
            .map_err(|errors| DraftError::NotValid {
                findings: crate::NotFinished::new(errors),
            })?;
        // The questions below read the stored rows of curved faces, so the
        // clone is completed first. It holds no record yet.
        crate::finish::fed(&mut staged, None, tol, |_| {
            Ok::<(), core::convert::Infallible>(())
        })
        .map_err(|fed| match fed {
            crate::finish::Fed::NotFinished(findings) => DraftError::NotValid { findings },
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
            .map_err(|findings| DraftError::NotValid { findings })?;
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

/// The selected faces grouped into walls: one surface, one outward side.
/// Every face named is live, named once and a plane, every face at a
/// vertex of one is a plane, and none on the same surface that touches
/// one was left out.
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
                let kind = body.proven_face(neighbour).expect_described().kind();
                if kind != geom::SurfaceKind::Plane {
                    return Err(DraftError::NeighbourNotPlanar {
                        wall,
                        neighbour,
                        kind,
                    });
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
        // cover-reader: two-sided — the wall's height range over the neutral plane, off its faces' covers: on a face bounded by lines, as every wall here is, the cover's range is its vertices' own
        crate::cover::face_cover(body, face, band).unwrap_or_else(|_| {
            unreachable!("{face:?} is a plane face at rest bounded by lines, so it is covered")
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
    // does not reach far. The wall is bounded by lines, so a vertex is its
    // farthest point.
    let line = geom::Line {
        origin: pivot,
        dir: UnitVec3::along(t),
    };
    let arm = faces
        .iter()
        .flat_map(|&face| vertices_of(body, face))
        .map(|vertex| {
            let at = point_at(body, vertex);
            // cover-reader: two-sided — the distance of a corner from the pivot line, read off the two points and no cover, levers sines that act on either definite sign
            crate::cover::point_reach(at, line.foot(at))
        })
        .reduce(Lever::max)
        .unwrap_or_else(|| unreachable!("a wall that rises has vertices"));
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
    /// Every face whose surface or boundary the draft changes.
    changed: Vec<FaceKey>,
}

impl<T: Real> Plan<T> {
    /// The drafted wall `face` is part of.
    fn wall_of(&self, face: FaceKey) -> Option<&Wall<T>> {
        self.walls.iter().find(|w| w.faces.contains(&face))
    }

    /// The pair as a refusal names it: a drafted wall first where one of
    /// them is one, and a changed face first otherwise.
    fn named(&self, a: FaceKey, b: FaceKey) -> (FaceKey, FaceKey) {
        let first = |f| (self.wall_of(f).is_some(), self.changed.contains(&f));
        if first(b) > first(a) { (b, a) } else { (a, b) }
    }

    /// The changed faces, the drafted ones first, so that a refusal names
    /// a drafted wall wherever one is at fault.
    fn changed_walls_first(&self) -> Vec<FaceKey> {
        let mut changed = self.changed.clone();
        changed.sort_by_key(|&f| self.wall_of(f).is_none());
        changed
    }
}

impl<T: geom_brep::ScalarLanes> Plan<T> {
    /// The two faces that meet where two edges of `face`'s boundary do: the
    /// ones across them from `face`, a drafted wall first. An edge between
    /// two faces that stand still is moved at an end, by the wall there.
    /// Where neither side has a drafted wall, or both have one and the same,
    /// `face` stands for one of them.
    fn named_where_edges_meet(
        &self,
        staged: &Body<T>,
        face: FaceKey,
        [a, b]: [EdgeKey; 2],
    ) -> (FaceKey, FaceKey) {
        let across = |edge: EdgeKey| {
            let drafted = |f: &FaceKey| self.wall_of(*f).is_some();
            let mut beside = crate::edge_faces(staged, edge).to_vec();
            let at_an_end = if beside.iter().any(drafted) {
                None
            } else {
                let (from, to) = crate::query::edge_ends(staged, edge);
                [from, to]
                    .into_iter()
                    .flat_map(|v| staged.faces_of_vertex_linked(v))
                    .find(drafted)
            };
            beside.retain(|&f| f != face);
            beside.sort_by_key(|f| !drafted(f));
            at_an_end.or(beside.first().copied()).unwrap_or(face)
        };
        let (a, b) = self.named(across(a), across(b));
        if a == b {
            self.named(face, a)
        } else if self.wall_of(a).is_none() && self.wall_of(face).is_some() {
            (face, a)
        } else {
            (a, b)
        }
    }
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
    ) -> Result<Self, DraftError<T>> {
        let mut plan = Self {
            walls,
            moved: Vec::new(),
            specs: Vec::new(),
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
                unreachable!("{face:?} meets a drafted wall, and every such face was read a plane")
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
            let (from, to) = (after(start), after(end));
            let old = point_at(body, end) - point_at(body, start);
            if !runs_forward(to - from, old, neutral.normal.get(), band).map_err(|source| {
                DraftError::Undecided {
                    wall: [fa, fb].into_iter().find(|&f| wall_index(f).is_some()),
                    question: DraftQuestion::Sweep,
                    source,
                }
            })? {
                let (wall, neighbour) = passed_at(body, edge, &|f| wall_index(f).is_some());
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
        plan.moved = moved;
        plan.specs = specs;
        plan.changed = changed;
        Ok(plan)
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

/// The two faces that a refused `edge` is reported with: one at each of
/// its ends, neither of them a side of it, a drafted one first where there
/// is one. Where neither end's is drafted, a drafted side of
/// the edge stands for the first.
fn passed_at<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
    drafted: &dyn Fn(FaceKey) -> bool,
) -> (FaceKey, FaceKey) {
    let sides = crate::edge_faces(body, edge);
    let (start, end) = crate::query::edge_ends(body, edge);
    let at = |v: VertexKey| {
        let beyond: Vec<FaceKey> = body
            .faces_of_vertex_linked(v)
            .into_iter()
            .filter(|f| !sides.contains(f))
            .collect();
        beyond
            .iter()
            .copied()
            .find(|&f| drafted(f))
            .or_else(|| beyond.first().copied())
            .unwrap_or(sides[0])
    };
    let (a, b) = (at(start), at(end));
    if drafted(a) {
        (a, b)
    } else if drafted(b) {
        (b, a)
    } else if drafted(sides[0]) {
        (sides[0], a)
    } else {
        (sides[1], a)
    }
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
/// joined.**
///
/// Two planar faces are read by the shell's own reading
/// ([`crate::shell::walls_cross`]), which is right for faces whose edges
/// cross neither each other ([`loops_stand_apart`]) nor themselves. A planar face and a
/// curved one are clear where their loci are proved apart
/// ([`crate::census::faces_apart`]), and are otherwise asked of the
/// clearance engine.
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
            if a.solid != b.solid
                || !(plan.changed.contains(&a.face) || plan.changed.contains(&b.face))
                || crate::shell::boxes_apart(a, b, band)
            {
                continue;
            }
            let (wall, other) = plan.named(a.face, b.face);
            match crate::shell::walls_cross(a, b, band) {
                Ok(None) => {}
                Ok(Some(_)) => {
                    return Err(DraftError::Interfere { wall, other });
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
    let curved_faces: Vec<FaceKey> = staged
        .face_views()
        .filter(|f| f.expect_described().kind() != geom::SurfaceKind::Plane)
        .map(|f| f.key())
        .collect();
    for face in plan.changed_walls_first() {
        for &curved in &curved_faces {
            if staged.solid_of_face(curved) != staged.solid_of_face(face) {
                continue;
            }
            if crate::census::faces_apart((staged, face), (staged, curved), &[], pad, band) {
                continue;
            }
            if geometric.is_none() {
                geometric = Some(crate::geometric(staged, tol).map_err(|findings| {
                    DraftError::NotValid {
                        findings: crate::NotFinished::new(findings),
                    }
                })?);
            }
            let Some(facts) = &geometric else {
                unreachable!("read just above")
            };
            let budgets = Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: PAIR_MAX_CELL_PAIRS,
            };
            let (wall, other) = plan.named(face, curved);
            match embedded(facts, vec![face, curved], band, budgets).verdict {
                Embedding::Embedded => {}
                Embedding::Crosses(_) => {
                    return Err(DraftError::Interfere { wall, other });
                }
                Embedding::Refused(refusal) => {
                    return Err(DraftError::InterferenceUncertified {
                        wall,
                        other,
                        refusal,
                    });
                }
            }
        }
    }
    Ok(())
}

/// **No two edges of a changed face meet away from a corner they share**:
/// each edge that moved read against every other edge of the face,
/// of its own loop or another ([`crate::edges_apart`]).
fn loops_stand_apart<T: geom_brep::ScalarLanes>(
    staged: &Body<T>,
    plan: &Plan<T>,
    band: Band,
) -> Result<(), DraftError<T>> {
    use crate::edges_apart::{HowEdgesMeet, Met, edges_stand_apart};
    let moved = plan.specs.iter().map(|&(e, _)| e).collect();
    edges_stand_apart(staged, plan.changed_walls_first(), &moved, band).map_err(|found| {
        let face = found.face;
        match found.how {
            HowEdgesMeet::Meet(Met::Two(edges)) => {
                let (wall, other) = plan.named_where_edges_meet(staged, face, edges);
                DraftError::Interfere { wall, other }
            }
            HowEdgesMeet::Undecided(source) => DraftError::Undecided {
                wall: None,
                question: DraftQuestion::Interference,
                source,
            },
            HowEdgesMeet::Unread(_, why) => DraftError::BoundaryUnread { face, why },
            HowEdgesMeet::Meet(Met::Itself(edge)) | HowEdgesMeet::ItselfUnread(edge, _) => {
                unreachable!("a draft moves straight edges alone, and {edge:?} meets itself")
            }
        }
    })
}

/// The cell pairs the clearance engine may read for one pair of faces: a
/// recorded run dial, and exhausting it refuses.
// work-bound: cap — refuses with the engine's `CellBudget::Pairs`
const PAIR_MAX_CELL_PAIRS: usize = 65_536;

/// Whether a wall turned over a point is left open.
struct TurnOpen;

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
        let [was, is, side] = geom_core::k_stats::unlogged("F75", || {
            [self.was, self.outward.get(), out[0] + out[1]].map(|n| sign(off.dot(n)))
        });
        match (was, is) {
            // Off both planes, between them.
            (Ok(Sign::Positive), Ok(Sign::Negative)) | (Ok(Sign::Negative), Ok(Sign::Positive)) => {
            }
            // On one of them, or on one side of both.
            (Ok(Sign::Zero), _) | (_, Ok(Sign::Zero)) | (Ok(_), Ok(_)) => return Ok(None),
            (Err(_), _) | (_, Err(_)) => return Err(TurnOpen),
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
