//! **A pose value** (D10, Variables): the evaluated value of a pose
//! variable — a frame known up to its kind's symmetry, as geometry
//! VALUES, never kernel entities or recipe references.
//!
//! Every pose a reader reads reaches it here: an operation's pose
//! output ([`crate::VarDef::Output`]: a datum's, a revolve's axis) or a
//! pose definition ([`crate::VarDef::Pose`]) bound at its reader by
//! `eval_pose` (`eval/wire/pose.rs`). Its normals and axis directions are
//! [`UnitVec3`], unit by construction, so an unnormalized pose has no
//! spelling.
//!
//! Each value carries its kind's symmetry ([`PoseSymmetry`]): the
//! [`Subgroup`] the mates fold is the one a pose is known up to, read
//! here once ([`crate::VarKind::symmetry`] names its family).

use crate::Said;
use crate::say;
use geom_core::decision::Escalation;
use geom_core::linalg::{Point3, RigidMotion, UnitVec3};
use geom_core::predicate::{Band, Indeterminate, Margin, Sign};
use geom_core::{Decide, Real};

use crate::mate::{PoseSymmetry, Subgroup};

geom_core::decisions! {
    /// **What a selector decides** (SELECT-DESIGN §1).
    pub enum SelectionRead {
        /// Which side of the stated distance from the pose the point
        /// lies ([`pose_distance_sign`]). Its comparand is a genuine
        /// length (the distance minus the stated value), so it goes
        /// through the plain [`Margin::of`] door.
        PlaneDistance,
        /// Whether a face leans one way against a pull direction: how
        /// far it runs sideways leaning that way
        /// ([`topo::query::face_lean`]), a length.
        FaceLean,
        /// The two bounds of [`Self::FaceLean`]'s length deciding apart.
        FaceLeanStraddle,
    }
}

/// **An evaluated pose**, one arm per pose kind (D10
/// `[variables.poses]`).
#[derive(Debug, Clone)]
pub enum PoseValue<T: Real> {
    /// A point.
    Point {
        /// Its position.
        position: Point3<T>,
    },
    /// A direction: known up to translation and spin about itself.
    Direction {
        /// The direction.
        dir: UnitVec3<T>,
    },
    /// An axis: known up to slide and spin along itself, so it holds
    /// its line alone ([`AxisLine`]), and no reader sees a slide along
    /// it.
    Axis(AxisLine<T>),
    /// The plane `p · normal = offset`: known up to in-plane motion, so
    /// it holds those invariants alone, and no reader sees a point in
    /// the plane ([`Self::plane_through`] reads one off).
    Plane {
        /// The normal.
        normal: UnitVec3<T>,
        /// The signed distance of the plane from its space's origin
        /// along `normal` (Length).
        offset: T,
    },
    /// A pivot: an axis with a point on it, known up to spin about the
    /// axis.
    Pivot {
        /// The point.
        point: Point3<T>,
        /// The axis's direction.
        dir: UnitVec3<T>,
    },
    /// A flag: a plane, a line in it and the side of the line its face
    /// lies on, known up to slide along the line, so it holds its line's
    /// foot ([`FlagLine`]), and no reader sees a slide along it.
    Flag(FlagLine<T>),
    /// **A frame**: origin plus a right-handed orthonormal pair of
    /// in-plane directions, so the surface and the spin about its
    /// normal are pinned. The payload is the frame witness: `u` and `v`
    /// are unit and orthogonal as a property of the type, and
    /// `w = u × v` is the normal.
    Frame(RigidMotion<T>),
}

/// **An axis's line**: its direction and its foot, the line's point
/// nearest its space's origin. The fields are private, so every foot is
/// the one [`Self::through`] projects, and a construction that keeps
/// the line ([`Self::reversed`]) goes through this type.
#[derive(Debug, Clone, Copy)]
pub struct AxisLine<T: Real> {
    foot: Point3<T>,
    dir: UnitVec3<T>,
}

impl<T: Real> AxisLine<T> {
    /// **The line through `point` along `dir`**: its foot is the
    /// origin's foot on that line ([`geom::Line::foot`]).
    #[must_use]
    pub fn through(point: Point3<T>, dir: UnitVec3<T>) -> Self {
        let line = geom::Line { origin: point, dir };
        Self {
            foot: line.foot(Point3::origin()),
            dir,
        }
    }

    /// The line itself, from its foot along its direction.
    #[must_use]
    pub fn line(&self) -> geom::Line<T> {
        geom::Line {
            origin: self.foot,
            dir: self.dir,
        }
    }

    /// The line's point nearest its space's origin.
    #[must_use]
    pub fn foot(&self) -> Point3<T> {
        self.foot
    }

    /// The line's point nearest `p` ([`geom::Line::foot`]).
    #[must_use]
    pub fn foot_of(&self, p: Point3<T>) -> Point3<T> {
        self.line().foot(p)
    }

    /// The line's direction.
    #[must_use]
    pub fn dir(&self) -> UnitVec3<T> {
        self.dir
    }

    /// The same line in the opposite sense: its foot is kept.
    #[must_use]
    pub fn reversed(self) -> Self {
        Self {
            foot: self.foot,
            dir: -self.dir,
        }
    }
}

/// **A flag's plane, line and side**, held as a frame whose origin is
/// the line's foot, the line's point nearest its space's origin: `u`
/// runs along the line, `v` lies in the plane across it, towards the
/// face, and `w` is the plane's normal. So the line runs with the face
/// on its left, seen from the normal's side, as a face's boundary does.
/// The fields are private, so every origin is a foot: the one
/// [`Self::through`] projects, or one a cut has made ([`Self::on_its_foot`]).
///
/// The line's direction is held beside the frame, as it was minted. The
/// frame's `u` is the same direction squared against the normal, which
/// over a box is wider: a reader of the line alone takes none of that.
#[derive(Debug, Clone, Copy)]
pub struct FlagLine<T: Real> {
    at: RigidMotion<T>,
    dir: UnitVec3<T>,
}

impl<T: Real> FlagLine<T> {
    /// **The flag `at` gives**: its line through `at`'s origin along
    /// `u`, its side `v`, its normal `w`.
    ///
    /// # Errors
    ///
    /// [`geom_core::RigidMotionError::NonFinite`] where the line's foot
    /// is not finite.
    pub fn through(at: RigidMotion<T>) -> Result<Self, geom_core::RigidMotionError> {
        Self::along(at, at.u())
    }

    /// **The flag `at` gives, its line along `dir`**, the direction `at`'s
    /// `u` was squared from ([`FlagLine`]).
    ///
    /// # Errors
    ///
    /// As [`Self::through`].
    pub(crate) fn along(
        at: RigidMotion<T>,
        dir: UnitVec3<T>,
    ) -> Result<Self, geom_core::RigidMotionError> {
        let foot = AxisLine::through(at.origin(), dir).foot();
        Ok(Self {
            at: at.standing_at(foot)?,
            dir,
        })
    }

    /// **The flag `at` gives, its line along `dir`, where its origin is
    /// its line's foot already**, as a cut's is: kept as it is, since at an
    /// enclosure a second projection widens it.
    pub(crate) fn on_its_foot(at: RigidMotion<T>, dir: UnitVec3<T>) -> Self {
        Self { at, dir }
    }

    /// The flag as a frame standing on its line's foot.
    #[must_use]
    pub fn frame(&self) -> RigidMotion<T> {
        self.at
    }

    /// Its line, running with the face on its left.
    #[must_use]
    pub fn line(&self) -> AxisLine<T> {
        AxisLine {
            foot: self.at.origin(),
            dir: self.dir,
        }
    }

    /// **The direction its line runs in with every flip along its
    /// definition undone**, `against` where they reverse it
    /// ([`crate::mate::flipped`]): what a slide along it is measured in.
    pub(crate) fn own_line(&self, against: bool) -> UnitVec3<T> {
        let dir = self.line().dir();
        if against { -dir } else { dir }
    }

    /// Its plane's normal.
    #[must_use]
    pub fn normal(&self) -> UnitVec3<T> {
        self.at.w()
    }

    /// The direction across its line, in its plane, that its face lies
    /// on.
    #[must_use]
    pub fn side(&self) -> UnitVec3<T> {
        self.at.v()
    }

    /// **The flag turned over, its side kept** (D10
    /// `[placement.mates]`): the half-turn about the line in its plane
    /// perpendicular to its own.
    #[must_use]
    pub fn flipped(self) -> Self {
        let at = self
            .at
            .with_signed_axes((0, true), (1, false))
            .unwrap_or_else(|| unreachable!("a frame's x and y are two axes"));
        Self { at, dir: -self.dir }
    }
}

impl<T: Real> PoseValue<T> {
    /// **A direction, an axis, a pivot or a plane with its sense
    /// reversed**: the direction negated, the axis's line reversed, a
    /// pivot's axis reversed about its point, the plane's normal and
    /// offset negated — the one spelling a `Flip` of such a pose and
    /// a mate's `Opposed` sense ([`crate::mate::MateSense::mated`]) read.
    /// A point, which has no sense, and a flag or a frame, whose flip is
    /// a half-turn of its own, come back as they are, in `Err`.
    ///
    /// # Errors
    ///
    /// The pose itself, where it is a point, a flag or a frame.
    pub fn sense_reversed(self) -> Result<Self, Self> {
        match self {
            Self::Direction { dir } => Ok(Self::Direction { dir: -dir }),
            Self::Axis(line) => Ok(Self::Axis(line.reversed())),
            Self::Plane { normal, offset } => Ok(Self::Plane {
                normal: -normal,
                offset: -offset,
            }),
            Self::Pivot { point, dir } => Ok(Self::Pivot { point, dir: -dir }),
            other @ (Self::Point { .. } | Self::Flag(_) | Self::Frame(_)) => Err(other),
        }
    }

    /// **The axis through `point` along `dir`** ([`AxisLine::through`]).
    #[must_use]
    pub fn axis_through(point: Point3<T>, dir: UnitVec3<T>) -> Self {
        Self::Axis(AxisLine::through(point, dir))
    }

    /// **The plane through `point` with `normal`**: its offset the
    /// point's along the normal.
    #[must_use]
    pub fn plane_through(point: Point3<T>, normal: UnitVec3<T>) -> Self {
        Self::Plane {
            normal,
            offset: (point - Point3::origin()).dot(normal.get()),
        }
    }

    /// The direction a direction or an axis runs along; `None` for any
    /// other kind.
    #[must_use]
    pub(crate) fn heading(&self) -> Option<UnitVec3<T>> {
        match self {
            Self::Direction { dir } => Some(*dir),
            Self::Axis(line) => Some(line.dir),
            Self::Point { .. }
            | Self::Plane { .. }
            | Self::Pivot { .. }
            | Self::Flag(_)
            | Self::Frame(_) => None,
        }
    }

    /// **A plane's point nearest its space's origin**: `offset · normal`.
    #[must_use]
    pub fn plane_foot(normal: UnitVec3<T>, offset: T) -> Point3<T> {
        Point3::origin() + normal.get() * offset
    }

    /// The kind this value is of.
    #[must_use]
    pub fn kind(&self) -> crate::VarKind {
        match self {
            Self::Point { .. } => crate::VarKind::Point,
            Self::Direction { .. } => crate::VarKind::Direction,
            Self::Axis(_) => crate::VarKind::Axis,
            Self::Plane { .. } => crate::VarKind::Plane,
            Self::Pivot { .. } => crate::VarKind::Pivot,
            Self::Flag(_) => crate::VarKind::Flag,
            Self::Frame(_) => crate::VarKind::Frame,
        }
    }
}

/// A pose is known up to its kind's subgroup: a point up to rotation
/// about it, a direction up to translation and spin about it, an axis
/// up to slide and spin along it, a plane up to in-plane motion, a
/// pivot up to spin about its axis, a flag up to slide along its line, a
/// frame up to nothing.
impl<T: Real> PoseSymmetry<T> for PoseValue<T> {
    fn symmetry(&self) -> Subgroup<T> {
        match *self {
            Self::Point { position } => Subgroup::Spherical { point: position },
            Self::Direction { dir } => Subgroup::Parallel { direction: dir },
            Self::Axis(line) => Subgroup::Cylindrical {
                point: line.foot,
                direction: line.dir,
            },
            Self::Plane { normal, .. } => Subgroup::Planar { normal },
            Self::Pivot { point, dir } => Subgroup::Revolute {
                point,
                direction: dir,
            },
            Self::Flag(flag) => Subgroup::Prismatic {
                direction: flag.line().dir(),
            },
            Self::Frame(_) => Subgroup::Trivial,
        }
    }
}

/// The distance of `p` from a pose: SIGNED along a plane's, a flag's or
/// a frame's normal (unit by construction, so the dot product is already
/// a length), UNSIGNED to an axis or a point. A flag and a frame answer
/// as the plane they lie in, a pivot as its point. `None` for a
/// direction, which has no position.
///
/// Arithmetic only: deciding what the distance means is
/// [`pose_distance_sign`]'s.
#[must_use]
pub fn pose_distance<T: Real>(pose: &PoseValue<T>, p: Point3<T>) -> Option<T> {
    Some(match pose {
        PoseValue::Plane { normal, offset } => (p - Point3::origin()).dot(normal.get()) - *offset,
        PoseValue::Axis(line) => line.line().distance(p),
        PoseValue::Point { position } => (p - *position).norm(),
        PoseValue::Pivot { point, .. } => (p - *point).norm(),
        PoseValue::Flag(flag) => (p - flag.line().foot()).dot(flag.normal().get()),
        PoseValue::Frame(f) => (p - f.origin()).dot(f.linear().c2),
        PoseValue::Direction { .. } => return None,
    })
}

/// DECIDED: which side of the stated `value` the point's
/// [`pose_distance`] lands on, under
/// [`SelectionRead::PlaneDistance`]. `None` for a direction.
///
/// # Errors
///
/// The funnel's [`Indeterminate`] when the margin lands strictly
/// inside the ambiguity band.
pub fn pose_distance_sign<T: Decide>(
    pose: &PoseValue<T>,
    p: Point3<T>,
    value: T,
    band: Band,
) -> Option<Result<Sign, Indeterminate>> {
    let d = pose_distance(pose, p)?;
    Some(
        geom_core::k_stats::decide(SelectionRead::PlaneDistance, Margin::of(d - value), band)
            .map_err(Escalation::erased),
    )
}

/// **A pose definition** (D10; FORK-S3P, FORK-1b, FORK-MOVE): how a
/// pose variable is defined, since no pose is free and none is defined
/// from nothing. Each arm states its result kind ([`Self::kind`]), and
/// the doors check each read and scalar at the kind it admits
/// ([`Self::reads`], [`Self::scalars`]).
///
/// Every number a definition holds is a `Length` along one direction or
/// an `Angle` about one axis ([`Self::Slide`], [`Self::Spin`]): no slot
/// holds a component of a direction or of a frame's axis, so a zero
/// direction, an axis that is not orthogonal and a normalisation cannot
/// be written.
///
/// Generic over its read form `R` and its scalar form `S`: the stored
/// definition reads variables by id (`PoseDef<VarId, VarId>`); the
/// authored one ([`crate::Operand::Pose`], defined at a seat)
/// reads operands and writes formulas, which the edit door lowers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound(
    serialize = "R: serde::Serialize, S: serde::Serialize",
    deserialize = "R: serde::Deserialize<'de>, S: serde::Deserialize<'de>"
))]
pub enum PoseDef<R = crate::VarId, S = crate::VarId> {
    /// **A face read as a plane**: its carrier's plane, with the face's
    /// outward normal (DM1a). A non-planar carrier refuses typed (DM1b).
    Plane {
        /// The face, a `Face` read.
        face: R,
    },
    /// **An axis read off geometry**: a face's carrier axis (a
    /// cylinder's, a cone's or a torus's), or an
    /// edge's line (a straight edge's line, a circular edge's axis).
    Axis {
        /// The face or edge.
        of: R,
    },
    /// **A point read off geometry**: a carrier's centre (a sphere's,
    /// a torus's, a cone's apex, a circle's or an ellipse's), or a
    /// vertex's point.
    Point {
        /// The face, edge or vertex.
        of: R,
    },
    /// **A flag read off a face and one of its edges**: the face's plane
    /// with its outward normal, the edge's line, and the side of it the
    /// face lies on, read off which way the edge bounds the face. Refuses
    /// typed: a face on a curved carrier, an edge on one, an edge that
    /// does not bound the face, and an edge the face lies on both sides
    /// of.
    Flag {
        /// The face, a `Face` read of a planar face.
        face: R,
        /// The edge, an `Edge` read of a straight edge of that face.
        edge: R,
    },
    /// **A pose cut by one that crosses it** (D10 `[variables.poses]`):
    /// `pose` held whole, and `by` read only for what `pose` leaves open.
    /// The two kinds say what it is ([`cut_of`]):
    ///
    /// - a plane cut by a plane is a **flag**: the line the two meet in,
    ///   and the side of it that lies behind the cutting plane, where the
    ///   material of a face read as that plane is. So a cut by a plane
    ///   flipped keeps the other side. The two need share no edge. Its
    ///   line, read through [`PoseRole::Line`], is the axis the two
    ///   planes meet in, along the cross of their normals;
    /// - a plane cut by an axis is a **pivot**: the plane's normal,
    ///   through the point the axis crosses it at;
    /// - an axis cut by a plane is a **pivot**: the axis, with the point
    ///   the plane crosses it at;
    /// - a flag cut by a plane is a **frame**: its origin where the
    ///   flag's line crosses the plane, its `z` the flag's normal and its
    ///   `x` along the line;
    /// - a flag cut by an axis is that **frame** at the point of the flag's
    ///   line nearest the axis;
    /// - an axis taken with a direction across it is a **flag**: its line
    ///   the axis, its plane the one through the axis that faces the part of
    ///   the direction across it;
    /// - a pivot taken with a direction across its axis is a **frame**: its
    ///   origin the pivot's point, its `z` the axis and its `x` that part of
    ///   the direction.
    ///
    /// A cut of a pose flipped is turned over with it
    /// ([`Self::sensed_through`]). Which way round the second pose is, is
    /// read of a flag's side and of a direction alone
    /// ([`CutOf::reads_the_sense_of_by`]). Two that do not cross refuse
    /// typed at evaluation.
    Cut {
        /// The pose cut: a `Plane`, an `Axis`, a `Pivot` or a `Flag` read.
        pose: RoleRead<R>,
        /// What it is cut by: a `Plane`, an `Axis` or a `Direction` read, as
        /// [`cut_of`] pairs them.
        by: RoleRead<R>,
    },
    /// **A pivot read off geometry**: a circular edge's axis and centre,
    /// a cone's axis and apex, a torus's axis and centre. Any other
    /// carrier refuses typed.
    Pivot {
        /// The face or edge.
        of: R,
    },
    /// **A pivot read off a face and one of its vertices**: the axis
    /// through the vertex along the face's outward normal. Refuses
    /// typed: a face on a curved carrier, and a vertex that does not
    /// bound the face.
    PivotAt {
        /// The face, a `Face` read of a planar face.
        face: R,
        /// The vertex, a `Vertex` read of a vertex of that face.
        vertex: R,
    },
    /// **A pose slid** along a direction by a length: a point, an axis,
    /// a plane, a pivot, a flag or a frame moved, its kind kept. A
    /// direction has no position to slide, so its slide is no variant. A
    /// chain is nesting, in the order the author wrote it.
    Slide {
        /// The pose slid.
        pose: RoleRead<R>,
        /// The direction it slides along, a `Direction` read, or an
        /// `Axis` read for its direction.
        along: RoleRead<R>,
        /// How far (Length).
        by: S,
    },
    /// **A pose spun** about an axis by an angle, right-handed: any
    /// pose turned about the line, its kind kept.
    Spin {
        /// The pose spun.
        pose: RoleRead<R>,
        /// The axis it spins about, an `Axis` read.
        about: RoleRead<R>,
        /// How far (Angle).
        by: S,
    },
    /// **The frame through an axis and a point** (FORK-1b): origin the
    /// foot of the point on the axis, `z` the axis, `x` towards the
    /// point. A point on the axis refuses typed at evaluation.
    Through {
        /// The axis, an `Axis` read.
        axis: RoleRead<R>,
        /// The point, a `Point` read.
        point: RoleRead<R>,
    },
    /// **The opposite sense** of a direction, axis, plane, pivot, flag
    /// or frame (a frame turned a half-turn about its `x`, a flag about
    /// the line in its plane perpendicular to its own, so its side is
    /// kept). A flip of a flip is the pose itself: the edit door
    /// normalises one whose inner flip reads plainly to that pose, and
    /// refuses one whose inner flip reads through a role (the pose read
    /// through the role is the one spelling), so a document never stores
    /// one
    /// ([`PoseFault::DoubleFlip`] at the load door).
    Flip {
        /// The pose flipped.
        pose: RoleRead<R>,
    },
    /// **A face's chart** (D10 `[placement]`; `REFERENCES.md` DM1): the
    /// frame a plane placement onto the face gives under the same
    /// orientation, spin and slides, computed by that placement's own
    /// code (`mate::value::FaceChart`). Its `z` is the face's outward
    /// normal; its `x` and origin are the face's space's under `orient`,
    /// carried onto the face by the least turn, then turned by `spin`
    /// about the normal and moved by `slides`, along the two target axes
    /// the orientation leaves ([`crate::mate::face_chart_slides`]).
    ///
    /// It stands in a profile's frame seat alone, read bare there
    /// ([`PoseConstruction::FaceChartUnseated`] anywhere else), and decides
    /// nothing there: what stands in it (the profile's loops, each sweep
    /// of it, the faces it traces) is carried over its own reach, and
    /// within the band about the least turn's pole that carriage refuses
    /// typed, naming the orientation to write
    /// ([`PoseConstruction::FaceChartBackwards`]).
    FaceChart {
        /// The face, a `Face` read of a planar face.
        face: R,
        /// Where the frame's axes lie among the space's.
        orient: crate::Orientation,
        /// The turn about the face's outward normal (Angle).
        spin: S,
        /// The slides along the two target axes the orientation leaves,
        /// in `x`, `y`, `z` order (Length).
        slides: [S; 2],
    },
    /// **A pose of a copied shape as the copy carries it** (FORK-S3M):
    /// `pose`, read off a shape a placement copies, moved by the motion
    /// that placement's bundle solved to, keyed by the placement whose
    /// copies `copy` reads. Its kind is its pose's.
    Carried {
        /// The placement's copies, a `Body` or `Bodies` read of a
        /// placement's output.
        copy: R,
        /// The pose carried.
        pose: RoleRead<R>,
    },
}

/// **The role a finer pose is read through** at a coarser read (D10:
/// "a finer value is read through its projection, and the role it is
/// read through is part of the read"): a frame's x, y or z axis, its
/// origin or one of its coordinate planes; a plane's normal; an axis's
/// direction; a pivot's axis or point; a flag's plane or line.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum PoseRole {
    /// A frame's x axis: through its origin along `u`.
    X,
    /// A frame's y axis: through its origin along `v`.
    Y,
    /// A frame's z axis: through its origin along its normal.
    Z,
    /// A frame's origin.
    Origin,
    /// A frame's xy plane: through its origin, normal its z.
    Xy,
    /// A frame's yz plane: through its origin, normal its x.
    Yz,
    /// A frame's zx plane: through its origin, normal its y.
    Zx,
    /// A plane's normal.
    Normal,
    /// An axis's direction.
    Direction,
    /// A pivot's axis.
    Axis,
    /// A pivot's point.
    Point,
    /// A flag's plane.
    Plane,
    /// A flag's line, an axis running with the flag's side on its left.
    Line,
}

impl PoseRole {
    /// Every role, in the order a reader lists them.
    pub const ALL: [Self; 13] = [
        Self::X,
        Self::Y,
        Self::Z,
        Self::Origin,
        Self::Xy,
        Self::Yz,
        Self::Zx,
        Self::Normal,
        Self::Direction,
        Self::Axis,
        Self::Point,
        Self::Plane,
        Self::Line,
    ];

    /// The kind of pose that offers this role.
    #[must_use]
    pub fn of(self) -> crate::VarKind {
        use crate::VarKind as K;
        match self {
            Self::X | Self::Y | Self::Z | Self::Origin | Self::Xy | Self::Yz | Self::Zx => K::Frame,
            Self::Normal => K::Plane,
            Self::Direction => K::Axis,
            Self::Axis | Self::Point => K::Pivot,
            Self::Plane | Self::Line => K::Flag,
        }
    }

    /// The kind a read through this role reads.
    #[must_use]
    pub fn kind(self) -> crate::VarKind {
        use crate::VarKind as K;
        match self {
            Self::X | Self::Y | Self::Z | Self::Axis | Self::Line => K::Axis,
            Self::Origin | Self::Point => K::Point,
            Self::Xy | Self::Yz | Self::Zx | Self::Plane => K::Plane,
            Self::Normal | Self::Direction => K::Direction,
        }
    }

    /// **Whether a flip of the pose reverses what this role reads of it**;
    /// `None` for a point, which has no sense ([`RoleRead::flip_reverses`]).
    #[must_use]
    pub fn flip_reverses(self) -> Option<bool> {
        match self {
            Self::Normal
            | Self::Direction
            | Self::Y
            | Self::Z
            | Self::Xy
            | Self::Zx
            | Self::Axis
            | Self::Plane
            | Self::Line => Some(true),
            Self::X | Self::Yz => Some(false),
            Self::Origin | Self::Point => None,
        }
    }

    /// The role as a reader says it: `x axis`, `xy plane`.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "x axis",
            Self::Y => "y axis",
            Self::Z => "z axis",
            Self::Origin => "origin",
            Self::Xy => "xy plane",
            Self::Yz => "yz plane",
            Self::Zx => "zx plane",
            Self::Normal => "normal",
            Self::Direction => "direction",
            Self::Axis => "axis",
            Self::Point => "point",
            Self::Plane => "plane",
            Self::Line => "line",
        }
    }

    /// **The frame axis normal to this coordinate plane**: `z` for `xy`,
    /// `x` for `yz`, `y` for `zx` — the axis a frame's coordinate plane
    /// is read about ([`Self::read`]), and the one it stands off along.
    /// `None` for a role that is no coordinate plane.
    #[must_use]
    pub fn normal_axis(self) -> Option<Self> {
        match self {
            Self::Xy => Some(Self::Z),
            Self::Yz => Some(Self::X),
            Self::Zx => Some(Self::Y),
            Self::X
            | Self::Y
            | Self::Z
            | Self::Origin
            | Self::Normal
            | Self::Direction
            | Self::Axis
            | Self::Point
            | Self::Plane
            | Self::Line => None,
        }
    }

    /// **`value` read through this role**, `None` where its kind offers
    /// no such role (a read the door refuses).
    #[must_use]
    pub fn read<T: Real>(self, value: &PoseValue<T>) -> Option<PoseValue<T>> {
        Some(match (value, self) {
            (PoseValue::Frame(f), Self::X | Self::Y | Self::Z) => {
                PoseValue::axis_through(f.origin(), Self::frame_axis(f, self))
            }
            (PoseValue::Frame(f), Self::Origin) => PoseValue::Point {
                position: f.origin(),
            },
            (PoseValue::Frame(f), Self::Xy | Self::Yz | Self::Zx) => {
                PoseValue::plane_through(f.origin(), Self::frame_axis(f, self.normal_axis()?))
            }
            (PoseValue::Plane { normal: dir, .. }, Self::Normal) => {
                PoseValue::Direction { dir: *dir }
            }
            (PoseValue::Axis(line), Self::Direction) => PoseValue::Direction { dir: line.dir },
            (PoseValue::Pivot { point, dir }, Self::Axis) => PoseValue::axis_through(*point, *dir),
            (PoseValue::Pivot { point, .. }, Self::Point) => PoseValue::Point { position: *point },
            (PoseValue::Flag(flag), Self::Plane) => {
                PoseValue::plane_through(flag.line().foot(), flag.normal())
            }
            (PoseValue::Flag(flag), Self::Line) => PoseValue::Axis(flag.line()),
            _ => return None,
        })
    }

    /// A frame's axis direction for an axis role.
    fn frame_axis<T: Real>(f: &RigidMotion<T>, axis: Self) -> UnitVec3<T> {
        match axis {
            Self::X => f.u(),
            Self::Y => f.v(),
            _ => f.w(),
        }
    }
}

impl core::fmt::Display for PoseRole {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.label())
    }
}

/// **A read of a pose, through the role it is read through where it
/// reads a finer pose at a coarser seat** (D10; VR4). A plain read
/// carries no role, and is serialized as the bare read; a read through
/// a role as `{"read": …, "role": …}`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RoleRead<R> {
    /// The variable read.
    pub read: R,
    /// The role it is read through, `None` for the pose itself.
    pub role: Option<PoseRole>,
}

impl<R> RoleRead<R> {
    /// A plain read of `read`.
    #[must_use]
    pub fn plain(read: impl Into<R>) -> Self {
        Self {
            read: read.into(),
            role: None,
        }
    }

    /// `read` read through `role`.
    #[must_use]
    pub fn through(read: impl Into<R>, role: PoseRole) -> Self {
        Self {
            read: read.into(),
            role: Some(role),
        }
    }

    /// This read in another form by an infallible `f`, its role kept.
    #[must_use]
    pub fn map<R2>(&self, f: impl FnOnce(&R) -> R2) -> RoleRead<R2> {
        RoleRead {
            read: f(&self.read),
            role: self.role,
        }
    }

    /// This read in another form, its role kept.
    ///
    /// # Errors
    ///
    /// `f`'s.
    pub fn try_map<R2, E>(&self, f: impl FnOnce(&R) -> Result<R2, E>) -> Result<RoleRead<R2>, E> {
        Ok(RoleRead {
            read: f(&self.read)?,
            role: self.role,
        })
    }

    /// **What the read's variable may be, at a seat admitting
    /// `admits`**: the seat's own kinds read plainly, or through a role,
    /// the kind that offers it.
    #[must_use]
    pub fn admits(&self, admits: crate::SlotKind) -> crate::SlotKind {
        self.role
            .map_or(admits, |role| crate::SlotKind::Is(role.of()))
    }
}

impl<R> RoleRead<R> {
    /// **Whether a flip of the pose read reverses what this read reads**
    /// (D10 `[placement.mates]`): read plainly, or through a plane's
    /// normal, an axis's direction or a pivot's axis, a flip reverses
    /// the pose. A flag's flip keeps its side, so it reverses its plane
    /// and its line. A frame's flip is a half-turn about its own x, so it
    /// reverses the frame's y and z axes and its xy and zx planes, and
    /// keeps its x axis and yz plane. `None` for a frame's origin or a
    /// pivot's point, a point with no sense. The one rule
    /// [`crate::mate::flipped`], a sensed mate's side
    /// ([`crate::mate::reversed_side`]) and the mate's equated poses read.
    #[must_use]
    pub fn flip_reverses(&self) -> Option<bool> {
        self.role.map_or(Some(true), PoseRole::flip_reverses)
    }

    /// **The read of a kept pose seen through this one** (D10
    /// `[placement.mates]`): where `self` reads a pose that keeps `kept`
    /// (a slide, spin, flip or carriage of it), what `self` reads is
    /// `kept`'s read through `kept`'s own role, or, where `kept` is read
    /// plainly, through `self`'s. A role read of a role read is a plane's
    /// normal or an axis's direction of a frame's, a flag's or a pivot's
    /// plane or axis, whose sense is that plane's or axis's.
    #[must_use]
    pub fn through_kept<S: Clone>(&self, kept: &RoleRead<S>) -> RoleRead<S> {
        RoleRead {
            read: kept.read.clone(),
            role: kept.role.or(self.role),
        }
    }
}

impl<R: core::fmt::Debug> core::fmt::Debug for RoleRead<R> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // A plain read dumps as the bare read, as it serializes.
        let Self { read, role } = self;
        match role {
            None => read.fmt(f),
            Some(role) => f
                .debug_struct("RoleRead")
                .field("read", read)
                .field("role", role)
                .finish(),
        }
    }
}

impl From<crate::VarId> for RoleRead<crate::VarId> {
    fn from(read: crate::VarId) -> Self {
        Self::plain(read)
    }
}

impl From<crate::Operand> for RoleRead<crate::Operand> {
    fn from(read: crate::Operand) -> Self {
        Self::plain(read)
    }
}

impl From<crate::VarId> for RoleRead<crate::Operand> {
    fn from(var: crate::VarId) -> Self {
        Self::plain(var)
    }
}

impl From<crate::RecipeNodeId> for RoleRead<crate::Operand> {
    fn from(node: crate::RecipeNodeId) -> Self {
        Self::plain(node)
    }
}

impl<R: serde::Serialize> serde::Serialize for RoleRead<R> {
    fn serialize<Z: serde::Serializer>(&self, ser: Z) -> Result<Z::Ok, Z::Error> {
        use serde::ser::SerializeStruct as _;
        let Some(role) = self.role else {
            return self.read.serialize(ser);
        };
        let mut st = ser.serialize_struct("RoleRead", 2)?;
        st.serialize_field("read", &self.read)?;
        st.serialize_field("role", &role)?;
        st.end()
    }
}

impl<'de, R: serde::Deserialize<'de>> serde::Deserialize<'de> for RoleRead<R> {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use crate::operand::{Prepended, Spelled};
        use serde::de::value::MapAccessDeserializer;
        use serde::de::{Error as _, MapAccess, Visitor};

        /// Told apart by the first key, in one forward pass: a map whose
        /// first key is `read` or `role` is the read through its role,
        /// and anything else is the bare read, handed on whole.
        struct Either<R>(core::marker::PhantomData<R>);

        impl<'de, R: serde::Deserialize<'de>> Visitor<'de> for Either<R> {
            type Value = RoleRead<R>;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("a read, or a read through its role (`{\"read\": …, \"role\": …}`)")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                R::deserialize(Spelled::<E>(v, core::marker::PhantomData)).map(RoleRead::plain)
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let first = map.next_key::<String>()?;
                if !matches!(first.as_deref(), Some("read" | "role")) {
                    let rest = Prepended { first, rest: map };
                    return R::deserialize(MapAccessDeserializer::new(rest)).map(RoleRead::plain);
                }
                let (mut read, mut role) = (None, None);
                let mut next = first;
                while let Some(k) = next {
                    match k.as_str() {
                        "read" if read.is_none() => read = Some(map.next_value::<R>()?),
                        "role" if role.is_none() => role = Some(map.next_value::<PoseRole>()?),
                        "read" | "role" => return Err(A::Error::duplicate_field("read or role")),
                        other => return Err(A::Error::unknown_field(other, &["read", "role"])),
                    }
                    next = map.next_key::<String>()?;
                }
                let read = read.ok_or_else(|| A::Error::missing_field("read"))?;
                let role = role.ok_or_else(|| A::Error::missing_field("role"))?;
                Ok(RoleRead::through(read, role))
            }
        }

        de.deserialize_any(Either(core::marker::PhantomData))
    }
}

/// **Which read of a pose definition** an error or a walk addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PoseRead {
    /// The face of a definition read off a face.
    Face,
    /// [`PoseDef::Flag`]'s edge.
    Edge,
    /// [`PoseDef::PivotAt`]'s vertex.
    Vertex,
    /// The geometry a read off geometry reads.
    Of,
    /// [`PoseDef::Through`]'s axis.
    Axis,
    /// [`PoseDef::Through`]'s point.
    Point,
    /// What a move, a flip or a carried pose moves, and a cut cuts.
    Pose,
    /// The pose a [`PoseDef::Cut`] cuts by.
    By,
    /// [`PoseDef::Slide`]'s direction.
    Along,
    /// [`PoseDef::Spin`]'s axis.
    About,
    /// The copies a [`PoseDef::Carried`] pose is carried by.
    Copy,
}

impl PoseRead {
    /// The read as a reader says it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Face => "face",
            Self::Edge => "edge",
            Self::Vertex => "vertex",
            Self::Of => "source",
            Self::Axis => "axis",
            Self::Point => "point",
            Self::Pose => "pose",
            Self::By => "cutting pose",
            Self::Along => "direction",
            Self::About => "axis",
            Self::Copy => "copy",
        }
    }
}

/// **Which scalar of a pose definition**: a slide's length or a spin's
/// angle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PoseSlot {
    /// [`PoseDef::Slide`]'s length.
    Slide,
    /// [`PoseDef::Spin`]'s angle.
    Spin,
}

impl PoseSlot {
    /// The dimension the slot is read at.
    #[must_use]
    pub fn dimension(self) -> crate::expr::Dimension {
        use crate::expr::Dimension;
        match self {
            Self::Slide => Dimension::Length,
            Self::Spin => Dimension::Angle,
        }
    }

    /// The slot as a reader says it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Slide => "slide",
            Self::Spin => "spin",
        }
    }
}

/// **The kinds a pose read admits beyond one** ([`crate::SlotKind::Pose`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PoseAdmits {
    /// A face or an edge: what an axis or a pivot is read off.
    Carrier,
    /// A face, an edge or a vertex: what a point is read off.
    Centre,
    /// Every pose but a point: what has a sense, so what a flip reads. A
    /// frame's is the half-turn about its x, a flag's the one that keeps
    /// its side; a mate's sense ([`crate::mate::Sensed`]) is held by a
    /// mate fixing one direction alone ([`crate::mate::holds_sense`]), a
    /// flag or a frame turned over being a flip on its side.
    Sensed,
    /// Every pose but a direction: what has a position to slide.
    Slid,
    /// A direction or an axis: what a slide is along.
    Heading,
    /// A plane, an axis, a pivot or a flag: what a cut cuts.
    Cut,
    /// A plane, an axis or a direction: what a cut cuts by.
    Cutter,
    /// Any pose: what a copy carries and a spin turns.
    Any,
}

impl PoseAdmits {
    /// The kinds admitted, in the order a reader lists them.
    #[must_use]
    pub const fn kinds(self) -> &'static [crate::VarKind] {
        use crate::VarKind as K;
        match self {
            Self::Carrier => &[K::Face, K::Edge],
            Self::Centre => &[K::Face, K::Edge, K::Vertex],
            Self::Sensed => &[K::Direction, K::Axis, K::Plane, K::Pivot, K::Flag, K::Frame],
            Self::Slid => &[K::Point, K::Axis, K::Plane, K::Pivot, K::Flag, K::Frame],
            Self::Heading => &[K::Direction, K::Axis],
            Self::Cut => &CUT,
            Self::Cutter => &CUTTER,
            Self::Any => &POSES,
        }
    }
}

/// **What is wrong with a pose definition's shape**, decided at the
/// doors from the kinds it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PoseFault {
    /// A read of a kind the read does not admit.
    ReadKind {
        /// The read.
        read: PoseRead,
        /// The kind it reads.
        found: crate::VarKind,
        /// What it admits.
        expected: crate::SlotKind,
    },
    /// A cut of a pair that determines no finer pose ([`cut_kind`]).
    NoCut {
        /// The kind cut.
        pose: crate::VarKind,
        /// The kind it is cut by.
        by: crate::VarKind,
    },
    /// A flip of a flip: the pose itself, said a second way. The edit
    /// door normalises one; a file holding one refuses at load.
    DoubleFlip,
    /// A read through a role its pose's kind does not offer, or whose
    /// projection the read does not admit.
    Role {
        /// The read.
        read: PoseRead,
        /// The role it reads through.
        role: PoseRole,
        /// The kind of the pose it reads.
        found: crate::VarKind,
        /// What the read admits.
        expected: crate::SlotKind,
    },
    /// A read or a scalar the document's mint log does not hold (a
    /// file's fault, never a door's).
    Unminted {
        /// The variable read.
        var: crate::VarId,
    },
    /// A scalar of another dimension than its slot's.
    ScalarKind {
        /// The slot.
        slot: PoseSlot,
        /// The kind it holds.
        found: crate::VarKind,
    },
    /// A move, a flip or a carried pose stored at another kind than the
    /// pose it reads.
    Kind {
        /// The kind stored.
        stored: crate::VarKind,
        /// The kind its read defines.
        defined: crate::VarKind,
    },
    /// The definition reaches itself through the poses it reads.
    Cycle,
    /// A carried pose's copy is no placement's output: only a
    /// placement's copies carry a pose.
    NotACopy {
        /// The variable read as the copy.
        var: crate::VarId,
    },
}

impl PoseFault {
    /// The edit that writes this pose as a door stores it, where the
    /// fault names one of its own; `None` where the read's kinds are
    /// the way through.
    pub(crate) fn own_recourse(&self) -> Option<&'static str> {
        match self {
            Self::DoubleFlip => Some(
                "read the unflipped pose instead, through the role the inner flip reads it \
                 through if it reads one",
            ),
            Self::NoCut { pose, .. } => Some(match pose {
                crate::VarKind::Axis => {
                    "cut it by a plane, or by a direction across it: a plane's normal, or an \
                     axis's direction"
                }
                crate::VarKind::Pivot => {
                    "cut it by a direction across its axis: a plane's normal, or an axis's \
                     direction"
                }
                _ => "cut it by a plane or an axis",
            }),
            _ => None,
        }
    }
}

impl crate::Say for PoseFault {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::ReadKind {
                read,
                found,
                expected,
            } => write!(
                f,
                "its {} reads {} {found}, where {expected} is read",
                read.label(),
                crate::sentence::article(&found.to_string())
            ),
            Self::NoCut { pose, by } => write!(
                f,
                "it cuts {} {pose} by {} {by}, which determines no finer pose",
                crate::sentence::article(&pose.to_string()),
                crate::sentence::article(&by.to_string())
            ),
            Self::DoubleFlip => f.write_str("it flips a flip, which is the unflipped pose"),
            Self::Unminted { var } => crate::say!(
                f,
                "it reads ",
                by.said_var(*var),
                ", which the document's mint log does not hold"
            ),
            Self::ScalarKind { slot, found } => write!(
                f,
                "its {} holds {} {found}, where {} {} is read",
                slot.label(),
                crate::sentence::article(&found.to_string()),
                crate::sentence::article(&slot.dimension().to_string()),
                slot.dimension()
            ),
            Self::Kind { stored, defined } => write!(
                f,
                "it is stored as {} {stored} and reads {} {defined}",
                crate::sentence::article(&stored.to_string()),
                crate::sentence::article(&defined.to_string())
            ),
            Self::Cycle => f.write_str("it reaches itself through the poses it reads"),
            Self::NotACopy { var } => crate::say!(
                f,
                "it carries its pose by ",
                by.said_var(*var),
                ", which is no placement's copies"
            ),
            Self::Role {
                read,
                role,
                found,
                expected,
            } if *found != role.of() => write!(
                f,
                "its {} reads {} {found} through its {role}, which only {} {} offers (a frame \
                 its axes, origin and planes; a plane its normal; an axis its direction; a \
                 pivot its axis and point; a flag its plane and line); {expected} is read there",
                read.label(),
                crate::sentence::article(&found.to_string()),
                crate::sentence::article(&role.of().to_string()),
                role.of()
            ),
            Self::Role {
                read,
                role,
                found,
                expected,
            } => write!(
                f,
                "its {} reads {} {found}'s {role}, which is {} {}, where {expected} is read",
                read.label(),
                crate::sentence::article(&found.to_string()),
                crate::sentence::article(&role.kind().to_string()),
                role.kind()
            ),
        }
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for PoseFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl<R, S> PoseDef<R, S> {
    /// **The kind this definition defines whatever it reads**, `None` for
    /// one whose kind follows from its reads' ([`Self::kind_over`]): a
    /// move, a flip, a carried pose and a cut.
    #[must_use]
    pub fn kind(&self) -> Option<crate::VarKind> {
        use crate::VarKind as K;
        Some(match self {
            Self::Plane { .. } => K::Plane,
            Self::Axis { .. } => K::Axis,
            Self::Flag { .. } => K::Flag,
            Self::Pivot { .. } | Self::PivotAt { .. } => K::Pivot,
            Self::Point { .. } => K::Point,
            Self::Through { .. } | Self::FaceChart { .. } => K::Frame,
            Self::Slide { .. }
            | Self::Spin { .. }
            | Self::Flip { .. }
            | Self::Carried { .. }
            | Self::Cut { .. } => return None,
        })
    }

    /// **The kind this definition defines over what it reads**, `read`
    /// answering a read's own kind: its own ([`Self::kind`]), the kind of
    /// the read a move, a flip or a carried pose keeps, or what a cut's
    /// two make ([`cut_kind`]). `None` where a read has none, or the cut's
    /// two make nothing.
    pub fn kind_over(&self, read: impl Fn(&R) -> Option<crate::VarKind>) -> Option<crate::VarKind> {
        let of = |r: &RoleRead<R>| kind_through(r, &read);
        match self {
            Self::Cut { pose, by } => cut_kind(of(pose)?, of(by)?),
            _ => self.kind().or_else(|| of(self.kept()?)),
        }
    }

    /// **The read whose kind this definition's is**, for a move, a flip
    /// and a carried pose; `None` for an arm that states its kind.
    #[must_use]
    pub fn kept(&self) -> Option<&RoleRead<R>> {
        match self {
            Self::Slide { pose, .. }
            | Self::Spin { pose, .. }
            | Self::Flip { pose }
            | Self::Carried { pose, .. } => Some(pose),
            Self::Plane { .. }
            | Self::Axis { .. }
            | Self::Point { .. }
            | Self::Flag { .. }
            | Self::Cut { .. }
            | Self::Pivot { .. }
            | Self::PivotAt { .. }
            | Self::Through { .. }
            | Self::FaceChart { .. } => None,
        }
    }

    /// **The reads whose flips each turn over what `read` reads of this
    /// definition** (D10 `[placement.mates]`), so an even number of them
    /// turned over leaves it as it is: the read a move, a flip or a
    /// carried pose keeps, under `read`'s role
    /// ([`RoleRead::through_kept`]), the axis a frame is built through,
    /// and the pose a cut holds whole. Empty for a definition read off
    /// geometry, and for a part of a frame that no flip beneath it turns.
    ///
    /// A cut's line runs along the cross of its two planes' normals, so a
    /// flip of either reverses it, and its pivot or its flag is turned
    /// over by the pose cut alone: a flag by a plane flipped is another
    /// flag, on the line's other side. A frame cut from a flag has its `z`
    /// off the flag's plane and its `x` off its line, and its `y` is `z ×
    /// x`, turned over where one of the two is. Taken with a direction, an
    /// axis gives its flag the line and a pivot its frame the `z`, and the
    /// direction gives the plane and the `x`. `kind` answers a read's own
    /// kind, which says which cut it is.
    #[must_use]
    pub fn sensed_through(
        &self,
        read: &RoleRead<R>,
        kind: impl Fn(&R) -> Option<crate::VarKind>,
    ) -> Vec<RoleRead<R>>
    where
        R: Clone,
    {
        use PoseRole as P;
        match self {
            Self::Cut { pose, by } => {
                let of = |read: &RoleRead<R>| kind_through(read, &kind);
                let part = |role| RoleRead::through(pose.read.clone(), role);
                // What turns a frame's `z` over, and its `x`.
                let axes = |z: RoleRead<R>, x: RoleRead<R>| match read.role {
                    Some(P::Z | P::Xy) => vec![z],
                    Some(P::X | P::Yz) => vec![x],
                    Some(P::Y | P::Zx) => vec![z, x],
                    _ => vec![pose.clone()],
                };
                match of(pose).zip(of(by)).and_then(|(pose, by)| cut_of(pose, by)) {
                    Some(CutOf::AxisByDirection) => match read.role {
                        Some(P::Plane) => vec![by.clone()],
                        _ => vec![pose.clone()],
                    },
                    Some(CutOf::PivotByDirection) => axes(part(P::Axis), by.clone()),
                    Some(CutOf::FlagByPlane | CutOf::FlagByAxis) => {
                        axes(part(P::Plane), part(P::Line))
                    }
                    Some(CutOf::PlaneByPlane) if read.role == Some(P::Line) => {
                        vec![pose.clone(), by.clone()]
                    }
                    Some(CutOf::PlaneByPlane | CutOf::PlaneByAxis | CutOf::AxisByPlane) | None => {
                        vec![pose.clone()]
                    }
                }
            }
            // `x` runs towards the point, and `y` is `z × x`.
            Self::Through { axis, .. } => match read.flip_reverses() {
                Some(true) => vec![axis.clone()],
                Some(false) | None => Vec::new(),
            },
            _ => self
                .kept()
                .map(|kept| read.through_kept(kept))
                .into_iter()
                .collect(),
        }
    }

    /// **Its reads, each with the role it reads through and the kind it
    /// admits**, in field order.
    #[must_use]
    pub fn reads(&self) -> Vec<(PoseRead, &R, Option<PoseRole>, crate::SlotKind)> {
        use crate::SlotKind::{Is, Pose};
        use crate::VarKind as K;
        fn at<R>(
            read: PoseRead,
            r: &RoleRead<R>,
            admits: crate::SlotKind,
        ) -> (PoseRead, &R, Option<PoseRole>, crate::SlotKind) {
            (read, &r.read, r.role, admits)
        }
        match self {
            Self::Plane { face } => vec![(PoseRead::Face, face, None, Is(K::Face))],
            Self::Axis { of } => vec![(PoseRead::Of, of, None, Pose(PoseAdmits::Carrier))],
            Self::Point { of } => vec![(PoseRead::Of, of, None, Pose(PoseAdmits::Centre))],
            Self::Flag { face, edge } => vec![
                (PoseRead::Face, face, None, Is(K::Face)),
                (PoseRead::Edge, edge, None, Is(K::Edge)),
            ],
            Self::Cut { pose, by } => vec![
                at(PoseRead::Pose, pose, Pose(PoseAdmits::Cut)),
                at(PoseRead::By, by, Pose(PoseAdmits::Cutter)),
            ],
            Self::Pivot { of } => vec![(PoseRead::Of, of, None, Pose(PoseAdmits::Carrier))],
            Self::PivotAt { face, vertex } => vec![
                (PoseRead::Face, face, None, Is(K::Face)),
                (PoseRead::Vertex, vertex, None, Is(K::Vertex)),
            ],
            Self::Slide { pose, along, .. } => vec![
                at(PoseRead::Pose, pose, Pose(PoseAdmits::Slid)),
                at(PoseRead::Along, along, Pose(PoseAdmits::Heading)),
            ],
            Self::Spin { pose, about, .. } => vec![
                at(PoseRead::Pose, pose, Pose(PoseAdmits::Any)),
                at(PoseRead::About, about, Is(K::Axis)),
            ],
            Self::Through { axis, point } => vec![
                at(PoseRead::Axis, axis, Is(K::Axis)),
                at(PoseRead::Point, point, Is(K::Point)),
            ],
            Self::Flip { pose } => vec![at(PoseRead::Pose, pose, Pose(PoseAdmits::Sensed))],
            Self::Carried { copy, pose } => vec![
                (PoseRead::Copy, copy, None, crate::SlotKind::Placeable),
                at(PoseRead::Pose, pose, Pose(PoseAdmits::Any)),
            ],
            Self::FaceChart { face, .. } => vec![(PoseRead::Face, face, None, Is(K::Face))],
        }
    }

    /// **Its scalars, each with its slot**, in field order.
    #[must_use]
    pub fn scalars(&self) -> Vec<(PoseSlot, &S)> {
        match self {
            Self::Slide { by, .. } => vec![(PoseSlot::Slide, by)],
            Self::Spin { by, .. } => vec![(PoseSlot::Spin, by)],
            Self::FaceChart {
                spin,
                slides: [a, b],
                ..
            } => vec![
                (PoseSlot::Spin, spin),
                (PoseSlot::Slide, a),
                (PoseSlot::Slide, b),
            ],
            Self::Plane { .. }
            | Self::Axis { .. }
            | Self::Point { .. }
            | Self::Flag { .. }
            | Self::Cut { .. }
            | Self::Pivot { .. }
            | Self::PivotAt { .. }
            | Self::Through { .. }
            | Self::Flip { .. }
            | Self::Carried { .. } => Vec::new(),
        }
    }

    /// **This definition in another form**: every read rewritten by
    /// `read` (handed its role in the definition), every scalar by
    /// `scalar` (handed its slot), in field order; each read's
    /// projection role is kept.
    ///
    /// # Errors
    ///
    /// The first refusal of either.
    pub fn try_map<R2, S2, E>(
        &self,
        read: &mut impl FnMut(PoseRead, &R) -> Result<R2, E>,
        scalar: &mut impl FnMut(PoseSlot, &S) -> Result<S2, E>,
    ) -> Result<PoseDef<R2, S2>, E> {
        fn at<R, R2, E>(
            read: &mut impl FnMut(PoseRead, &R) -> Result<R2, E>,
            which: PoseRead,
            r: &RoleRead<R>,
        ) -> Result<RoleRead<R2>, E> {
            r.try_map(|r| read(which, r))
        }
        Ok(match self {
            Self::Plane { face } => PoseDef::Plane {
                face: read(PoseRead::Face, face)?,
            },
            Self::Axis { of } => PoseDef::Axis {
                of: read(PoseRead::Of, of)?,
            },
            Self::Point { of } => PoseDef::Point {
                of: read(PoseRead::Of, of)?,
            },
            Self::Flag { face, edge } => PoseDef::Flag {
                face: read(PoseRead::Face, face)?,
                edge: read(PoseRead::Edge, edge)?,
            },
            Self::Cut { pose, by } => PoseDef::Cut {
                pose: at(read, PoseRead::Pose, pose)?,
                by: at(read, PoseRead::By, by)?,
            },
            Self::Pivot { of } => PoseDef::Pivot {
                of: read(PoseRead::Of, of)?,
            },
            Self::PivotAt { face, vertex } => PoseDef::PivotAt {
                face: read(PoseRead::Face, face)?,
                vertex: read(PoseRead::Vertex, vertex)?,
            },
            Self::Slide { pose, along, by } => PoseDef::Slide {
                pose: at(read, PoseRead::Pose, pose)?,
                along: at(read, PoseRead::Along, along)?,
                by: scalar(PoseSlot::Slide, by)?,
            },
            Self::Spin { pose, about, by } => PoseDef::Spin {
                pose: at(read, PoseRead::Pose, pose)?,
                about: at(read, PoseRead::About, about)?,
                by: scalar(PoseSlot::Spin, by)?,
            },
            Self::Through { axis, point } => PoseDef::Through {
                axis: at(read, PoseRead::Axis, axis)?,
                point: at(read, PoseRead::Point, point)?,
            },
            Self::Flip { pose } => PoseDef::Flip {
                pose: at(read, PoseRead::Pose, pose)?,
            },
            Self::Carried { copy, pose } => PoseDef::Carried {
                copy: read(PoseRead::Copy, copy)?,
                pose: at(read, PoseRead::Pose, pose)?,
            },
            Self::FaceChart {
                face,
                orient,
                spin,
                slides: [a, b],
            } => PoseDef::FaceChart {
                face: read(PoseRead::Face, face)?,
                orient: *orient,
                spin: scalar(PoseSlot::Spin, spin)?,
                slides: [scalar(PoseSlot::Slide, a)?, scalar(PoseSlot::Slide, b)?],
            },
        })
    }
}

impl PoseDef<crate::Operand, crate::Formula> {
    /// **The point at `(x, y, z)` in `frame`** (FORK-MOVE): the frame's
    /// origin slid along its x, then its y, then its z axis, each by its
    /// length, as an author would write it nested.
    #[must_use]
    pub fn point_in(frame: &crate::Operand, at: [crate::Formula; 3]) -> Self {
        let [x, y, z] = at;
        let slide = |pose: RoleRead<crate::Operand>, along, by| PoseDef::Slide {
            pose,
            along: RoleRead::through(frame.clone(), along),
            by,
        };
        let nested = |def: Self| RoleRead::plain(crate::Operand::Pose(Box::new(def)));
        let along_x = slide(
            RoleRead::through(frame.clone(), PoseRole::Origin),
            PoseRole::X,
            x,
        );
        let along_y = slide(nested(along_x), PoseRole::Y, y);
        slide(nested(along_y), PoseRole::Z, z)
    }
}

/// **A cut, by the kinds it is of** ([`cut_of`]). The kind it makes, the
/// words of its refusal and its arithmetic match on it, so a cut added to
/// the table has each or does not build. What a flip beneath it turns over
/// is read by role ([`PoseDef::sensed_through`]), and is its author's to
/// add.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutOf {
    /// A plane cut by a plane, a flag.
    PlaneByPlane,
    /// A plane cut by an axis, a pivot.
    PlaneByAxis,
    /// An axis cut by a plane, a pivot.
    AxisByPlane,
    /// A flag cut by a plane, a frame.
    FlagByPlane,
    /// A flag cut by an axis that is not parallel to its line, a frame.
    FlagByAxis,
    /// An axis taken with a direction across it, a flag.
    AxisByDirection,
    /// A pivot taken with a direction across its axis, a frame.
    PivotByDirection,
}

impl CutOf {
    /// The kind of the finer pose it makes.
    #[must_use]
    pub const fn kind(self) -> crate::VarKind {
        match self {
            Self::PlaneByPlane | Self::AxisByDirection => crate::VarKind::Flag,
            Self::PlaneByAxis | Self::AxisByPlane => crate::VarKind::Pivot,
            Self::FlagByPlane | Self::FlagByAxis | Self::PivotByDirection => crate::VarKind::Frame,
        }
    }

    /// **Whether the pose made is another where what cuts is turned over**: a
    /// flag's side, and which of two opposite turns a direction ends. Every
    /// other cut takes a point from the second pose alone.
    #[must_use]
    pub const fn reads_the_sense_of_by(self) -> bool {
        match self {
            Self::PlaneByPlane | Self::AxisByDirection | Self::PivotByDirection => true,
            Self::PlaneByAxis | Self::AxisByPlane | Self::FlagByPlane | Self::FlagByAxis => false,
        }
    }

    /// Whether it ends a turn by the way a direction points across an axis,
    /// so the turn is only as well known as the direction runs across.
    #[must_use]
    pub const fn is_by_a_direction(self) -> bool {
        matches!(self, Self::AxisByDirection | Self::PivotByDirection)
    }
}

/// `read`'s kind through its role, `kind` answering its variable's own.
fn kind_through<R>(
    read: &RoleRead<R>,
    kind: impl Fn(&R) -> Option<crate::VarKind>,
) -> Option<crate::VarKind> {
    match read.role {
        Some(role) => Some(role.kind()),
        None => kind(&read.read),
    }
}

/// **Which cut a `pose` cut by a `by` is**, `None` where the pair
/// determines no finer pose. The one table of cuts.
#[must_use]
pub const fn cut_of(pose: crate::VarKind, by: crate::VarKind) -> Option<CutOf> {
    use crate::VarKind as K;
    match (pose, by) {
        (K::Plane, K::Plane) => Some(CutOf::PlaneByPlane),
        (K::Plane, K::Axis) => Some(CutOf::PlaneByAxis),
        (K::Axis, K::Plane) => Some(CutOf::AxisByPlane),
        (K::Flag, K::Plane) => Some(CutOf::FlagByPlane),
        (K::Flag, K::Axis) => Some(CutOf::FlagByAxis),
        (K::Axis, K::Direction) => Some(CutOf::AxisByDirection),
        (K::Pivot, K::Direction) => Some(CutOf::PivotByDirection),
        _ => None,
    }
}

/// **What a `pose` cut by a `by` is** ([`PoseDef::Cut`]), read off the
/// two kinds: `None` where the pair determines no finer pose.
#[must_use]
pub const fn cut_kind(pose: crate::VarKind, by: crate::VarKind) -> Option<crate::VarKind> {
    match cut_of(pose, by) {
        Some(cut) => Some(cut.kind()),
        None => None,
    }
}

/// The `N` kinds of `among` that some cut cuts, or cuts by where
/// `cutters`: [`PoseAdmits::Cut`]'s and [`PoseAdmits::Cutter`]'s, read off
/// [`cut_of`]. A pair added to that table which changes how many there are
/// does not build.
const fn cut_admits<const N: usize>(cutters: bool) -> [crate::VarKind; N] {
    let among = POSES;
    let mut kinds = [crate::VarKind::Point; N];
    let (mut n, mut i) = (0, 0);
    while i < among.len() {
        let mut j = 0;
        while j < among.len() {
            let cut = match cutters {
                true => cut_of(among[j], among[i]),
                false => cut_of(among[i], among[j]),
            };
            if cut.is_some() {
                kinds[n] = among[i];
                n += 1;
                break;
            }
            j += 1;
        }
        i += 1;
    }
    assert!(n == N);
    kinds
}

/// Every kind of pose.
const POSES: [crate::VarKind; 7] = {
    use crate::VarKind as K;
    [
        K::Point,
        K::Direction,
        K::Axis,
        K::Plane,
        K::Pivot,
        K::Flag,
        K::Frame,
    ]
};

/// What a cut cuts, and what it cuts by.
const CUT: [crate::VarKind; 4] = cut_admits(false);
const CUTTER: [crate::VarKind; 3] = cut_admits(true);

/// **The kind a read through `role` reads, where `found` offers it and
/// `admits` admits it**; `None` otherwise: the one rule both doors
/// check a role read by.
#[must_use]
pub fn role_kind(
    found: crate::VarKind,
    role: PoseRole,
    admits: crate::SlotKind,
) -> Option<crate::VarKind> {
    let kind = role.kind();
    let admitted = match admits {
        crate::SlotKind::Is(is) => is == kind,
        crate::SlotKind::Pose(set) => set.kinds().contains(&kind),
        crate::SlotKind::Placeable
        | crate::SlotKind::Measured(_)
        | crate::SlotKind::Cleared
        | crate::SlotKind::Number => false,
    };
    (found == role.of() && admitted).then_some(kind)
}

/// **A carrier's kind**, surface or curve: what a pose read off
/// geometry found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Carrier {
    /// A face's carrier.
    Surface(geom::SurfaceKind),
    /// An edge's carrier.
    Curve(geom::CurveKind),
}

impl Carrier {
    /// **Whether a pose of `kind` is read off an entity on this
    /// carrier**: a plane off a planar face; an axis off a carrier of
    /// revolution other than a sphere, or off a line's or a centred
    /// curve's; a point off a carrier with one centre or apex; a pivot
    /// off one whose symmetry is the spin about its axis alone; a flag off
    /// a planar face beside another or beside a straight edge. The one
    /// table a pose's read refuses by ([`PoseReadFault`]).
    #[must_use]
    pub fn has(self, kind: crate::VarKind) -> bool {
        use crate::VarKind as K;
        use geom::{CurveKind as C, SurfaceKind as S};
        match kind {
            K::Plane => matches!(self, Self::Surface(S::Plane)),
            K::Axis => matches!(
                self,
                Self::Surface(
                    S::Cylinder
                        | S::EllipticCylinder
                        | S::Cone
                        | S::Spheroid
                        | S::Torus
                        | S::Spindle
                ) | Self::Curve(C::Line | C::Circle | C::Ellipse)
            ),
            K::Point => matches!(
                self,
                Self::Surface(S::Sphere | S::Spheroid | S::Torus | S::Spindle | S::Cone)
                    | Self::Curve(C::Circle | C::Ellipse)
            ),
            K::Pivot => matches!(
                self,
                Self::Surface(S::Cone | S::Spheroid | S::Torus | S::Spindle)
                    | Self::Curve(C::Circle)
            ),
            K::Flag => matches!(self, Self::Surface(S::Plane) | Self::Curve(C::Line)),
            _ => false,
        }
    }
}

impl core::fmt::Display for Carrier {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let name = match self {
            Self::Surface(kind) => kind.name(),
            Self::Curve(kind) => kind.name(),
        };
        write!(f, "{} {name}", crate::sentence::article(name))
    }
}

/// **Why a pose read off geometry found none**
/// ([`crate::NodeErrorKind::PoseRead`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoseReadFault {
    /// A face read as a plane lies on a curved carrier (DM1b).
    NotPlanar {
        /// The carrier the face has.
        carrier: geom::SurfaceKind,
    },
    /// The carrier has no axis: a plane, a sphere, a curve with no line
    /// or centre axis.
    NoAxis {
        /// The carrier found.
        carrier: Carrier,
    },
    /// The carrier has no centre: a plane, a cylinder, a straight edge.
    NoCentre {
        /// The carrier found.
        carrier: Carrier,
    },
    /// The carrier's symmetry is no spin about one axis through one
    /// point: a plane, a sphere, a cylinder, a straight edge, an ellipse.
    NoPivot {
        /// The carrier found.
        carrier: Carrier,
    },
    /// A flag's edge lies on a curved carrier.
    NotStraight {
        /// The carrier the edge has.
        carrier: geom::CurveKind,
    },
    /// A flag's edge, or a pivot's vertex, does not bound the face it is
    /// read with: it is another face's, or another body's.
    NotOfTheFace {
        /// The read that does not bound it.
        read: PoseRead,
    },
    /// A flag's face lies on both sides of its edge.
    BothSides,
    /// The entity resolved to a key its body could not read back.
    Readback {
        /// The kernel's refusal, unaltered.
        error: topo::readback::ReadbackError,
    },
}

impl PoseReadFault {
    /// **What an author does about it**, as the refusal's sentence ends:
    /// a cell that does not bound the face is answered by one that does,
    /// and any other by geometry whose carrier has the pose.
    #[must_use]
    pub fn recourse(&self) -> &'static str {
        match self {
            Self::NotOfTheFace {
                read: PoseRead::Vertex,
            } => "read a vertex of that face, off the same body the face is read off",
            Self::NotOfTheFace { .. } => {
                "read an edge of that face, off the same body the face is read off, or cut the \
                 face's plane by another face's"
            }
            Self::BothSides => {
                "read an edge with the face on one side of it alone, or cut the face's plane by \
                 a plane through this one"
            }
            Self::NotStraight { .. } => {
                "read a straight edge of the face, or cut the face's plane by another face's"
            }
            Self::NotPlanar { .. }
            | Self::NoAxis { .. }
            | Self::NoCentre { .. }
            | Self::NoPivot { .. }
            | Self::Readback { .. } => "read it off geometry whose carrier has one",
        }
    }
}

impl core::fmt::Display for PoseReadFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotPlanar { carrier } => write!(
                f,
                "the face lies on {} carrier, not a plane",
                Carrier::Surface(*carrier)
            ),
            Self::NoAxis { carrier } => write!(f, "{carrier} carrier has no axis"),
            Self::NoCentre { carrier } => write!(f, "{carrier} carrier has no centre"),
            Self::NoPivot { carrier } => write!(
                f,
                "{carrier} carrier has no one point on one axis (a circular edge, a cone and a \
                 torus do)"
            ),
            Self::NotStraight { carrier } => write!(
                f,
                "the edge lies on {} carrier, not a line",
                Carrier::Curve(*carrier)
            ),
            Self::NotOfTheFace { read } => {
                write!(f, "the {} does not bound the face", read.label())
            }
            Self::BothSides => f.write_str("the face lies on both sides of the edge"),
            Self::Readback { error } => {
                write!(
                    f,
                    "the entity resolved to a key its body could not read back: {error}"
                )
            }
        }
    }
}

/// **A construction that refuses its degenerate case**
/// ([`crate::NodeErrorKind::PoseDegenerate`]).
#[derive(Debug, Clone, PartialEq)]
pub enum PoseConstruction {
    /// [`PoseDef::Through`]: the point lies on the axis.
    Through,
    /// [`PoseDef::Cut`]: the two do not cross.
    Cut {
        /// Which cut.
        cut: CutOf,
    },
    /// A value's chart: a direction its least turn carries that the
    /// band cannot mint as a unit.
    Chart,
    /// [`PoseDef::FaceChart`]: the orientation puts the frame's `z`
    /// opposite the face's outward normal, within the band about the
    /// least turn's pole.
    FaceChartBackwards {
        /// The orientation written.
        orient: crate::Orientation,
        /// The orientation nearest it that puts the frame's `z` nearest
        /// the face's outward normal: the one to write.
        write: crate::Orientation,
    },
    /// [`PoseDef::FaceChart`]: no lever is formed for what the chart
    /// carries: its reach is not in hand
    /// ([`crate::mate::LeverRefusal::Carried`]); it, the slides and the
    /// face stand too far from the space's origin for the least turn to
    /// be decided over them ([`crate::mate::LeverRefusal::OutOfRange`]),
    /// or for its rounding under any orientation
    /// ([`crate::mate::LeverRefusal::PastRoundingReach`]); or they are
    /// smaller than the band can see
    /// ([`crate::mate::LeverRefusal::BelowZeroBand`]).
    FaceChartUnleverable {
        /// Why.
        refusal: Box<crate::mate::LeverRefusal>,
    },
    /// [`PoseDef::FaceChart`] read anywhere but bare in a profile's frame
    /// seat, where nothing it carries is levered.
    FaceChartUnseated,
}

impl crate::Say for PoseConstruction {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Through => {
                "the frame through an axis and a point has no x direction: the point lies on \
                 the axis. Recourse: read a point off the axis"
            }
            Self::Cut { cut } => match cut {
                CutOf::PlaneByAxis => {
                    "the axis runs along the plane, so it cuts it at no one point. Recourse: cut \
                     the plane by an axis that crosses it, or take the axis with the plane's \
                     normal, which ends the turn about it"
                }
                CutOf::AxisByPlane => {
                    "the axis runs along the plane, so the plane cuts it at no one point. \
                     Recourse: cut the axis by a plane that crosses it, or take it with the \
                     plane's normal, which ends the turn about it"
                }
                CutOf::FlagByPlane => {
                    "the flag's line runs along the plane, so the plane cuts it at no one point. \
                     Recourse: cut the flag by a plane that crosses its line"
                }
                CutOf::FlagByAxis => {
                    "the flag's line runs along the axis, so no one point of it is nearest the \
                     axis. Recourse: cut the flag by an axis that is not parallel to its line"
                }
                CutOf::AxisByDirection => {
                    "the direction runs along the axis, so it says nothing of the turn about it. \
                     Recourse: take the axis with a direction across it"
                }
                CutOf::PivotByDirection => {
                    "the direction runs along the pivot's axis, so it says nothing of the turn \
                     about it. Recourse: take the pivot with a direction across its axis"
                }
                CutOf::PlaneByPlane => {
                    "the planes are parallel, so neither cuts the other. Recourse: cut the plane \
                     by one that crosses it"
                }
            },
            Self::Chart => {
                "a value's chart cannot mint the direction its least turn carries as a unit. \
                 Recourse: read the mate's poses off geometry whose directions are unit"
            }
            Self::FaceChartBackwards { orient, write } => {
                return write!(
                    f,
                    "the face's chart's orientation ({orient}) puts the frame's z opposite the \
                     face's outward normal, where no least turn is decided. Recourse: write the \
                     orientation {write}"
                );
            }
            Self::FaceChartUnleverable { refusal } => {
                return say!(
                    f,
                    "the face's chart's turn cannot be levered over what it carries: ",
                    Said(&refusal, by)
                );
            }
            Self::FaceChartUnseated => {
                "a face's chart stands in a profile's frame seat alone, where what is drawn on it \
                 is carried over its own reach. Recourse: draw a profile on the chart itself, \
                 writing its spin and slides there, or read the face as a plane"
            }
        })
    }
}

/// Its sentence, each node said by tag.
impl core::fmt::Display for PoseConstruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::{PoseValue, pose_distance, pose_distance_sign};
    use geom_core::linalg::{Point3, UnitVec3, Vec3};
    use geom_core::predicate::{Band, Sign};

    /// **A pose built from any scale measures a LENGTH**: the same
    /// plane spelled at scale 1e6 answers the same distance.
    #[test]
    fn a_pose_built_at_any_scale_measures_a_length() {
        let band = Band::new(1e-6, 1e-3).expect("a well-ordered band");
        let p = Point3::new(3.0, 4.0, -2.0);
        let at = |v| PoseValue::Plane {
            normal: UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band)
                .expect("a vector with a length"),
            offset: 0.0,
        };
        assert_eq!(
            pose_distance(&at(Vec3::new(0.0, 0.0, 1e6)), p),
            pose_distance(&at(Vec3::new(0.0, 0.0, 1.0)), p)
        );
    }

    #[test]
    fn the_decided_door_partitions_on_the_band() {
        let band = Band::new(1e-6, 1e-3).expect("a well-ordered band");
        let up = UnitVec3::new(
            Vec3::new(0.0, 0.0, 1.0),
            topo::PoseQueryRead::UnitNorm,
            band,
        )
        .expect("a unit z");
        let origin = Point3::new(0.0, 0.0, 0.0);
        let plane = PoseValue::plane_through(origin, up);
        let axis = PoseValue::axis_through(origin, up);
        let point = PoseValue::Point { position: origin };
        let p = Point3::new(3.0, 4.0, -2.0);
        // SIGNED along a plane's normal, UNSIGNED to an axis or point.
        assert_eq!(pose_distance(&plane, p), Some(-2.0));
        assert_eq!(pose_distance(&axis, p), Some(5.0));
        assert!(pose_distance(&point, p).is_some_and(|d| (d - 29.0_f64.sqrt()).abs() < 1e-12));
        assert_eq!(pose_distance(&PoseValue::Direction { dir: up }, p), None);
        for pose in [&plane, &axis, &point] {
            let d = pose_distance(pose, p).expect("a pose with a position");
            let sign = |value| pose_distance_sign(pose, p, value, band).expect("a position");
            for dv in [0.0, 1e-7, -1e-7] {
                assert_eq!(sign(d - dv), Ok(Sign::Zero), "dv={dv}");
            }
            for dv in [5e-4, -5e-4, 2e-6, -2e-6] {
                assert!(sign(d - dv).is_err(), "dv={dv}");
            }
            for dv in [2e-3, 1.0] {
                assert_eq!(sign(d - dv), Ok(Sign::Positive), "dv={dv}");
                assert_eq!(sign(d + dv), Ok(Sign::Negative), "dv={dv}");
            }
        }
    }
}
