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
//!   edge would be left with no length, or run backwards, since the walls
//!   at its two ends have passed each other;
//! - **two walls interfere** ([`DraftError::Interfere`]): two faces, one
//!   of them changed, meet away from where they are joined. The question
//!   is of the faces, never of the planes run on past their edges.
//!   Two faces also interfere where one has passed the other's whole
//!   feature, a pocket or a void, without crossing it.

use geom_brep::EdgeCurveSpec;
use geom_brep::recourse::{ReadAt, read_at};
use geom_core::k_stats::decide;
use geom_core::{
    Angle, Band, BandError, Decide, Indeterminate, Lever, Margin, NOT_YET_ENDING, Point3, Real,
    RigidMotion, Sign, Tol, UnitVec3, Vec3,
};

use crate::body::Body;
use crate::cell::Cell;
use crate::entity::{EdgeKey, EntityId, FaceKey, LoopKey, ShellKey, VertexKey};
use crate::geometry::SurfaceKey;
use crate::live::proven;
use crate::offset_together::{CornerMiss, corner_arms, solve_planar_corner};
use crate::replace_face::ReplaceFaceError;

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
            Self::Reach => "use a smaller angle, or a neutral plane closer to square with the pull",
            Self::ClearOfNeutral => {
                "use a smaller angle, or a neutral plane closer to square with the pull"
            }
            Self::Corner => {
                "draft every wall at that corner or none of them, or put the neutral plane \
                 through it"
            }
            Self::Sweep | Self::Interference => {
                "use a smaller angle, or move the neutral plane closer to where the walls come \
                 together"
            }
        }
    }
}

/// How two faces interfere ([`DraftError::Interfere`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interference {
    /// The two faces meet away from every edge and vertex they share.
    Cross,
    /// The wall has moved past the whole feature the other face bounds
    /// (a pocket, a boss, a void or another solid) without crossing it.
    Pass,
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
    /// A selected wall is not a plane.
    NotPlanar {
        /// The wall.
        wall: FaceKey,
        /// Its kind.
        kind: geom::SurfaceKind,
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
    /// An edge would be left with no length: the faces at its ends have
    /// passed each other.
    SweptPast {
        /// The drafted wall.
        wall: FaceKey,
        /// The face it swept past.
        neighbour: FaceKey,
        /// The edge between them.
        edge: EdgeKey,
    },
    /// Two faces interfere at the angle.
    Interfere {
        /// The drafted wall, or the changed face where neither is one.
        wall: FaceKey,
        /// The other face.
        other: FaceKey,
        /// How they do.
        how: Interference,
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
    /// Whether a wall passed a whole feature could not be read.
    PassUnread {
        /// The drafted wall.
        wall: FaceKey,
        /// A face of the feature.
        other: FaceKey,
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
            Self::NotPlanar { wall, kind } => {
                f.cell(Face(*wall))?;
                write!(
                    f,
                    " is {}, and only a flat wall can be drafted. {NOT_YET_ENDING}",
                    kind.adjective()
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
                f.cell(Face(*wall))?;
                f.write_str(" sweeps past ")?;
                f.cell(Face(*neighbour))?;
                f.write_str(", and ")?;
                f.cell(Edge(*edge))?;
                write!(
                    f,
                    " between them has no length left. Recourse: {}",
                    Q::Sweep.lever()
                )
            }
            Self::Interfere { wall, other, how } => {
                f.write_str("at the draft angle ")?;
                f.cell(Face(*wall))?;
                f.write_str(match how {
                    Interference::Cross => " runs into ",
                    Interference::Pass => " has moved past the whole feature bounded by ",
                })?;
                f.cell(Face(*other))?;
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
            Self::PassUnread { wall, other, error } => {
                f.write_str("cannot tell whether ")?;
                f.cell(Face(*wall))?;
                f.write_str(" passed ")?;
                f.cell(Face(*other))?;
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
            Self::WallInPart { wall, left_out } => vec![Face(*wall), Face(*left_out)],
            Self::Corner { vertex, walls, .. } => core::iter::once(Vertex(*vertex))
                .chain(walls.iter().map(|&wall| Face(wall)))
                .collect(),
            Self::SweptPast {
                wall,
                neighbour,
                edge,
            } => vec![Face(*wall), Face(*neighbour), Edge(*edge)],
            Self::Interfere { wall, other, .. }
            | Self::InterferenceUncertified { wall, other, .. }
            | Self::PassUnread { wall, other, .. } => vec![Face(*wall), Face(*other)],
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
    /// The outward normal before.
    was: Vec3<T>,
    /// The outward normal after.
    outward: UnitVec3<T>,
    /// The plane after, oriented as the stored chart was.
    surface: geom::Surface<T>,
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

        // ---- Decide: no two faces interfere. ----
        interference(&staged, &plan, band, tol)?;
        passed_features(body, &staged, &plan, band, tol)?;
    }

    // ---- One finish. ----
    let lineage = crate::Lineage::new().from_source(source.clone());
    let carried = crate::FinishedBody::records(operand)
        .carried_through(0, &lineage, &staged, band, T::region_lane())
        .map_err(|refusal| DraftError::Carry { refusal })?;
    let body = T::finish(crate::Built::of(staged).recording(carried), tol)
        .map_err(|findings| DraftError::NotValid { findings })?;
    Ok(Drafted { body, source })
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
/// would stand from the case the predicate excludes.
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
    let (low, high) = cover.range_along(m);
    let level = (o - Point3::origin()).dot(m);
    let (low, high) = (low - level, high - level);
    match decide("draft_wall_rise", Margin::of(high - low), band) {
        Ok(Sign::Positive) => {}
        Ok(_) => return Err(DraftError::ParallelToNeutral { wall }),
        Err(source) => return Err(undecided(DraftQuestion::Pivot)(source)),
    }
    for past in [low, -high] {
        // question-mark: not-a-search — both sides of the plane are needed, and a refusal is the wall's
        let side = decide("draft_pivot_gap", Margin::of(past), band)
            .map_err(undecided(DraftQuestion::Pivot))?;
        if side == Sign::Positive {
            return Err(DraftError::PivotMissesWall { wall, gap: past });
        }
    }

    // ---- The pivot line, and how far the wall reaches from it. ----
    let (t, slope) = n.cross(m).direction_and_length();
    let near = point_at(body, vertices_of(body, wall)[0]);
    let pivot = near - (m - n * n.dot(m)) * ((near - o).dot(m) / slope.powi(2));
    let mut arms: Vec<Lever<T>> = Vec::with_capacity(faces.len());
    for &face in &faces {
        // cover-reader: two-sided — each face's reach from the pivot line, from below, levers the sines below, each of which clears only on a definite sign: a shorter arm refuses sooner
        arms.push(
            crate::cover::boundary_reach_below(body, face, pivot).unwrap_or_else(|unread| {
                unreachable!(
                    "{face:?} is a plane face at rest whose neighbours are planes: {unread}"
                )
            }),
        );
    }
    let wall_clears = |name: &'static str, sine: T, question| {
        clears_at_every_arm(name, sine, &arms, band).map_err(undecided(question))
    };

    // ---- The angle is one a wall can have. ----
    let angle = draft.angle.get();
    if !geom_core::is_finite_length(angle)
        || !wall_clears(
            "draft_angle_range",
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
    if !wall_clears("draft_angle_reach", rho - sin.abs(), DraftQuestion::Reach)? {
        return Err(DraftError::TooSteep {
            wall,
            steepest_sine: rho,
        });
    }
    let h = q.cross(t);
    let faced = n.dot(h);
    if !wall_clears("draft_wall_facing", faced.abs(), DraftQuestion::FacesPull)? {
        return Err(DraftError::FacesPull { wall });
    }
    let h = h.turned_toward(n);
    let s = sin / rho;
    let after = q * s + h * ((T::one() - s) * (T::one() + s)).sqrt();

    // ---- It did not turn into the neutral plane or past it. ----
    if !wall_clears(
        "draft_wall_clear_of_neutral",
        after.cross(m).dot(t),
        DraftQuestion::ClearOfNeutral,
    )? {
        return Err(DraftError::MeetsNeutral { wall });
    }

    let outward = UnitVec3::checked(after);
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
        pivot,
        was: n,
        outward,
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

/// Whether `sine` is decided positive levered by each of `arms`: the far
/// end of every face of the wall stands clear.
///
/// # Errors
///
/// The first escalation.
fn clears_at_every_arm<T: Decide>(
    name: &'static str,
    sine: T,
    arms: &[Lever<T>],
    band: Band,
) -> Result<bool, Indeterminate> {
    for &arm in arms {
        // question-mark: not-a-search — every arm has to clear, and a refusal is the wall's
        if decide(name, Margin::levered(sine, arm), band)? != Sign::Positive {
            return Ok(false);
        }
    }
    Ok(true)
}

/// **Everything the draft writes, decided**: the walls that turn, the
/// corners at them with their new points, and the edges at those.
struct Plan<T: Real> {
    walls: Vec<Wall<T>>,
    moved: Vec<(VertexKey, Point3<T>)>,
    specs: Vec<(EdgeKey, EdgeCurveSpec<T>)>,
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
        let plane = |face: FaceKey| {
            let record = proven(&body.faces, face, EntityId::Face);
            if let Some(i) = wall_index(face) {
                let wall = &plan.walls[i];
                return Plane {
                    key: record.surface,
                    wall: Some(i),
                    normal: wall.outward.get(),
                    at: wall.pivot,
                };
            }
            let geom::Surface::Plane { frame } = body.proven_face(face).expect_described() else {
                unreachable!("{face:?} meets a drafted wall, and every such face was read a plane")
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
                EdgeCurveSpec {
                    description,
                    carrier,
                    param_start: span.0,
                    param_end: span.1,
                },
            ));
        }
        plan.moved = moved;
        plan.specs = specs;
        plan.changed = changed;
        Ok(plan)
    }
}

/// **Whether an edge still runs the way it ran**, with a length: `now` its
/// chord after the draft and `old` its chord before.
///
/// An edge of a drafted wall turns about the point where it meets the
/// neutral plane, and no wall turns through that plane, so an edge that
/// climbs from the plane goes on climbing, however far it turned: its
/// climb, signed the way it climbed, is a length it still has. An edge
/// level with the plane does not turn at all, and its length along its
/// old chord is read.
///
/// # Errors
///
/// The escalation of a climb or a length in the band.
fn runs_forward<T: Decide>(
    now: Vec3<T>,
    old: Vec3<T>,
    up: Vec3<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    let kept = match decide("draft_edge_climb", Margin::of(old.dot(up)), band)? {
        Sign::Positive => now.dot(up),
        Sign::Negative => -now.dot(up),
        Sign::Zero => now.dot(UnitVec3::chord(old).0.get()),
    };
    Ok(decide("draft_edge_length", Margin::of(kept), band)? == Sign::Positive)
}

/// The two faces that pass each other where `edge` lost its length: one
/// at each of its ends, neither of them a side of it, a drafted one first
/// where there is one. Where neither end's is drafted, a drafted side of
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
        match *cell {
            Cell::Vertex(v) => body.faces_of_vertex_linked(v),
            Cell::Edge(e) => crate::edge_faces(body, e).to_vec(),
            Cell::Face(f) => vec![f],
        }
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
/// ([`crate::shell::walls_cross`]): each is cut by the line their planes
/// share, and the two cuts are compared off the edges and vertices they
/// share. Parallel planes are not read: two faces that came to lie on one
/// plane and overlap there are crossed by each other's neighbours. A
/// planar face and a curved one are first read where they meet a common
/// face ([`ring_contacts`]), and are clear where their loci are proved
/// apart ([`crate::census::faces_apart`]), and are otherwise asked of the
/// clearance engine.
// bounds: at-rest — 2026-12-23, the certified at-rest validator: asks the clearance verdict door of
// the staged clone; the bound is the door's own and reads no bracket
fn interference<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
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
    let mut changed = plan.changed.clone();
    changed.sort_by_key(|&f| plan.wall_of(f).is_none());
    for (i, a) in faces.iter().enumerate() {
        for b in &faces[i + 1..] {
            if !(plan.changed.contains(&a.face) || plan.changed.contains(&b.face))
                || crate::shell::boxes_apart(a, b, band)
            {
                continue;
            }
            let (wall, other) = plan.named(a.face, b.face);
            match crate::shell::walls_cross(a, b, band) {
                Ok(None) => {}
                Ok(Some(_)) => {
                    return Err(DraftError::Interfere {
                        wall,
                        other,
                        how: Interference::Cross,
                    });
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
    ring_contacts(staged, plan, &changed, band)?;
    let pad = crate::boxes::sweep_pad(band);
    let mut geometric = None;
    let curved_faces: Vec<FaceKey> = staged
        .face_views()
        .filter(|f| f.expect_described().kind() != geom::SurfaceKind::Plane)
        .map(|f| f.key())
        .collect();
    for face in changed {
        for &curved in &curved_faces {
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
                    return Err(DraftError::Interfere {
                        wall,
                        other,
                        how: Interference::Cross,
                    });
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

/// **No two loops of a changed face touch.** A wall reaches a curved
/// feature through the face they both stand on as well as directly, and
/// there it is read exactly, loop against loop, by the reading the at-rest
/// gate itself makes ([`crate::validate::ring_outer_contact`]).
fn ring_contacts<T: geom_brep::ScalarLanes>(
    staged: &Body<T>,
    plan: &Plan<T>,
    changed: &[FaceKey],
    band: Band,
) -> Result<(), DraftError<T>> {
    use crate::validate::{RingContact as C, RingOuterVerdict, ring_outer_contact};
    for &face in changed {
        let loops: Vec<LoopKey> = staged
            .proven_face(face)
            .loops()
            .map(|(lp, ..)| lp)
            .collect();
        for (i, &outer) in loops.iter().enumerate() {
            for &ring in &loops[i + 1..] {
                // The face across `cell` from this one, a drafted one first.
                let across = |cell: Cell| {
                    let beside = match cell {
                        Cell::Edge(e) => crate::edge_faces(staged, e).to_vec(),
                        Cell::Vertex(v) => staged.faces_of_vertex_linked(v),
                        Cell::Face(f) => vec![f],
                    };
                    let mut beside: Vec<_> = beside.into_iter().filter(|&f| f != face).collect();
                    beside.sort_by_key(|&f| plan.wall_of(f).is_none());
                    beside.first().copied().unwrap_or(face)
                };
                let first = |lp| Cell::Vertex(loop_vertices(staged, lp)[0]);
                match ring_outer_contact(staged, outer, ring, band) {
                    RingOuterVerdict::Disjoint => {}
                    RingOuterVerdict::Contact(contact) => {
                        let (a, b) = match contact {
                            C::Vertex {
                                ring_vertex,
                                outer_vertex,
                            } => (Cell::Vertex(ring_vertex), Cell::Vertex(outer_vertex)),
                            C::VertexOnEdge {
                                ring_vertex,
                                outer_edge,
                            } => (Cell::Vertex(ring_vertex), Cell::Edge(outer_edge)),
                            C::OuterVertexOnEdge {
                                outer_vertex,
                                ring_edge,
                            } => (Cell::Edge(ring_edge), Cell::Vertex(outer_vertex)),
                            C::Edge {
                                ring_edge,
                                outer_edge,
                            }
                            | C::EdgesMeet {
                                ring_edge,
                                outer_edge,
                            } => (Cell::Edge(ring_edge), Cell::Edge(outer_edge)),
                            C::Circles {
                                ring_loop,
                                outer_loop,
                            } => (first(ring_loop), first(outer_loop)),
                        };
                        let (wall, other) = plan.named(across(a), across(b));
                        return Err(DraftError::Interfere {
                            wall,
                            other,
                            how: Interference::Cross,
                        });
                    }
                    RingOuterVerdict::Escalated(source) => {
                        return Err(DraftError::Undecided {
                            wall: Some(plan.named(across(first(outer)), across(first(ring))).0),
                            question: DraftQuestion::Interference,
                            source,
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

/// The cell pairs the clearance engine may read for one pair of faces: a
/// recorded run dial, and exhausting it refuses.
const PAIR_MAX_CELL_PAIRS: usize = 65_536;

/// **No wall has moved past a whole feature.** Where no two faces cross,
/// a feature joined to the rest by no edge (a pocket's or a boss's rim in
/// a face, a void's shell, another solid) lies all on one side of each
/// wall, so one vertex of it says which. Every ring of a changed face has
/// to stand inside the face's outer loop and outside its other rings, and
/// every shell has to stand on the side of a changed shell it stood on.
fn passed_features<T: crate::props::CertifiedPolicy>(
    before: &Body<T>,
    after: &Body<T>,
    plan: &Plan<T>,
    band: Band,
    tol: Tol,
) -> Result<(), DraftError<T>> {
    use crate::containment::{LoopContainment, point_in_loop};
    // The first wall that now stands on the other side of `vertex`, or,
    // where none does, the first drafted.
    let passed_by = |vertex: VertexKey| -> Result<FaceKey, DraftError<T>> {
        let (was, is) = (point_at(before, vertex), point_at(after, vertex));
        for wall in &plan.walls {
            let side = |n: Vec3<T>, x: Point3<T>| {
                decide(
                    "draft_feature_side",
                    Margin::of(n.dot(x - wall.pivot)),
                    band,
                )
                .map_err(|source| DraftError::Undecided {
                    wall: Some(wall.faces[0]),
                    question: DraftQuestion::Interference,
                    source,
                })
            };
            if side(wall.was, was)? != side(wall.outward.get(), is)? {
                return Ok(wall.faces[0]);
            }
        }
        Ok(plan.walls[0].faces[0])
    };
    // A face of the feature `vertex` is on, other than `than`.
    let feature = |vertex: VertexKey, than: FaceKey| {
        after
            .faces_of_vertex_linked(vertex)
            .into_iter()
            .find(|&f| f != than)
            .unwrap_or(than)
    };

    for &face in &plan.changed {
        let (outer, _) = after.proven_face(face).outer();
        let rings: Vec<LoopKey> = after
            .proven_face(face)
            .loops()
            .map(|(lp, ..)| lp)
            .filter(|&lp| lp != outer)
            .collect();
        let geom::Surface::Plane { frame } = after.proven_face(face).expect_described() else {
            unreachable!("{face:?} meets a drafted wall, and every such face was read a plane")
        };
        for &ring in &rings {
            let vertex = loop_vertices(after, ring)[0];
            let at = point_at(after, vertex);
            let others = rings.iter().filter(|&&other| other != ring);
            let wants = core::iter::once((outer, LoopContainment::In))
                .chain(others.map(|&other| (other, LoopContainment::Out)));
            for (lp, want) in wants {
                let stands = match point_in_loop(after, lp, *frame, at, band) {
                    Ok(stands) => stands,
                    Err(error) => {
                        return Err(DraftError::PassUnread {
                            wall: passed_by(vertex)?,
                            other: feature(vertex, face),
                            error: Box::new(error.into()),
                        });
                    }
                };
                if stands != want {
                    return Err(DraftError::Interfere {
                        wall: passed_by(vertex)?,
                        other: feature(vertex, face),
                        how: Interference::Pass,
                    });
                }
            }
        }
    }

    let mut shells: Vec<ShellKey> = Vec::new();
    for &face in &plan.changed {
        let shell = proven(&after.faces, face, EntityId::Face).shell;
        if !shells.contains(&shell) {
            shells.push(shell);
        }
    }
    for &shell in &shells {
        let reads = [before, after].map(|b| (b, crate::SolidFaces::of_shell(b, shell)));
        for (other, _) in after.shells() {
            if other == shell {
                continue;
            }
            let Some((face, _)) = after.faces().find(|(_, f)| f.shell == other) else {
                continue;
            };
            let vertex = vertices_of(after, face)[0];
            let mut stands = Vec::with_capacity(2);
            for (body, faces) in &reads {
                let at = point_at(body, vertex);
                match crate::point_in_solid_faces(body, faces, at, band, tol) {
                    Ok(side) => stands.push(side),
                    Err(error) => {
                        return Err(DraftError::PassUnread {
                            wall: passed_by(vertex)?,
                            other: face,
                            error: Box::new(error),
                        });
                    }
                }
            }
            if stands[0] != stands[1] {
                return Err(DraftError::Interfere {
                    wall: passed_by(vertex)?,
                    other: face,
                    how: Interference::Pass,
                });
            }
        }
    }
    Ok(())
}
