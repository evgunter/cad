//! **Whether the cut leaves a knife edge at a vertex** ([`knife_edge`];
//! `crates/topo/README.md`, `[topo.split-face]`): the wedge of material
//! between the split plane and a face, of angle zero there.
//!
//! It is the reading tier 3 makes of an edge
//! ([`geom_brep::classify_dihedral`]), taken across the edge the cut
//! leaves, which does not exist yet: at a vertex with a tangent plane,
//! along the line the two planes meet in; at a cone's apex, along a
//! ruling on the plane.
//!
//! # Which faces ask
//!
//! Only a cylinder or a cone with its material outside, the one kind of
//! face the split cuts that bends away from its material. A plane's
//! wedge with the cut is a corner wherever the plane is not in it, and a
//! convex wall the plane touches keeps all its material on one side.
//!
//! # Where there is an edge to read
//!
//! A cut leaves an edge in a sector where the sector's two bounds are read
//! on different sides of the plane, or where one of them lies on it. Where
//! both are read off it on one side, the plane leaves the face there: a
//! plane that leans off a hole's wall into the material touches the wall
//! at the vertex and leaves no edge on it, however thin the material
//! between them, and tier 3 then has none to read. A plane tangent to the
//! face is asked first, since between two bounds read off it on one side
//! the face can still touch it, along a ruling.
//!
//! # Which side, and how far
//!
//! Where the plane leans across the face, the thin wedge stands on one
//! side of it only: the side the face's outward normal points to, where
//! the plane goes under the face, into its material. On the other the
//! plane is out in the open, and the wedge is the rest of the straight
//! angle. The wedge's part of the face is the part on that side of the
//! plane, so a sector with no bound there leaves no such wedge, and the
//! face's run is read over the points known on it there (`Cut::run`).
//!
//! It is the plane that parts the points, and not the line the edge
//! leaves the vertex along. A hole's wall under a slanted rim has all of
//! itself past that line on one side, where the rim is tangent to it, and
//! the wedge is what stands between the rim and the cut, which both turn
//! off the line the same way.
//!
//! A tangency is acted on, so it is read from above, over the farthest
//! the face stands from the vertex; that bounds the run on either side,
//! so no side is asked where the plane does not lean. A corner is read
//! from below, over the points known on the face on the wedge's side.
//! Between the two it is undecided and refuses in band; where no point is
//! known to read the run at, it is unread
//! ([`SectorReading::KnifeEdgeUnread`]).
//!
//! At an apex the normal is constant along the ruling and the cone's
//! radius grows along it, so the reading from above is made at the
//! face's reach and the reading from below at a point known on the
//! ruling: the far end of an edge that runs along it, or, on a ruling the
//! cut makes, a point decided to lie in the face
//! ([`crate::face_reach::inside_on_ruling`]).

use geom_brep::{Dihedral, OutwardNormal, ReachBounds};
use geom_core::k_stats::straddle;
use geom_core::{Band, Decided, Lever, Margin, Point3, Sign, UnitVec3};

use super::parallel_face::SectorReach;
use super::{PlaneSide, SectorReading, SplitPlane};
use crate::body::Body;
use crate::live::Proven;
use crate::star::{Bound, Star, StarFace};
use crate::validate::decide;

/// The row a sector's bound is read on the thin wedge's side on.
const SIDE: &str = "split_knife_edge_side";

/// The row a point known on the face is read on the thin wedge's side on.
const POINT: &str = "split_knife_edge_point";

/// The row a wedge refuses on that reads a tangency at the points known
/// on the face and a corner at the face's reach.
const STRADDLE: &str = "split_knife_edge_straddle";

/// **Whether the cut leaves a knife edge at `star`'s vertex in sector
/// `k`** (module docs), whose face reaches `reach`. `sides` holds each
/// bound's side of the plane as it was read, before rule (a) moved any.
///
/// # Errors
///
/// [`SectorReading::Escalated`] where the wedge reads neither a corner
/// nor a tangency, or whether the sector or a point known on the face
/// stands on its side is in band;
/// [`SectorReading::KnifeEdgeUnread`] where no point known on the face
/// gives the run from below.
pub(super) fn knife_edge<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    (star, k): (&Star<T>, usize),
    reach: &SectorReach<T>,
    sides: &[PlaneSide],
    band: Band,
) -> Result<bool, SectorReading> {
    let face = body.proven_face(star.sectors[k].face);
    let wall = face.expect_described();
    let bends = matches!(
        wall,
        geom::Surface::Cylinder { .. } | geom::Surface::Cone { .. }
    );
    if !bends || face.sense().same_sense() {
        return Ok(false);
    }
    let bounds = [k, (k + 1) % star.bounds.len()];
    let cut = Cut {
        plane,
        surface: plane.surface(),
        wall,
        reach,
        sector: bounds.map(|j| (&star.bounds[j], sides[j])),
        band,
    };
    let vertex = body.resolve_vertex_point(star.vertex, Proven);
    match reach.at() {
        &StarFace::Tangent(normal) => cut.leaves_a_knife_along(
            normal,
            || UnitVec3::squared(plane.normal.get().cross(normal.vec())),
            vertex,
            Some(vertex),
        ),
        StarFace::Apex(apex) => {
            for j in bounds.into_iter().filter(|&j| sides[j] == PlaneSide::On) {
                let bound = &star.bounds[j];
                let ruling = bound.dir;
                let far = vertex + ruling.get() * reach.above().length();
                let normal = apex.normal_along(ruling.get());
                let known = if bound.real() {
                    let end = body.proven_half_edge_end(bound.he);
                    Some(body.resolve_vertex_point(end, Proven))
                } else {
                    let across = ruling.get().cross(normal.vec());
                    let face = star.sectors[k].face;
                    let on = (ruling.get(), across);
                    crate::face_reach::inside_on_ruling(body, face, star.vertex, on, band)
                };
                // A ruling's own refusal
                // stands whatever the other ruling reads: each is an edge
                // the cut would leave.
                if cut.leaves_a_knife_along(normal, || ruling, far, known)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}

/// The split plane at one sector's face.
struct Cut<'a, T: geom_core::Real> {
    plane: &'a SplitPlane<T>,
    surface: geom::Surface<T>,
    wall: &'a geom::Surface<T>,
    reach: &'a SectorReach<T>,
    /// The sector's bounds, each with its side of the plane.
    sector: [(&'a Bound<T>, PlaneSide); 2],
    band: Band,
}

impl<T: geom_brep::ScalarLanes> Cut<'_, T> {
    /// Whether the wedge along the edge the cut would leave is a
    /// tangency: read from above at `far`, and from below at `known`, a
    /// point of the face on that edge, where the face's outward normal is
    /// `normal` at both. `along` is the edge's direction, asked only once
    /// the plane is read to lean across the face.
    fn leaves_a_knife_along(
        &self,
        normal: OutwardNormal<T>,
        along: impl FnOnce() -> UnitVec3<T>,
        far: Point3<T>,
        known: Option<Point3<T>>,
    ) -> Result<bool, SectorReading> {
        let above = self.wedge(far, self.reach.above());
        if matches!(above, Ok((Dihedral::Tangent(_), _))) {
            return Ok(true);
        }
        let [(_, first), (_, second)] = self.sector;
        if first == second && first != PlaneSide::On {
            return Ok(false);
        }
        let (_, above) = above?;
        // The plane's normal on the side it goes under the face.
        let up = self.plane.normal.turned_toward(normal.vec());
        let facing = Margin::levered(up.get().dot(self.plane.normal.get()), self.reach.above());
        let thin = match self.side(facing)? {
            Sign::Negative => PlaneSide::Below,
            Sign::Zero | Sign::Positive => PlaneSide::Above,
        };
        if !self.extends_to(thin, up, normal)? {
            return Ok(false);
        }
        let at = known.ok_or(SectorReading::KnifeEdgeUnread)?;
        let run = self
            .run(up, at, along())?
            .ok_or(SectorReading::KnifeEdgeUnread)?;
        let (dihedral, below) = self.wedge(at, run)?;
        match dihedral {
            Dihedral::Corner(_) => Ok(false),
            Dihedral::Tangent(_) => {
                let read = |sign, margin| Decided { sign, margin };
                Err(SectorReading::Escalated(straddle(
                    STRADDLE,
                    read(Sign::Zero, below),
                    read(Sign::Positive, above),
                    self.band,
                )))
            }
        }
    }

    /// **How far the wedge's part of the face runs from the edge through
    /// `at` along `along`**, from below, over the points known on the face
    /// that stand off the plane on the side `up` points to: the run tier 3
    /// reads of an edge
    /// ([`crate::wedge_reach::WedgeReach::run_from_edge`]), for one that is
    /// not there yet. `None` where no point is known there.
    ///
    /// # Errors
    ///
    /// [`SectorReading::Escalated`] where a point's side is in band.
    fn run(
        &self,
        up: UnitVec3<T>,
        at: Point3<T>,
        along: UnitVec3<T>,
    ) -> Result<Option<Lever<T>>, SectorReading> {
        self.reach.region().known_run_from_line(at, along, |p| {
            decide(POINT, Margin::of((p - at).dot(up.get())), self.band)
                .map(|sign| sign == Sign::Positive)
                .map_err(SectorReading::Escalated)
        })
    }

    /// Whether the sector extends to the `thin` side of the plane, the one
    /// `up` points to: where one of its bounds is read there. Between two
    /// bounds on the plane it does where one leaves the other's tangent
    /// line that way, along the face: `normal` is the face's at the edge.
    fn extends_to(
        &self,
        thin: PlaneSide,
        up: UnitVec3<T>,
        normal: OutwardNormal<T>,
    ) -> Result<bool, SectorReading> {
        let [(first, a), (second, b)] = self.sector;
        if (a, b) != (PlaneSide::On, PlaneSide::On) {
            return Ok(a == thin || b == thin);
        }
        let (up, n) = (up.get(), normal.vec());
        let across = UnitVec3::squared(up - n * up.dot(n)).get();
        let leaves = |bound: &Bound<T>| {
            let margin = Margin::levered(bound.dir.get().dot(across), bound.support().lever());
            self.side(margin).map(|sign| sign == Sign::Positive)
        };
        Ok(leaves(first)? || leaves(second)?)
    }

    /// A reading of which side of the plane the wedge is on, or a bound.
    fn side(&self, margin: Margin<T>) -> Result<Sign, SectorReading> {
        decide(SIDE, margin, self.band).map_err(SectorReading::Escalated)
    }

    /// The plane against the face at `p`, over `run`.
    fn wedge(
        &self,
        p: Point3<T>,
        run: Lever<T>,
    ) -> Result<(Dihedral<T>, geom_core::MarginDiag), SectorReading> {
        let run = ReachBounds::exact(run);
        geom_brep::classify_dihedral_reported(&self.surface, self.wall, p, run, self.band)
            .map_err(|escalation| SectorReading::Escalated(escalation.diag()))
    }
}
