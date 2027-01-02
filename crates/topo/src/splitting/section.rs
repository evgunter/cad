//! Slicing (ch. 14 §14.9): the **plane-section query** — the section
//! polygons a splitting plane cuts through a body, WITHOUT
//! constructing the result solids. Near-free from the join machinery:
//! the polygons exist as completed null faces the moment
//! `splitconnect` finishes; slicing reads them off the scratch clone,
//! takes out of each outline the slits where a piece on one side
//! touches itself along the plane (`drop_slits`; the section's region
//! runs on across them), groups each hole with the outline around it by
//! the rule the finish nests holes with, and discards the clone (our functional pipeline never mutates the operand,
//! so the book's "delete the inserted vertices to restore S" step
//! vanishes). The first real sectioning feature.
//!
//! # A multi-solid body
//!
//! `plane_section` stops after the join — it shares the section-loop
//! reading (`section_loops`) with the finish, not the finish
//! itself — so a multi-solid body is sliced whole: every solid the
//! plane crosses contributes regions, and they all land in one
//! `regions` vec (no per-solid attribution). This is deliberate for a
//! read-only query; [`super::split`] on the same body splits it whole
//! too and sorts each side into solids.

use geom_core::{Decide, Point2, Point3, Real, Vec2, Vec3};

use super::join::SectionKind;
use super::section_loops::{self, NestFault, SenseFault};
use super::{KnifeEdge, SplitError, SplitPlane, SplitReduceError, split_scratch};
use crate::PlaneSide;
use crate::body::Body;
use crate::entity::{HalfEdgeKey, LoopKey};
use crate::live::{EdgeMember, NoCycle};
use geom_brep::props::chord_bulge;
use geom_core::Tol;

/// The lever every section refusal names: a section takes no
/// declarations, and its plane is the caller's.
const SECTION_PLANE_RECOURSE: &str = "move the section plane";

/// One section polygon: the closed boundary the plane cuts, by its
/// corners — as 3-D points and as in-plane `(u, v)` coordinates in the
/// section's frame — and by the edge from each corner to the next, on
/// its own carrier. An edge may be an arc (the bore through a brick
/// cuts a circle with two corners), so the corners alone need not
/// enclose the polygon's area; [`SectionPolygon::area`] reads it on the
/// edges. Only [`plane_section`] builds one, from one walk of the
/// section loop with its slits taken out (where a piece on one side
/// touches itself along an edge in the plane, straight or a conic
/// arc), so there is exactly one edge per corner and no corner is
/// visited twice.
#[derive(Clone, Debug)]
pub struct SectionPolygon<T: Real> {
    points: Vec<Point3<T>>,
    uv: Vec<Point2<T>>,
    edges: Vec<SectionEdge<T>>,
}

/// One edge of a [`SectionPolygon`], in the section's `(u, v)` frame.
/// Its ends are the polygon's corners.
#[derive(Clone, Copy, Debug)]
pub enum SectionEdge<T: Real> {
    /// A straight segment: the chord between its ends.
    Line,
    /// An arc of the conic `c(θ) = center + a·cos θ + b·sin θ`, run from
    /// `θ = start` to `θ = end` — `end < start` when it runs against its
    /// carrier's parameter. A circle's `a` and `b` are perpendicular,
    /// each of the radius's length; an ellipse's are its semi-axes. The
    /// conic is the section plane's own cut through a face, so it lies
    /// in the plane and its semi-axes chart without distortion.
    Arc {
        /// The conic's centre.
        center: Point2<T>,
        /// The conic's `θ = 0` semi-axis.
        a: Vec2<T>,
        /// The conic's `θ = π/2` semi-axis.
        b: Vec2<T>,
        /// The parameter at the edge's first end.
        start: T,
        /// The parameter at the edge's second end.
        end: T,
    },
}

impl<T: Real> SectionPolygon<T> {
    /// The corner points, in chain order (closed: the last connects to
    /// the first).
    pub fn points(&self) -> &[Point3<T>] {
        &self.points
    }

    /// The same corners in split-plane coordinates:
    /// `u = (p − origin)·u_ref`, `v = (p − origin)·v_ref`.
    pub fn uv(&self) -> &[Point2<T>] {
        &self.uv
    }

    /// The edges, one per corner: `edges()[i]` runs from corner `i` to
    /// corner `i + 1` (the last back to the first).
    pub fn edges(&self) -> &[SectionEdge<T>] {
        &self.edges
    }

    /// The signed area the polygon encloses in `(u, v)`: positive for
    /// an outline (counter-clockwise), negative for a hole. Exact on
    /// the carriers: the corners' shoelace, plus for each arc the
    /// segment between it and its chord, `(a × b)·(Δ − sin Δ)/2` for
    /// the signed span `Δ = end − start`.
    pub fn area(&self) -> T {
        let n = self.uv.len();
        let mut twice = T::zero();
        for (i, edge) in self.edges.iter().enumerate() {
            let (p, q) = (self.uv[i], self.uv[(i + 1) % n]);
            twice = twice + (p.x * q.y - q.x * p.y);
            if let SectionEdge::Arc {
                a, b, start, end, ..
            } = *edge
            {
                twice = twice + a.perp_dot(b) * chord_bulge(end - start);
            }
        }
        twice / (T::one() + T::one())
    }
}

/// One connected piece of a section: an outline and the holes inside
/// it. The outline winds counter-clockwise in `(u, v)`, each hole
/// clockwise, so the material lies to the left of every polygon.
#[derive(Clone, Debug)]
pub struct SectionRegion<T: Real> {
    /// The region's outer boundary.
    pub outline: SectionPolygon<T>,
    /// The holes the outline immediately encloses (an island inside a
    /// hole is a region of its own). A hole can touch the outline, or
    /// another hole, at a point where the solid is pinched.
    pub holes: Vec<SectionPolygon<T>>,
}

impl<T: Real> SectionRegion<T> {
    /// The region's area: its outline's, less its holes'.
    pub fn area(&self) -> T {
        self.holes
            .iter()
            .fold(self.outline.area(), |area, hole| area + hole.area())
    }
}

/// A plane section: the frame and the regions (empty when the plane
/// misses the body — a typed success, not an error).
#[derive(Clone, Debug)]
pub struct Section<T: Real> {
    /// The sectioning plane, as given.
    pub plane: SplitPlane<T>,
    /// The in-plane u axis (unit; derived from the first polygon's
    /// below loop by `section_loops::chord_u_ref` — deterministic data;
    /// zero polygons ⇒ `u_ref`/`v_ref` are `None`).
    pub u_ref: Option<Vec3<T>>,
    /// The in-plane v axis (`normal × u_ref`).
    pub v_ref: Option<Vec3<T>>,
    /// The section's regions, each outline and each region's holes in
    /// completion order.
    pub regions: Vec<SectionRegion<T>>,
}

/// Typed failure of [`plane_section`].
#[derive(Debug)]
pub enum SectionError<T: Real> {
    /// The reduce or join stage refused, exactly as it does for
    /// [`super::split`].
    Split(SplitError),
    /// The plane is tangent to a curved wall that bends away from its
    /// material ([`KnifeEdge`]): the wall touches the section along a
    /// line, a contact of zero width that a region list cannot state.
    /// The split refuses the same contact as the knife edge it would
    /// mint.
    KnifeEdge(KnifeEdge),
    /// Whether a section polygon is an outline or a hole cannot be
    /// read: which way it turns is not read (`unread`), or (`None`) it
    /// encloses nothing or carries an edge the winding does not read
    /// (`crate::loop_winding`).
    WindingUndecided {
        /// A corner of the polygon.
        corner: Point3<T>,
        /// Why its turn is not read, and how near.
        unread: Option<crate::LoopTurnUnread>,
    },
    /// An edge of the section runs along a spline or a spiric, which
    /// [`SectionEdge`] states no form of.
    EdgeUnstated {
        /// The corner the edge leaves.
        corner: Point3<T>,
    },
    /// A hole of the section no outline is decided to enclose
    /// ([`super::UnplacedHole`], `hole` a corner of it), as the split
    /// refuses it ([`super::SplitFinishError::UnplacedHole`]).
    UnplacedHole(super::UnplacedHole<Point3<T>>),
    /// Two outlines each read as enclosing the other around a hole
    /// (a kernel bug).
    NestingContradiction {
        /// A corner of the hole.
        corner: Point3<T>,
    },
}

impl<T: Real> From<SplitError> for SectionError<T> {
    fn from(e: SplitError) -> Self {
        match e.knife_edge() {
            Some(&knife) => Self::KnifeEdge(knife),
            None => Self::Split(e),
        }
    }
}

impl<T: Real> SectionError<T> {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Split(e) => write!(f, "{}", geom_brep::recourse::read_at(e, at)),
            Self::KnifeEdge(_) => write!(
                f,
                "the section plane is tangent to a curved face from inside the material, so \
                 the face only touches the section along a line. Recourse: move the section \
                 plane off the tangency"
            ),
            Self::WindingUndecided {
                unread: Some(unread),
                ..
            } => write!(f, "{}", unread.written(Some(SECTION_PLANE_RECOURSE), at)),
            Self::WindingUndecided { unread: None, .. } => write!(
                f,
                "whether a polygon of the section is an outline or a hole cannot be read: it \
                 has an edge whose winding the kernel does not read (spiric edges pinched near \
                 a torus's inner equator, or a spline edge whose area it cannot enclose), or \
                 is a single point or not drawn yet. Recourse: {SECTION_PLANE_RECOURSE}"
            ),
            Self::EdgeUnstated { .. } => write!(
                f,
                "an edge of the section runs along a spline or a torus's plane section, and a \
                 section polygon states only straight edges and arcs of circles and ellipses. \
                 Recourse: {SECTION_PLANE_RECOURSE}, or split the body, whose section faces \
                 have such edges"
            ),
            Self::UnplacedHole(hole) => {
                write!(f, "{}. Recourse: {SECTION_PLANE_RECOURSE}", hole.reason())
            }
            Self::NestingContradiction { .. } => write!(
                f,
                "two outlines of the section each read as enclosing the other around a hole. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
        }
    }
}

geom_brep::ended_by_write!([T: Real] SectionError<T>);

impl<T: Real> std::error::Error for SectionError<T> {}

/// Computes the section regions of `operand` against `plane` without
/// building the result bodies (module docs).
///
/// # Winding contract
///
/// Each polygon's role is read from its winding about the plane normal,
/// decided on its edges' own carriers (`section_loops::loop_sense`,
/// the reading `split` gives its section faces' senses): an outline
/// winds counter-clockwise in `(u, v)`, a hole clockwise. Each hole is
/// placed in the outline that immediately encloses it by the section
/// nesting rule (`section_loops::nest`), which `split` nests its
/// holed section faces with. A slit trace bounds no region and is not
/// read: its slit lies inside an outline.
///
/// # Frame semantics
///
/// `u_ref` is the normalized first chord of the first polygon's
/// below loop, or, when that loop has one corner (a whole section
/// conic), the first axis of the plane normal's own basis
/// (deterministic data either way); `v_ref = normal × u_ref`. Both are `None` iff `regions` is empty
/// (the plane misses the body — a typed success). `uv` coordinates
/// are `((p − origin)·u_ref, (p − origin)·v_ref)`.
///
/// # Errors
///
/// [`SectionError`]: [`SectionError::Split`] passes the reduce and join
/// stages' refusals through unchanged, save a curved wall's knife-edge
/// contact, which refuses as [`SectionError::KnifeEdge`] rather than
/// reporting a trace with the contact in it.
///
/// # Panics
///
/// On a torn scratch body, a kernel bug: the section's loops are the
/// join's own, on the clone it carved, so a record on their walk that
/// does not resolve is no refusal (`section_walk`, and the nesting's
/// reads of the same loops).
#[expect(
    clippy::disallowed_methods,
    reason = "a reporter into a centre-form format: the public `SectionEdge::Arc` states a conic arc by its centre and semi-axis vectors"
)]
pub fn plane_section<F: crate::FinishedBody>(
    operand: &F,
    plane: &SplitPlane<F::Scalar>,
    tol: Tol,
) -> Result<Section<F::Scalar>, SectionError<F::Scalar>>
where
    F::Scalar: geom_core::Decide,
{
    let band = geom_core::Band::linear(tol)
        .map_err(|e| SectionError::Split(SplitError::Reduce(SplitReduceError::from(e))))?;
    let (red, completed, _fragments) = split_scratch(operand, plane, tol)?;
    // The below loops are read, so the frame is the below section
    // face's: its outward normal, and `u_ref × v_ref` equals it.
    let below = section_loops::section_frame(plane.frame(), PlaneSide::Below);
    let normal = below.axis();

    let mut u_ref = None;
    let mut v_ref = None;
    let mut outlines = Vec::new();
    let mut holes = Vec::new();
    let walked = completed
        .iter()
        .filter_map(|section| match &section.kind {
            // A slit trace bounds no region: its slit lies inside an outline.
            SectionKind::Area { slit } => Some((section, slit)),
            SectionKind::Slit { .. } => None,
        })
        .map(|(section, slit)| {
            section_walk(&red.body, section.below_loop).map(|halves| (section, slit, halves))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let paired = closed_keels(
        &walked
            .iter()
            .map(|(_, _, h)| h.as_slice())
            .collect::<Vec<_>>(),
    );
    for (k, (section, slit, halves)) in walked.into_iter().enumerate() {
        // Two below loops that are one cycle of edges walked both ways
        // bound no area: the below side's material lies on both sides of
        // those edges, so its section runs on across them, as across a
        // slit ([`closed_keels`]).
        if paired[k] {
            continue;
        }
        // The caller's plane, which the frame is reported on: the below
        // loop's first chord, as the split's section face reads it.
        let u = *u_ref.get_or_insert_with(|| {
            let corners: Vec<_> = halves.iter().map(|h| h.corner).collect();
            section_loops::chord_u_ref(&red.body, section.below_loop, &corners, plane.normal)
        });
        let halves = drop_slits(halves, slit);
        let points: Vec<_> = halves.iter().map(|h| h.corner).collect();
        let v = *v_ref.get_or_insert_with(|| normal.cross(u));
        let corner = points[0];
        let outline = match section_loops::loop_sense(&red.body, section.below_loop, normal, band) {
            Ok(outline) => outline,
            Err(SenseFault::Undecided(unread)) => {
                return Err(SectionError::WindingUndecided { corner, unread });
            }
        };
        let chart = |w: Vec3<F::Scalar>| Vec2::new(w.dot(u), w.dot(v));
        let mut uv = Vec::with_capacity(halves.len());
        let mut edges = Vec::with_capacity(halves.len());
        for half in &halves {
            let c = chart(half.corner - plane.origin);
            uv.push(Point2::new(c.x, c.y));
            edges.push(match &half.carrier {
                HalfCarrier::Chord => SectionEdge::Line,
                HalfCarrier::Conic {
                    carrier,
                    start,
                    end,
                } => {
                    let conic = carrier
                        .conic()
                        .unwrap_or_else(|| unreachable!("a conic half's carrier is a conic"));
                    let c = chart(conic.centre().coordinates() - plane.origin);
                    // The semi-axis vectors, and the span in the principal
                    // anomaly: the parameter itself save on an ellipse
                    // held on its arc, where it is the anchor's anomaly on.
                    // A conjugate pair's cross would cancel off a vertex.
                    let ((u_p, v_p), (sa, sb)) = (conic.plane_basis(), conic.semi_axes());
                    let (s0, c0) = conic.principal_anomaly(F::Scalar::zero());
                    let turn = geom::Azimuth::of(s0, c0).near(F::Scalar::zero());
                    SectionEdge::Arc {
                        center: Point2::new(c.x, c.y),
                        a: chart(u_p * sa),
                        b: chart(v_p * sb),
                        start: *start + turn,
                        end: *end + turn,
                    }
                }
                HalfCarrier::Unread => {
                    return Err(SectionError::EdgeUnstated {
                        corner: half.corner,
                    });
                }
            });
        }
        let polygon = SectionPolygon { points, uv, edges };
        if outline {
            outlines.push((polygon, section.below_loop));
        } else {
            holes.push((polygon, section.below_loop));
        }
    }
    let nesting =
        section_loops::nest(&red.body, outlines, holes, below, band, None).map_err(|fault| {
            match fault {
                // `section_walk` resolved, on this body, every record the
                // nesting reads of these loops.
                NestFault::Torn(unresolved) => unreachable!(
                    "the section nesting read a torn scratch body ({unresolved}), over loops whose \
                 every record the section walk resolved on the same body"
                ),
                NestFault::Contradiction(hole) => SectionError::NestingContradiction {
                    corner: hole.points()[0],
                },
            }
        })?;
    if let Some(hole) = nesting.unplaced.first() {
        return Err(SectionError::UnplacedHole(super::UnplacedHole {
            hole: hole.points()[0],
            beside: None,
        }));
    }
    Ok(Section {
        plane: *plane,
        u_ref,
        v_ref,
        regions: nesting
            .regions
            .into_iter()
            .map(|(outline, holes)| SectionRegion { outline, holes })
            .collect(),
    })
}

/// **Which walked below loops are a closed keel's two sides**: two loops
/// whose halves are the same edges', each edge once in each, are one
/// cycle of edges in the plane walked both ways round, with the below
/// side's material on both sides of it (a closed keel: the trace of a
/// circle of the operand in the plane, under which the below half's
/// section face runs on, as the finish merges it). They bound no area,
/// so the section reads neither; each such pair is marked. A tree edge's
/// slit is [`drop_slits`]'; a closed edge the loop runs out and back
/// along is its own slit there. This is the closed edge that bounds two
/// polygons instead, which no prune from a free end reaches.
fn closed_keels<T: Real>(loops: &[&[Half<T>]]) -> Vec<bool> {
    let edges = |halves: &[Half<T>]| {
        let mut e: Vec<_> = halves.iter().map(|h| h.edge).collect();
        e.sort_unstable();
        e
    };
    let sets: Vec<_> = loops.iter().map(|l| edges(l)).collect();
    let mut paired = vec![false; loops.len()];
    for a in 0..loops.len() {
        if paired[a] || sets[a].windows(2).any(|w| w[0] == w[1]) {
            continue;
        }
        if let Some(b) = (a + 1..loops.len()).find(|&b| !paired[b] && sets[b] == sets[a]) {
            paired[a] = true;
            paired[b] = true;
        }
    }
    paired
}

/// Takes the slit out of a walked section loop: the halves `slit` names,
/// which run over a tree of the other loop ([`super::join::SectionKind::Area`])
/// out to its tips and back to a second copy of the vertex they left, where
/// the side whose loop this is touches itself. The slit lies inside the
/// section's region, so the outline goes on from the first copy along the
/// second copy's run: the first half of each run of slit halves keeps its
/// corner and takes the run of the half after it, and the rest of the run
/// and that half leave the walk.
fn drop_slits<T: Real>(mut halves: Vec<Half<T>>, slit: &[HalfEdgeKey]) -> Vec<Half<T>> {
    let n = halves.len();
    let in_slit: Vec<bool> = halves.iter().map(|h| slit.contains(&h.he)).collect();
    let mut gone = vec![false; n];
    for first in 0..n {
        if !in_slit[first] || in_slit[(first + n - 1) % n] {
            continue;
        }
        let mut copy = (first + 1) % n;
        while in_slit[copy] {
            gone[copy] = true;
            copy = (copy + 1) % n;
        }
        halves[first].carrier = core::mem::replace(&mut halves[copy].carrier, HalfCarrier::Chord);
        gone[copy] = true;
    }
    halves
        .into_iter()
        .zip(gone)
        .filter_map(|(half, gone)| (!gone).then_some(half))
        .collect()
}

/// One traversed half of a section loop: the corner it starts at, and
/// what it runs along to the next.
struct Half<T: Real> {
    he: HalfEdgeKey,
    edge: crate::entity::EdgeKey,
    corner: Point3<T>,
    carrier: HalfCarrier<T>,
}

/// What a half runs along.
enum HalfCarrier<T: Real> {
    /// Its chord: a line, or a null-edge scaffold, which states no
    /// carrier (the winding reads it the same way).
    Chord,
    /// An arc of `conic` from parameter `start` to `end`, in traversal
    /// order.
    Conic {
        carrier: geom::Curve3<T>,
        start: T,
        end: T,
    },
    /// A spiric or spline carrier, which [`SectionEdge`] has no form of.
    Unread,
}

/// The halves of cycle loop `l` in cycle order — the corners and
/// the edges between them from one walk, so each edge runs from its
/// own corner to the next. The walk is the claimed one
/// ([`Body::loop_walk_of`]): each `next` resolves and names `l` as its
/// `parent_loop`.
///
/// # Errors
///
/// A lone-vertex loop is a broken section invariant
/// ([`crate::chord_join::JoinError::SectionInvariant`]).
///
/// # Panics
///
/// On a torn scratch body, a kernel bug: `l` is a loop the join
/// completed on `body`, and every hop past it is a link.
fn section_walk<T: Decide>(body: &Body<T>, l: LoopKey) -> Result<Vec<Half<T>>, SectionError<T>> {
    let lp = match body.cycle_loop(l) {
        Ok(lp) => lp,
        Err(NoCycle::Lone(_)) => {
            return Err(
                SplitError::Join(crate::chord_join::JoinError::SectionInvariant {
                    face: body.loops[l].face,
                    what: "a completed section polygon's below loop holds a lone vertex instead \
                           of a cycle",
                })
                .into(),
            );
        }
        Err(NoCycle::Torn) => body.torn_loop(l),
        Err(NoCycle::Stale) => unreachable!(
            "the join's completed section names below loop {l:?}, which does not resolve: the \
             join walks a section's below loop and files it in its null face's pair as it \
             completes the polygon, and {}",
            crate::live::OPERATORS_KEEP_LINKS
        ),
    };
    let mut halves = Vec::new();
    for EdgeMember {
        he,
        edge,
        point: corner,
        ..
    } in lp.edges()
    {
        let ek = edge.key();
        let forward = crate::live::claimed(he, ek, edge.record()).plus;
        let curve = edge.certified();
        let carrier = match curve {
            None => HalfCarrier::Chord,
            Some(curve) => match curve.carrier() {
                carrier @ (geom::Curve3::Circle(_) | geom::Curve3::Ellipse(_)) => {
                    let (t0, t1) = curve.params();
                    let (start, end) = if forward { (t0, t1) } else { (t1, t0) };
                    HalfCarrier::Conic {
                        carrier: carrier.clone(),
                        start,
                        end,
                    }
                }
                geom::Curve3::Line(_) => HalfCarrier::Chord,
                geom::Curve3::Spiric { .. }
                | geom::Curve3::Nurbs(_)
                | geom::Curve3::Periodic(_) => HalfCarrier::Unread,
            },
        };
        halves.push(Half {
            he,
            edge: ek,
            corner,
            carrier,
        });
    }
    Ok(halves)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod winding_ending {
    use geom_core::{Band, Decide, Indeterminate, MarginDiag, Point3};

    use super::SectionError;

    /// **An undecided section winding ends in the section's lever
    /// alone**, as its unreadable sibling does: no tolerance on a read
    /// margin, the unreadable-margin note on poison.
    #[test]
    fn an_undecided_winding_ends_in_the_section_lever() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = 3e-9_f64
            .sign_within(band)
            .unwrap_err()
            .named(geom_core::test_support::StandIn::Reading.erased());
        let text = SectionError::<f64>::WindingUndecided {
            corner: Point3::origin(),
            unread: Some(crate::LoopTurnUnread::fixture(read)),
        }
        .render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            text,
            format!(
                "which way a loop of a face turns where two of its edges come near each other \
                 is undecided: {}. \
                 Recourse: move the section plane",
                read.payload()
            )
        );
        let poisoned = Indeterminate {
            margin: MarginDiag::INVALID,
            ..read
        };
        let text = SectionError::<f64>::WindingUndecided {
            corner: Point3::origin(),
            unread: Some(crate::LoopTurnUnread::fixture(poisoned)),
        }
        .render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains(". Recourse: move the section plane; "),
            "the lever and the note, got {text}"
        );
    }
}

/// **A torn record on a section loop's walk panics naming it**: a cube
/// face's loop, one tear at a time, each panic pinned by the holding
/// record, the key it names and the premise.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod torn_walk {
    use geom_core::Tol;

    use super::section_walk;
    use crate::body::Body;
    use crate::entity::{EntityId, GeomRef, HalfEdgeKey, LoopBoundary, LoopKey};
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    /// A cube, one of its loops and that loop's first half-edge.
    fn cube() -> (Body<f64>, LoopKey, HalfEdgeKey) {
        let body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let (l, first) = body
            .loops()
            .find_map(|(l, data)| match data.boundary {
                LoopBoundary::Cycle { first } => Some((l, first)),
                LoopBoundary::Empty { .. } => None,
            })
            .unwrap();
        (body, l, first)
    }

    /// The walk's length, or that it refused.
    fn walk(body: &Body<f64>, l: LoopKey) -> Result<usize, &'static str> {
        section_walk(body, l)
            .map(|halves| halves.len())
            .map_err(|_| "refused")
    }

    /// `walk(l)` on the torn `body` panics naming `named` and both
    /// premises.
    fn assert_walk_panics(body: &mut Body<f64>, l: LoopKey, named: &str) {
        assert_torn_op_panics(
            "section_walk",
            body,
            &[named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| walk(b, l),
        );
    }

    /// The sound loop the torn rows below start from walks whole, so each
    /// of their panics is its tear's.
    #[test]
    fn a_sound_loop_walks_its_four_halves() {
        let (body, l, first) = cube();
        let halves = section_walk(&body, l).unwrap();
        assert_eq!(halves.len(), 4, "a cube face's loop");
        assert_eq!(halves[0].he, first, "the walk starts at the loop's first");
    }

    #[test]
    fn a_completed_sections_loop_that_does_not_resolve_panics() {
        let l = LoopKey::default();
        let named = format!("the join's completed section names below loop {l:?}");
        assert_torn_op_panics(
            "section_walk",
            &mut Body::<f64>::new(),
            &[&named, OPERATORS_KEEP_LINKS],
            |b| walk(b, l),
        );
    }

    #[test]
    fn a_next_that_leaves_the_loop_panics_naming_the_hop() {
        let (mut body, l, first) = cube();
        let stray = body
            .half_edges()
            .find_map(|(he, data)| (data.parent_loop != l).then_some(he))
            .unwrap();
        body.get_half_edge_mut(first).unwrap().next = stray;
        let named = format!("the loop walk from {first:?} breaks at {first:?}, leaving loop {l:?}");
        assert_walk_panics(&mut body, l, &named);
    }

    #[test]
    fn a_half_its_edge_does_not_claim_panics_as_its_own_fault() {
        let (mut body, l, first) = cube();
        let other = body
            .edges()
            .find_map(|(e, data)| data.claim(first).is_none().then_some(e))
            .unwrap();
        body.get_half_edge_mut(first).unwrap().edge = other;
        let named = format!("{first:?}'s edge {other:?} does not claim it in either slot");
        assert_walk_panics(&mut body, l, &named);
    }

    #[test]
    fn an_edge_whose_curve_does_not_resolve_panics_naming_the_edge() {
        let (mut body, l, first) = cube();
        let edge = body.get_half_edge(first).unwrap().edge;
        let curve = body.get_edge(edge).unwrap().curve;
        body.curves.remove(curve);
        let named = format!(
            "{}'s curve names {}",
            EntityId::Edge(edge),
            GeomRef::Curve(curve)
        );
        assert_walk_panics(&mut body, l, &named);
    }

    /// A corner's vertex and its point are two records, and each miss
    /// names its own holder.
    #[test]
    fn a_corner_whose_vertex_or_point_does_not_resolve_panics_naming_which() {
        let (sound, l, first) = cube();
        let start = sound.get_half_edge(first).unwrap().start;
        let point = sound.get_vertex(start).unwrap().point;

        let mut body = sound.clone();
        body.vertices.remove(start);
        let named = format!(
            "{}'s start names {}",
            EntityId::HalfEdge(first),
            EntityId::Vertex(start)
        );
        assert_walk_panics(&mut body, l, &named);

        let mut body = sound;
        body.points.remove(point);
        let named = format!(
            "{}'s point names {}",
            EntityId::Vertex(start),
            GeomRef::Point(point)
        );
        assert_walk_panics(&mut body, l, &named);
    }
}
