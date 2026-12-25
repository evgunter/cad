//! Per-face integral properties over the **exact** B-rep (M2 PR 7):
//! face contributions to the divergence-theorem volume and the surface
//! area. Key-free like the rest of this crate — the owning body
//! flattens each face loop into [`LoopEdge`]s and injects them.
//!
//! **Two lanes, and this header describes one of them.** Everything
//! below is the CLOSED-FORM lane: the M2 analytic surfaces over every
//! loop of a face their closed forms read — a cylinder or torus face
//! over any region its rims and rulings bound, a cone face over its
//! boundary's vector area, a sphere face over any loops of circle arcs.
//! The other is
//! [`quad`], the certified-quadrature lane — NURBS patches, conic-
//! trimmed faces, an enclosure with a `pad` rather than an exact
//! number — and it is `pub`, larger than this lane, and governed by
//! its own module docs. A claim here about "every face" or "no
//! fallback" is a claim about the closed-form lane only.
//!
//! # Formulation
//!
//! The solid volume is `V = (1/3)·Σ_faces ∮_face p·n dA` (divergence
//! theorem; Mäntylä §13.3 generalized off the polyhedral case). A face's
//! measure is read at the face (`[geom-brep.face-anchored]`, the crate
//! README): about a point `a` of its own, the mean of its stored vertex
//! points ([`face_anchor`]), its flux splits as
//!
//! ```text
//! ∮_f p·n dA  =  a · A⃗_f  +  ∮_f (p − a)·n dA
//! ```
//!
//! - `A⃗_f = ∮_f n dA` is the **vector area**, a pure boundary integral
//!   `(1/2)∮_{∂f}(p − ref)×dp` (Stokes) over the loops closed through
//!   their vertices — each edge's carrier over its span, each end joined
//!   to its vertex's stored point by a straight segment — with exact
//!   per-carrier closed forms ([line and circular-arc][mod@self#boundary-closed-forms]),
//!   summed about a point near the face: a plane's about the least corner
//!   of its vertices' box, a curved face's about its anchor's lever. It is
//!   automatically signed by the stored loop orientation (outward CCW,
//!   D1), so no orientation data is needed for this term.
//! - `∮_f (p − a)·n dA` is the **shape term**. A plane's is minus the
//!   anchor's offset from its record times the projected area
//!   ([`planar_face`]). A cylinder's, a cone's and a sphere's are read
//!   at their anchor: the curvature term and the anchor's offset term
//!   (`curved::cylinder_shape`, `cone_shape`, `curved::sphere_face`). A
//!   torus's is read loop by loop, each about a point of the torus beside
//!   one of its own: the curvature term there and that point's offset from
//!   the anchor (`curved::torus_loop`). A sphere face as wide as its
//!   radius is read against its centre `c_f`,
//!   `∮_f (p − c_f)·n dA + (c_f − a)·A⃗_f`: `s_f·K_f` against the chart
//!   normal, `radius·Area_f`. `s_f = ±1` records whether the face's
//!   outward normal is the chart normal or its negation, recovered from
//!   stored boundary data (below).
//!
//! **Where the orientation lives after M5 S10.** `topo::Face` now
//! carries an explicit `sense` bit, but this module remains almost
//! entirely **winding-derived**, and that is deliberate. `A⃗` and every
//! chart Green form read the face's stored loop traversal, which the
//! interior-left rule already ties to the *outward* normal; `revert`
//! reverses loops and flips `sense` in the same step, so feeding the
//! bit into a winding-derived term would negate the volume twice. The
//! bit enters only on the sphere, whose area is signed by it, whose
//! Gauss–Bonnet reading takes its arcs' curvature against the outward
//! normal and whose radial term `s_f` IS the bit
//! (`curved::sphere_face`). There the boundary's own
//! reading of the side (`curved::sphere_loop_side`) is held against
//! the bit before it is used, and a contradiction refuses; elsewhere
//! the *agreement* of the two encodings is a tier-3 obligation (check
//! 6), not this module's.
//!
//! Areas of curved faces: a cylinder's, a cone's and a torus's from the
//! chart Jacobian over the region their loops bound (`−∮ v du` on the
//! cylinder, `−∮ ½v²·sin α du` on the cone, every loop included); a
//! sphere's its outer region's less its holes', each from the curvature
//! term and `A⃗` at its own loop's anchor, or by Gauss–Bonnet over its
//! circle arcs where the loop is as wide as the radius; a planar face's
//! `‖A⃗_f‖` (rings subtract automatically via their stored opposite
//! orientation).
//!
//! # Boundary closed forms
//!
//! With `ref` a fixed reference point, `w = start/end` the traversal
//! endpoints on the carrier:
//!
//! - line: `(1/2)·(a − ref)×(b − ref)`;
//! - circular arc (unit axis n̂, radius R, angle `Δ = t1 − t0`):
//!   `(1/2)·[(p0 − ref)×(p1 − p0) + R²·(Δ − sin Δ)·n̂]`
//!
//! (the triangle `ref, p0, p1` plus the segment between chord and arc,
//! from `(p − C)×dp = R²·n̂·dt`; an ellipse's is the same with
//! `R² → a·b`, and [`loop_vector_area`] says why the lever is `p0`
//! rather than the centre). Reversed traversal negates the form.
//!
//! # Stored-data discipline and the iso-rectangle premise
//!
//! Every curved-face quantity is extracted from **stored** data —
//! carrier parameter intervals (angle-true for circle carriers; spans
//! minted from the segment's stored sweep or the sweep angle at
//! construction), stored circle centers/axes/radii, and carrier
//! endpoint evaluations — never from endpoint `atan2` chart inversion
//! (the wedge-unwrap trap, M2 PR 6's blocker: two endpoint inversions
//! differenced lose the winding and sit on a branch cut wherever an
//! arc is anchored at the seam or a pole). The `atan2`s the module
//! does take are angles between two stored directions — a sphere
//! loop's turning at a vertex, a projected arc's tangent–chord angle —
//! each read where its cut is decided absent. Each kind's boundary is
//! verified as its closed form needs — carrier kind, incidence on the
//! surface, closure — through the crate's [`decide`](crate::dihedral)
//! funnel, and a definite failure is a typed [`PropsError`]. **No
//! silent quadrature fallback**: the [`quad`] lane exists and is
//! `pub`, but nothing here routes to it on a refusal.
//!
//! **The iso-rectangle premise is ONE named predicate** —
//! `curved::require_rims_at_extremes` (`RimRead::Level`): *every rim
//! sits at one of the face's two extreme `v`-levels*. Before S58 it
//! was re-derived per consumer to three different strengths, and the
//! rim-group span-sum rule that stood in for it admitted a
//! cross-shaped domain and certified a 19%-low volume with
//! `pad = 0.0` (#649). Its one consumer is **[`require_iso_rectangle`]**,
//! the predicate's own public door for a reader that rests on the premise
//! without wanting a volume, on every curved kind, with its sense-free
//! companion: every rim encodes the SAME side
//! (`curved::unanimous_rim_side`). No lane of `mesh` reads it: its readers
//! are rows that pin a body's statement
//! (`work/tesslane/the-iso-rectangle-doors-and-the-walks-classifiers-lost-their-only-caller.md`).
//!
//! No side reading and no flux lane rests on it. The cylinder and the
//! torus integrate the region their loops bound by their chart Green
//! forms, the cone reads its boundary's vector area, and the sphere
//! reads any loops of circles by Gauss–Bonnet, so a notched or ringed
//! face measures and encodes its side as a rectangle does. [`boundary_material_sign_loops`] reads
//! each kind's side off the quantity its flux integrates.
//!
//! Closure: every lane on a cylinder, torus or cone chart decides it one way
//! (`closure`): each junction's chart gap, less whole periods, against a
//! stated slack, then whole-number windings held to a face boundary's
//! integer facts. The windings are read two ways by what the lane holds:
//! an interval lane sums the whole periods its junctions are nearest, a
//! closed form reads its loop's total angle at half-turn thresholds. The
//! sphere's Gauss–Bonnet decides every junction in space
//! (`SphereFaceRead::LoopClosed`). The vector area reads the loop-local vertex
//! **tags** ([`LoopEdge`]) only to find each vertex's stored point.

mod bernstein;
mod bracket;
mod closure;
mod cone_shape;
mod curved;
mod elliptic;
mod loop_area;
pub mod quad;
pub mod rational_rim;
pub mod spiric;
pub(crate) mod taylor;
mod trig;

pub use closure::ChartLoopRead;
pub use curved::ConeFaceRead;
pub use curved::CylinderFaceRead;
pub use curved::FaceRead;
pub use curved::MeridianRead;
pub use curved::RimRead;
pub use curved::SphereFaceRead;
pub use curved::TorusFaceRead;
use geom::Curve3;
use geom_core::spline::SpanLocate;
use geom_core::{Decide, Indeterminate, Margin, Point3, Real, Sign, SizedPass, Vec3, k_stats};
pub use quad::QuadRead;

use crate::recourse::{RefusedArm, RefusedSide, SizedDecision, Unsized};

pub use bracket::exact_point;
pub use curved::{
    ClosedSurface, MaterialSign, SeamCover, SeamLoops, boundary_material_sign,
    boundary_material_sign_holding, boundary_material_sign_loops, closed_surface,
    cone_face_contribution, curved_face, curved_face_about, curved_face_holding, curved_face_loops,
    iso_rectangle_sides, require_cone_cap, require_iso_rectangle, require_one_chart_branch,
    seam_loops, sphere_face_at_offset, sphere_offset, sphere_region_cover,
    sphere_region_material_sign, strip_area, whole_surface,
};
pub(crate) use curved::{PoleLeft, sphere_pole_left};
pub use loop_area::{
    NoTermAt, SegmentKind, SegmentQ, SegmentTerm, arc_segment_term, chord_bulge,
    closed_segment_term, closure_vector_area, is_rational, loop_vector_area, segment_kind,
    vector_area_reads,
};

/// Whether `predicate` is decided by a face's mass-properties reading:
/// a name of a family declared in this module or under it.
#[must_use]
pub fn decided_by_props(predicate: geom_core::Predicate) -> bool {
    fn of<D: geom_core::decision::Decision>(predicate: geom_core::Predicate) -> bool {
        D::of(predicate).is_some()
    }
    [
        of::<FaceRead>,
        of::<ChartLoopRead>,
        of::<RimRead>,
        of::<MeridianRead>,
        of::<CylinderFaceRead>,
        of::<ConeFaceRead>,
        of::<SphereFaceRead>,
        of::<TorusFaceRead>,
        of::<QuadRead>,
    ]
    .iter()
    .any(|decided| decided(predicate))
}

/// One traversed boundary edge of a face loop: a key-free view of
/// (carrier, certified `he_plus`-forward parameter interval, traversal
/// direction within this loop, loop-local endpoint tags). The owning
/// body flattens its half-edge cycles into these (traversal order;
/// `start`/`end` are the traversal-order vertex tags — any small ints
/// injective over the loop's vertices).
///
/// # Trust boundary: vertex tags
///
/// The tags must **faithfully identify shared vertices** — no residual
/// can catch a tag lie, because a lie leaves the carriers unchanged.
/// Two props readings take them: the vector area joins each edge to its
/// vertices' stored points by tag ([`VertexPoints`]), so a tag lie in a
/// loop that states its points joins an edge to another vertex; and a
/// cone loop that passes its apex point more than once is measured only
/// where every pass is at one vertex tag (`curved`'s apex lobes,
/// `ConeFaceRead::ApexVertices`), so a tag lie there admits two cones of
/// material meeting at the apex. Elsewhere closure is decided on the
/// traversed endpoints, and in a loop stated without points a tag lie
/// moves no flux (`torus_flux_reads_no_tags`).
/// `topo`'s flattening satisfies the contract by construction
/// (first-seen traversal order over the half-edge cycle); callers
/// constructing `LoopEdge`s by hand own it.
#[derive(Clone, Debug, geom_core::MapScalar)]
pub struct LoopEdge<T: Real> {
    /// The edge's carrier locus.
    pub carrier: Curve3<T>,
    /// The identity of the edge this one is a piece of, when the
    /// owning body records one ([`CarrierId`]); `None` for a loop
    /// built without a body ([`LoopEdge::hand_built`]). Two edges with
    /// equal ids are pieces of ONE edge — one carrier, one
    /// parametrisation, intervals that partition its own — which is
    /// what lets a parse fold them back into it ([`curved`]'s torus
    /// meridian fold). Equality of ids is the only identity test props
    /// runs; two edges carrying the same locus as VALUES are never
    /// inferred to be one edge. A hand-built id is the loop author's
    /// assertion of what a body would have recorded, exactly as the
    /// vertex tags are: the fold enforces what it can see — the pieces
    /// meet, and span one certified interval — and trusts the identity
    /// for the rest.
    pub carrier_id: Option<CarrierId>,
    /// Certified interval start (`he_plus`-forward, `t0 < t1`).
    pub t0: T,
    /// Certified interval end.
    pub t1: T,
    /// Whether this loop traverses the edge `t0 → t1` (`he_plus`) or
    /// reversed (`he_minus`).
    pub forward: bool,
    /// Traversal-order start vertex tag (loop-local).
    pub start: u32,
    /// Traversal-order end vertex tag (loop-local).
    pub end: u32,
    /// The stored points of the loop's vertices, one per tag
    /// ([`VertexPoints`]), shared by every edge of the loop; `None` for a
    /// loop stated without them ([`LoopEdge::hand_built`]), whose
    /// vertices are read as its carriers' ends.
    pub vertices: Option<VertexPoints<T>>,
    /// Where the face's stored lift leaves the edge ([`LiftedEnd`]), on a
    /// face whose readers take it: a spindle sheet's, where the copy of an
    /// apex a loop passes is the lift's (`curved`'s apex jumps and tip
    /// closure). `None` where the flattening read none: a loop stated
    /// without a body ([`LoopEdge::hand_built`], which states it by
    /// [`LoopEdge::lifted_at`]), a face of another kind, a half-edge
    /// that stores no row, or an edge after which the chart image
    /// dropped a spur whose tip the lift does not name once. A reader
    /// that needs it refuses an edge without it ([`PropsError::Defect`]).
    pub lifted: Option<LiftedEnd<T>>,
}

/// **The face's stored lift at one edge's end**, in its chart's second
/// coordinate: `v` where the lift leaves the edge, and, where the face's
/// chart image dropped a spur right after it (a wrap edge walked out to
/// its tip and back), `v` at that spur's tip. On a spindle sheet an end
/// at an apex reads `±v*`, and its sign is the copy of the apex the face
/// reaches there ([`crate::chart_singularity::sheet_apex_copy`]).
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct LiftedEnd<T: Real> {
    /// `v` at the edge's traversal end.
    pub exit: T,
    /// `v` at the tip of the one spur the chart image dropped after the
    /// edge, where it dropped one.
    pub tip: Option<T>,
}

/// **A loop's vertex points, each stated once**: the stored point of
/// each loop-local vertex tag, the tag its index. Every edge of the loop
/// holds the one table ([`state_vertex_points`]), so two edges cannot
/// state one vertex two ways.
#[derive(Clone, Debug)]
pub struct VertexPoints<T: Real>(std::sync::Arc<[Point3<T>]>);

impl<T: Real> VertexPoints<T> {
    /// The point of `tag`, where the table holds one.
    #[must_use]
    pub fn of(&self, tag: u32) -> Option<Point3<T>> {
        self.0.get(tag as usize).copied()
    }

    /// The same table with every point moved by `f`, at this scalar: a
    /// carry, not a crossing. It takes any map of a point to a point at
    /// the same scalar; its one caller moves the table by a translation
    /// ([`LoopEdge::carried`]).
    #[must_use]
    pub fn moved(&self, f: impl Fn(Point3<T>) -> Point3<T>) -> Self {
        VertexPoints(self.0.iter().map(|&p| f(p)).collect())
    }
}

/// **A vertex table in a record map** ([`geom_core::scalar_map`]): every
/// point walked, in tag order, into one new table.
impl<T: Real> geom_core::scalar_map::MapScalar<T> for VertexPoints<T> {
    type At<U: Real> = VertexPoints<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> VertexPoints<W::To> {
        let Self(points) = self;
        VertexPoints(points.iter().map(|p| p.walked(walk)).collect())
    }
}

/// **States a loop's vertex points**: `points[tag]` is the stored point
/// of the vertex `tag` names, and every edge of `edges` is given the one
/// table.
///
/// # Errors
///
/// `edges`, unchanged, where a tag has no point.
pub fn state_vertex_points<T: Real>(
    edges: Vec<LoopEdge<T>>,
    points: Vec<Point3<T>>,
) -> Result<Vec<LoopEdge<T>>, Vec<LoopEdge<T>>> {
    let table = VertexPoints(points.into());
    if edges
        .iter()
        .any(|e| table.of(e.start).is_none() || table.of(e.end).is_none())
    {
        return Err(edges);
    }
    Ok(edges
        .into_iter()
        .map(|e| LoopEdge {
            vertices: Some(table.clone()),
            ..e
        })
        .collect())
}

impl<T: Real> LoopEdge<T> {
    /// A loop edge stated without a body — a test's or a consumer's
    /// hand-built loop. It carries no [`CarrierId`], so no two such
    /// edges are ever folded into one; the opt-out is said here, once.
    pub fn hand_built(
        carrier: Curve3<T>,
        t0: T,
        t1: T,
        forward: bool,
        start: u32,
        end: u32,
    ) -> Self {
        Self {
            carrier,
            carrier_id: None,
            t0,
            t1,
            forward,
            start,
            end,
            vertices: None,
            lifted: None,
        }
    }

    /// This edge with the face's stored lift at its end stated
    /// ([`LiftedEnd`]): what a body's flattening reads, stated by the
    /// author of a loop built without one.
    #[must_use]
    pub fn lifted_at(self, lifted: LiftedEnd<T>) -> Self {
        Self {
            lifted: Some(lifted),
            ..self
        }
    }
}

impl<T: Real> LoopEdge<T> {
    /// **The edge carried by `−by`**, so a closed form read on it is read
    /// about `by`: its carrier's centre or origin moved, a spline's
    /// control net moved point for point (its net is stored Euclidean, so
    /// a translation is the curve's image), and its loop's vertex points
    /// with it.
    #[must_use]
    pub fn carried(&self, by: Point3<T>) -> Self {
        let shift = |p: Point3<T>| Point3::origin() + (p - by);
        let back = -(by - Point3::origin());
        let carrier = match self.carrier.clone() {
            Curve3::Line(geom::Line { origin, dir }) => Curve3::line(shift(origin), dir),
            Curve3::Circle(c) => Curve3::Circle(c.placed(|f| f.translated(back))),
            Curve3::Ellipse(e) => Curve3::Ellipse(e.translated(back)),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => Curve3::Spiric {
                frame: frame.with_origin(shift(frame.origin())),
                ring,
                offset,
            },
            Curve3::Nurbs(n) => Curve3::Nurbs(std::sync::Arc::new(n.map_points(shift))),
            Curve3::Periodic(n) => Curve3::Periodic(std::sync::Arc::new(n.map_points(shift))),
        };
        Self {
            carrier,
            vertices: self.vertices.as_ref().map(|v| v.moved(shift)),
            ..self.clone()
        }
    }
}

impl<T: SpanLocate> LoopEdge<T> {
    /// The carrier point at the interval start `t0` (the `he_plus`
    /// start; **not** the traversal start when `forward` is false).
    pub(crate) fn p0(&self) -> Point3<T> {
        self.carrier.eval(self.t0)
    }

    /// The carrier point at the interval end `t1`.
    pub(crate) fn p1(&self) -> Point3<T> {
        self.carrier.eval(self.t1)
    }

    /// The carrier point the edge's traversal starts at: `p0` forward,
    /// `p1` reversed.
    pub fn traversal_start(&self) -> Point3<T> {
        if self.forward { self.p0() } else { self.p1() }
    }

    /// The carrier points at the edge's TRAVERSAL ends, in traversal
    /// order — `(p0, p1)` forward, swapped otherwise, the geometric
    /// twin of the `(start, end)` tag pair.
    #[must_use]
    pub fn traversal_ends(&self) -> (Point3<T>, Point3<T>) {
        if self.forward {
            (self.p0(), self.p1())
        } else {
            (self.p1(), self.p0())
        }
    }

    /// The stored points of the edge's traversal-order vertices, where
    /// its loop states them ([`VertexPoints`]).
    #[must_use]
    pub fn vertex_points(&self) -> Option<(Point3<T>, Point3<T>)> {
        let table = self.vertices.as_ref()?;
        Some((table.of(self.start)?, table.of(self.end)?))
    }

    /// **The edge's closure path** (`[geom-brep.face-anchored.closed]`),
    /// in traversal order: its start vertex's stored point, its carrier's
    /// traversal start and end, and its end vertex's stored point. The
    /// one spelling of the closure: the vector area's segments
    /// ([`loop_vector_area`]) and a polygon reading's rings take it here.
    /// `None` where the loop states no vertex points.
    #[must_use]
    pub fn closure_path(&self) -> Option<[Point3<T>; 4]> {
        let (v_start, v_end) = self.vertex_points()?;
        let (c_start, c_end) = self.traversal_ends();
        Some([v_start, c_start, c_end, v_end])
    }
}

/// **A loop edge read by name** ([`geom_core::scalar_map::Reads`]): its
/// carrier, interval and vertex points, geometry with no certificate.
/// Its carrier holds a direction or a frame, so its brackets are read and
/// its `f64` shadow only at a point scalar.
impl<T: Real> geom_core::scalar_map::Reads<T> for LoopEdge<T> {}
impl<T: Real> geom_core::scalar_map::Reads<T> for VertexPoints<T> {}
impl<T: Real> geom_core::scalar_map::HoldsNoDirection for VertexPoints<T> {}

/// The identity of the original edge a boundary edge is a piece of —
/// the root of its split lineage in the owning body, opaque here. A
/// body's loop flattening mints one per edge from its own keys
/// (`topo` chases each edge's split provenance to the edge that was
/// never itself minted by a split), so ids are comparable only within
/// ONE body's flattening: a graft re-keys, and two bodies' ids mean
/// nothing to each other. A split keeps the parent's carrier and
/// partitions its interval, so equal ids assert one carrier and one
/// parametrisation by construction, never by a comparison of stored
/// geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CarrierId(u64);

/// An identity names no number and no proof.
impl geom_core::scalar_map::HoldsNoScalar for CarrierId {}

impl CarrierId {
    /// The one constructor. `topo`'s flattening is the minter in
    /// production; anyone else who mints one asserts, as the loop's
    /// author, what a body would have recorded ([`LoopEdge`]'s
    /// `carrier_id` states the contract).
    pub fn minted(raw: u64) -> Self {
        Self(raw)
    }
}

/// A face's closed-form contribution to the body integrals.
#[derive(Clone, Copy, Debug)]
pub struct FaceContribution<T: Real> {
    /// `∮_face p·n dA` with `n` the face's **outward** unit normal —
    /// the divergence-theorem flux; the body volume is `Σ flux / 3`.
    pub flux: T,
    /// The face's (unsigned) surface area.
    pub area: T,
}

/// Typed failure of a per-face closed form (closed enum, D4 ¶3): the
/// boundary is outside the M2 iso-rectangle inventory, a consistency
/// residual is definitely nonzero, or a structural classification
/// escalated. Never a silent fallback.
#[derive(Clone, Debug, PartialEq)]
// The variant roster `topo`'s sample-coverage row reads (this
// crate's `test-support` feature, test builds only).
#[cfg_attr(
    feature = "test-support",
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(PropsErrorKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum PropsError {
    /// A carrier or surface this closed-form inventory has no arm for
    /// and never will in this lane: a
    /// `Curve3::Spiric` boundary edge on a plane (the oval's area is an
    /// elliptic integral) or on a cylinder, cone or sphere (a spiric
    /// lies on none). A spiric-bounded face is measured by the
    /// quadrature lane instead ([`spiric`]), which `topo`'s face walk
    /// routes it to by carrier kind; this lane's refusal is what a walk
    /// holding no quadrature lane reads. The variant carries no `what`,
    /// so the frontier is named here and at each raising site.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    Unimplemented,
    /// A face on an analytic kind whose area and volume no lane measures
    /// yet ([`crate::unbuilt_kind`]). The face is valid.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    KindUnbuilt {
        /// The surface's kind.
        kind: geom::SurfaceKind,
    },
    /// The boundary shape is outside the M2 iso-rectangle inventory:
    /// a carrier that is no rim or meridian of the face's chart (an
    /// ellipse, a tilted circle, a line off a ruling), a rim away from
    /// the face's two extreme levels (a notch), rims that encode
    /// different material sides, or a torus face with no meridian.
    /// Every arm a face reaches is a decided verdict on a face as stored
    /// — valid input this inventory has no closed form for, never a face
    /// it could not read ([`Self::Escalated`]) or one whose stored data
    /// contradicts itself ([`Self::OffSurface`],
    /// [`Self::SpanUncertified`], [`Self::Defect`]). A curved door asked
    /// of a plane is no verdict on a face either, and answers
    /// [`Self::Defect`], the caller's misuse: this variant would rank it
    /// row 2 and send it to a lane. The payload names the structural
    /// expectation that failed.
    ///
    /// **Name-only**, like [`Self::NotOneChartBranch`] and for the
    /// same reason. Where a margin decided the refusal, `what` is that
    /// decision's predicate name (`RimRead::Level`, `RimRead::Side`)
    /// and the K stream holds the margin under it; the other arms'
    /// `what` is a structural sentence no margin decided. Either way
    /// this `Decide`-generic lane does not read a margin back as
    /// `f64`.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    NotIsoRectangle {
        /// Which structural expectation failed (static description).
        what: &'static str,
    },
    /// **A boundary edge does not lie on its own face's surface** — the
    /// premise every closed form here starts from, and one no valid
    /// body violates at any tolerance, so this is a defect of the
    /// kernel or of the file the body was read from.
    ///
    /// Split from [`Self::NotIsoRectangle`] because the two readings
    /// are not one fact and no consumer could tell them apart from the
    /// variant: a face outside the inventory is valid input on an
    /// unbuilt lane, while an edge off its surface is a contradiction
    /// between a stored carrier and the surface it is stored against.
    /// The split is taken at the RAISING site, by the premise the
    /// residual checks ([`PropsCheck::Exact`]), not by a census of
    /// predicate names: the same name is one premise on one surface and
    /// the other on another — `RimRead::Fit` places a circle on a
    /// cylinder, cone or sphere, while on a torus it reads the circle as
    /// a coaxial one, so a miss is this variant only where the circle is
    /// coaxial (a Villarceau circle misses it on the surface, and is no
    /// rim). Where one decision cannot tell the two readings apart, the
    /// incidence is decided on the refusing path alone
    /// (`MeridianRead::Great` on the sphere), so a face the parse admits
    /// records the same decisions it did.
    ///
    /// **Name-only**, like [`Self::NotIsoRectangle`] and for the same
    /// reason.
    ///
    /// Standing ([`Self::refusal`]): row 4, a kernel or stored-data fault: aborts.
    OffSurface {
        /// Which incidence failed (static description).
        what: &'static str,
    },
    /// **A stored edge span is outside certification's per-edge bounds**
    /// `0 < Δt ≤ τ` (`props_rim_span_*` on a rim, `props_meridian_span_*`
    /// on a sphere or torus meridian arc), or the pieces of one split
    /// edge do not assemble one such span (`props_meridian_pieces_*` on
    /// a reconstructed torus meridian). Certification admits no edge
    /// with such a span, so the stored data contradicts the
    /// certification it was stored under: a defect of the kernel or of
    /// the file the body was read from.
    ///
    /// Split from [`Self::NotIsoRectangle`], at the raising sites, for
    /// the reason [`Self::OffSurface`] was: a face outside the
    /// inventory is valid input on an unbuilt lane, and a span no
    /// certification admits is not, and no consumer could tell the two
    /// apart from one variant.
    ///
    /// **Name-only**, like [`Self::NotIsoRectangle`] and for the same
    /// reason.
    ///
    /// Standing ([`Self::refusal`]): row 4, a kernel or stored-data fault: aborts.
    SpanUncertified {
        /// Which span bound failed (the deciding predicate's name).
        what: &'static str,
    },
    /// **A state no correct parse reaches on a stored body**: a torus
    /// frame whose axis or meridian radial is zero or not a finite
    /// length, a meridian orientation the frame leaves degenerate, a loop
    /// of meridian pieces with no rim. Each follows only from a defect of
    /// the kernel's own derivation or from stored data no valid surface
    /// carries (a non-finite or zero-length axis).
    ///
    /// Split from [`Self::NotIsoRectangle`], at the raising sites: a face
    /// outside the inventory is valid input, and these are not.
    ///
    /// **Name-only**, like [`Self::NotIsoRectangle`].
    ///
    /// Standing ([`Self::refusal`]): row 4, a kernel or stored-data fault: aborts.
    Defect {
        /// Which state was met (the deciding predicate's name, or a
        /// structural sentence where no margin decided it).
        what: &'static str,
    },
    /// A cone face's `v` range definitely spans both nappes — not a
    /// face any M2 construction produces.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    NappeSpanning,
    /// A sphere face (`curved::sphere_face`) fails a premise of its
    /// Gauss–Bonnet closed form: an edge not a circle on the sphere,
    /// a loop that does not close, a cusp, or a degenerate area.
    /// Name-only, as [`Self::NotIsoRectangle`]: `what` is the deciding
    /// predicate's name.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    SphereLoop {
        /// Which premise failed (the predicate's name).
        what: &'static str,
    },
    /// A cone face (`curved::cone_face_contribution`) fails a premise of
    /// its vector-area closed form: a loop that sweeps past a turn
    /// through the apex, that meets itself at a vertex off the apex,
    /// whose lobes at the apex cover it other than once, or a ring that
    /// touches the apex. Name-only, as [`Self::SphereLoop`]: `what` is
    /// the deciding predicate's name.
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    ConeLoop {
        /// Which premise failed (the predicate's name).
        what: &'static str,
    },
    /// **A face's holes cover more than its region**: every ring is
    /// wound against the outer loop (`FaceRead::RingWinding` against
    /// `ConeFaceRead::OuterSide`), but their areas sum past the outer
    /// loop's — the face's side (`ConeFaceRead::AreaSide`) is not the
    /// outer loop's — so the face's area would come out
    /// negative. Holes that overlap each other or leave the region.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    HolesExceedFace,
    /// A one-loop sphere face's sense bit contradicts the side its
    /// boundary encodes (`curved::sphere_loop_side`), so its radial
    /// flux term — read off the bit — would measure the complement of
    /// the face.
    /// Two causes, which the boundary cannot tell apart: the bit is
    /// inverted, or the face holds in its interior the one chart pole
    /// off its loop, which import must normalise into a vertex of the
    /// face.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    SenseContradicted,
    /// A sphere face WITH HOLES whose sense bit contradicts the side
    /// its boundary encodes — the side of its loops with positive
    /// area, which no chart pole enters — so the bit is inverted.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    SenseInverted,
    /// **A sphere seam region's faces overlap**: under their sense bits,
    /// its members claim the region `times` times over (`times ≥ 2`,
    /// [`sphere_region_cover`]). Tier 3's check 6 refuses the same region
    /// (`ValidationError::SeamRegionOvercovered`).
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    SeamRegionOvercovered {
        /// How many times over the members claim the region.
        times: usize,
    },
    /// **A sphere seam region's cover census is undecided**: in the band
    /// of a half-sphere threshold, or below its floor of no cover
    /// ([`SeamCover::Unresolved`]). Tier 3's check 6 refuses the same
    /// (`ValidationError::SeamRegionCoverUnresolved`).
    ///
    /// Standing ([`Self::refusal`]): a payload that mixes classes: aborts until it is split.
    SeamRegionCoverUnresolved,
    /// **Two faces of one sphere meet with their material on one side of
    /// their seam**: their sense bits disagree across a shared edge, a
    /// lamina there. It is the finding tier 3's check 4 names
    /// (`ValidationError::LaminaWedge`), read here off the seam region
    /// ([`SeamCover::MixedSense`]), since the measurement door runs no
    /// check 4.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    SeamRegionSensesDisagree,
    /// **A hole is wound the same way as its face** (`FaceRead::RingWinding`):
    /// a ring's signed area has the sign of the face's whole, where a
    /// hole's boundary is traversed opposite to the region it is cut
    /// from. Its area would be ADDED to the face's. Stored data that is
    /// wrong, whichever lane reads it: the closed forms', the cylinder
    /// quadrature's and the spiric lane's one decision
    /// (`curved::require_holes_wound_against`).
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    RingWoundWithFace,
    /// **A loop does not close on its periodic chart**
    /// (`ChartLoopRead::JunctionClosed`, decided positive): at one junction
    /// the edge after starts definitely farther from where the edge before
    /// ends than the junction's stated slack allows, once whole periods are
    /// taken off. Stored data that is wrong: consecutive edges of a loop meet
    /// at their shared vertex. Every lane on a cylinder or torus chart
    /// decides it the one way (`closure::require_junction_closed`).
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    ChartLoopOpen,
    /// **A face's loops wind its periodic chart as no face's boundary
    /// does**: with every junction decided closed, one loop winds the
    /// chart more than once about one of its directions, or the face's
    /// loops wind it a nonzero number of times together, so they bound
    /// no region of it. Stored data that is wrong: a face's boundary is
    /// simple closed curves that bound it. A band's two rims, once each
    /// and opposite ways, are not this; a lane whose closed form cannot
    /// fold such a band refuses it as its inventory.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    LoopsWindChart,
    /// A boundary edge's traversed **arc** leaves one branch of the
    /// chart, though its CARRIER is a certified iso curve: the arc's
    /// stored parameter span contains a chart singularity in its
    /// interior, so the chart coordinate the edge is supposed to hold
    /// constant jumps by π mid-edge.
    ///
    /// Raised only by [`require_one_chart_branch`], which is a
    /// different question from [`Self::NotIsoRectangle`]'s and is
    /// asked by a different set of consumers: the flux lane's extent
    /// derivation FOLDS the singularity in and measures such a face
    /// exactly, while a lane that reads one chart coordinate per edge
    /// cannot read this edge at all. Valid input, unbuilt lane (D2
    /// addendum row 2): the recourse is to state the meridian as two
    /// edges meeting at the singularity, which every consumer reads.
    ///
    /// **`what` carries the per-kind sentence, not this variant's
    /// prose**, because the jump is not one fact: a sphere meridian's
    /// azimuth jumps by π at a pole, a cone generator's flips to the
    /// mirror nappe at the apex. A single sentence here would be a
    /// sphere sentence printed over a cone refusal.
    ///
    /// **Name-only: the measured overshoot's record is the K
    /// stream, not this payload.** The margin that decided the
    /// refusal is the `MeridianRead::Pole` / `ConeFaceRead::Apex`
    /// decision, levered to metres, and `k_stats::decide` records it
    /// under that name — so the number that separates "re-author the
    /// part" from "kernel bug" exists, where a diagnosis reads
    /// margins. The caller's recourse (state the edge as two meeting
    /// at the singularity) does not depend on its size. Carrying it
    /// here would mean reading a definite margin back as `f64` from a
    /// `Decide`-generic lane, a compound `Bounds` bound that
    /// `scripts/gates/bounds-allowlist.sh` exists to keep off
    /// `props/curved.rs`; one payload does not earn that seam. Every
    /// arm of this enum is name-only, as [`Self::NotIsoRectangle`] is.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    NotOneChartBranch {
        /// Which boundary edge, as its index in the loop slice the
        /// caller handed in — the same order `topo::props::loop_edges`
        /// flattens the half-edge cycle into.
        ///
        /// **An index and not an `EdgeKey`, structurally.** A
        /// [`LoopEdge`] is a KEY-FREE view by construction — that is
        /// the trust boundary this module's docs draw — and
        /// `geom-brep` sits BELOW `topo` in the dependency order, so
        /// `EdgeKey` is not a type this crate can name. The index is
        /// what a caller can resolve: it indexes the same slice it
        /// passed, and `topo::props::loop_edges` returns the loop's
        /// half-edges in that order beside it, so the caller holds
        /// the key it wants without props ever handling one.
        edge: usize,
        /// The per-kind sentence: which chart singularity the span
        /// crosses and what the edge's constant coordinate does there
        /// (static description).
        what: &'static str,
    },
    /// The face's parameter extent is coincident with zero — a
    /// degenerate (zero-area) face, refused rather than integrated.
    ///
    /// Read precisely: `FaceRead::Extent` decided the extent zero, or
    /// `QuadRead::FaceExtent` read an area enclosure whose upper bound
    /// is in the band (an enclosure straddling the band escalates there
    /// instead, [`PropsCheck::Extent`]), or the quadrature's convergence
    /// meter, which needs a positive lever, met an area enclosure
    /// reaching zero. At the meter a face whose true area is positive but
    /// whose enclosure straddles zero — an area pad that dwarfs the area,
    /// e.g. the extreme-weight rational patches in [`quad`]'s envelope
    /// table — lands here: a false negative (a capability gap, recorded
    /// as such), never a wrong answer.
    ///
    /// Standing ([`Self::refusal`]): row 1(a), an invalid input: aborts.
    DegenerateFace,
    /// A structural classification landed in the ambiguity band or was
    /// poisoned (D4 ¶3: escalate, never guess).
    ///
    /// Standing ([`Self::refusal`]): row 1(b), a precision limit: kept by its margin.
    Escalated {
        /// The escalation, with its predicate name attached.
        cause: Indeterminate,
        /// **What was being decided**, as the closed type its ending is
        /// an exhaustive match over (D4 ¶1 (i)). Some forty decisions
        /// raise this variant and no one lever reaches them all, so the
        /// recourse follows the check rather than the predicate's name,
        /// which stays routing a developer reads in `Debug`.
        check: PropsCheck,
    },
    /// A quadrature input is outside the lane's certified inventory
    /// (M5 PR 11): a rational pcurve channel, a chart kind without a
    /// closed-form flux algebra (every analytic chart MINTS pcurves
    /// since M6-3; only the cylinder and described-NURBS lanes carry
    /// flux), a scalar with no certification bracket, or a missing
    /// stored cache. The payload names the
    /// structural fact AND the real blocker (exact structural doors —
    /// no in-band twin exists, stated so the omission of the
    /// two-tolerance shape reads as a decision).
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    QuadratureUnsupported {
        /// Which structural expectation failed, with its blocker.
        what: &'static str,
    },
    /// A rational spline face whose degrees and knot spans ask more time
    /// than the quadrature spends ([`crate::patch_bound::TooCostly`]). No
    /// table ends here and no bound fails: the lane would answer, late.
    ///
    /// Standing ([`Self::refusal`]): row 2, valid input the kernel has not built: a limit.
    WallCostly(crate::patch_bound::TooCostly),
}

/// **What a props decision was deciding** — the closed type a refusal's
/// ending is an exhaustive match over (D4 ¶1 (i): "the decision is a
/// closed type at its site, so its recourse is an exhaustive match,
/// never a lookup by predicate name").
///
/// Some forty decisions raise [`PropsError::Escalated`], and no one
/// lever reaches them all: a stored-boundary incidence is a defect
/// however it is refused, an inventory premise is a measurement the
/// kernel does not have, a face extent is a size the user may intend,
/// and the quadrature's convergence meter is the kernel's own
/// approximation limit. The check says which, so this `Display` and
/// `topo::validate`'s at-rest reading of it end one way per decision
/// out of [`crate::recourse`]'s one table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropsCheck {
    /// **A premise an exact construction establishes**: a boundary
    /// edge's incidence on its own face's surface, a cone face staying
    /// on one nappe, a sphere loop that closes with no cusp, one
    /// surface's representation of every rim level of a face. No valid
    /// body violates it at any tolerance, so every refused arm —
    /// definitely nonzero, or in band — is a defect of the kernel or of
    /// the file the body was read from ([`Unsized::Defect`]).
    Exact,
    /// **A premise of a lane's certified inventory**: iso-ness, a rim's
    /// level or side, a stored span inside certification's per-edge
    /// bounds, a boundary shape a closed form has an arm for, a trim
    /// piece the quadrature can decompose. A valid face can fail it — a
    /// sphere circle cut by an oblique plane, a torus Villarceau circle,
    /// a lune's meridian that is not a great circle — so a refusal is a
    /// measurement the kernel does not have yet, not a fault in the
    /// body, and it ends in [`geom_core::NOT_YET_ENDING`].
    Inventory,
    /// **The face's parameter extent**: a size the user may intend, so
    /// it ends in [`FACE_EXTENT`]'s lever and, on a band-decided arm
    /// whose margin gives one, the tolerance below which a smaller one
    /// certifies the extent positive.
    Extent,
}

/// The face-extent decision, whose refused side is a face too thin for
/// its area to certify positive: the one home both its definite arm
/// ([`PropsError::DegenerateFace`]) and its in-band arm
/// ([`PropsCheck::Extent`]) read, so the pair tells one story (D4 ¶1
/// (iv)).
pub const FACE_EXTENT: SizedDecision = SizedDecision {
    lever: "widen the face well past the tolerance",
    size: "width",
    passes: SizedPass::Positive,
    // The stored description a lever edits IS the face's own extent.
    side: RefusedSide::Lever,
    no_size: None,
};

impl PropsCheck {
    /// What this check decides, as the question a refusal names before
    /// its payload.
    #[must_use]
    pub fn subject(self) -> &'static str {
        match self {
            Self::Exact => {
                "whether the face's stored boundary is one a construction here \
                            could produce"
            }
            Self::Inventory => "whether this face's boundary is one the closed forms here fold",
            Self::Extent => "whether the face's area is positive",
        }
    }

    /// **The one ending a refusal of this check carries** on `arm`, read
    /// at `reading` — [`crate::recourse`]'s table, one row per check.
    #[must_use]
    pub fn ending(
        self,
        arm: RefusedArm<'_>,
        reading: impl Into<crate::recourse::ReadAt>,
    ) -> String {
        self.end(arm).render(reading)
    }

    /// [`Self::ending`]'s [`crate::recourse::End`], which a reader at
    /// rest stands the refusal by too.
    #[must_use]
    pub const fn end(self, arm: RefusedArm<'_>) -> crate::recourse::End<'_> {
        use crate::recourse::End;
        match self {
            Self::Exact => End::Unsized(Unsized::Defect, arm),
            Self::Inventory => End::NotYet(arm),
            Self::Extent => End::Sized(FACE_EXTENT, arm),
        }
    }
}

impl PropsError {
    /// **This refusal's standing** ([`geom_core::ladder::Refusal`]), each
    /// variant's `[failure.taxonomy]` row as its doc states it:
    /// [`Escalated`](Self::Escalated), row 1(b), is kept by its margin;
    /// the unbuilt lanes, row 2, are limits; an invalid input (1(a)), a
    /// stored-data fault (4) and a payload that mixes classes abort.
    /// Exhaustive with no catch-all arm, so an added variant states its
    /// standing here before it compiles.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for an invalid input, a stored-data
    /// fault and a payload that mixes classes.
    pub const fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self {
            Self::Escalated { cause, .. } => Ok(geom_core::ladder::Refusal::Margin(*cause)),
            Self::Unimplemented
            | Self::KindUnbuilt { .. }
            | Self::NotIsoRectangle { .. }
            | Self::NotOneChartBranch { .. }
            | Self::QuadratureUnsupported { .. }
            | Self::WallCostly(_) => Ok(geom_core::ladder::Refusal::Limit),
            Self::NappeSpanning
            | Self::HolesExceedFace
            | Self::SenseContradicted
            | Self::SenseInverted
            | Self::SeamRegionOvercovered { .. }
            | Self::SeamRegionSensesDisagree
            | Self::RingWoundWithFace
            | Self::ChartLoopOpen
            | Self::LoopsWindChart
            | Self::DegenerateFace
            | Self::OffSurface { .. }
            | Self::SpanUncertified { .. }
            | Self::Defect { .. }
            | Self::SphereLoop { .. }
            | Self::ConeLoop { .. }
            | Self::SeamRegionCoverUnresolved => Err(geom_core::ladder::Aborts),
        }
    }
}

/// `at` ends a decision's refusal at the door that reads it; `None`
/// writes the payload alone, as `Display` does. Every other arm carries
/// its own recourse.
impl PropsError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<crate::recourse::ReadAt>,
    ) -> core::fmt::Result {
        // What these arms state is a stored body's, at rest at every run door.
        // reads-at: at_rest — a face's share of mass properties is read at rest
        let defect = crate::recourse::defect_after(crate::recourse::at_rest(at));
        match self {
            Self::Unimplemented => f.write_str(
                "no closed form here measures a NURBS or Approx carrier. Recourse: state the \
                 face on an analytic surface, where one is",
            ),
            Self::KindUnbuilt { kind } => write!(
                f,
                "a {} face's area and volume are not measured yet; the face is valid. {}",
                kind.word(),
                geom_core::NOT_YET_ENDING
            ),
            Self::NotIsoRectangle { what } => write!(
                f,
                "this face's boundary is not one the closed forms here fold ({what}). \
                 Recourse: re-cut the face into iso-parameter rectangles — a wall merged \
                 across iso lines splits back into rectangular sub-faces"
            ),
            Self::OffSurface { what } => write!(
                f,
                "a boundary edge does not lie on its own face's surface ({what}){defect}"
            ),
            Self::Defect { what } => write!(
                f,
                "a face's boundary reached a state no correct parse of a stored body \
                 reaches ({what}){defect}"
            ),
            Self::SpanUncertified { what } => write!(
                f,
                "a boundary edge's stored parameter span is one no certified edge has \
                 ({what}){defect}"
            ),
            Self::SphereLoop { what } => write!(
                f,
                "a sphere face's boundary does not bound a region of its sphere ({what}). \
                 Recourse: state its edges as circles ON the sphere, meeting end to end with \
                 no cusp, around an area short of the whole sphere"
            ),
            Self::ConeLoop { what } => write!(
                f,
                "a cone face's boundary does not bound a region of its cone once ({what}). \
                 Recourse: state each loop as edges ON one nappe, meeting end to end, \
                 going round the axis at most once and meeting itself nowhere"
            ),
            Self::HolesExceedFace => write!(
                f,
                "a face's holes cover more area than its outer boundary encloses, so they \
                 overlap one another or leave the face{defect}"
            ),
            Self::SeamRegionOvercovered { times } => write!(
                f,
                "the faces of one sphere overlap: together they cover their region {times} \
                 times{defect}"
            ),
            Self::SeamRegionCoverUnresolved => f.write_str(
                "whether the faces of one sphere overlap cannot be decided at this tolerance. \
                 Recourse: measure at a finer tolerance",
            ),
            Self::SeamRegionSensesDisagree => write!(
                f,
                "two faces of one sphere meet with their material on the same side of the edge \
                 between them, so the body is a sheet there{defect}"
            ),
            Self::SenseContradicted => write!(
                f,
                "a sphere face's orientation sense contradicts the side its boundary encodes: \
                 either the face is inside-out, or it holds a pole of its sphere in its \
                 interior, which import must make a vertex of the face{defect}"
            ),
            Self::SenseInverted => write!(
                f,
                "a sphere face with holes is inside-out: its orientation sense contradicts \
                 the side of its boundary that has positive area{defect}"
            ),
            Self::RingWoundWithFace => write!(
                f,
                "a hole in a face is traversed the same way as the face's own boundary, so \
                 its area would be added to the face's rather than taken from it{defect}"
            ),
            Self::ChartLoopOpen => write!(
                f,
                "a face's stored boundary does not close on its surface: one edge starts away \
                 from where the edge before it ends{defect}"
            ),
            Self::LoopsWindChart => write!(
                f,
                "a face's stored boundary loops wind around its surface as no face's boundary \
                 does: one winds more than once, or together they do not wind to zero, so they \
                 bound no region of the face{defect}"
            ),
            Self::NappeSpanning => write!(
                f,
                "a cone face's parameter range spans both nappes, and a cone face stays on \
                 one nappe{defect}"
            ),
            Self::NotOneChartBranch { edge, what } => write!(
                f,
                "boundary edge {edge}'s traversed arc leaves one chart branch — {what}. \
                 Recourse: state that side as two edges meeting at the singularity"
            ),
            // The definite arm of the face-extent decision, ending in
            // the same table its in-band arm does (D4 ¶1 (iv)): the
            // verdict carries no margin, so the lever stands alone.
            Self::DegenerateFace => write!(
                f,
                "this face's parameter extent is coincident with zero, so its area cannot be \
                 certified positive{}",
                at.map(|at| format!(
                    ". {}",
                    FACE_EXTENT.recourse(RefusedArm::SignCertain(None), at)
                ))
                .unwrap_or_default()
            ),
            Self::Escalated { cause, check } => write!(
                f,
                "{}",
                crate::recourse::undecided_at(
                    cause,
                    check.subject(),
                    at.map(|at| check.ending(RefusedArm::Undecided(cause), at)),
                )
            ),
            Self::WallCostly(costly) => {
                write!(f, "{costly} to measure. Recourse: {}", costly.recourse())
            }
            Self::QuadratureUnsupported { what } => write!(
                f,
                "a quadrature input is outside the certified inventory ({what}). Recourse: \
                 re-mint a missing stored cache; every other blocker named is a lane this \
                 build has not certified, so state the face inside the certified inventory"
            ),
        }
    }
}

crate::ended_by_write!(PropsError);

impl std::error::Error for PropsError {}

/// **Where a face's measure is read from** ([`face_anchor`]), out of
/// its vertices alone.
#[derive(Clone, Copy, Debug)]
pub struct FaceAnchor<T: Real> {
    /// The least corner of the box of the face's vertices, each
    /// coordinate one of theirs: the point its vector area is summed
    /// about, which a closed loop's does not depend on. Read with no
    /// arithmetic, it is as exact as the vertices are, so a face of
    /// grid points reads its vector area exactly, and a face far from
    /// the origin rounds no coordinate taking it.
    pub lever: Point3<T>,
    /// The mean of the vertices' offsets from `lever`: `lever + offset`
    /// ([`Self::at`]) is the mean of the vertices, a convex combination
    /// of boundary points, on the face's plane to within their stand-off
    /// from it. Kept as an offset so a reading levered from another
    /// point takes the difference of two stored points and this, never
    /// a rounded absolute coordinate.
    pub offset: Vec3<T>,
}

impl<T: Real> FaceAnchor<T> {
    /// The mean of the face's vertices: the point its flux is read about.
    #[must_use]
    pub fn at(&self) -> Point3<T> {
        self.lever + self.offset
    }

    /// The offset of [`Self::at`] from `from`, taken as `(lever − from) +
    /// offset`.
    #[must_use]
    pub fn from(&self, from: Point3<T>) -> Vec3<T> {
        (self.lever - from) + self.offset
    }
}

/// **Where a face's measure is read from**, out of its boundary's
/// `vertices`: the stored point of each of the face's vertices, one per
/// vertex ([`anchor_points`]), or each point of a vertex polygon's
/// rings ([`FaceAnchor`]). In ℝ it is a function of the vertex set
/// alone: no loop order, no traversal start and no carrier direction
/// moves it, so a face reads the same however an operation happened to
/// write its loops; its bits follow the order the points are summed in.
/// It lies within the box of its vertices, so the lever of every term
/// its reading sums is the face's own extent; a face whose vertices
/// share a coordinate reads that coordinate exactly. It reads only the
/// stored boundary, so both scalars take it before either reads the
/// face. `None` where there is no vertex.
pub fn face_anchor<T: Real>(
    vertices: impl IntoIterator<Item = Point3<T>>,
) -> Option<FaceAnchor<T>> {
    let points: Vec<Point3<T>> = vertices.into_iter().collect();
    let (&first, rest) = points.split_first()?;
    let lever = rest.iter().fold(first, |lo, p| {
        Point3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z))
    });
    // The count kept in `T`, one per vertex: an exact small integer.
    let (sum, n) = points
        .iter()
        .fold((Vec3::zero(), T::zero()), |(sum, n), &p| {
            (sum + (p - lever), n + T::one())
        });
    Some(FaceAnchor {
        lever,
        offset: sum * (T::one() / n),
    })
}

/// [`face_anchor`] of a face's loops: each loop's vertices' stored points
/// ([`anchor_points`]), or, for a loop stated without them, its
/// carriers' traversal starts.
pub fn loops_anchor<T: SpanLocate, L: AsRef<[LoopEdge<T>]>>(loops: &[L]) -> Option<FaceAnchor<T>> {
    face_anchor(loops.iter().flat_map(|lp| anchor_points(lp.as_ref())))
}

/// **The points a loop's anchor is taken over**: one per vertex, the
/// stored point of each vertex an edge starts at, taken once however many
/// edges leave it (a seam's vertex, which the traversal passes twice,
/// counts once), in traversal order (`[geom-brep.face-anchored.anchor]`).
/// Where the loop states no vertex points, its carriers' traversal starts,
/// one per edge: a hand-built loop's tags name no vertex.
#[must_use]
pub fn anchor_points<T: SpanLocate>(edges: &[LoopEdge<T>]) -> Vec<Point3<T>> {
    let mut seen: Vec<u32> = Vec::with_capacity(edges.len());
    edges
        .iter()
        .filter_map(|e| match e.vertex_points() {
            Some((start, _)) => (!seen.contains(&e.start)).then(|| {
                seen.push(e.start);
                start
            }),
            None => Some(e.traversal_start()),
        })
        .collect()
}

geom_core::decisions! {
    /// How two stored points are put in order.
    pub enum PointOrder {
        /// By their coordinates in turn ([`first_by_coordinates`]).
        Coordinate,
    }
}

/// **Whether `p` comes before `q` by its coordinates in turn**: the
/// lesser x, or, at equal x, the lesser y, or, at equal y, the lesser z;
/// `false` where the two are one point, and `None` where an enclosure
/// leaves a coordinate's order open. Decided on the least band
/// ([`geom_core::Band::least`]), the home of an exact order, so at `f64` it is the
/// exact order and answers for every pair; it asks the same question of
/// `q` and `p` whichever is passed first. It picks which of two stored
/// points to read about, each as sound, so it is read off the log (ledger
/// row F73 in `docs/predicate-dimension-audit.md`).
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F73): which of two stored points to read about, each as sound, and an open order is handed back as `None`"
)]
pub fn first_by_coordinates<T: Decide>(p: Point3<T>, q: Point3<T>) -> Option<bool> {
    k_stats::unlogged("F73", || {
        for d in [p.x - q.x, p.y - q.y, p.z - q.z] {
            match k_stats::prove(PointOrder::Coordinate, Margin::sign_of(d))? {
                Sign::Negative => return Ok(true),
                Sign::Positive => return Ok(false),
                Sign::Zero => {}
            }
        }
        Ok::<_, geom_core::Escalation<PointOrder>>(false)
    })
    .ok()
}

/// The flux and area of a **planar** face from its loops (outer +
/// rings, all traversed as stored), read at the face ([`face_anchor`])
/// and through its record, the plane through `origin` normal to
/// `normal` (`[geom-brep.face-anchored.plane]`): `A⃗ = Σ_loops
/// (1/2)∮(p−l)×dp`, the loops closed through their vertices
/// ([`loop_vector_area`]) and summed about `l`, the least corner of their
/// box (a closed loop's does not depend on it), and
///
/// ```text
/// flux = a·A⃗ − d(a)·(A⃗·N)/(N·N),    d(a) = (a − origin)·N
/// ```
///
/// with `a` the mean of the vertices: the fan the boundary spans from a
/// point of the face, less the anchor's offset from the record times the
/// projected area. Over loops on the record `d(a)` is zero; a face whose
/// loops stand off its record — a face moved onto a record in band of
/// its own — reads its record. The offset is the one quantity read at
/// the record origin's distance, and it is read without rounding at that
/// distance ([`Real::difference_dot`] from the vertex corner `l`, plus
/// the anchor's offset from `l` along `N`), so the term's lever is the
/// face's own extent wherever the stored origin stands. A caller that
/// reads the face about another point carries the loops and reads the
/// offset from the record as stored ([`planar_face_at_offset`]), never
/// from an origin carried there, which would round at its own distance.
/// `area = ‖A⃗‖` (rings
/// subtract via their stored opposite winding; the loop orientation
/// convention points `A⃗` along the face's outward normal). Over a closed
/// shell the fans meet at their shared segments, so the sum is the
/// volume they bound, about any point. The interval lane encloses this
/// same flux about the same anchor (`topo`'s
/// `props::quad_lane::planar_face_about`).
///
/// **Sense-invariant by derivation** (M5 S10). This function takes no
/// sense at all — not the bit its curved sibling takes — and
/// deliberately must not: `A⃗` is a boundary integral
/// in the face's STORED traversal order, and the interior-left rule
/// already points it along the *outward* normal, whichever side that
/// is; the offset term reads `N` twice, so either sense of the record
/// gives it. `revert` reverses loops and flips `Face::sense` together;
/// applying the sense here as well would negate the volume twice.
///
/// # Errors
///
/// [`PropsError::DegenerateFace`] where no loop has a point;
/// [`PropsError::Unimplemented`] on a rational `Nurbs` carrier, which
/// the certified lane reads instead ([`rational_rim`]); non-rational
/// spline boundaries integrate exactly through
/// [`loop_vector_area`]'s per-span Gauss closed form (the reachable
/// at-rest case is a stage-1-promoted plane keeping its parsed spline
/// boundary carriers).
pub fn planar_face<T: SpanLocate>(
    origin: Point3<T>,
    normal: Vec3<T>,
    loops: &[Vec<LoopEdge<T>>],
) -> Result<FaceContribution<T>, PropsError> {
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    planar_face_at_offset(plane_offset(&anchor, origin, normal), normal, loops)
}

/// [`planar_face`] given its anchor's offset from the record along
/// `normal` ([`plane_offset`]) rather than the record's origin. The
/// offset does not move with the point the face is read about, so a
/// caller that carries the face's loops to another point reads it from
/// the record as stored, before the carry, and the origin is never
/// rounded at its own distance from that point.
pub fn planar_face_at_offset<T: SpanLocate>(
    offset: T,
    normal: Vec3<T>,
    loops: &[Vec<LoopEdge<T>>],
) -> Result<FaceContribution<T>, PropsError> {
    let anchor = loops_anchor(loops).ok_or(PropsError::DegenerateFace)?;
    let mut va = Vec3::zero();
    for lp in loops {
        va = va + loop_vector_area(lp, anchor.lever)?;
    }
    Ok(FaceContribution {
        flux: anchor.from(Point3::origin()).dot(va) - offset * va.dot(normal) / normal.dot(normal),
        area: va.norm(),
    })
}

/// **The anchor's offset from a plane record along its `normal`**,
/// `(a − origin)·N`, read without rounding at the origin's distance: the
/// part from the vertex corner `l` error-free ([`Real::difference_dot`]),
/// and the anchor's offset from `l`, the face's own extent, plain.
pub fn plane_offset<T: Real>(anchor: &FaceAnchor<T>, origin: Point3<T>, normal: Vec3<T>) -> T {
    let l = anchor.lever;
    T::difference_dot(
        [l.x, l.y, l.z],
        [origin.x, origin.y, origin.z],
        [normal.x, normal.y, normal.z],
    ) + anchor.offset.dot(normal)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **Whether a spheroid is closed is not read as "no"**: its measures
    /// are unbuilt, and the refusal names the kind.
    #[test]
    fn a_spheroids_closure_refuses_by_its_kind() {
        let s = geom::Surface::Spheroid {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radii: geom::SpheroidRadii::<f64>::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        assert!(matches!(
            closed_surface(&s),
            Err(PropsError::KindUnbuilt {
                kind: geom::SurfaceKind::Spheroid
            })
        ));
    }

    fn line_edge(a: Point3<f64>, b: Point3<f64>) -> LoopEdge<f64> {
        let d = b - a;
        let len = d.norm();
        LoopEdge::hand_built(
            Curve3::line(a, geom::stated_direction(d * (1.0 / len))),
            0.0,
            len,
            true,
            0,
            0,
        )
    }

    /// Assemble the unit cube from six planar faces (outward CCW
    /// loops): total flux/3 = +1, total area = 6; with every loop
    /// reversed (an inside-out cube) the volume flips to −1 — the
    /// sign the tier-3 +V invariant fires on.
    #[test]
    fn hand_built_cube_volume_sign_tracks_orientation() {
        let p = Point3::new;
        // Faces as (origin-on-plane, CCW-from-outside vertex cycles).
        let faces: [[Point3<f64>; 4]; 6] = [
            // bottom (z = 0, outward −z): CW seen from +z.
            [p(0., 0., 0.), p(0., 1., 0.), p(1., 1., 0.), p(1., 0., 0.)],
            // top (z = 1, outward +z).
            [p(0., 0., 1.), p(1., 0., 1.), p(1., 1., 1.), p(0., 1., 1.)],
            // front (y = 0, outward −y).
            [p(0., 0., 0.), p(1., 0., 0.), p(1., 0., 1.), p(0., 0., 1.)],
            // back (y = 1, outward +y).
            [p(0., 1., 0.), p(0., 1., 1.), p(1., 1., 1.), p(1., 1., 0.)],
            // left (x = 0, outward −x).
            [p(0., 0., 0.), p(0., 0., 1.), p(0., 1., 1.), p(0., 1., 0.)],
            // right (x = 1, outward +x).
            [p(1., 0., 0.), p(1., 1., 0.), p(1., 1., 1.), p(1., 0., 1.)],
        ];
        let volume = |reverse: bool| -> (f64, f64) {
            let mut flux = 0.0;
            let mut area = 0.0;
            for cycle in &faces {
                let order: Vec<Point3<f64>> = if reverse {
                    cycle.iter().rev().copied().collect()
                } else {
                    cycle.to_vec()
                };
                let mut edges = Vec::new();
                for i in 0..4 {
                    edges.push(line_edge(order[i], order[(i + 1) % 4]));
                }
                let c = planar_face(
                    order[0],
                    (order[1] - order[0]).cross(order[2] - order[0]),
                    &[edges],
                )
                .unwrap();
                flux += c.flux;
                area += c.area;
            }
            (flux / 3.0, area)
        };
        let (v_out, a_out) = volume(false);
        assert!((v_out - 1.0).abs() < 1e-12, "outward cube volume {v_out}");
        assert!((a_out - 6.0).abs() < 1e-12, "cube area {a_out}");
        let (v_in, a_in) = volume(true);
        assert!((v_in + 1.0).abs() < 1e-12, "inside-out cube volume {v_in}");
        assert!((a_in - 6.0).abs() < 1e-12, "area is orientation-blind");
    }

    /// `[geom-brep.face-anchored.closed]`: a vertex inserted on a line
    /// edge, with the neighbouring edge's carrier stood off it by ε
    /// along the line (short of it or past it), bounds the same region,
    /// so the face reads the same to rounding. The square sits on the
    /// plane `z = 1/4` with corners on dyadic coordinates, so its exact
    /// area is 1 and its exact flux `∫ p·n̂ dA` is 1/4; the plane record
    /// stands far from the face with an unnormalised normal, so the
    /// record's offset term is exercised too.
    #[test]
    fn a_vertex_inserted_on_a_line_moves_no_reading() {
        let p = |x: f64, y: f64| Point3::new(x, y, 0.25);
        let corners = [p(0.5, 0.5), p(1.5, 0.5), p(1.5, 1.5), p(0.5, 1.5)];
        let mid = p(1.5, 1.0);
        let origin = Point3::new(7.0, -3.0, 0.25);
        let normal = Vec3::new(0.0, 0.0, 2.0);
        let up = Curve3::line(corners[1], geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)));
        let tagged = |e: LoopEdge<f64>, start: u32, end: u32| LoopEdge { start, end, ..e };
        let read = |edges: Vec<LoopEdge<f64>>| {
            let points = vec![corners[0], corners[1], corners[2], corners[3], mid];
            let edges = state_vertex_points(edges, points).unwrap();
            planar_face(origin, normal, &[edges]).unwrap()
        };
        let whole = read(vec![
            tagged(line_edge(corners[0], corners[1]), 0, 1),
            tagged(line_edge(corners[1], corners[2]), 1, 2),
            tagged(line_edge(corners[2], corners[3]), 2, 3),
            tagged(line_edge(corners[3], corners[0]), 3, 0),
        ]);
        let tolerance = 4.0 * f64::EPSILON;
        assert!(
            (whole.flux - 0.25).abs() <= tolerance,
            "whole flux {}",
            whole.flux
        );
        assert!(
            (whole.area - 1.0).abs() <= tolerance,
            "whole area {}",
            whole.area
        );
        let eps = 2f64.powi(-20);
        for stand_off in [eps, -eps] {
            let halves = read(vec![
                tagged(line_edge(corners[0], corners[1]), 0, 1),
                LoopEdge::hand_built(up.clone(), 0.0, 0.5, true, 1, 4),
                LoopEdge::hand_built(up.clone(), 0.5 + stand_off, 1.0, true, 4, 2),
                tagged(line_edge(corners[2], corners[3]), 2, 3),
                tagged(line_edge(corners[3], corners[0]), 3, 0),
            ]);
            assert!(
                (halves.flux - whole.flux).abs() <= tolerance,
                "stand-off {stand_off}: flux {} against {}",
                halves.flux,
                whole.flux
            );
            assert!(
                (halves.area - whole.area).abs() <= tolerance,
                "stand-off {stand_off}: area {} against {}",
                halves.area,
                whole.area
            );
        }
    }

    /// **A plane face reads its record at the mean of its vertices, closed
    /// through its carriers, the offset from a far origin without
    /// rounding**, bit for bit against the formula worked by hand
    /// (`[geom-brep.face-anchored.plane]`, `.closed`, `.anchor`): a square
    /// on `z = 0` whose first edge's carrier starts `1/8` along it from
    /// its vertex, whose second runs `1/16` outside it and whose last
    /// starts `1/8` short of its vertex, so the closure polygon spans
    /// `17/16` and the carriers' starts have another mean than the
    /// vertices; its record leans `45°`, normal `(0, 1, 1)`,
    /// through the origin `(0, 2⁶⁰, −2⁶⁰)`, which stands `2⁶⁰` along the
    /// record from the face. Every quantity is a short dyadic, so the
    /// formula's value `a·A⃗ − ((a − o)·N)(A⃗·N)/(N·N) = −17/64` is exact.
    /// Dropping the record term reads `0`; taking the anchor over the
    /// carriers' starts moves `a` and the offset with it; reading the
    /// offset as `(a − o)·N` rounds `a`'s coordinates at `2⁶⁰` and reads
    /// `0` for it.
    #[test]
    fn a_leaning_far_record_reads_at_the_vertex_mean_through_the_closure() {
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let corners = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
        let tagged = |e: LoopEdge<f64>, start: u32, end: u32| LoopEdge { start, end, ..e };
        let edges = state_vertex_points(
            vec![
                tagged(line_edge(p(0.125, 0.0), p(1.0, 0.0)), 0, 1),
                tagged(line_edge(p(1.0625, 0.0), p(1.0625, 1.0)), 1, 2),
                tagged(line_edge(p(1.0, 1.0), p(0.0, 1.0)), 2, 3),
                tagged(line_edge(p(0.0, 0.875), p(0.0, 0.25)), 3, 0),
            ],
            corners.to_vec(),
        )
        .unwrap();
        let far = 2f64.powi(60);
        let origin = Point3::new(0.0, far, -far);
        let normal = Vec3::new(0.0, 1.0, 1.0);
        let got = planar_face(origin, normal, &[edges]).unwrap();
        // The closure polygon, by hand: the square and the strip the
        // second carrier stands out by.
        let ring = [
            (0.0, 0.0),
            (0.125, 0.0),
            (1.0, 0.0),
            (1.0625, 0.0),
            (1.0625, 1.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.0, 0.875),
            (0.0, 0.25),
        ];
        let area: f64 = 0.5
            * (0..ring.len())
                .map(|i| {
                    let ((x0, y0), (x1, y1)) = (ring[i], ring[(i + 1) % ring.len()]);
                    x0 * y1 - x1 * y0
                })
                .sum::<f64>();
        assert_eq!(area, 1.0625, "the closure spans 17/16");
        // `a` = the corners' mean (1/2, 1/2, 0); `A⃗ = (0, 0, area)`;
        // `(a − o)·N = 1/2 + 0 − (2⁶⁰ − 2⁶⁰) = 1/2`; `A⃗·N = area`,
        // `N·N = 2`.
        let (a, offset) = ([0.5, 0.5, 0.0], 0.5);
        let want = a[2] * area - offset * area / 2.0;
        assert_eq!(want, -17.0 / 64.0);
        assert_eq!(
            (got.flux.to_bits(), got.area.to_bits()),
            (want.to_bits(), area.to_bits()),
            "flux {} and area {} against the formula's {want} and {area}",
            got.flux,
            got.area
        );
    }

    /// S6 (two-tolerance, D4 ¶1 addendum): the face-extent pair —
    /// exactly-zero extent (`DegenerateFace`) and in-band
    /// (`Escalated` under [`PropsCheck::Extent`]) — is one user
    /// situation, so both arms end in [`FACE_EXTENT`]'s lever, the one
    /// table (D4 ¶1 (iv)).
    ///
    /// They are not the same STRING, and that is the rule working: the
    /// definite arm has no size to tighten below and names the lever
    /// alone, while the in-band arm names the tolerance its own margin
    /// gives. One decision, one lever, the value where there is one.
    #[test]
    fn face_extent_pair_ends_in_one_levers_table() {
        let definite = PropsError::DegenerateFace.render(crate::recourse::Reading::AtRest);
        assert!(
            definite.ends_with("Recourse: widen the face well past the tolerance"),
            "{definite}"
        );
        let in_band = PropsError::Escalated {
            cause: Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: geom_core::Band::new(1e-9, 1e-8).unwrap(),
                predicate: Some(FaceRead::Extent.erased()),
                terminal_sliver: false,
            },
            check: PropsCheck::Extent,
        }
        .render(crate::recourse::Reading::AtRest);
        assert!(
            in_band.ends_with(
                "Recourse: widen the face well past the tolerance, or, if this width is \
                 intended, tighten the tolerance below 5e-10 m"
            ),
            "{in_band}"
        );
        // Neither arm offers a declaration: a face too thin to certify
        // is nobody's coincidence to declare.
        for msg in [&definite, &in_band] {
            assert!(!msg.contains("declare"), "{msg}");
        }
    }

    /// **The in-band arm's ending follows its CHECK, not its predicate
    /// name** (D4 ¶1 (i)): one escalation payload, four checks, four
    /// endings out of [`crate::recourse`]'s table — and each names a
    /// lever that check actually has.
    #[test]
    fn an_escalation_ends_by_the_check_that_raised_it() {
        let under = |check| {
            PropsError::Escalated {
                cause: Indeterminate {
                    margin: geom_core::MarginDiag::value(5e-9),
                    band: geom_core::Band::new(1e-9, 1e-8).unwrap(),
                    predicate: Some(RimRead::Fit.erased()),
                    terminal_sliver: false,
                },
                check,
            }
            .render(crate::recourse::Reading::AtRest)
        };
        // A premise no valid body violates, read at rest and not decided,
        // is reported as undecided (ONEHOME fork 259): at a point, the
        // last resort, and no tolerance below is offered for one.
        let on_surface = under(PropsCheck::Exact);
        assert!(
            on_surface.ends_with(geom_core::KERNEL_LIMIT_RECOURSE),
            "{on_surface}"
        );
        assert!(!on_surface.contains("tolerance below"), "{on_surface}");
        // An inventory premise a valid face can fail is a lane not
        // built: no lever, and the sentence says so plainly.
        let inventory = under(PropsCheck::Inventory);
        assert!(
            inventory.ends_with(geom_core::NOT_YET_ENDING),
            "{inventory}"
        );
        assert!(!inventory.contains("Recourse:"), "{inventory}");
        // A size the user may intend carries the value its margin gives.
        assert!(
            under(PropsCheck::Extent).ends_with("tighten the tolerance below 5e-10 m"),
            "{}",
            under(PropsCheck::Extent)
        );
    }

    /// **`PropsError`'s recourse claim, made enforceable** — the same
    /// row `topo`'s `every_chart_region_arm_names_a_recourse` writes,
    /// for the carrier tier 3 reaches through
    /// `ValidationError::VolumeUncomputable { MassPropsError::Face }`.
    /// That arm renders this error whole and adds nothing, so an arm
    /// here that states a condition and stops is a message that stops.
    ///
    /// **Exactly one marker per arm**, counted the way every other
    /// roster in the repo counts it
    /// (`test_utils::refusal::recourse_markers`): a labelled
    /// `Recourse:`, or the words that say there is no way through. An
    /// arm that ends in a dead end is not labelled `Recourse:` and is
    /// not expected to be.
    ///
    /// **A vocabulary floor on top of that, not a proof.** A check
    /// cannot tell a recourse from a sentence containing a verb, and a
    /// new arm whose recourse uses a word not on this list fails it
    /// honestly — extend the list in the same change. The payloads
    /// below are chosen to carry no verb of their own, so what the row
    /// measures is the variant's own clause and not its `what`.
    /// Every arm of [`PropsError`], one payload each, chosen to carry
    /// no recourse verb of its own so a row reads the variant's clause.
    fn props_error_arms() -> Vec<PropsError> {
        let escalated = PropsError::Escalated {
            cause: Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: geom_core::Band::new(1e-9, 1e-8).unwrap(),
                predicate: Some(FaceRead::Extent.erased()),
                terminal_sliver: false,
            },
            check: PropsCheck::Extent,
        };
        vec![
            PropsError::Unimplemented,
            PropsError::NotIsoRectangle {
                what: RimRead::Level.key(),
            },
            PropsError::OffSurface {
                what: RimRead::Fit.key(),
            },
            PropsError::SpanUncertified {
                what: RimRead::SpanWinding.key(),
            },
            PropsError::Defect {
                what: MeridianRead::Radial.key(),
            },
            PropsError::SphereLoop {
                what: SphereFaceRead::LoopCusp.key(),
            },
            PropsError::ConeLoop {
                what: ConeFaceRead::LoopVertex.key(),
            },
            PropsError::HolesExceedFace,
            PropsError::SenseContradicted,
            PropsError::SenseInverted,
            PropsError::RingWoundWithFace,
            PropsError::ChartLoopOpen,
            PropsError::LoopsWindChart,
            PropsError::NappeSpanning,
            PropsError::NotOneChartBranch {
                edge: 0,
                what: "azimuth jumps by one half-turn at the pole",
            },
            PropsError::DegenerateFace,
            escalated,
            PropsError::QuadratureUnsupported {
                what: "a rational pcurve channel",
            },
        ]
    }

    #[test]
    fn every_props_error_arm_names_a_recourse() {
        const RECOURSE_VERBS: &[&str] = &[
            "state", "widen", "loosen", "report", "re-cut", "re-mint", "lie",
        ];
        let arms = props_error_arms();
        assert_eq!(arms.len(), 18, "an arm was added without a row here");
        for arm in &arms {
            let msg = arm.render(crate::recourse::Reading::AtRest);
            assert_eq!(
                test_utils::refusal::recourse_markers(&msg),
                1,
                "not exactly one recourse marker: {msg}"
            );
            let lower = msg.to_lowercase();
            assert!(
                RECOURSE_VERBS.iter().any(|v| lower.contains(v)),
                "no recourse in: {msg}"
            );
        }
    }

    /// **No arm opens with a stage prefix and none runs past the word
    /// budget** — the shape the viewer's own guard reads
    /// (`test_utils::refusal`), on the sentence a caller holding a
    /// `PropsError` reads directly.
    #[test]
    fn every_props_error_arm_fits_where_it_is_shown() {
        for arm in props_error_arms() {
            let msg = arm.render(crate::recourse::Reading::AtRest);
            assert_eq!(
                test_utils::refusal::stage_prefixes(&msg, &[]),
                Vec::<String>::new(),
                "{msg}"
            );
            let words = msg.split_whitespace().count();
            assert!(
                words <= test_utils::refusal::BUDGET,
                "{words} words, over the budget: {msg}"
            );
        }
    }
}

/// **`PropsError`'s standing by row** ([`PropsError::refusal`]): a lane
/// not built (row 2) is a limit, and an invalid input (row 1(a)) aborts.
#[cfg(test)]
mod refusal_rows {
    use super::PropsError;
    use geom_core::ladder::{Aborts, Refusal};

    #[test]
    fn an_unbuilt_lane_is_a_limit_and_invalid_input_aborts() {
        assert_eq!(PropsError::Unimplemented.refusal(), Ok(Refusal::Limit));
        assert_eq!(PropsError::HolesExceedFace.refusal(), Err(Aborts));
    }
}
