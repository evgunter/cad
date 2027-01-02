//! **The chart lane**: every face that is not a plane. The face's
//! **domain** provides the trim polygon in its chart: every loop's lift,
//! the rings placed in the outer loop's sheet (`topo::Body::face_lift`),
//! each half-edge's ends its lift's corners (`topo::pcurves::Lift::joint_point`)
//! and its image evaluated at exactly the shared per-edge interior chord
//! parameters; and the CDT + even-odd machinery of the planar lane (#116:
//! combinatorial flood fill, no geometric classification) picks the
//! interior, which is the outer loop's region less each ring's. A face
//! whose loops have no reading in one sheet (a loop that winds its chart,
//! a ring with no one place) refuses with the door's cause
//! ([`TessellateError::DomainUnread`]).
//!
//! **Two emitters.** A cylinder or cone face whose lift is two rows (its
//! rims, or a rim and the apex) is **walked** ([`walkable`],
//! `crate::ruled_walk`): no lattice and no CDT, its triangles written
//! along its two rows in order of angle, each triangle read by the row's
//! certificate. Every other face takes the **lattice**: nodes laid in its
//! chart at its row's steps and triangulated with its boundary. Every
//! face here sizes at δ: a walked face by the theorems at
//! `sizing::sagitta_step` and `sizing::cone_grid_step`, every other from
//! its chart's cell bound as a first guess the certificate corrects
//! (below, "The correction").
//!
//! # Watertightness is inherited, not re-derived
//!
//! The polygon's mesh-vertex ids are the per-edge chord ids computed
//! once in 3-D (`crate::chords`) and consumed by both adjacent faces.
//! Chart coordinates only shape THIS face's triangulation; the 3-D
//! identification is by id.
//!
//! # Chart scope, stated
//!
//! Every chart constructs here, from the face's chart row
//! (`crate::chart_table`): the analytic charts — **cylinder**, **cone**,
//! **sphere**, **spheroid**, **torus** and **spindle sheet** — and, since M7's montage
//! skin-scenes unit, **described NURBS** (the loft/sweep walls; RATIONAL
//! faces since M8-5, whose Hessian bound is the second-order quotient
//! statement over the homogeneous nets).
//! The NURBS lane's certificate is the
//! hull-derived Hessian interpolation bound (`crate::nurbs_cert`:
//! derivation, covered-vs-refused inventory). Its boundary pcurves
//! are the four forms whose UV steps the chord pass can size, and
//! each has exactly one mint: `Harmonic` (the analytic charts' form,
//! reaching a NURBS chart only across a shared edge), `IsoLine`
//! (every loft/sweep wall boundary), `IsoArc` (the M8-3 arc rim's
//! rational-quadratic parameter) and `General` (the P-2 route's
//! interior-column `Intersection` image, and nothing else on this
//! head). The first three are closed forms of the image; `General` is
//! a spline, sized from its own differenced control net
//! (`geom_brep::Pcurve::speed_bound`) rather than a formula.
//!
//! An analytic arm's boundary images are the analytic mints' closed
//! forms, each read exactly at the chord pass's parameters: `Harmonic`
//! (rims, meridians, rulings), `Projected` (a circle tilted against the
//! chart, its inverse of the carrier), `FocalSection` (a cone's section
//! conic) and `Spiric` (a torus's plane section). The chord pass bounds
//! each image's UV step by the arm's lattice steps
//! (`geom_brep::Pcurve::speed_bound`) — except the cylinder arm's, which
//! is chorded at its target alone — and each triangle's certificate is
//! the row's. A singular row the loop passes (a sphere's or a spheroid's pole, a cone's
//! apex, a spindle sheet's apex) is a side of the trim polygon
//! ([`singular_row_shape`]): the loop's lift (`topo::Body::loop_lift`)
//! runs along the row through the face's turn there, so each run of the
//! loop between two such points already sits where the face is. A face
//! holding a row's point inside it winds about it, and the door refuses
//! it ([`TessellateError::DomainUnread`]). On every analytic arm a trim polygon wound
//! against the face refuses typed
//! ([`TessellateError::TrimLoopOrientation`]), and a triangle folded
//! over the chord beside it gets a point inside it and the face is
//! rebuilt, or refuses ([`TessellateError::FoldedTriangle`]). A side
//! this face and a face across both make is split where the patches join
//! (`crate::join`); the lane reads nothing about the faces across.
//! A **fitted** chart image (`Pcurve::Fitted`) meshes on a spline chart
//! as a stated net does, read through the net its door admitted
//! (`Pcurve::net`): the chord pass bounds its UV speed off that net, and
//! the points it walks are the drawn fit's, each within the fit's
//! certified envelope of the boundary it stands for. On every other chart
//! it refuses typed, as a stated net does.
//!
//! # The lattice metric
//!
//! No arm's CDT runs in raw UV: the cone arm's runs in its development
//! (below), a leaning chart's in the plane that shows its wall as it is
//! (`crate::nurbs_cert::Lean::plane`), every other arm's in the lattice
//! metric. Delaunay is not
//! stretch-invariant, and a ruled wall's lattice is a strip whose
//! columns are many times narrower than its rows (a lofted circle's
//! wall: `s_u/s_v ≈ 0.03`; a cone's, square in 3-D at its widest
//! radius `ρ`, `≈ 1/ρ` in (θ, v)); there, any point off the lattice — a trim
//! chord point between two rows, a band interface's foreign column, a
//! correction's point — has an empty circle many columns wide and a
//! sliver across them. So points enter the CDT at `(u/k, v)`, with `k`
//! the lattice metric (`crate::nurbs_cert::lattice_metric`, a power of
//! two near the mean realized aspect: of the NURBS schedule's bands, or
//! of an analytic arm's one uniform lattice; on the sphere arm the
//! chart's own metric at the trim box's mid latitude, `1/cos v_mid`),
//! where the lattice is near square. One face-wide `k` cannot square
//! bands whose aspects
//! spread far apart, so the NURBS schedule also raises a band's rows
//! when its columns stay too narrow over `k`
//! ([`crate::nurbs_cert::NurbsCellGrid::band_schedule`], **Rows for
//! narrow-column bands**). The map is applied after the crate's
//! coordinate floor (`crate::cdt`), which merges the band
//! `(0, 2⁻¹⁴²)` into `0.0` and is neither affine nor injective there;
//! the metric itself scales the axis that grows by a power of two, so
//! it is affine (constraint segments stay straight), exact and
//! injective on floored points, and two points are one CDT vertex
//! exactly when they are one location after the floor. It is `(u/k, v)`
//! times a uniform power of two: spade's predicates are exact under
//! that scale, but its bulk loader's hull walk compares against an
//! absolute `f64::EPSILON`, so the triangulation is not guaranteed the
//! one `(u/k, v)` itself would give, and nothing here relies on it
//! being. Only the CDT sees it: `meta`, the creases, the polygon's
//! orientation and every certificate read UV.
//!
//! # The development
//!
//! **A spline face that is a cone over a curve** (its patch affine in `v`
//! and one row of it a point, [`CollapsedSides::apex_row`]: a loft wall
//! from an arc to a corner) takes this plane too, with its rulings for
//! the cone's, for the reason below. Its angle is a chosen multiple of
//! `u` and its radius the distance in `v` from the point's row, so the
//! plane is no isometry, and what holds its triangles is its own
//! certificate ([`crate::nurbs_cert::NurbsCellGrid::cert_about`]). The
//! sector is all but closed and then stretched, so that a chord of the rim
//! is straight in it as it is in space ([`SPLINE_OPENING`]). That
//! certificate charges how far round the apex a triangle reaches and
//! nothing for its reach along a ruling, so where the boundary is a graph
//! over the angle the rulings to its points are edges
//! ([`TrimmedFace::lay_rulings`]) and the face needs no point inside it.
//!
//! A cone face's CDT runs in the cone's development
//! ([`crate::chart_table::AnalyticRow::development`]): the chart point
//! `(u, v)` at radius `σ·w`, `w` its slant from the apex
//! ([`crate::chart_table::Apex`]), and angle `σ·sin α·u`,
//! `σ = ±1` the face's nappe ([`developed`]). It is an isometry of the
//! nappe onto a plane sector, so the CDT is the surface's own Delaunay
//! triangulation, and it keeps the chart's orientation on either nappe.
//! Its reason is the apex. In the chart the apex is a row, the loop
//! keeps it once at each azimuth it meets it at, and a Delaunay
//! triangulation of the chart can join one apex copy to two points of
//! one column: three points of one ruling, a straight line of the
//! surface, so a triangle of zero area. In the development every copy is
//! one point and every column a ray from it, cut so each point of a
//! column is an exact multiple of one direction ([`developed`]): the
//! exact predicates read any three points of one column (one `u`, bit
//! for bit), or two and the apex, as collinear, and no triangle lies
//! along one. A ruling is one column but for an end vertex the walk reads
//! through its rim's image, which can sit a rounding off it
//! (`work/tesslane/a-rulings-end-vertex-read-through-its-rims-image-is-off-the-rulings-exact-line.md`);
//! a triangle that made of a ruling would have no area, and the winding
//! rule refuses it. Three points of a cone on one line
//! lie on a ruling (a line meets the quadric in two points or lies in
//! it), so no other triangle of zero area exists to make. A THIN triangle
//! is another matter, and nothing bounds it: beside a ruling a triangle's
//! `2·area/L²` goes as `(h/L)²`, and a needle cone's face through its
//! apex meshes certified triangles near `1e-10`
//! (`work/tesslane/a-needle-cone-face-meshes-thin-triangles-beside-its-rulings.md`).
//!
//! Near a small end the development puts points far apart in azimuth
//! close together, and its Delaunay triangulation joins them. Three things
//! answer that. The certificate is the flat triangle's own deviation
//! ([`cert::cert_cone`]): each chord at its own two radii and its own
//! azimuth difference, no chart box, so such a triangle is charged what it
//! sags, which goes as its smaller radius. And the rows are graded to
//! their own radius ([`AnalyticRow::lattice_rows`]), so the row next to a
//! small end stands a chord of the lattice's target from it rather than
//! many: under rows uniform in `v` a face ending near its apex holds
//! triangles truly past δ. And on a face more than a quarter turn round,
//! every gap between rows is graded to its lower radius
//! ([`reach_graded`]), so no triangle across it reaches far round the
//! axis: a triangle reaching past a quarter turn from two points of a
//! small end certifies and still winds into the surface.
//!
//! - **Which points are one CDT vertex.** Every copy of the apex is the
//!   origin. The development rounds, so it is not injective: the cut
//!   resolves a slant radius to `2⁻²⁷` of itself, a length that grows as
//!   the cone flattens toward a cylinder (`2⁻²⁷·r / sin α`). Consecutive
//!   points of the loop along one ruling that it puts at one point are a
//!   run ([`Run`]): the triangulation holds one vertex for them, and the
//!   emit pass gives each triangle there the run's point it stands on
//!   and adds the triangles between the run's points, each certified and
//!   wound on its true corners like any other ([`TrimmedFace::emit`]).
//!   A face whose polygon points would share a CDT vertex any other way
//!   (a point with the apex, points of two sides, a ruling side wholly
//!   inside the cut) refuses `SphereTrimShape { DevelopedMerge }` before
//!   its first attempt ([`developed_runs`]) rather than merge two mesh
//!   vertices. A lattice node is laid clear of every polygon point
//!   ([`lay`]), the apex among them, so none shares a vertex with one.
//!   [`crate::cdt::ids_at_two_uvs`] still reads UV locations, so it names
//!   the apex's id; the census of identified-vertex fan edges then counts
//!   the apex's one fan, whose edges a single vertex's fan uses twice at
//!   most.
//! - **The sector.** A face lies on one nappe (`singular_row_shape`
//!   refuses one on both, [`SphereTrimCause::BothNappes`]); a whole turn
//!   spans `2π·sin α < 2π`, so its seam ruling's two sides are two rays;
//!   a face through the apex meets it at the sector's corner; a loop
//!   meeting the apex twice is two wedges touching at the origin, which
//!   the even-odd classification reads as such.
//! - **What it moves.** The triangulation alone, and each kept triangle
//!   is still certified, so a different triangulation changes the
//!   triangles' shape, not what is guaranteed of them. Every other
//!   decision reads what it is about. The lattice's columns are the
//!   chart's, uniform in `u`, where the cell bound's azimuth step lives,
//!   and its rows stand a 3-D chord apart at their own radius. The
//!   certificate reads the flat triangle in space through its chart
//!   corners, which is neither the chart's box nor the development. The
//!   fold census reads the triangle's 3-D normal against the surface's.
//!   The polygon's orientation and the creases read the chart. A point
//!   the fold census inserts is the developed centroid read back to the chart
//!   ([`TrimmedFace::inside_point`]), strictly inside its triangle where
//!   the CDT runs.
//! - **Replay.** `sin` and `cos` are [`geom_core::Real`]'s, the pure-Rust
//!   `libm` every platform shares, and the read back is
//!   [`geom::Azimuth::near`], the angle door: what decides the
//!   triangulation replays bit for bit (D9).
//!
//! # C⁰ creases
//!
//! A NURBS face may carry interior knots of multiplicity equal to the
//! degree, where its first derivative may jump: a lofted circle's wall
//! has one per sub-arc joint. No triangle may cross one
//! (`NurbsCellGrid::cert` answers `+∞` for a box that does), so the
//! lane cuts its triangulation along each (`Creases`): boundary points
//! within rounding of a crease snap onto it, the lattice lays no node
//! within its clearance of one and gains a point on the crease at every
//! grid line across it, and the points on a crease are chained into
//! constraints. A boundary chord can only meet a
//! crease at a chord point, which an arc rim's schedule places
//! (`crate::chords`); any other boundary crossing one refuses typed, as
//! do creases in both directions.
//!
//! # The lattice keeps clear of the boundary
//!
//! A lattice node is laid only where the box [`BOUNDARY_CLEARANCE`] of
//! its own step each way, per chart axis, meets no side or point of the
//! trim polygon and no crease line ([`lay`]; `crates/mesh/README.md`
//! `[mesh.sizing]`). A node on a side would split it inside spade,
//! leaving this face triangulated against a sub-segment its neighbour
//! does not share (a T-junction), and a node within rounding of a side
//! or of a chord point makes a triangle with no area between them. The
//! lattice is laid without regard to the boundary, so both happen where
//! a boundary point sits on a lattice line; the clearance is what keeps
//! them from the triangulation, decided once, before the first attempt.
//! Nothing is merged or moved and nothing asks whether two points are
//! the same: the boundary point already there serves.
//!
//! - **The step is the node's own**: on an analytic chart the lattice's
//!   realized column step and its row's gap, the smaller of the two
//!   beside it where the rows are graded (the cone's); its band's on a
//!   spline chart, where a node on a cut line is laid by each band
//!   beside it at that band's steps, and a strip that the trim leaves
//!   past a cut reads its neighbour's
//!   ([`crate::nurbs_cert::BandSchedule::clearing_step`]).
//! - **Every loop is read**, a ring's sides as the outer loop's. A
//!   period seam the loop runs along and a singular row
//!   ([`singular_row_shape`]) are sides of the polygon like any other:
//!   the column nearest a seam ruling, or the row nearest a pole, is
//!   laid when it is a clearance away and not otherwise.
//! - **The plane is the one the CDT runs in** ([`Side`]): a flat triangle
//!   is a node on the line of a side where the triangulation holds that
//!   side straight. In the chart that is the chart segment against the
//!   node's chart rectangle, which the lattice metric scales together.
//!   In the cone's development it is the segment between the ends'
//!   developed points, which bows from the chart's chord toward the
//!   apex, against the image of the node's chart rectangle: the annular
//!   sector of its azimuths and slant lengths.
//! - **A face may lay no node.** A strip under two clearances wide loses
//!   every one; its triangles then stand on its boundary points, and the
//!   per-triangle certificate bounds each as it does any other.
//!
//! A point the lane places later is not held to the clearance. A fold's
//! is inside a kept triangle ([`TrimmedFace::inside_point`] says
//! how far down f64 holds that). A correction's is the middle of a kept
//! triangle's side that is no constraint, so it is on no side of the
//! polygon and on no crease link; it can stand nearer the boundary than
//! a clearance, and the triangles it makes there are held by their
//! certificates like any other. How far down f64 a side's middle stays
//! off the triangle's other sides is
//! `correction::tests::a_sides_middle_is_off_the_other_two_sides_down_to_eight_epsilons`'s
//! to say. A
//! point of the mesher's that still enters at an existing vertex, or
//! that a side or a crease link is realised through, refuses typed
//! ([`TessellateError::Triangulation`]): it is not dropped and the face
//! is not rebuilt around it.
//!
//! # The retry loop
//!
//! The lane rebuilds a face for two causes, each on its own budget: a
//! triangle folded over the chord beside it is split by a point inside
//! it, at most [`MAX_FOLD_ROUNDS`] times, and (below) a triangle read
//! over δ adds a point, at most
//! [`crate::correction::MAX_CORRECTION_ROUNDS`] times.
//! Lattice nodes are a fixed, (v, u)-sorted list computed once, before
//! the loop, and every arm appends, so indices only grow.
//! An attempt's interior positions belong to that attempt: the patch
//! this lane returns is the ACCEPTED attempt's, and a retried attempt's
//! points are dropped with it.
//!
//! ## The order of the two cures
//!
//! An attempt asks for one rebuild, and it reads its causes in the order
//! fold, correction. The correction is second because the fold decides
//! whether the triangulation is one this lane could return at all (a
//! triangle wound against its face), and its cure changes the triangles
//! it acts on: a fold is split by a point inside it, so the triangles a
//! certificate read over δ there are gone at the next attempt, and a
//! point added for one of them would stay in the face for good, since
//! nothing removes a point. So a triangle's reading over δ is acted on
//! only in a triangulation with no fold. (A side two faces can both make
//! is no cure of this loop: it is cut where `tessellate` joins the
//! patches, `crate::join`, from the corners each face's `Book` offers.)
//!
//! What follows from the order, each as built. No face of the suites
//! with its own first guess takes both cures, so the order is held on a
//! forced one
//! (`tests::a_face_takes_both_cures_fold_first_on_two_counts`):
//!
//! - **A fold at the fold budget's end refuses without a correction
//!   tried**, whatever the certificates read
//!   ([`TessellateError::FoldedTriangle`]): the fold arm returns before
//!   the correction is consulted.
//! - **A fold's point and a correction's point are both kept.** Neither
//!   cure removes a point, so a face's candidates only grow, and a
//!   correction's point outlives every later fold round.
//! - **The two budgets are two counts**: a correction's rebuild does not
//!   spend or reset the fold's, nor the other way round, and the fold
//!   count runs across every correction round.
//! - **Across attempts the two interleave.** The order is within one
//!   attempt. A correction's point makes new triangles, one of which
//!   may fold, so a face's rebuilds can run fold, correction, fold: the
//!   order says which cause an attempt acts on, not that every fold
//!   round comes before every correction round.
//!
//! # The correction
//!
//! A face's lattice and rim chords are sized at δ from its chart's cell
//! bound, the coarsest step the bound allows (`crates/mesh/README.md`
//! `[mesh.sizing]`). That is a first guess, and the certificate decides:
//! each triangle read over δ adds one point and the face is triangulated
//! again, under its own round budget. The rule, the budget, the verdict
//! that fires it and what becomes of a point that cannot be inserted are
//! [`crate::correction`]'s. This lane's part is where a side's middle is taken
//! ([`TrimmedFace::correction_point`]: in the chart, or in the cone's
//! development) and where the round stands in the retry loop (above,
//! "The order of the two cures").
//!
//! On a spline row the sliver's cure is the lattice metric and the row
//! raise (above), which make the lattice near square where the CDT runs
//! ([`crate::nurbs_cert::NurbsCellGrid::band_schedule`]); an added point
//! in a lattice still anisotropic there re-admits the empty circumcircle
//! beside itself (measured on the #316 leaf and a lofted circle's wall:
//! `work/tesslane/lofted-rational-walls-refuse-at-some-deltas`).
//!
//! A BOUNDARY point as intermediate is a
//! self-touching trim loop, refused typed
//! ([`TessellateError::SelfTouchingTrimLoop`]): a boundary point
//! inside another segment of the polygon, of its own loop or of another
//! (a ring touching its outer loop along a side). A loop through two vertices at
//! one point is not that shape; both are walk entries at one handle,
//! which [`Pinches`] reads. The refusal has no at-rest fixture:
//! hand-building a boundary point inside another segment at the mesh
//! layer would need a full body whose certified pcurve caches describe
//! a loop the mint pass itself refuses (`LoopNotClosed`/continuity) —
//! the arm stands as the backstop's tripwire (review MIN-1).

use std::collections::{HashMap, HashSet};

use geom::Surface;
use geom_brep::{Pcurve, PolygonOrientation};
use geom_core::period::Period;
use geom_core::{Band, Indeterminate, Point3};
use spade::handles::FixedVertexHandle;
use spade::{ConstrainedDelaunayTriangulation, Point2 as SpadePoint, Triangulation};
use topo::pcurves::{FaceLift, Lift};
use topo::{Body, EdgeKey, FaceKey};

use crate::cert;
use crate::chart_table::{AnalyticRow, ChartRow, RowEnd, SingularPoint, at_a_singular_point};
use crate::chords::ChordPass;
use crate::division::FaceDivision;
use crate::nurbs_cert::{FaceBounds, Lean, NurbsCellGrid, Rolled};
use crate::planar::{Pinches, Walk};
use crate::region::{Sides, classify_faces};
use crate::sizing::{SizingTols, ceil_count};
use crate::tessellate::{Patch, PatchVertex};
use crate::types::{SphereTrimCause, TessellateError};

/// The winding census's rebuilds of one face: each splits every folded
/// triangle by a point inside it, and a fold left after this many
/// refuses [`TessellateError::FoldedTriangle`]. **Termination.** A
/// typed-refusal backstop rather than a tuning knob, and its own: a fold
/// never spends a correction's round
/// ([`crate::correction::MAX_CORRECTION_ROUNDS`]). What it rests on,
/// measured: near a sphere's pole a fold's split can stand edge-on again
/// beside itself, and the loop converges on one limit point, the
/// centroid landing either side of it with the swing halving about every
/// two rounds until no triangle stands edge-on. Its value is set from the
/// rounds the suites' faces were measured to take (`crates/mesh/README.md`,
/// the termination bullet). A face whose splits multiply its
/// folds instead (that family at 10⁻⁷) does not converge at any budget,
/// and refuses as the fold ([`Rounds::curing_a_fold`]). The cure is the
/// sphere arm's plane
/// (`work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md`).
/// Read through [`budget`].
///
/// **The ceiling on one face's triangulations is the two budgets' sum
/// and one**: each rebuild raises one count, a count is raised only
/// below its budget, so a face is triangulated at most
/// `MAX_FOLD_ROUNDS + MAX_CORRECTION_ROUNDS + 1` times before it
/// is accepted or refuses.
const MAX_FOLD_ROUNDS: usize = 32;

/// The fold budget: `rounds`, or under `cfg(test)` an override a row
/// sets to reach an exhaustion through the real call path
/// (`tests::LAST_ATTEMPT`). The correction's budget has its own seam
/// (`correction::budget`).
fn budget(rounds: usize) -> usize {
    #[cfg(test)]
    if let Some(k) = tests::LAST_ATTEMPT.with(std::cell::Cell::get) {
        return k;
    }
    rounds
}

/// **A refusal of face `fk`'s attempt, as the face refuses**: while a
/// fold's split is being tried (`curing`), the cure's own debris (a
/// triangle of this face inside the rounding, `UnresolvedWinding` on
/// `fk`: the splits multiplied the folds until one stood edge-on) refuses
/// as the fold, which asked for the rebuild. Any other refusal is its
/// own, and keeps its type: nothing else is the cure's to rename. Only
/// that debris and the fold reach a cure today (measured over `mesh` and
/// `sweep`'s meshing modules at the three ε rows).
fn mid_cure(e: TessellateError, fk: FaceKey, curing: bool) -> TessellateError {
    let debris = matches!(e, TessellateError::UnresolvedWinding { face, .. } if face == fk);
    if curing && debris {
        TessellateError::FoldedTriangle { face: fk }
    } else {
        e
    }
}

/// The rebuilds one face has spent, by cause.
#[derive(Default)]
struct Rounds {
    folds: usize,
    corrections: usize,
    /// Whether the last rebuild was asked by a fold and the census has
    /// not yet read the attempt that follows: the cure's own debris before
    /// it (a triangle of this face inside the rounding) is the fold's.
    curing_a_fold: bool,
}

/// **How far a lattice node keeps from the face's boundary**, in its own
/// steps: a node is laid only where the box this share of its step each
/// way, per chart axis, meets no side or point of the trim polygon and no
/// crease line ([`lay`]; `crates/mesh/README.md` `[mesh.sizing]`).
/// **Quality, and a debt.** The value is temporary: the worst triangle
/// beside the boundary grows with it, and this one is small enough that
/// a face which meshes with no clearance still does. The value nobody
/// has to choose is 1/2, a node not laid where the boundary crosses its
/// own cell, and that waits on the bound for a boundary run
/// (`work/tesslane/the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound.md`).
/// Read by `tessellate`, which hands it to [`tessellate_trimmed`]; the
/// lane takes its clearance as a value ([`TrimmedFace::clearance`]).
pub(crate) const BOUNDARY_CLEARANCE: f64 = 1.0 / 16.0;

/// **Whether the walk takes a face** (`crate::ruled_walk`): a cylinder
/// (of either kind) or cone face with no ring whose lift is two rows, its rims, or a rim
/// and the apex. The shape is read from the outer lift's image forms
/// ([`straight_row`]): an image that holds the chart's `u` is a straight
/// side and one that holds `v` is a rim, and the loop is one of the
/// walk's two shapes (`ruled_walk::rim_runs`): two runs of rims with no
/// vertex at a cone's apex, or one run whose sides meet at the apex. A
/// face with an image on no coordinate line takes the lattice. The apex
/// is the face's `singular` vertices, the one decision the polygon reads
/// it by ([`singular_vertices`]). A side through the apex onto the other
/// nappe holds the apex inside an edge, which no finished body has:
/// finish refuses a chart singularity in a face's closure that is not a
/// vertex (`topo::ValidationError::ChartSingularityNotAVertex`).
fn walkable(surface: &Surface<f64>, lift: &FaceLift<f64>, apex: impl FnOnce() -> bool) -> bool {
    if !matches!(
        surface,
        Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } | Surface::Cone(_)
    ) || !lift.rings().is_empty()
    {
        return false;
    }
    let Some(line) = lift
        .outer()
        .iter()
        .map(straight_row)
        .collect::<Option<Vec<bool>>>()
    else {
        return false;
    };
    match crate::ruled_walk::rim_runs(&line) {
        1 => apex(),
        2 => !apex(),
        _ => false,
    }
}

/// **The analytic row of a face the chart lane lays a lattice on**, or
/// `None` where it lays none: a face off an analytic chart, or one the
/// walk takes ([`walkable`]). `lift` is the face's domain
/// ([`face_domain`]), and the apex the walk reads, only on a face of the
/// walk's shape, is a loop vertex on a singular point of the row at
/// `band`, as [`singular_vertices`] reads it. A vertex whose place there
/// the band does not decide answers `None`: the lane refuses that face
/// at its own turn. The division of the turn reads its runs here
/// (`crate::division`).
pub(crate) fn lattice_row<'s>(
    body: &Body<f64>,
    fk: FaceKey,
    surface: &'s Surface<f64>,
    lift: &FaceLift<f64>,
    band: geom_core::Band,
) -> Option<AnalyticRow<'s>> {
    let row = AnalyticRow::of(body, fk, surface).ok()?;
    let mut undecided = false;
    let apex = || {
        let mut apex = false;
        for lifted in every_loop(lift).flat_map(Lift::rows) {
            let ends = body
                .get_half_edge(lifted.half_edge)
                .and_then(|he| body.edge_vertices(he.edge));
            let Some((a, b)) = ends else {
                undecided = true;
                return false;
            };
            for vk in [a, b] {
                match topo::readback::vertex_point(body, vk).map(|p| row.is_singular(p, band)) {
                    Ok(Ok(at)) => apex |= at,
                    _ => undecided = true,
                }
            }
        }
        apex
    };
    let walks = walkable(surface, lift, apex);
    (!walks && !undecided).then_some(row)
}

/// **The chart points row `i` of `lift` runs between**, its entry and its
/// exit: the trim polygon's corners there ([`loop_polygon`]), and what the
/// division reads a rim's ends as (`crate::division`).
pub(crate) fn row_ends(
    lift: &Lift<f64>,
    i: usize,
) -> (geom_core::Point2<f64>, geom_core::Point2<f64>) {
    (lift.joint_point(i), lift.exit_point(i))
}

/// **The chart axis a boundary image holds**: `U` where it is a ruling
/// (its `u` held), `V` where it is a rim (its `v` held), `None` where it
/// lies on no coordinate line. The one read of which a row is, for the walk
/// ([`straight_row`]) and for the division's rims (`crate::division`).
pub(crate) fn held_axis(image: &geom_brep::Pcurve<f64>) -> Option<geom_brep::ChartAxis> {
    image.coordinate_line().map(|held| held.line.axis)
}

/// Whether a lifted row is a straight side of a ruled chart: `Some(true)`
/// where its image holds the chart's `u` (a ruling), `Some(false)` where
/// it holds `v` (a rim), `None` where it lies on no coordinate line
/// ([`held_axis`]).
fn straight_row(row: &topo::pcurves::LiftedRow<f64>) -> Option<bool> {
    held_axis(row.image.placed()?).map(|axis| axis == geom_brep::ChartAxis::U)
}

/// **Each edge of the face's loops that is a straight side**
/// ([`straight_row`]: its image holds the chart's `u`), by its key: what
/// the walk and the cone's development read a polygon side as.
fn straight_sides(
    body: &Body<f64>,
    lift: &FaceLift<f64>,
) -> Result<HashMap<EdgeKey, bool>, TessellateError> {
    every_loop(lift)
        .flat_map(Lift::rows)
        .map(|row| {
            let he = body
                .get_half_edge(row.half_edge)
                .ok_or(TessellateError::MissingEntity { what: "half-edge" })?;
            Ok((he.edge, straight_row(row) == Some(true)))
        })
        .collect()
}

/// Whether the polygon side from point `i` is a straight side: every
/// polygon edge is an edge of the face's loops, whose sides
/// [`straight_sides`] read.
fn is_straight(straight: &HashMap<EdgeKey, bool>, polygon: &TrimPolygon, i: usize) -> bool {
    let ek = polygon.edges[i];
    straight.get(&ek).copied().unwrap_or_else(|| {
        unreachable!("polygon edge {ek:?} is an edge of the face's loops, whose sides were read")
    })
}

/// Whether the trim polygon lies on one meridian: every point at one end
/// of the box `(u0, u1)` in `u`, and the same mesh points at both ends
/// (`AnalyticRow::lattice_rows`' floor).
fn on_one_meridian(polygon: &TrimPolygon, (u0, u1): (f64, f64)) -> bool {
    let ends = |at: f64| -> HashSet<u32> {
        polygon
            .points
            .iter()
            .filter(|p| p.0 == at)
            .map(|p| p.2)
            .collect()
    };
    u0 < u1 && polygon.points.iter().all(|&(u, _, _)| u == u0 || u == u1) && ends(u0) == ends(u1)
}

/// **The chart lane's steps on an analytic chart** `(h_u, h_v)`: the
/// row's steps ([`AnalyticRow::steps`]) at `target`, which the lane and
/// the chord pass hand it as δ. The chord pass reads the same steps to bound each
/// boundary chord's UV step (`chords::tighten`), so the lattice and the
/// trim polygon are sized from one value.
pub(crate) fn arm_steps(row: &AnalyticRow<'_>, target: f64) -> (f64, f64) {
    row.steps(crate::correction::first_guess_target(target))
}

/// **A trimmed face's domain**: its outer loop's lift and each ring's,
/// placed in the outer loop's sheet by the door ([`topo::Body::face_lift`])
/// at the run's band. The tessellation reads it once per face and hands
/// the one value to the memo key and to [`tessellate_trimmed`].
///
/// # Errors
///
/// [`TessellateError::DomainUnread`] with the door's cause: the lane's one
/// refusal of a loop that does not close in the chart or a ring with no
/// one place. A finished body stores every loop's lift and holds no loop
/// that is one vertex, so those causes panic.
pub(crate) fn face_domain(
    body: &Body<f64>,
    fk: FaceKey,
    band: geom_core::Band,
) -> Result<FaceLift<f64>, TessellateError> {
    use topo::pcurves::RingPlacementError as R;
    body.face_lift(fk, band).map_err(|cause| {
        if let R::Gap(_) | R::OuterEmpty | R::RingEmpty { .. } = cause {
            unreachable!("face {fk:?} of a finished body: {cause:?}, which tier 2 refuses at rest");
        }
        TessellateError::DomainUnread {
            face: fk,
            cause: Box::new(cause),
        }
    })
}

/// Tessellates one trimmed curved face (module docs) over its domain
/// `lift` ([`face_domain`]): pcurve-driven UV polygon, interior grid, CDT
/// with even-odd classification, and the chart row's certificate per
/// triangle ([`ChartRow::cert`]).
#[allow(clippy::too_many_arguments)] // the face, its domain, and what the run shares
pub(crate) fn tessellate_trimmed(
    body: &Body<f64>,
    fk: FaceKey,
    surface: &Surface<f64>,
    chords: &ChordPass,
    shared: &[Point3<f64>],
    tol: &SizingTols,
    bounds: &FaceBounds,
    lift: &FaceLift<f64>,
    clearance: f64,
    division: Option<(&FaceDivision, Means)>,
) -> Result<Laid, TessellateError> {
    let face = body
        .get_face(fk)
        .ok_or(TessellateError::MissingEntity { what: "face" })?;
    // The face's chart row (`crate::chart_table`). A spline face's is the
    // cell table under this FACE's key, which the chord pass assembled
    // from the same `Surface::spline_chart()` this lane reads: the memo
    // holds it, and the row borrows it.
    let row = ChartRow::of(body, fk, surface, bounds)?;
    // A spline chart's C⁰ creases; an analytic chart has none.
    let creases = match row {
        ChartRow::Spline { grid, .. } => match surface.spline_chart() {
            Some(chart) => Creases::of(grid, chart, fk)?,
            None => None,
        },
        ChartRow::Analytic(_) => None,
    };
    let spline = match row {
        ChartRow::Spline { .. } => Some(row.lean()),
        ChartRow::Analytic(_) => None,
    };
    let (row, singular, polygon) = face_polygon(PolygonOf {
        body,
        fk,
        surface,
        row,
        lift,
        creases: creases.as_ref(),
        chords,
        shared,
        band: tol.band,
        delta: tol.delta,
    })?;
    let orientation = trim_orientation(fk, face.sense, spline.is_some(), &polygon)?;
    // THE TWO EMITTERS: a cylinder or cone face whose lift is two rows is
    // walked, and every other face takes the lattice.
    let straight = straight_sides(body, lift)?;
    if let ChartRow::Analytic(ref a) = row
        && walkable(surface, lift, || !singular.is_empty())
    {
        assert!(
            division.is_none(),
            "face {fk:?}: the walk takes it, so it lays no lattice and is in no run"
        );
        return walk_face(body, fk, a, &straight, &polygon, &singular, shared, tol)
            .map(Laid::Patch);
    }
    // A CHART WITH SINGULAR POINTS keeps its polygon to the shapes
    // `singular_row_shape` admits: no point past a row that ends the
    // chart, no face on both sides of one inside it. #678's fan is kept
    // off the lattice by `repeat_columns`.
    if let ChartRow::Analytic(ref a) = row
        && !a.singular_points().is_empty()
    {
        singular_row_shape(fk, a.singular_points(), &singular, &polygon)?;
    }

    // The lattice, over the trim box: on an analytic chart a uniform
    // one at the row's steps at the face's target (`arm_steps`); on a
    // spline chart bands of rows, each at the steps that what the
    // certificate charges it allows at the lane's lattice budget
    // (`NurbsCellGrid::band_schedule`).
    let (mut u0, mut u1, mut v0, mut v1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &(u, v, _) in &polygon.points {
        u0 = u0.min(u);
        u1 = u1.max(u);
        v0 = v0.min(v);
        v1 = v1.max(v);
    }
    let opens_in_rulings =
        row.spline_apex().is_some() && polygon.is_radial(|id| singular.contains(&id));
    let (lattice, nurbs_stats, metric) = match row {
        ChartRow::Analytic(ref a) => {
            // The row's steps at the face's target, the steps the chord
            // pass bounded this face's boundary UV steps by (`arm_steps`),
            // and the lattice the row lays from them: its columns counted at
            // the angular width, its rows from that width.
            let (hu, hv) = arm_steps(a, tol.delta);
            let (columns, column_step) =
                lattice_columns(a, &polygon, (u0, u1), division.map(|(d, _)| (d, fk)), hu)?;
            let nu = columns.len() + 1;
            let width = a.width(geom_brep::ChartAxis::U, hu);
            let rows =
                a.lattice_rows((v0, v1), (width, hv), on_one_meridian(&polygon, (u0, u1)))?;
            let rows = match a.development() {
                Some((sin_alpha, apex)) => reach_graded(
                    (v0, v1),
                    &rows,
                    (sin_alpha, apex),
                    u1 - u0,
                    !singular.is_empty(),
                )?,
                None => rows,
            };
            (
                lattice_candidates(&columns, column_step, (v0, v1), &rows),
                None,
                // The cone's CDT runs in its development and reads no
                // metric; every other arm's rows are uniform, one fewer
                // than their gaps, and a cylinder's none, so its one gap is
                // the window's height ([`AnalyticRow::trimmed_metric`] says what
                // that plane is for).
                match a.development() {
                    Some(_) => 1.0,
                    None => a.trimmed_metric((u0, u1), (v0, v1), (nu, rows.len() + 1)),
                },
            )
        }
        ChartRow::Spline { grid, apex } => {
            // Rows are what keeps a triangle from reaching round the apex
            // where the rulings are not laid.
            let (mut cand, stats) = per_cell_candidates(
                grid,
                (u0, u1),
                (v0, v1),
                crate::nurbs_cert::lattice_budget(tol.delta),
                apex.filter(|_| opens_in_rulings),
            )?;
            if let Some(c) = &creases {
                c.cut_candidates(&mut cand)?;
            }
            (cand, Some(stats), stats.metric)
        }
    };
    // THE FALSIFICATION ACCUMULATOR, deliberately OUTSIDE the retry
    // loop and reset by nothing.
    //
    // Two obligations share the deviation samples and they want
    // different scopes. The CSV's `worst_dev` / `dev_samples` describe
    // the mesh that was KEPT, so they are per-attempt (below). The
    // falsification — was any triangle's measured deviation ever above
    // its own certificate — is about every triangle this face
    // TESSELLATED, discarded attempts included: a certificate that
    // fails on a triangle we then threw away has still failed, and a
    // falsifier that stops watching a case is the defect it exists to
    // catch. So `worst_ratio` accumulates across attempts and is
    // handed over once, at the end.
    let mut falsification = Falsification {
        worst_ratio: f64::NAN,
        ratio_samples: 0,
    };
    // The CSV's deviation columns and the face's worst certificate.
    // These describe ONE attempt — the one the face exits on — and are
    // reset at the top of each; `worst_ratio` above deliberately is
    // not. They live out here so the single hand-off below can read
    // them whichever way the loop ends.
    let mut measure = AttemptMeasure::fresh();
    // THE FACE'S ONE EXIT. Every path out of the retry loop lands
    // here, so the measurement hand-off below is on all of them —
    // including the two typed REFUSALS, which is the case the
    // falsification accumulator above exists for. It is never `None`
    // after the loop: an attempt asks for a rebuild only within its
    // cause's budget (`Rounds`), so the loop ends accepting or refusing.
    let mut outcome: Option<Result<Laid, TessellateError>> = None;
    let plane = CdtPlane::of(&row, metric, &polygon, &singular);
    let runs = developed_runs(plane, &polygon, &singular, &|i| {
        is_straight(&straight, &polygon, i)
    })
    .map_err(|i| TessellateError::SphereTrimShape {
        face: fk,
        edge: polygon.edges[i],
        cause: SphereTrimCause::DevelopedMerge,
    })?;
    let trimmed = TrimmedFace {
        fk,
        sense: face.sense,
        orientation,
        metric,
        surface,
        row: &row,
        singular: &singular,
        polygon: &polygon,
        creases: creases.as_ref(),
        shared,
        tol,
        runs: &runs,
        clearance,
        opens_in_rulings,
    };
    // The lattice the face lays: every node clear of the boundary
    // (`TrimmedFace::lay`), decided once, here. The retry loop appends
    // fold points, each strictly inside a kept triangle, and correction
    // points, each on a kept triangle's free side.
    let (mut candidates, met) = trimmed.lay(&lattice, division.is_some());
    let mut rounds = Rounds::default();
    for attempt in 0..=budget(MAX_FOLD_ROUNDS) + crate::correction::budget() {
        // THIS ATTEMPT's columns, cleared at its FIRST line: a
        // discarded attempt's triangles must not contribute to numbers
        // that describe the mesh the face exits on, and every path out
        // of this loop — including the ones that leave before the emit
        // pass — reaches the hand-off below. (`worst_ratio` is
        // deliberately not among them; see above.)
        measure = AttemptMeasure::fresh();
        match trimmed.attempt(
            &mut rounds,
            &mut candidates,
            &mut measure,
            &mut falsification,
        ) {
            Ok(Next::Rebuild) => {
                if attempt == 0
                    && let Some((d, Means::Read)) = division
                {
                    let points = declines(&DeclineRead {
                        body,
                        fk,
                        division: d,
                        window: (u0, u1),
                        polygon: &polygon,
                        lattice: &lattice,
                        met: &met,
                        folded: &measure.folded,
                    })?;
                    if !points.is_empty() {
                        return Ok(Laid::Declines(points));
                    }
                }
            }
            Ok(Next::Accept(patch)) => {
                outcome = Some(Ok(Laid::Patch(patch)));
                break;
            }
            Err(e) => {
                outcome = Some(Err(mid_cure(e, fk, rounds.curing_a_fold)));
                break;
            }
        }
    }
    crate::correction::note_rounds(rounds.corrections);

    // BUDGET METER (dead in normal runs): this face's measurements,
    // handed over ONCE, however the face ENDED — everything derivable
    // downstream is derived downstream (`crate::budget`, issue #320 /
    // TESS-SPAN). The certified bounds are the ones the sizing above
    // already read; nothing is recomputed for the meter.
    //
    // A refused face is measured too, and that is the point: the
    // falsification `worst_ratio` carries is about every triangle this
    // face TESSELLATED, and a face whose certificate was exceeded is
    // the likeliest carrier of a violating sample there is. The other
    // columns describe the attempt the face exited on — for a refusal
    // that is the attempt that lost, which is the only mesh there was.
    if crate::budget::armed()
        && let (Some(stats), ChartRow::Spline { grid, .. }) = (nurbs_stats, &row)
    {
        let patch = grid.patch();
        let budget = crate::nurbs_cert::lattice_budget(tol.delta);
        crate::budget::note_face(crate::budget::FaceMeasure {
            face: fk,
            u: (u0, u1),
            v: (v0, v1),
            delta_s: budget,
            grid_cells: stats.grid_cells,
            bands: stats.bands,
            cap_bands: stats.cap_bands,
            // No band is projected; the column stays for the CSV's shape
            // until the budget lane's re-cut drops it
            // (`work/instr/snap-bands-column-reads-zero-since-the-snap-retired`).
            snap_bands: 0,
            realized_aspect: stats.realized_aspect,
            muu: patch.muu,
            muv: patch.muv,
            mvv: patch.mvv,
            mu1: patch.mu1,
            mv1: patch.mv1,
            patch_steps: grid.steps(budget),
            cells: grid
                .cells()
                .map(|c| crate::budget::CellMeasure {
                    u: c.u,
                    v: c.v,
                    muu: c.bound.muu,
                    muv: c.bound.muv,
                    mvv: c.bound.mvv,
                    mu1: c.bound.mu1,
                    mv1: c.bound.mv1,
                    steps: {
                        let s = grid.split(&c.bound, budget);
                        (s.hu, s.hv)
                    },
                })
                .collect(),
            worst_cert: measure.verdict.worst(),
            worst_dev: measure.worst_dev,
            worst_dev_cert: measure.worst_dev_cert,
            worst_ratio: falsification.worst_ratio,
            dev_samples: measure.dev_samples,
        });
    }
    outcome.unwrap_or_else(|| {
        unreachable!(
            "the last attempt accepts or refuses: `TrimmedFace::attempt` asks for a \
             rebuild only within its cause's budget, and the loop runs both budgets' \
             rounds and one more"
        )
    })
}

/// Handle-index → (mesh id or grid candidate index, uv).
#[derive(Clone, Copy)]
enum Slot {
    Boundary(u32),
    Grid(usize),
}

/// The falsification accumulator [`tessellate_trimmed`] carries across
/// attempts (its comment there says why it is never reset).
struct Falsification {
    worst_ratio: f64,
    ratio_samples: u64,
}

/// One attempt's measurements: the budget CSV's deviation columns and
/// the face's worst certificate, reset at the top of each attempt.
struct AttemptMeasure {
    /// The attempt's certificate verdict over its triangles.
    verdict: cert::FaceVerdict,
    worst_dev: f64,
    worst_dev_cert: f64,
    dev_samples: u64,
    /// The attempt's triangles read folded, by their corners: what the
    /// clearance's means reads of a first attempt ([`declines`]).
    folded: Vec<[Corner; 3]>,
}

impl AttemptMeasure {
    fn fresh() -> Self {
        Self {
            verdict: cert::FaceVerdict::new(),
            worst_dev: f64::NAN,
            worst_dev_cert: f64::NAN,
            dev_samples: 0,
            folded: Vec::new(),
        }
    }
}

/// **What the chart lane makes of a face**: its patch, or the division
/// points the clearance's means does not lay, in which case the face is
/// meshed again with its run's division laid without them
/// (`crates/mesh/README.md` `[mesh.sizing]`, the clearance bullet).
pub(crate) enum Laid {
    Patch(Patch),
    Declines(Vec<crate::division::DivisionPoint>),
}

/// What an attempt that did not refuse asks of the retry loop.
enum Next {
    /// Rebuild: a fold's or a correction's points appended.
    Rebuild,
    /// The attempt's patch, accepted.
    Accept(Patch),
}

/// What every attempt on one face reads and none changes.
struct TrimmedFace<'a> {
    fk: FaceKey,
    /// How far the face's lattice keeps from its boundary, in a node's
    /// own steps ([`lay`]): [`BOUNDARY_CLEARANCE`] from `tessellate`.
    clearance: f64,
    /// The face's orientation sense: its outward normal is the
    /// surface's when true ([`Self::folded`]).
    sense: geom_brep::FaceSense,
    /// The trim polygon's orientation in the chart
    /// ([`trim_orientation`]), which the emitted triangles take. It is
    /// the polygon's and not `sense` restated: on the spline arm
    /// nothing compares the two. `None` where a loop's signed area reads
    /// neither way, which refuses once the loops are known to bound a
    /// region (`attempt`).
    orientation: Option<PolygonOrientation>,
    /// The lattice metric `k`: in the chart, points enter the CDT at
    /// `(u/k, v)` times a uniform power of two, scaling the axis that
    /// grows ([`Self::plane`]).
    metric: f64,
    surface: &'a Surface<f64>,
    row: &'a ChartRow<'a>,
    /// The mesh ids of the loop's vertices that are the chart's singular
    /// points ([`singular_vertices`]).
    singular: &'a HashSet<u32>,
    /// Every loop of the face's domain ([`TrimPolygon`]).
    polygon: &'a TrimPolygon,
    creases: Option<&'a Creases>,
    shared: &'a [Point3<f64>],
    tol: &'a SizingTols,
    /// The runs of the polygon the development holds as one CDT vertex
    /// each ([`developed_runs`]); none in the chart.
    runs: &'a [Run],
    /// Whether the face is triangulated along the rulings to its boundary's
    /// points ([`Self::lay_rulings`]).
    opens_in_rulings: bool,
}

/// One attempt's triangulation, between inserting its points and
/// emitting its triangles.
struct Cdt {
    /// The triangulation, in the plane the face's CDT runs in
    /// ([`cdt_point`]).
    cdt: ConstrainedDelaunayTriangulation<SpadePoint<f64>>,
    /// The first entry's slot at each handle; [`Pinches`] overrides
    /// a boundary slot per triangle at a pinch handle.
    meta: Vec<(f64, f64, Slot)>,
    /// The trim polygon's handles, in walk order.
    handles: Vec<FixedVertexHandle>,
    /// Every vertex exactly on a crease, with the crease and its
    /// position along it: the crease lines' constraint chain.
    on_crease: Vec<(f64, f64, FixedVertexHandle)>,
    /// The walk's pinch handles ([`Pinches`]).
    pinches: Pinches,
}

/// What the emit pass hands back: the attempt's patch, unless a cure
/// takes another round.
struct Emitted {
    interior: Vec<Point3<f64>>,
    /// The even-odd fill the triangles were kept by, per CDT face.
    inside: Vec<bool>,
    triangles: Vec<[PatchVertex; 3]>,
    /// The points of the triangles read over δ ([`crate::correction`]).
    refine: crate::correction::Pass,
    /// A point inside each kept triangle wound against the face
    /// ([`TrimmedFace::folded`]), to insert and rebuild.
    folds: Vec<(f64, f64)>,
    /// Each kept triangle's chart corners, for the face's offers
    /// (`crate::join`).
    book: crate::join::Book,
}

impl TrimmedFace<'_> {
    /// **The plane the CDT runs in**: the cone's development on the
    /// face's nappe ([`nappe`]; `singular_row_shape` has refused a face
    /// on both), or the chart in the lattice metric.
    fn plane(&self) -> CdtPlane {
        CdtPlane::of(self.row, self.metric, self.polygon, self.singular)
    }

    /// `(u, v)` as the CDT sees it, off the chart's singular vertex
    /// ([`cdt_point`]).
    #[cfg(test)]
    fn cdt_point(&self, u: f64, v: f64) -> SpadePoint<f64> {
        cdt_point(self.plane(), u, v, false)
    }

    /// **The point a kept triangle's fold split inserts, and the
    /// correction's for a triangle of three constraint sides**, inside
    /// the triangle where the CDT runs, in exact arithmetic: in
    /// the chart, the centroid of its corners. In the development, the centroid of its
    /// developed corners (`at`), read back to the chart: its angle by
    /// [`geom::Azimuth::near`] about the developed angle of a corner off
    /// the apex (a triangle has one, its angle at the apex under half a
    /// turn), its radius as its length. The chart centroid is no answer
    /// there: the development bends the chart's straight lines, and at
    /// an apex corner the chart holds the apex at one copy's `u`, which
    /// is any azimuth.
    ///
    /// **In f64 it is strictly inside down to a stated thinness** (the
    /// chart's is [`crate::correction::chart_centroid`]'s premise), held
    /// by `a_point_placed_inside_a_kept_triangle_is_strictly_inside_it`
    /// to spade's exact location: in the chart, a triangle at least four
    /// epsilons of its largest coordinate high; in the development, one
    /// whose height over its longest side is at least `2⁻²⁵` of its
    /// farthest radius, [`developed`]'s cut. A thinner developed triangle's
    /// point can land on its side, where the lane refuses
    /// (`work/tesslane/a-point-placed-inside-a-developed-needle-triangle-can-land-on-its-side.md`).
    fn inside_point(
        plane: CdtPlane,
        uv: &[[f64; 2]; 3],
        at: [SpadePoint<f64>; 3],
        apex: [bool; 3],
    ) -> (f64, f64) {
        match plane {
            CdtPlane::Lattice { .. } | CdtPlane::Rolled(_) => crate::correction::chart_centroid(uv),
            CdtPlane::Development {
                sin_alpha,
                nappe,
                apex: held,
                ..
            } => {
                let at = at.map(|p| plane.unstretched(p));
                let g = SpadePoint::new(
                    (at[0].x + at[1].x + at[2].x) / 3.0,
                    (at[0].y + at[1].y + at[2].y) / 3.0,
                );
                let k = apex.iter().position(|&a| !a).unwrap_or(0);
                let turn = nappe * sin_alpha;
                // `Azimuth::of` takes `(y, x)`, atan2's order, and the
                // development puts a point at `r·(sin θ, cos θ)`: its first
                // coordinate is the angle's sine, so it goes first, and the
                // angle read is `θ` itself.
                let direction = geom::Azimuth::of(g.x, g.y);
                let theta = direction.near(turn * uv[k][0]);
                (theta / turn, held + nappe * direction.length())
            }
        }
    }

    /// **The point a triangle read over δ adds**: [`crate::correction::point`]'s
    /// rule, with a side's middle taken where this lane's CDT runs. In
    /// the lattice plane that is the chart middle (the metric scales each
    /// axis and keeps middles). In the development it is the middle of
    /// the side's developed ends, read back to the chart as
    /// [`Self::inside_point`] reads a developed point back: of the
    /// triangle that is the middle three times, at the azimuth of the
    /// side's end that is no apex. Three constraint sides take
    /// [`Self::inside_point`]. `on` is the surface's point there
    /// ([`ChartRow::point`]).
    fn correction_point(
        plane: CdtPlane,
        on: impl Fn((f64, f64)) -> Point3<f64>,
        uv: &[[f64; 2]; 3],
        at: [SpadePoint<f64>; 3],
        apex: [bool; 3],
        p: [Point3<f64>; 3],
        free: [bool; 3],
    ) -> (f64, f64) {
        let middle = |k: usize| {
            let j = (k + 1) % 3;
            match plane {
                CdtPlane::Lattice { .. } | CdtPlane::Rolled(_) => {
                    crate::correction::chart_middle(uv, k)
                }
                CdtPlane::Development { .. } => {
                    let m = SpadePoint::new(
                        geom::mid_param(at[k].x, at[j].x),
                        geom::mid_param(at[k].y, at[j].y),
                    );
                    let near = if apex[k] { uv[j] } else { uv[k] };
                    Self::inside_point(plane, &[near; 3], [m; 3], [false; 3])
                }
            }
        };
        crate::correction::point(on, p, free, middle, || {
            Self::inside_point(plane, uv, at, apex)
        })
    }

    /// The lattice the face lays ([`lay`]) at its clearance.
    fn lay(&self, nodes: &[Node], note: bool) -> Laying {
        lay(
            nodes,
            self.clearance,
            self.plane(),
            self.polygon,
            self.singular,
            self.creases,
            note,
        )
    }

    /// Whether a triangle with `normal` and corners `tri` is folded
    /// against the face ([`crate::validate::folded`]), on an analytic arm.
    /// On the spline arm `false` means not read: a spline face's
    /// triangles take their winding from the trim polygon's orientation
    /// (`trim_orientation`), and `validate::resolved_normal` holds each one
    /// resolved.
    fn folded(
        &self,
        normal: geom_core::Vec3<f64>,
        tri: [Point3<f64>; 3],
        singular: [bool; 3],
    ) -> bool {
        match self.row {
            ChartRow::Analytic(a) => a.folded(self.sense, normal, tri, singular),
            ChartRow::Spline { .. } => false,
        }
    }

    /// A triangle's chart corners. Every point of a spline chart's
    /// collapsed row is its one vertex, so a corner there is read under
    /// the middle of the other two, where the triangle's chart box is
    /// the one they span: the polygon holds the vertex only at the
    /// columns its loop meets it at.
    fn off_the_apex_row(&self, corners: [Corner; 3]) -> [[f64; 2]; 3] {
        let mut uv = corners.map(|c| c.uv);
        if self.row.spline_apex().is_some()
            && let Some(k) = corners.iter().position(|c| c.is_singular(self.singular))
        {
            uv[k][0] = geom::mid_param(uv[(k + 1) % 3][0], uv[(k + 2) % 3][0]);
        }
        uv
    }

    /// One attempt of the retry loop (module docs): the points, the
    /// boundary constraints, the crease chain, the emit pass, then a
    /// cure's rebuild or the verdict. `rounds` is the fold rebuilds and
    /// the correction's rounds run so far, each read against its own
    /// budget.
    fn attempt(
        &self,
        rounds: &mut Rounds,
        candidates: &mut Vec<(f64, f64)>,
        measure: &mut AttemptMeasure,
        falsification: &mut Falsification,
    ) -> Result<Next, TessellateError> {
        let fk = self.fk;
        let mut at = self.insert_points(candidates)?;
        let sides = self.constrain_boundary(&mut at)?;
        crate::region::require_a_region(fk, &sides)?;
        let Some(orientation) = self.orientation else {
            return Err(TessellateError::TrimLoopOrientation { face: fk });
        };
        self.chain_crease_lines(&mut at)?;
        if self.opens_in_rulings {
            self.lay_rulings(&mut at);
        }
        let Emitted {
            interior,
            triangles,
            refine,
            folds,
            book,
            inside,
        } = self.emit(&at, &sides, orientation, candidates, measure, falsification)?;
        // THE WINDING CENSUS (every analytic arm): a triangle whose
        // normal points into the surface is folded over the chord beside
        // it — a lattice point inside the UV polygon but past the 3-D
        // chord, within the boundary arc's sagitta, or a triangle of
        // boundary points across such an arc (where the chord's-lens rule,
        // `crate::lens`, has not cut it). A point strictly inside it
        // where the CDT runs (`TrimmedFace::inside_point`) is inserted and
        // the face rebuilt, which takes the fold apart; one the retry
        // budget does not clear refuses typed.
        if !folds.is_empty() {
            if rounds.folds == budget(MAX_FOLD_ROUNDS) {
                return Err(TessellateError::FoldedTriangle { face: fk });
            }
            rounds.folds += 1;
            rounds.curing_a_fold = true;
            candidates.extend(folds);
            return Ok(Next::Rebuild);
        }
        // No fold is left: the cure is done, and what follows refuses as
        // itself.
        rounds.curing_a_fold = false;
        // THE CORRECTION (module docs): every triangle read over δ has
        // queued a point, and the face is triangulated again with them.
        if let Some(points) = refine.round(&measure.verdict, rounds.corrections) {
            rounds.corrections += 1;
            candidates.extend(points);
            return Ok(Next::Rebuild);
        }
        measure.verdict.refusal(fk, self.tol.delta)?;
        crate::region::require_fill_bounds_face(fk, &at.cdt, &sides, &inside)?;
        // D2 addendum row 5, the same re-derivation `tessellate`'s join
        // makes across patches, for the same class (issue 897): an edge
        // incident to a vertex this walk placed at two distinct UV
        // locations, used more than twice inside ONE patch, is the
        // non-manifold state the duplicate-id drop in `emit` is claimed
        // never to produce. On an analytic chart this lane's sources of
        // such a vertex are one vertex on two branches, a seam's double
        // traversal (on one branch it is one location,
        // `one_location_per_branch`; a spline chart's entries are read
        // as walked), and a singular point's copies — the sphere's and the
        // spindle's pole sides, a spline chart's walked collapsed sides
        // ([`SidePoints`]), and the cone's apex, which its development holds as one CDT vertex, so
        // its fan's edges are used twice at most — so on every other face
        // the set is empty and the census returns on one branch.
        // The spline arm reads no fold (`Self::folded`).
        let splits = book.splits(&triangles);
        let patch = Patch {
            interior,
            triangles,
            splits,
        };
        #[cfg(debug_assertions)]
        {
            let identified = crate::cdt::ids_at_two_uvs(self.polygon.points.iter().copied());
            // NOTHING IDENTIFIED, NOTHING MATERIALISED: `census_ids`
            // copies the whole patch, and this block runs in every
            // build with debug assertions on — the shipped release
            // profile included. On every face but a full-2π seam the
            // set is empty and this branch is the whole cost.
            if !identified.is_empty() {
                let over = crate::boundary::overused_identified_edge_in(
                    &identified,
                    &patch.census_ids(self.shared),
                );
                debug_assert!(
                    over.is_none(),
                    "face {fk:?}: identified-vertex fan edge {:?} used {} times in one trimmed \
                     patch; the duplicate-id drop left something other than a fan — see \
                     repeat_columns, issue #678",
                    over.map(|(e, _)| e),
                    over.map_or(0, |(_, n)| n)
                );
            }
        }
        Ok(Next::Accept(patch))
    }

    /// The trim polygon's points, then the kept grid candidates, into a
    /// fresh triangulation, noting every point on a crease.
    fn insert_points(&self, candidates: &[(f64, f64)]) -> Result<Cdt, TessellateError> {
        let fk = self.fk;
        // BULK-LOADED, not inserted one by one. Incremental insertion
        // along a dense boundary chain is quadratic in the flips it
        // cascades (a tilted circle near a sphere pole asks tens of
        // thousands of chord points, and their insertion took seconds per
        // attempt while constraining and emitting took milliseconds);
        // spade's bulk loader is `O(n log n)` and exact on the same
        // predicates. It drops duplicate positions keeping the first, as
        // `insert` answers the existing handle, so the duplicates are
        // dropped here first, by the same equality (`-0.0 == 0.0`), and
        // each input reads its handle off its unique position's index:
        // the loader keeps the input order.
        //
        // WHICH POINTS ARE ONE CDT VERTEX. The key is the point
        // `cdt_point` answers. In the chart that map is injective on
        // floored points, so two inputs share a vertex exactly when they
        // are one UV location ([`crate::cdt::ids_at_two_uvs`]'s reading):
        // a pinch's vertices, or a vertex the walk meets again on one
        // branch, which `one_location_per_branch` puts at its first
        // entry's UV on that branch. The
        // development rounds, and puts every copy of the apex at one
        // point on purpose: there the copies of the singular vertex share
        // one, and so do the points of a run ([`Run`]), which enters the
        // walk once, so its vertex is no pinch, and
        // which the emit pass tells apart again. A face whose polygon
        // points would share one any other way has refused before its
        // first attempt ([`developed_runs`]). A point of the mesher's
        // landing on an earlier point refuses below.
        let plane = self.plane();
        let inputs: Vec<(f64, f64, bool)> = self
            .polygon
            .points
            .iter()
            .map(|&(u, v, id)| (u, v, self.singular.contains(&id)))
            .chain(candidates.iter().map(|&(u, v)| (u, v, false)))
            .collect();
        let mut unique: Vec<SpadePoint<f64>> = Vec::with_capacity(inputs.len());
        let mut index_of: HashMap<(u64, u64), usize> = HashMap::with_capacity(inputs.len());
        let mut handle_of: Vec<FixedVertexHandle> = Vec::with_capacity(inputs.len());
        for &(u, v, singular) in &inputs {
            let p = cdt_point(plane, u, v, singular);
            let next = unique.len();
            let i = *index_of.entry(cdt_key(p)).or_insert(next);
            if i == next {
                unique.push(p);
            }
            handle_of.push(FixedVertexHandle::from_index(i));
        }
        let Ok(cdt) =
            ConstrainedDelaunayTriangulation::<SpadePoint<f64>>::bulk_load_cdt(unique, Vec::new())
        else {
            return Err(TessellateError::Triangulation { face: fk });
        };
        let mut meta: Vec<(f64, f64, Slot)> = Vec::new();
        let mut handles = Vec::with_capacity(self.polygon.points.len());
        let mut on_crease = Vec::new();
        let mut walk = Walk::new();
        let later_in_a_run: HashSet<usize> = self
            .runs
            .iter()
            .flat_map(|run| {
                let entry = run.entry();
                run.members.iter().copied().filter(move |&i| i != entry)
            })
            .collect();
        for (i, (&(u, v, id), &h)) in self.polygon.points.iter().zip(&handle_of).enumerate() {
            if later_in_a_run.contains(&i) {
                walk.skip();
            } else {
                walk.enter(&mut meta, h, (u, v, Slot::Boundary(id)), id);
            }
            handles.push(h);
            if let Some(c) = self.creases {
                c.note(&mut on_crease, (u, v), h);
            }
        }
        let pinches = Pinches::of(&walk, fk);
        for ((k, &(u, v)), &h) in candidates
            .iter()
            .enumerate()
            .zip(&handle_of[self.polygon.points.len()..])
        {
            // A point of the mesher's at an existing vertex. Nothing is
            // merged: the lattice keeps clear of the polygon (`lay`), a
            // fold's point is inside its triangle, and a
            // correction's is on a side no vertex stands inside.
            if h.index() != meta.len() {
                return Err(TessellateError::Triangulation { face: fk });
            }
            meta.push((u, v, Slot::Grid(k)));
            if let Some(c) = self.creases {
                c.note(&mut on_crease, (u, v), h);
            }
        }
        Ok(Cdt {
            cdt,
            meta,
            handles,
            on_crease,
            pinches,
        })
    }

    /// The trim polygon's sides as constraints, with crossing counts
    /// (the planar #116 pattern).
    fn constrain_boundary(&self, at: &mut Cdt) -> Result<Sides, TessellateError> {
        let fk = self.fk;
        let Cdt {
            cdt,
            meta,
            handles,
            pinches,
            ..
        } = at;
        let mut sides = Sides::default();
        for i in 0..handles.len() {
            let j = self.polygon.next(i);
            let (a, b) = (handles[i], handles[j]);
            if a == b {
                continue;
            }
            let realised = cdt.try_add_constraint(a, b);
            if realised.is_empty() {
                return Err(TessellateError::Triangulation { face: fk });
            }
            if realised.len() > 1 {
                // An intermediate vertex (a vertex of a realised
                // sub-edge that is neither endpoint of THIS segment)
                // splits the side, and keeping it would emit a 3-D
                // T-junction: this face triangulated against a
                // sub-segment its neighbour does not share. A BOUNDARY
                // point there is the trim loop touching itself on this
                // segment. A point of the mesher's there is refused, not
                // moved: the lattice keeps clear of every side (`lay`),
                // a fold's point is inside its triangle, and a
                // correction's is the middle of a side that is no
                // constraint (`crate::correction`).
                for e in &realised {
                    let e = cdt.directed_edge(*e);
                    for vh in [e.from(), e.to()] {
                        let h = vh.fix();
                        if h == a || h == b {
                            continue;
                        }
                        let idx = h.index();
                        match meta[idx].2 {
                            Slot::Grid(_) => {
                                return Err(TessellateError::Triangulation { face: fk });
                            }
                            Slot::Boundary(_) => {
                                return Err(TessellateError::SelfTouchingTrimLoop { face: fk });
                            }
                        }
                    }
                }
            }
            for &e in &realised {
                let e = cdt.directed_edge(e);
                pinches.note_side(e, (a, i), (b, j))?;
            }
            sides.traverse(cdt, (a, b), &realised);
        }
        Ok(sides)
    }

    /// THE CREASE LINES (`Creases`): each crease is a chain of
    /// constraints through its vertices in order along it, so no
    /// triangle crosses it. Boundary crossings of a crease are
    /// vertices of the chain (`trim_polygon` refuses any other), so
    /// a link never crosses a boundary constraint, and the lattice lays
    /// no node within its clearance of a crease but the crease's own
    /// (`lay`), so a link runs through no vertex: one that does refuses.
    /// The links stay out of the face's `Sides`: a crease is not a side of the
    /// face.
    fn chain_crease_lines(&self, at: &mut Cdt) -> Result<(), TessellateError> {
        match chain_creases(&mut at.cdt, &mut at.on_crease) {
            Some(through) if through.is_empty() => Ok(()),
            Some(_) | None => Err(TessellateError::Triangulation { face: self.fk }),
        }
    }

    /// **The rulings of a spline face that opens about its apex**: the
    /// ruling to each point of its boundary, as an edge. The certificate
    /// charges a triangle there for how far round the apex it reaches and
    /// nothing for its reach along a ruling
    /// ([`crate::nurbs_cert::NurbsCellGrid::cert_about`]), and between two
    /// neighbouring rulings a triangle reaches one boundary chord round,
    /// which is what the chord pass sizes. Without them the triangulation
    /// is free to join the points another face chords a side ruling at to
    /// the far side of this one.
    ///
    /// The polygon is a graph over the angle ([`TrimPolygon::is_radial`]), so
    /// each ruling is inside it, and one that the triangulation will not
    /// take is left out: the certificate reads the triangles that are there.
    /// Like the crease lines they are no side of the face.
    ///
    /// **A side that runs along a ruling is that ruling.** Another is laid to
    /// no point that the boundary reaches from one nearer the apex on the same
    /// ruling ([`Self::along_a_ruling`]): the points between are on it in
    /// space, and a rounding off it in the plane, so it would cut them off in
    /// triangles of three points of one line.
    fn lay_rulings(&self, at: &mut Cdt) {
        let is_apex = |i: usize| self.singular.contains(&self.polygon.points[i].2);
        let Some(apex) = (0..at.handles.len()).find(|&i| is_apex(i)) else {
            return;
        };
        let p = self.polygon;
        for i in (0..at.handles.len()).filter(|&i| !is_apex(i)) {
            if [p.prev(i), p.next(i)]
                .into_iter()
                .any(|near| !is_apex(near) && self.along_a_ruling(apex, near, i))
            {
                continue;
            }
            let (from, to) = (at.handles[apex], at.handles[i]);
            if from != to {
                let _ = at.cdt.try_add_constraint(from, to);
            }
        }
    }

    /// Whether the polygon's points `near` and `far` are on one ruling from the
    /// point `apex`, `near` the nearer: the three are one line in space, as far
    /// as a triangle's winding can tell ([`crate::validate::resolved_normal`]).
    fn along_a_ruling(&self, apex: usize, near: usize, far: usize) -> bool {
        let at = [apex, near, far].map(|i| self.shared[self.polygon.points[i].2 as usize]);
        (at[1] - at[0]).norm() < (at[2] - at[0]).norm()
            && crate::validate::resolved_normal(at).is_err()
    }

    /// The emit pass: even-odd interior flags, the kept grid points
    /// numbered, and every kept triangle certified, measured and
    /// queued for the correction when it reads over δ.
    fn emit(
        &self,
        at: &Cdt,
        sides: &Sides,
        orientation: PolygonOrientation,
        candidates: &[(f64, f64)],
        measure: &mut AttemptMeasure,
        falsification: &mut Falsification,
    ) -> Result<Emitted, TessellateError> {
        let Cdt {
            cdt, meta, pinches, ..
        } = at;
        let (surface, shared, tol) = (self.surface, self.shared, self.tol);
        let plane = self.plane();
        // Even-odd interior flags, then emission with certificates.
        let inside = classify_faces(cdt, sides);
        // The CDT's triangles are counter-clockwise in the chart; the
        // patch's take the polygon's orientation.
        let flip = orientation == PolygonOrientation::Clockwise;
        // Pass 1: which grid candidates the kept triangles use; number
        // them in (v, u) row-major order over the FINAL kept set —
        // sorted by coordinates, not by candidate index, so the
        // candidates appended by a later round (`attempt`) keep the same
        // determinism contract. The indices are this attempt's own: a
        // retry starts a fresh `interior` and only the accepted
        // attempt's becomes the patch.
        let mut kept = vec![false; candidates.len()];
        for f in cdt.inner_faces() {
            if !inside[f.fix().index()] {
                continue;
            }
            for vtx in f.vertices() {
                if let (_, _, Slot::Grid(k)) = meta[vtx.fix().index()] {
                    kept[k] = true;
                }
            }
        }
        // In index order, which is sorted but for a later round's points.
        let mut used: Vec<usize> = (0..candidates.len()).filter(|&k| kept[k]).collect();
        used.sort_by(|&a, &b| {
            let ((ua, va), (ub, vb)) = (candidates[a], candidates[b]);
            va.total_cmp(&vb).then(ua.total_cmp(&ub))
        });
        let mut interior: Vec<Point3<f64>> = Vec::with_capacity(used.len());
        // By candidate: `None` for one no kept triangle uses.
        let mut grid_ids: Vec<Option<PatchVertex>> = vec![None; candidates.len()];
        for &k in &used {
            let (u, v) = candidates[k];
            #[allow(clippy::cast_possible_truncation)]
            let id = PatchVertex::Local(interior.len() as u32);
            interior.push(self.row.point(surface, (u, v)));
            grid_ids[k] = Some(id);
        }
        // Pass 2: emit and certify.
        //
        // The meter's arming is read ONCE per face, not per triangle:
        // this loop runs a quarter of a million times on #320's leaf,
        // and arming cannot change inside a face, so hoisting is
        // observationally identical. It is what makes the meter cost
        // exactly nothing per triangle when it is disarmed, which is
        // every normal run.
        // NURBS ONLY, and that is a coverage gap rather than a
        // subtlety: `cert::cert_cylinder` certifies every cylinder
        // triangle and no build samples one against it.
        // Left open rather than closed here because closing it changes
        // what a `FaceMeasure` means, which reaches the consumers of
        // `budget` in `tools/`.
        let dev_samples_per_edge = if matches!(self.row, ChartRow::Spline { .. }) {
            crate::budget::deviation_samples()
        } else {
            None
        };
        let mut triangles = Vec::new();
        // The correction's points, one per triangle read over δ
        // (`correction::Pass`).
        let mut refine = crate::correction::Pass::new();
        let mut folds = Vec::new();
        let mut book = crate::join::Book::default();
        // Each run's CDT vertex ([`Run`]).
        let run_at: HashMap<usize, &Run> = self
            .runs
            .iter()
            .map(|run| (at.handles[run.entry()].index(), run))
            .collect();
        for f in cdt.inner_faces() {
            if !inside[f.fix().index()] {
                continue;
            }
            let vs = f.vertices();
            let mut corners = [Corner {
                id: PatchVertex::Shared(0),
                uv: [0.0; 2],
            }; 3];
            for (k, vtx) in vs.iter().enumerate() {
                let (u, v, slot) = meta[vtx.fix().index()];
                corners[k] = Corner {
                    id: match slot {
                        Slot::Boundary(id) => PatchVertex::Shared(id),
                        Slot::Grid(c) => grid_ids[c].unwrap_or_else(|| {
                            unreachable!(
                                "grid point {c} is a kept triangle's corner, and pass 1 \
                                 numbered every one of those"
                            )
                        }),
                    },
                    uv: [u, v],
                };
                match pinches.id_in(f, vtx.fix(), flip) {
                    Ok(Some(id)) => corners[k].id = PatchVertex::Shared(id),
                    Ok(None) => {}
                    Err(e) => {
                        return Err(e);
                    }
                }
            }
            let between = if run_at.is_empty() {
                Vec::new()
            } else {
                let hs = vs.map(|vtx| vtx.fix().index());
                cut_along_runs(self.polygon, &at.handles, &run_at, hs, &mut corners).map_err(
                    |i| TessellateError::SphereTrimShape {
                        face: self.fk,
                        edge: self.polygon.edges[i],
                        cause: SphereTrimCause::DevelopedMerge,
                    },
                )?
            };
            let developed = vs.map(|vtx| vtx.position());
            // The point the winding census inserts for this CDT triangle,
            // whichever of the triangles cut from it folds: a triangle
            // between two points of a run has no inside where the CDT runs,
            // and the one it is cut from has. It is queued once however many
            // of them fold, since a location queued twice enters the next
            // attempt at an existing vertex, which `insert_points` refuses
            // `Triangulation`.
            let inside_point = {
                let uv = corners.map(|c| c.uv);
                let apex = corners.map(|c| c.is_singular(self.singular));
                move || Self::inside_point(plane, &uv, developed, apex)
            };
            // The correction's point for this CDT triangle. Nothing of it
            // is computed unless a triangle reads over δ: this loop runs
            // once a kept triangle, and few faces ask.
            let correction_point = {
                let interior = &interior;
                move || {
                    let uv = corners.map(|c| c.uv);
                    let apex = corners.map(|c| c.is_singular(self.singular));
                    let free: [bool; 3] = core::array::from_fn(|k| {
                        !cdt.exists_constraint(vs[k].fix(), vs[(k + 1) % 3].fix())
                    });
                    let p = corners.map(|c| c.id.position(shared, interior));
                    Self::correction_point(
                        plane,
                        |uv| self.row.point(surface, uv),
                        &uv,
                        developed,
                        apex,
                        p,
                        free,
                    )
                }
            };
            let mut a_fold = false;
            for corners in core::iter::once(corners).chain(between) {
                let ids = corners.map(|c| c.id);
                let uv = self.off_the_apex_row(corners);
                // A triangle with two corners on one mesh vertex is
                // degenerate in 3-D. Dropping it collapses a pole fan
                // (#678): on the sphere's and the spindle's arms at a pole
                // side, and on
                // a spline chart at each piece of a walked collapsed side
                // ([`SidePoints`]); the cone's apex is one CDT vertex in its development, so no
                // triangle there has two corners on it; elsewhere the drop is
                // all it is, because neither ingredient of that fan reaches
                // the face — no singular point, and no repeated id at two UV
                // locations with a single interior column between them.
                //
                // WHAT IS ASSERTED, AND WHERE THE COVER STOPS. The singular
                // half is the row's: an analytic chart with singular points
                // holds its polygon to `singular_row_shape`'s shapes. A
                // spline chart's singular points are its collapsed sides, and
                // no shape check runs on that arm: what it relies on is the
                // census after this loop, which re-derives the fan about each
                // walked side's vertex. The INGREDIENT
                // half — a repeated id with a single interior column between
                // the entries — is kept off every analytic arm's lattice by
                // `repeat_columns`, and this emit pass also runs for
                // NURBS, where there is no `nu`: the candidates come from
                // the cell grid rather than a uniform division, so the
                // "single interior column" has no analogue to test. That
                // arm's ingredient check is therefore still an ARGUMENT
                // and not a check.
                //
                // ITS EMISSION IS NOT (issue 897). The census after this
                // loop re-derives the CONCLUSION over the emitted patch,
                // and it needs no `nu` — it counts uses of the edges
                // incident to a repeated id, which every arm has. So the
                // NURBS arm, which had neither half, now has the half that
                // actually observes the defect.
                if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
                    continue; // boundary-degenerate sliver
                }
                // A corner on a singular row has no azimuth
                // (`crate::chart_table`, the singular-row rule).
                let singular = corners.map(|c| c.is_singular(self.singular));
                let tri = [
                    ids[0].position(shared, &interior),
                    ids[1].position(shared, &interior),
                    ids[2].position(shared, &interior),
                ];
                // Wound as emitted below: reversed under `flip`.
                let wound = if flip { [tri[0], tri[2], tri[1]] } else { tri };
                // A triangle f64 cannot wind refuses the face at once
                // (`validate::resolved_normal`, `[mesh.winding]`): its normal
                // is noise, so it is neither outward nor a fold, and no retry
                // of this lane is built to resolve it (a fold's drop and a
                // split answers another cause). The join reads the same
                // definition for every lane; reading it here is what keeps
                // the sign below a resolved normal's.
                let normal = crate::validate::resolved_normal(wound).map_err(|unresolved| {
                    TessellateError::UnresolvedWinding {
                        face: self.fk,
                        unresolved: Box::new(unresolved),
                    }
                })?;
                if self.folded(normal, tri, singular) {
                    a_fold = true;
                    measure.folded.push(corners);
                }
                let bound = self.row.cert(tri, uv, singular);
                // The attempt's verdict takes the triangle in, its worst bound
                // a NaN kept once met (`cert::FaceVerdict`): what a refusal
                // reports is what refused.
                let verdict = measure.verdict.read(bound, tol.delta);
                // THE DEVIATION PASS (`crate::budget`, issue #320):
                // barycentric samples of |S(w) − Π(w)| on this triangle,
                // reduced to the largest ratio against the triangle's OWN
                // certificate.
                //
                // INVARIANT: that maximum is the per-TRIANGLE claim, not a
                // per-face average — `worst_ratio ≤ 1` holds exactly when
                // every sample on every triangle was dominated by the
                // certificate of the triangle it was taken on. The suite
                // that drives the meter asserts it, and this lane does
                // not: no build of this crate may turn `tessellate`'s
                // typed-error contract into a panic.
                //
                // INVARIANT: this whole block is ABSENT from a default
                // build, and there is deliberately no `#[cfg]` here saying
                // so. `dev_samples_per_edge` comes from a module-gated
                // `deviation_samples()`; with the feature off that is a
                // `const fn` answering `None` in the module's inert half,
                // so the block is deleted outright. Do not convert this to
                // a `#[cfg]`: one lane in one version, shared by every
                // configuration, is the whole point.
                if let Some(m) = dev_samples_per_edge {
                    for a in 0..=m {
                        for b in 0..=(m - a) {
                            #[allow(clippy::cast_precision_loss)]
                            let (b0, b1) = (a as f64 / m as f64, b as f64 / m as f64);
                            let b2 = 1.0 - b0 - b1;
                            let (u, v) = (
                                b0 * uv[0][0] + b1 * uv[1][0] + b2 * uv[2][0],
                                b0 * uv[0][1] + b1 * uv[1][1] + b2 * uv[2][1],
                            );
                            // The surface's point the certificate reads
                            // this one against.
                            let u = match self.row.spline_apex() {
                                Some(apex) if v != apex => {
                                    (b0 * (uv[0][1] - apex) * uv[0][0]
                                        + b1 * (uv[1][1] - apex) * uv[1][0]
                                        + b2 * (uv[2][1] - apex) * uv[2][0])
                                        / (v - apex)
                                }
                                _ => u,
                            };
                            let s = self.row.point(surface, (u, v));
                            let pi = Point3::new(
                                b0 * tri[0].x + b1 * tri[1].x + b2 * tri[2].x,
                                b0 * tri[0].y + b1 * tri[1].y + b2 * tri[2].y,
                                b0 * tri[0].z + b1 * tri[1].z + b2 * tri[2].z,
                            );
                            let d = ((s.x - pi.x).powi(2)
                                + (s.y - pi.y).powi(2)
                                + (s.z - pi.z).powi(2))
                            .sqrt();
                            // ε is the crate's documented promise: f64
                            // EVALUATION rounding sits outside the bound,
                            // and on a flat wall certifying at ~5e-17 a
                            // bare `d / cert` would read pure rounding
                            // dust as a violation.
                            // eps-read: measure — widens the published
                            // `worst_ratio`'s divisor; no mesh coordinate moves
                            let r = d / tol.eps.pad(bound);
                            // A first sample replaces the NaN seed; after
                            // that, max — sticky-NaN, the same rule the
                            // certificate accumulation below follows,
                            // because a `>` comparison silently DROPS a
                            // NaN and a NaN here is the loudest reading
                            // there is.
                            if measure.dev_samples == 0 || d.is_nan() || d > measure.worst_dev {
                                measure.worst_dev = d;
                                measure.worst_dev_cert = bound;
                            }
                            if falsification.ratio_samples == 0
                                || r.is_nan()
                                || r > falsification.worst_ratio
                            {
                                falsification.worst_ratio = r;
                            }
                            falsification.ratio_samples += 1;
                            measure.dev_samples += 1;
                        }
                    }
                }
                if crate::correction::fires(verdict) {
                    refine.push(correction_point());
                }
                let wound = crate::tessellate::Wound(flip);
                book.push(
                    &mut triangles,
                    wound.of(ids),
                    wound.of(uv),
                    wound.of(singular),
                );
            }
            if a_fold {
                folds.push(inside_point());
            }
        }

        Ok(Emitted {
            interior,
            triangles,
            refine,
            folds,
            book,
            inside,
        })
    }
}

/// **One CDT triangle with a run's vertex for a corner, cut into the
/// triangles the patch holds** ([`Run`]): `corners` are the triangle's, at
/// the CDT vertices `hs`, and `run_at` is each run by its vertex. A corner
/// at a run's vertex becomes the run's point this triangle stands on: in
/// the triangle on the run's anchored side the point next to the
/// anchoring neighbour, in every other the run's far end. Answered are
/// the triangles added between the run's points, which only the triangle
/// on the anchored side has: each on two consecutive points of the run
/// and that triangle's third corner, wound as the triangle they are cut
/// from. The run's fan about its vertex becomes a fan about each of its
/// points, and the side between two of them is a side of one triangle,
/// as a boundary side is.
///
/// **Two runs anchored by one neighbour** are each the other's third
/// corner: both beside the apex, the one point on two rulings. The
/// triangle is then cut along both. One run's triangles fan about the
/// other run's far end, which leaves the other's points and the first
/// run's point next to the apex, and the other's fan about that point.
/// Which run cuts first is free, and the triangle's corner order (the
/// CDT's, which replays) fixes it.
///
/// # Errors
///
/// The first polygon index of a run whose anchored triangle has for its
/// third corner a run anchored there by the first run's own vertex: a
/// neighbour, a run and the next run of one ruling in one triangle, where
/// the face refuses `SphereTrimShape { DevelopedMerge }`. Three points of
/// one chart column are exactly collinear where the CDT runs and make no
/// triangle, so no body measured reaches this; a neighbour that sits a
/// rounding off the column could make one
/// (`work/tesslane/a-rulings-end-vertex-read-through-its-rims-image-is-off-the-rulings-exact-line.md`),
/// and the two fans have no one reading of it.
fn cut_along_runs<'c>(
    polygon: &TrimPolygon,
    handles: &[FixedVertexHandle],
    run_at: &HashMap<usize, &'c Run>,
    hs: [usize; 3],
    corners: &mut [Corner; 3],
) -> Result<Vec<[Corner; 3]>, usize> {
    // The run at each corner, and the corner anchoring it when this is
    // the triangle on its anchored side.
    let runs: [Option<(&'c Run, Option<usize>)>; 3] = core::array::from_fn(|k| {
        let run = *run_at.get(&hs[k])?;
        let by = handles[run.neighbour(polygon)].index();
        Some((run, (0..3).find(|&j| j != k && hs[j] == by)))
    });
    for (corner, at) in corners.iter_mut().zip(runs) {
        if let Some((run, by)) = at {
            *corner = run.point(polygon, run.corner(by.is_some()));
        }
    }
    let mut between = Vec::new();
    for k in 0..3 {
        let Some((run, Some(by))) = runs[k] else {
            continue;
        };
        let third = 3 - k - by;
        let mut fan = *corners;
        match runs[third] {
            Some((other, Some(common))) if common == by => {
                let cuts_first = k < third;
                if cuts_first {
                    fan[third] = other.point(polygon, other.corner(false));
                }
            }
            Some((_, Some(_))) => return Err(run.members[0]),
            Some((_, None)) | None => {}
        }
        let (first, second) = match run.anchor {
            Anchor::Before => (by, k),
            Anchor::After => (k, by),
        };
        for m in 0..run.members.len() - 1 {
            let mut t = fan;
            t[first] = run.point(polygon, m);
            t[second] = run.point(polygon, m + 1);
            between.push(t);
        }
    }
    Ok(between)
}

/// One corner of a triangle the emit pass makes.
#[derive(Clone, Copy)]
struct Corner {
    id: PatchVertex,
    /// Its chart point.
    uv: [f64; 2],
}

impl Corner {
    /// Whether the corner is a copy of the chart's singular vertex.
    fn is_singular(&self, singular: &HashSet<u32>) -> bool {
        matches!(self.id, PatchVertex::Shared(id) if singular.contains(&id))
    }
}

/// `(u, v)` as the CDT sees it on `plane`, `singular` where the point
/// is a copy of the chart's singular vertex.
///
/// - **The chart** ([`CdtPlane::Lattice`]): in the lattice metric
///   ([`crate::cdt::lattice_point`]; module docs, "The lattice metric",
///   on what that scale does and does not leave unchanged).
/// - **A leaning chart** ([`CdtPlane::Rolled`]): on the wall rolled flat, then
///   floored. That rounds, and polygon points that it puts at one place
///   refuse the face ([`developed_runs`]).
/// - **The cone's development** ([`CdtPlane::Development`], module
///   docs, "The development"): every copy of the apex at the origin, any
///   other point at [`developed`], then floored. The development rounds,
///   so it is not injective: [`TrimmedFace::insert_points`] says which
///   points it lets share a vertex.
///
/// Only the CDT sees these: `meta`, the creases, the polygon's
/// orientation and every certificate read UV.
fn cdt_point(plane: CdtPlane, u: f64, v: f64, singular: bool) -> SpadePoint<f64> {
    match plane {
        CdtPlane::Lattice { metric } => crate::cdt::lattice_point(u, v, metric),
        CdtPlane::Rolled(Rolled { metric, shear }) => {
            crate::cdt::spade_point(u / metric + shear * v, v)
        }
        CdtPlane::Development { .. } if singular => crate::cdt::spade_point(0.0, 0.0),
        CdtPlane::Development {
            sin_alpha,
            nappe,
            apex,
            stretch,
        } => {
            let (x, y) = developed(sin_alpha, nappe, u, v - apex);
            crate::cdt::spade_point(x * stretch, y)
        }
    }
}

/// **Which CDT vertex a point is**: two points are one vertex exactly
/// when their keys are equal, spade's own equality (`-0.0 == 0.0`).
/// [`TrimmedFace::insert_points`] builds the triangulation's vertices by
/// it and [`developed_runs`] finds the points that share one.
fn cdt_key(p: SpadePoint<f64>) -> (u64, u64) {
    let key = |x: f64| if x == 0.0 { 0u64 } else { x.to_bits() };
    (key(p.x), key(p.y))
}

/// What [`lay`] gives: the nodes laid, as chart points, and the
/// (node, side) pairs it noted.
type Laying = (Vec<(f64, f64)>, Vec<(usize, usize)>);

/// **The lattice the face lays**: the nodes of `nodes` (row-major,
/// [`sort_nodes`]) whose clearance box meets no side of the trim
/// polygon and no crease line, as chart points, row-major, each
/// location once (`crates/mesh/README.md` `[mesh.sizing]`, "The
/// lattice keeps clear of the boundary"). A node's box is `c`
/// ([`BOUNDARY_CLEARANCE`]) of its own step each way, per chart axis
/// ([`Side::meets`] says in which plane it is read). Every loop's
/// sides are read, a ring's, a period seam's and a singular row's as
/// any other. A crease's own point on a grid line
/// ([`Creases::cut_candidates`], [`Node::on_crease`]) is held clear of
/// the polygon alone. One location laid more than once is laid where
/// each copy clears ([`Node`], "its own step").
///
/// Nothing is merged or moved: a node is laid or it is not, and the
/// decision is made before the first attempt. Where `note`, beside them
/// every (node, side) whose box and side meet, by index: what the
/// clearance's means reads ([`declines`]).
#[allow(clippy::too_many_arguments)] // the nodes, the clearance and what it reads
fn lay(
    nodes: &[Node],
    c: f64,
    plane: CdtPlane,
    polygon: &TrimPolygon,
    singular: &HashSet<u32>,
    creases: Option<&Creases>,
    note: bool,
) -> Laying {
    let mut met = Vec::new();
    let mut near = vec![false; nodes.len()];
    // Each row's run of `nodes`, and the widest window a side's
    // search has to open either way.
    let mut rows: Vec<(usize, usize)> = Vec::new();
    let (mut reach_u, mut reach_v) = (0.0f64, 0.0f64);
    for (k, n) in nodes.iter().enumerate() {
        match rows.last_mut() {
            Some((start, end)) if nodes[*start].v == n.v => *end = k + 1,
            _ => rows.push((k, k + 1)),
        }
        reach_u = reach_u.max(c * n.step.0);
        reach_v = reach_v.max(c * n.step.1);
    }
    let points = &polygon.points;
    for i in 0..points.len() {
        let side = Side::of(plane, points[i], points[polygon.next(i)], singular);
        let ((u_lo, u_hi), (v_lo, v_hi)) = side.window();
        let first = rows.partition_point(|&(start, _)| nodes[start].v < v_lo - reach_v);
        for &(start, end) in &rows[first..] {
            if nodes[start].v > v_hi + reach_v {
                break;
            }
            let from = start + nodes[start..end].partition_point(|n| n.u < u_lo - reach_u);
            for k in from..end {
                if nodes[k].u > u_hi + reach_u {
                    break;
                }
                if note {
                    if side.meets(&nodes[k], c) {
                        near[k] = true;
                        met.push((k, i));
                    }
                } else {
                    near[k] = near[k] || side.meets(&nodes[k], c);
                }
            }
        }
    }
    if let Some(creases) = creases {
        for (n, near) in nodes.iter().zip(&mut near) {
            let (x, h) = if creases.axis == 0 {
                (n.u, n.step.0)
            } else {
                (n.v, n.step.1)
            };
            *near = *near || !n.on_crease && creases.at.iter().any(|&at| (x - at).abs() <= c * h);
        }
    }
    // One location, every copy of it ([`Node`], "its own step"): a
    // crease's own copies where it has them, else all, and the location
    // is laid when each of those clears.
    let mut laid: Vec<(f64, f64)> = Vec::new();
    let mut start = 0;
    while start < nodes.len() {
        let at = (nodes[start].u, nodes[start].v);
        let end = start + nodes[start..].partition_point(|n| (n.u, n.v) == at);
        let copies = start..end;
        let crease = copies.clone().any(|k| nodes[k].on_crease);
        if copies
            .filter(|&k| nodes[k].on_crease == crease)
            .all(|k| !near[k])
        {
            laid.push(at);
        }
        start = end;
    }
    (laid, met)
}

/// **Whether a face reads the clearance's means**: on a first meshing
/// of its run, with every division point laid, it does; on the meshing
/// after a decline it does not, so a run is meshed again at most once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Means {
    Read,
    Unread,
}

/// What [`declines`] reads of a face's first attempt.
struct DeclineRead<'r> {
    body: &'r Body<f64>,
    fk: FaceKey,
    division: &'r FaceDivision,
    window: (f64, f64),
    polygon: &'r TrimPolygon,
    lattice: &'r [Node],
    /// Every (node, side) whose box and side met ([`lay`]).
    met: &'r [(usize, usize)],
    folded: &'r [[Corner; 3]],
}

/// **The clearance's means** (`crates/mesh/README.md` `[mesh.sizing]`,
/// the clearance bullet): the division points a face's first attempt,
/// with every one laid, says are not to be laid. A division point is
/// declined where all of these hold:
///
/// - a lattice node on its line is not laid, because a side of the trim
///   polygon meets the node's box;
/// - that side's edge meets a rim of this face that takes a chord point
///   on the line, at a vertex, and does not cross the line;
/// - the first attempt holds a fold with a corner at one of that side's
///   points and another on the line;
/// - and the run can do without it: every rim that takes a chord point
///   there keeps its pieces within the sizing's bound on a rim piece
///   ([`crate::division::Line::declinable`]).
///
/// Where one fails the line stands, and a fold there is corrected or
/// refused as any other ([`Verdict`] names each way it stands).
fn declines(r: &DeclineRead<'_>) -> Result<Vec<crate::division::DivisionPoint>, TessellateError> {
    let d = r.division;
    let columns = d.columns(r.window, r.fk);
    let mut out = Vec::new();
    let mut read: HashSet<(usize, EdgeKey)> = HashSet::new();
    for &(k, i) in r.met {
        let node = &r.lattice[k];
        let edge = r.polygon.edges[i];
        let Some(column) = columns.iter().find(|c| c.u == node.u) else {
            continue;
        };
        let line = &d.lines[column.line];
        let Some(point) = line.point else {
            continue;
        };
        // The rims of this face that take a chord point on the line.
        let carriers: Vec<EdgeKey> = d
            .carried
            .iter()
            .filter(|&(&rim, lines)| rim != edge && lines.contains(&column.line))
            .map(|(&rim, _)| rim)
            .collect();
        if carriers.is_empty() || !read.insert((k, edge)) {
            continue;
        }
        let verdict = verdict(r, i, edge, column.u, &carriers, line.declinable)?;
        if verdict == Verdict::Declines && !out.contains(&point) {
            out.push(point);
        }
    }
    out.sort();
    Ok(out)
}

/// **How the clearance's means reads one node it left out on a division
/// point's line, against one side that met its box** ([`declines`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The side's edge crosses the line: the line stands.
    Crosses,
    /// The side's edge meets no rim that takes a chord point on the line.
    MeetsNoCarrier,
    /// The first attempt holds no fold of the side's point and the line.
    NoFold,
    /// The fold is there, but a rim's piece left would pass the sizing's
    /// bound on a rim piece.
    BoundForbids,
    /// The point is not laid.
    Declines,
}

/// The verdict on side `i` of edge `edge` against the line at `u`, which
/// `carriers` take a chord point on.
fn verdict(
    r: &DeclineRead<'_>,
    i: usize,
    edge: EdgeKey,
    u: f64,
    carriers: &[EdgeKey],
    declinable: bool,
) -> Result<Verdict, TessellateError> {
    let d = r.division;
    let (lo, hi) = (0..r.polygon.points.len())
        .filter(|&j| r.polygon.edges[j] == edge)
        .flat_map(|j| [r.polygon.points[j].0, r.polygon.points[r.polygon.next(j)].0])
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        });
    if lo < u - d.merge && hi > u + d.merge {
        return Ok(Verdict::Crosses);
    }
    let (a, b) = crate::chords::edge_ends(r.body, edge)?;
    let mut meets = false;
    for &rim in carriers {
        let (c0, c1) = crate::chords::edge_ends(r.body, rim)?;
        meets |= [c0, c1].iter().any(|v| *v == a || *v == b);
    }
    if !meets {
        return Ok(Verdict::MeetsNoCarrier);
    }
    let ids = [r.polygon.points[i].2, r.polygon.points[r.polygon.next(i)].2];
    let folds_here = r.folded.iter().any(|tri| {
        (0..3).any(|x| {
            matches!(tri[x].id, PatchVertex::Shared(id) if ids.contains(&id))
                && (0..3).any(|y| y != x && d.on(tri[y].uv[0], u))
        })
    });
    Ok(if !folds_here {
        Verdict::NoFold
    } else if declinable {
        Verdict::Declines
    } else {
        Verdict::BoundForbids
    })
}

/// **One side of the trim polygon, where the triangulation holds it
/// straight**, for [`TrimmedFace::lay`]'s clearance: a flat triangle is a
/// node on the line of a side in the plane the CDT runs in, so that is
/// the plane a node's box is read in.
///
/// - **In the chart** ([`CdtPlane::Lattice`]) the side is the chart
///   segment and the box the chart rectangle about the node. The lattice
///   metric scales one axis, and a box against a segment reads the same
///   under it.
/// - **In the cone's development** ([`CdtPlane::Development`]) the side
///   is the segment between its ends' developed points, which bows from
///   the chart's toward the apex, and the box is the image of the node's
///   chart rectangle: the annular sector of its azimuths and slant
///   lengths. Reading the cone's box against the chart's chord instead
///   differs by that bow, on either side of it, so neither reading is
///   the permissive one; no measured body tells them apart (no mesh or
///   digest of the suite moves at this clearance), and
///   `in_the_development_a_nodes_box_is_its_sector` is what holds the
///   choice.
#[derive(Clone, Copy, Debug)]
enum Side {
    Chart {
        a: (f64, f64),
        b: (f64, f64),
    },
    Developed {
        a: SpadePoint<f64>,
        b: SpadePoint<f64>,
        /// The developed angle per chart `u`, `σ·sin α`, and the nappe
        /// `σ` ([`developed`]).
        turn: f64,
        nappe: f64,
        /// The apex's `v` ([`CdtPlane::Development`]).
        apex: f64,
        /// The side's extent in the chart ([`Self::window`]).
        window: ((f64, f64), (f64, f64)),
    },
}

impl Side {
    /// The side from polygon point `a` to `b` on `plane`.
    fn of(
        plane: CdtPlane,
        a: (f64, f64, u32),
        b: (f64, f64, u32),
        singular: &HashSet<u32>,
    ) -> Self {
        match plane {
            CdtPlane::Lattice { .. } | CdtPlane::Rolled(_) => Self::Chart {
                a: (a.0, a.1),
                b: (b.0, b.1),
            },
            CdtPlane::Development {
                sin_alpha,
                nappe,
                apex: held,
                ..
            } => {
                let apex = (singular.contains(&a.2), singular.contains(&b.2));
                let (pa, pb) = (
                    plane.unstretched(cdt_point(plane, a.0, a.1, apex.0)),
                    plane.unstretched(cdt_point(plane, b.0, b.1, apex.1)),
                );
                // A developed segment's azimuth runs monotonically between
                // its ends'. The apex has none, and every sector that
                // reaches the origin holds it, whatever its azimuths: a
                // side with an end there is searched at every `u`.
                let u = if apex.0 || apex.1 {
                    (f64::NEG_INFINITY, f64::INFINITY)
                } else {
                    (a.0.min(b.0), a.0.max(b.0))
                };
                let (near, far) = radii_sq(pa, pb, (0.0, 1.0));
                let (near, far) = (near.sqrt(), far.sqrt());
                let v = if nappe > 0.0 {
                    (held + near, held + far)
                } else {
                    (held - far, held - near)
                };
                Self::Developed {
                    a: pa,
                    b: pb,
                    turn: nappe * sin_alpha,
                    nappe,
                    apex: held,
                    window: (u, v),
                }
            }
        }
    }

    /// The side's extent in the chart, `((u_lo, u_hi), (v_lo, v_hi))`: no
    /// node whose box lies wholly outside it meets the side. Unbounded in
    /// `u` for a side with an end at the cone's apex.
    fn window(&self) -> ((f64, f64), (f64, f64)) {
        match *self {
            Self::Chart { a, b } => ((a.0.min(b.0), a.0.max(b.0)), (a.1.min(b.1), a.1.max(b.1))),
            Self::Developed { window, .. } => window,
        }
    }

    /// Whether the box `c` of `node`'s own step each way, per chart axis,
    /// meets the side (both closed).
    fn meets(&self, node: &Node, c: f64) -> bool {
        let half = (c * node.step.0, c * node.step.1);
        match *self {
            Self::Chart { a, b } => {
                // Separating axes of a segment and a rectangle: the two
                // chart axes, and the segment's normal.
                let ((u_lo, u_hi), (v_lo, v_hi)) = self.window();
                if u_lo > node.u + half.0
                    || u_hi < node.u - half.0
                    || v_lo > node.v + half.1
                    || v_hi < node.v - half.1
                {
                    return false;
                }
                let d = (b.0 - a.0, b.1 - a.1);
                let cross = d.0 * (node.v - a.1) - d.1 * (node.u - a.0);
                cross.abs() <= half.0 * d.1.abs() + half.1 * d.0.abs()
            }
            Self::Developed {
                a,
                b,
                turn,
                nappe,
                apex,
                ..
            } => {
                // The sector: azimuths between the box's two, a wedge
                // narrower than a half turn and so two half-planes; slant
                // lengths between the box's two.
                let (t0, t1) = (turn * (node.u - half.0), turn * (node.u + half.0));
                let (lo, hi) = (t0.min(t1), t0.max(t1));
                let rho = nappe * (node.v - apex);
                let (r0, r1) = ((rho - half.1).max(0.0), rho + half.1);
                // The developed point at angle `θ` is `r·(sin θ, cos θ)`,
                // so `(cos θ, −sin θ)` points the way `θ` grows.
                let past = |p: SpadePoint<f64>, theta: f64| {
                    let (sin, cos) = <f64 as geom_core::Real>::sin_cos(theta);
                    p.x * cos - p.y * sin
                };
                let Some(span) = clip(past(a, lo), past(b, lo), (0.0, 1.0))
                    .and_then(|span| clip(-past(a, hi), -past(b, hi), span))
                else {
                    return false;
                };
                let (near, far) = radii_sq(a, b, span);
                near <= r1.powi(2) && far >= r0.powi(2)
            }
        }
    }
}

/// The part of `(t0, t1)` where the linear function running from `ga` at
/// `t = 0` to `gb` at `t = 1` is not negative.
fn clip(ga: f64, gb: f64, (t0, t1): (f64, f64)) -> Option<(f64, f64)> {
    let (lo, hi) = match (ga >= 0.0, gb >= 0.0) {
        (true, true) => (t0, t1),
        (false, false) => return None,
        (true, false) => (t0, t1.min(ga / (ga - gb))),
        (false, true) => (t0.max(ga / (ga - gb)), t1),
    };
    (lo <= hi).then_some((lo, hi))
}

/// The least and greatest squared distance from the origin of the
/// segment `a`–`b` over its parameters `(t0, t1)`.
fn radii_sq(a: SpadePoint<f64>, b: SpadePoint<f64>, (t0, t1): (f64, f64)) -> (f64, f64) {
    let d = (b.x - a.x, b.y - a.y);
    let at = |t: f64| {
        let (x, y) = (a.x + t * d.0, a.y + t * d.1);
        x.powi(2) + y.powi(2)
    };
    let len = d.0.powi(2) + d.1.powi(2);
    let foot = if len > 0.0 {
        (-(a.x * d.0 + a.y * d.1) / len).clamp(t0, t1)
    } else {
        t0
    };
    (at(foot), at(t0).max(at(t1)))
}

/// The plane a trimmed face's CDT runs in ([`cdt_point`]).
#[derive(Clone, Copy, Debug)]
enum CdtPlane {
    /// The chart in the lattice metric `k` (module docs, "The lattice
    /// metric").
    Lattice { metric: f64 },
    /// A leaning chart in the plane that shows its wall rolled flat
    /// ([`Lean::plane`]).
    Rolled(Rolled),
    /// The cone's development (module docs, "The development"):
    /// `sin α`, the face's nappe `σ = ±1` ([`nappe`]), and the `v` of the
    /// apex, from which the slant length is measured
    /// ([`crate::chart_table::Apex`]): the collapsed row's on a spline
    /// chart, whose `sin α` is a chosen opening ([`ChartRow::spline_apex`],
    /// [`SPLINE_OPENING`]).
    ///
    /// `stretch` is what the CDT's first coordinate, along the opening, is
    /// multiplied by: a power of two, so points on one line through the
    /// apex stay on one exactly. One on a cone, whose development is an
    /// isometry.
    Development {
        sin_alpha: f64,
        nappe: f64,
        apex: f64,
        stretch: f64,
    },
}

/// **How wide a sector a spline face that is a cone over a curve is opened
/// to**, at most, before it is stretched to its lattice's proportions. In a
/// sector a chord of the rim bows toward the apex by an eighth of the
/// square of its angle, and the surface's own chord does not bow: a wall
/// with a straight rim has one chord across it, and a hole beside that rim
/// has to stay on its inner side. So the sector is all but closed, and the
/// plane is the surface's rulings and rim chords as straight lines.
const SPLINE_OPENING: f64 = 1.0 / 1024.0;

impl CdtPlane {
    /// The plane of a face on chart `row` with lattice metric `metric`
    /// and trim polygon `polygon` ([`TrimmedFace::plane`]).
    fn of(row: &ChartRow<'_>, metric: f64, polygon: &TrimPolygon, singular: &HashSet<u32>) -> Self {
        match row {
            ChartRow::Analytic(a) => match a.development() {
                Some((sin_alpha, apex)) => Self::Development {
                    sin_alpha,
                    nappe: nappe(&polygon.points, singular, apex.v),
                    apex: apex.v,
                    stretch: 1.0,
                },
                None => Self::Lattice { metric },
            },
            ChartRow::Spline { apex, .. } => match *apex {
                Some(apex) => {
                    let (lo, hi) = polygon
                        .points
                        .iter()
                        .fold((f64::MAX, f64::MIN), |(lo, hi), &(u, _, _)| {
                            (lo.min(u), hi.max(u))
                        });
                    let sin_alpha = cert::binade(SPLINE_OPENING / (hi - lo));
                    Self::Development {
                        sin_alpha,
                        nappe: nappe(&polygon.points, singular, apex),
                        apex,
                        // A column's step is a row's at a unit from the
                        // apex, as the lattice metric makes them.
                        stretch: 1.0 / (metric * sin_alpha),
                    }
                }
                None => match row.lean().plane() {
                    Some(plane) => Self::Rolled(plane),
                    None => Self::Lattice { metric },
                },
            },
        }
    }

    /// The CDT's point `p` before its stretch: in the sector itself, where
    /// an angle is an azimuth and a length a radius.
    fn unstretched(self, p: SpadePoint<f64>) -> SpadePoint<f64> {
        match self {
            Self::Lattice { .. } | Self::Rolled(_) => p,
            Self::Development { stretch, .. } => SpadePoint::new(p.x / stretch, p.y),
        }
    }
}

/// The nappe a face lies on, `+1` or `−1`: the side of the apex's `v`
/// its points off the apex are on (`singular_row_shape` has refused a
/// cone face with points on both, and a spline's collapsed row ends its
/// chart).
fn nappe(polygon: &[(f64, f64, u32)], singular: &HashSet<u32>, apex: f64) -> f64 {
    let below = polygon
        .iter()
        .any(|&(_, v, id)| !singular.contains(&id) && v < apex);
    if below { -1.0 } else { 1.0 }
}

/// **A run of the trim polygon the development holds as one CDT
/// vertex**: consecutive points of one loop along one ruling that
/// [`developed`]'s cut puts at one point. The CDT
/// triangulates with the one vertex, and the emit pass gives each of its
/// triangles the run's point it stands on and adds the triangles between
/// the run's points ([`TrimmedFace::emit`]).
#[derive(Debug, PartialEq, Eq)]
struct Run {
    /// The run's points, as indices into the polygon, in walk order.
    members: Vec<usize>,
    anchor: Anchor,
}

/// **Which neighbour of a [`Run`] on its loop the run's triangles are
/// added beside**: the one the polygon's side to it is carried by a line,
/// as the sides between the run's points are, so the one on the run's
/// ruling. A run at a corner of the polygon has one such neighbour; a run
/// inside a ruling side has two and takes the first, a choice between two
/// valid triangulations.
///
/// **What stands behind the triangles added**, as behind every triangle,
/// is the certificate and the winding rule, read on the triangle made.
/// The anchor is what makes them have area: the CDT triangle on the side
/// to it has two corners on the ruling, so its third, which the added
/// triangles fan about, is off it. That is exact where the neighbour's
/// chart column is the run's bit for bit ([`developed`]), and to a
/// rounding where the neighbour is an end vertex read through its rim's
/// image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Anchor {
    /// The point before the run's first.
    Before,
    /// The point after the run's last.
    After,
}

impl Run {
    /// **The run's point that stands for it**, as a polygon index: the
    /// one that enters the boundary walk, whose handle is the run's CDT
    /// vertex. It is the run's lowest index, since handles are numbered as
    /// their points first appear and `Cdt::meta` holds a row per handle in
    /// that order.
    fn entry(&self) -> usize {
        self.members
            .iter()
            .copied()
            .min()
            .unwrap_or_else(|| unreachable!("a run holds two points at least"))
    }

    /// The polygon point the run is anchored by ([`Anchor`]).
    fn neighbour(&self, polygon: &TrimPolygon) -> usize {
        match self.anchor {
            Anchor::Before => polygon.prev(self.members[0]),
            Anchor::After => polygon.next(self.members[self.members.len() - 1]),
        }
    }

    /// The run's point `m`, as a triangle's corner.
    fn point(&self, polygon: &TrimPolygon, m: usize) -> Corner {
        let (u, v, id) = polygon.points[self.members[m]];
        Corner {
            id: PatchVertex::Shared(id),
            uv: [u, v],
        }
    }

    /// The run's point a triangle at its vertex stands on, as an index
    /// into `members`: the one next to the anchoring neighbour in the
    /// triangle on the anchored side, and the run's other end in every
    /// other triangle.
    fn corner(&self, anchored: bool) -> usize {
        match (self.anchor, anchored) {
            (Anchor::Before, true) | (Anchor::After, false) => 0,
            (Anchor::Before, false) | (Anchor::After, true) => self.members.len() - 1,
        }
    }
}

/// **The runs of the polygon the development holds as one CDT vertex
/// each** (module docs, "The development", which points are one CDT
/// vertex); none in the chart, whose map is injective on floored points.
/// The copies of the singular vertex share the origin, and points at one
/// UV location (a pinch's vertices, or a vertex the walk meets again)
/// share a point as in the chart. Any other polygon points that the
/// development's rounding or spade's floor put at one point are mesh
/// vertices the CDT holds as one, and they are a [`Run`] when, read from
/// the polygon's own order and never from a distance:
///
/// - they are every polygon point at that CDT point, consecutive on one
///   loop, and not the whole of it but two points at least, which lie at
///   two CDT points;
/// - none is the singular vertex, and no two are one mesh vertex;
/// - the polygon's side from each to the next is carried by a line
///   (`straight`, by the side's first point), which on a cone is a
///   ruling, and they run along it one way (`v` strictly monotone);
/// - the side to a neighbour of the run on its loop is carried by a line
///   too ([`Anchor`]).
///
/// # Errors
///
/// The index of the first polygon point merged with one at another UV
/// location in a group that is no run, where the face refuses
/// `SphereTrimShape { DevelopedMerge }`: a point merged with the apex,
/// points of two sides or of two loops, a ruling side wholly within the
/// cut.
fn developed_runs(
    plane: CdtPlane,
    trim: &TrimPolygon,
    singular: &HashSet<u32>,
    straight: &dyn Fn(usize) -> bool,
) -> Result<Vec<Run>, usize> {
    if let CdtPlane::Lattice { .. } = plane {
        return Ok(Vec::new());
    }
    let polygon = &trim.points;
    let keys: Vec<(u64, u64)> = polygon
        .iter()
        .map(|&(u, v, id)| cdt_key(cdt_point(plane, u, v, singular.contains(&id))))
        .collect();
    let mut first: HashMap<(u64, u64), usize> = HashMap::new();
    let mut merged: Vec<usize> = Vec::new();
    for (i, &(u, v, id)) in polygon.iter().enumerate() {
        let was = *first.entry(keys[i]).or_insert(i);
        let (wu, wv, wid) = polygon[was];
        let one_location = crate::cdt::spade_point(wu, wv) == crate::cdt::spade_point(u, v);
        if !(one_location || singular.contains(&id) && singular.contains(&wid)) {
            merged.push(i);
        }
    }
    if let CdtPlane::Rolled(_) = plane {
        // It opens about no apex, so no points of it are a run.
        return merged.first().map_or(Ok(Vec::new()), |&i| Err(i));
    }
    let mut runs: Vec<Run> = Vec::new();
    let mut seen: HashSet<(u64, u64)> = HashSet::new();
    for i in merged {
        if !seen.insert(keys[i]) {
            continue;
        }
        let group: Vec<usize> = (0..polygon.len()).filter(|&j| keys[j] == keys[i]).collect();
        runs.push(run_of(trim, &keys, &group, singular, straight).ok_or(i)?);
    }
    Ok(runs)
}

/// The [`Run`] that `group`, every polygon point at one CDT point, is;
/// `None` where it is not one ([`developed_runs`] states the conditions).
fn run_of(
    trim: &TrimPolygon,
    keys: &[(u64, u64)],
    group: &[usize],
    singular: &HashSet<u32>,
    straight: &dyn Fn(usize) -> bool,
) -> Option<Run> {
    let polygon = &trim.points;
    let inside: HashSet<usize> = group.iter().copied().collect();
    let mut starts = group.iter().filter(|&&i| !inside.contains(&trim.prev(i)));
    let (Some(&start), None) = (starts.next(), starts.next()) else {
        return None;
    };
    let mut members = vec![start];
    while members.len() < group.len() {
        let next = trim.next(members[members.len() - 1]);
        if !inside.contains(&next) {
            return None;
        }
        members.push(next);
    }
    let ids: HashSet<u32> = members.iter().map(|&i| polygon[i].2).collect();
    if ids.len() != members.len() || ids.iter().any(|id| singular.contains(id)) {
        return None;
    }
    let last = members[members.len() - 1];
    let up = polygon[members[1]].1 > polygon[start].1;
    let along = members.windows(2).all(|w| {
        let (va, vb) = (polygon[w[0]].1, polygon[w[1]].1);
        straight(w[0]) && if up { vb > va } else { vb < va }
    });
    let (before, after) = (trim.prev(start), trim.next(last));
    if !along || keys[before] == keys[after] {
        return None;
    }
    let anchor = if straight(before) {
        Anchor::Before
    } else if straight(last) {
        Anchor::After
    } else {
        return None;
    };
    Some(Run { members, anchor })
}

/// **How many whole turns' developed width a lattice gap may span**
/// ([`reach_graded`]): a gap above slant `a` is at most
/// `GAP_TURNS·2π·sin α·a`, the width the development gives that many
/// turns at its lower radius.
///
/// A measured choice, not a bound: a Delaunay triangle across a gap can
/// reach about the gap's own developed height round, as well as the
/// columns' spacing, and no lemma here turns that into an angle the fold
/// census admits. The census reads every triangle's winding and refuses
/// loud (`FoldedTriangle`), which is the guarantee. On needle funnels
/// (rim radius `0.002` to `0.1` over a unit height, whole, three-quarter
/// and half turns, cut `10⁻²` to `10⁻⁵` above the apex by planes tilted
/// `0`, `0.3` and `1`, at three δ each, 792 cells) eight turns leaves one
/// cell folding, four leave none, and 160 leave 52. The same funnels a
/// quarter turn and one radian round fold nowhere ungraded (504 cells).
const GAP_TURNS: f64 = 4.0;

/// The largest ratio of a graded gap's upper slant to its lower on a
/// cone of `sin α` ([`GAP_TURNS`]).
fn gap_bound(sin_alpha: f64) -> f64 {
    1.0 + geom_core::period::Period::<f64>::angle().length() * sin_alpha * GAP_TURNS
}

/// **A cone face's lattice rows with every gap graded to its lower
/// radius**, where its span lets a triangle reach far round the axis
/// (module docs, "The development"). `rows`, ascending inside the window
/// `(v0, v1)` on one nappe, are [`AnalyticRow::lattice_rows`]'s. On a
/// face whose `u` span is at most a quarter turn they are returned as
/// they are: no triangle of it reaches past a quarter turn, where a
/// chord triangle from two points of a small end starts to wind into
/// the surface. Otherwise the gap from the window's end nearer the apex
/// and each gap between rows is split geometrically into the fewest
/// pieces whose upper slant is at most [`gap_bound`] times their lower.
/// A window whose loop reaches the apex (`at_apex`) is not graded below
/// its first row: the apex is one point of the development, and the
/// window's end there is a rounding of zero. Errors as [`ceil_count`].
fn reach_graded(
    (v0, v1): (f64, f64),
    rows: &[f64],
    (sin_alpha, apex): (f64, crate::chart_table::Apex),
    span: f64,
    at_apex: bool,
) -> Result<Vec<f64>, TessellateError> {
    if span <= core::f64::consts::FRAC_PI_2 {
        return Ok(rows.to_vec());
    }
    let bound = gap_bound(sin_alpha);
    let (v0, v1) = (apex.slant(v0), apex.slant(v1));
    let sign = if v1 <= 0.0 { -1.0 } else { 1.0 };
    let (near, far) = (v0.abs().min(v1.abs()), v0.abs().max(v1.abs()));
    let mut stops: Vec<f64> = rows.iter().map(|&v| apex.slant(v).abs()).collect();
    stops.sort_by(f64::total_cmp);
    let mut out = Vec::with_capacity(stops.len());
    let mut below = if at_apex { 0.0 } else { near };
    for (k, &above) in stops.iter().chain(core::iter::once(&far)).enumerate() {
        if below > 0.0 && above > below * bound {
            let pieces = ceil_count(libm::log(above / below), libm::log(bound))?;
            #[allow(clippy::cast_precision_loss)]
            let piece = libm::pow(above / below, 1.0 / pieces as f64);
            let mut at = below;
            for _ in 1..pieces {
                at *= piece;
                out.push(at);
            }
        }
        if k < stops.len() {
            out.push(above);
        }
        below = above;
    }
    let mut out: Vec<f64> = out
        .into_iter()
        .filter(|&a| a > near && a < far)
        .map(|a| apex.at_slant(sign * a))
        .collect();
    out.sort_by(f64::total_cmp);
    Ok(out)
}

/// **The developed point of chart point `(u, v)` on the cone of
/// half-angle `α` (`sin_alpha`), on nappe `σ`**: radius `r = σ·v` (the
/// slant length, `geom::Surface::Cone`), angle `θ = σ·sin α·u`, at
/// `r·(sin θ, cos θ)`. It is an isometry of the nappe onto a plane
/// sector, and it keeps the chart's orientation on either nappe
/// (Jacobian `r·sin α > 0`), so the polygon's orientation is the CDT's.
///
/// **ONE RULING, ONE LINE, EXACTLY.** The direction's components are
/// cut to 26 significant bits and the radius to 27, so each product is
/// exact: every point of one chart column (one `u`, bit for bit) is an
/// exact multiple of one direction, on one line through the origin, and
/// spade's exact orientation predicate reads any three of them, or two
/// and the apex, as collinear. A CDT has no triangle on three collinear
/// points, so no triangle of the face lies along a column. That is a
/// ruling wherever its points share their `u` bit for bit, which an end
/// vertex read through its rim's image need not (module docs, "The
/// development"). The cut moves a point by under `2⁻²⁵` of its radius,
/// which the CDT alone sees.
///
/// `sin` and `cos` are [`geom_core::Real`]'s, the pure-Rust `libm`
/// every platform shares (D9), so the triangulation they decide replays
/// bit for bit.
fn developed(sin_alpha: f64, nappe: f64, u: f64, v: f64) -> (f64, f64) {
    let (sin, cos) = <f64 as geom_core::Real>::sin_cos(nappe * sin_alpha * u);
    let r = significant(nappe * v, 27);
    (r * significant(sin, 26), r * significant(cos, 26))
}

/// `x` cut toward zero to its leading `bits` significant bits (of the
/// 53 a normal `f64` holds).
fn significant(x: f64, bits: u32) -> f64 {
    f64::from_bits(x.to_bits() & !((1u64 << (53 - bits)) - 1))
}

/// **A vertex the boundary meets again on one chart branch is one UV
/// location**: each entry of a mesh id takes the `(u, v)` of that id's
/// first entry on its branch, bit for bit. A later entry is on an
/// earlier entry's branch where [`Period::near`] renames it onto that
/// entry's copy by no whole period, in every angle channel (`near`'s
/// half-period marks decide it, and it answers the entry itself, bit for
/// bit, on its own copy); a length channel has one branch. An entry on
/// no branch met yet starts one. The polygon takes a traversal's end
/// points from the lift (`Lift::joint_point` / `exit_point`: the meet
/// of held lines, or the image's own map value elsewhere) and its
/// interior points off its own pcurve, so two entries of one vertex,
/// read at two traversals' ends, agree only to rounding where no held
/// line meets there; pinned, the CDT holds the vertex as one handle per branch,
/// the boundary pinch [`Pinches`] meshes. So a mesh id at two UV
/// locations is a singular vertex's copies or one vertex on two
/// branches, at least half a period apart.
///
/// A spline chart (`periods` `None`) is read as walked: its periods are
/// its knot domains' and are decided at a band, which this pass has not.
fn one_location_per_branch(
    mut trim: TrimPolygon,
    periods: Option<geom::AnglePeriods<f64>>,
    singular: &HashSet<u32>,
) -> TrimPolygon {
    let Some((pu, pv)) = periods else {
        return trim;
    };
    #[allow(clippy::float_cmp)] // `near` answers `t` itself, bit for bit, on its own copy
    let on_copy =
        |p: Option<Period<f64>>, t: f64, first: f64| p.is_none_or(|p| p.near(t, first) == t);
    let mut branches: HashMap<u32, Vec<(f64, f64)>> = HashMap::new();
    for point in &mut trim.points {
        if singular.contains(&point.2) {
            continue;
        }
        let firsts = branches.entry(point.2).or_default();
        match firsts
            .iter()
            .find(|&&(u, v)| on_copy(pu, point.0, u) && on_copy(pv, point.1, v))
        {
            Some(&(u, v)) => (point.0, point.1) = (u, v),
            None => firsts.push((point.0, point.1)),
        }
    }
    trim
}

/// **What a face's polygon is read from** ([`face_polygon`]): the face
/// and its chart, its lift, and what the run shares (the chord pass and
/// its positions, the band, δ).
struct PolygonOf<'a> {
    body: &'a Body<f64>,
    fk: FaceKey,
    surface: &'a Surface<f64>,
    row: ChartRow<'a>,
    lift: &'a FaceLift<f64>,
    creases: Option<&'a Creases>,
    chords: &'a ChordPass,
    shared: &'a [Point3<f64>],
    band: Band,
    delta: f64,
}

/// **The face's singular vertices and its UV polygon** ([`tessellate_trimmed`]).
///
/// The singular vertices are the loop's vertices that are the chart's
/// singular points, decided at the run's band by the one read of that
/// incidence (`chart_table`'s `at_a_singular_point`, through
/// `geom_brep::chart_singularity::vertex_at_singular_point`): an analytic
/// chart's poles and apexes, a spline chart's collapsed sides
/// ([`CollapsedSides`]). It is the read topo's lift makes where it turns the
/// face at a vertex (`pcurves` `singular_at`), on the same points at the
/// same band. The lift does not store that decision: a joint at a singular
/// point stores an ordinary deck element, as every joint does, so the mesh
/// reads the incidence again rather than reading it off the lift. Each
/// vertex's mesh id is its edges' end chord id.
///
/// The polygon: per half-edge, the pcurve evaluated at the shared chord
/// parameters (each traversal contributes all but its last point; ids
/// stay the shared 3-D chord ids), every loop, a spline chart's
/// collapsed sides walked at the face's chord steps at `delta`
/// ([`SidePoints`]), the steps its rims are chorded at. Every loop has at
/// least three points: the chord pass's short-loop floor (`chords`).
///
/// The row comes back with the collapsed row its development opens about
/// ([`ChartRow::about`]), which the singular vertices decide.
fn face_polygon(
    of: PolygonOf<'_>,
) -> Result<(ChartRow<'_>, HashSet<u32>, TrimPolygon), TessellateError> {
    let PolygonOf {
        body,
        fk,
        surface,
        row,
        lift,
        creases,
        chords,
        shared,
        band,
        delta,
    } = of;
    let sides = CollapsedSides::of(surface);
    let singular = match row {
        ChartRow::Analytic(ref a) if !a.singular_points().is_empty() => {
            singular_vertices(body, fk, lift, chords, shared, |p| a.is_singular(p, band))?
        }
        ChartRow::Spline { .. } if !sides.is_empty() => {
            singular_vertices(body, fk, lift, chords, shared, |p| sides.holds(p, band))?
        }
        ChartRow::Analytic(_) | ChartRow::Spline { .. } => HashSet::new(),
    };
    let apex = match row {
        ChartRow::Spline { grid, .. } => sides.apex_row(body, fk, grid, band)?,
        ChartRow::Analytic(_) => None,
    };
    let row = row.about(apex);
    let walk = match row {
        // The development holds every copy of the row's vertex as one
        // point, so nothing stands between them.
        ChartRow::Spline { .. } if row.spline_apex().is_some() => SidePoints::default(),
        ChartRow::Spline { .. } if !singular.is_empty() => {
            sides.points(shared, &singular, row.steps(delta), band)
        }
        ChartRow::Analytic(_) | ChartRow::Spline { .. } => SidePoints::default(),
    };
    let spline = match row {
        ChartRow::Spline { .. } => Some(row.lean()),
        ChartRow::Analytic(_) => None,
    };
    let mut polygon = trim_polygon(body, fk, lift, chords, spline, creases, (&singular, &walk))?;
    if let ChartRow::Analytic(ref a) = row {
        on_their_rows(&mut polygon, &singular, a.singular_points());
    }
    let polygon = one_location_per_branch(polygon, surface.angle_periods(), &singular);
    Ok((row, singular, polygon))
}

/// **A singular vertex's chart points lie on its row.** The vertex is
/// decided the chart's singular point at the run's band
/// ([`singular_vertices`]), so its chart place is the row's `v`. The lift
/// stores no row there: a pole between two images that hold `u` (a
/// spindle's meridians) or meets one that holds none is where each image's
/// map ends (`topo::pcurves::Lift::joint_point`), which a vertex within
/// the band of the pole but off it puts a hair either side of the row.
/// Each such point takes the `v` of the nearest row. A horn's cusp has a
/// row at each copy, `v = ±π` (`topo::chart::Chart::poles`), so the
/// vertex's own `v`, the lift's, names the copy the face reaches.
///
/// This is a place where the mesh, not the lift, decides a chart point:
/// `work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md`
/// is the row for moving it into the lift. Without it a thin lemon's
/// poles refuse `PastPole` (`tests/a_thin_lemons_poles_are_its_rows.rs`).
fn on_their_rows(polygon: &mut TrimPolygon, singular: &HashSet<u32>, rows: &[SingularPoint]) {
    for p in &mut polygon.points {
        if !singular.contains(&p.2) {
            continue;
        }
        if let Some(v) = rows
            .iter()
            .map(|r| r.v)
            .filter(|v| v.is_finite())
            .min_by(|a, b| (a - p.1).abs().total_cmp(&(b - p.1).abs()))
        {
            p.1 = v;
        }
    }
}

/// **The loops' vertices that are the chart's singular points**, as mesh
/// ids, a ring's as an outer loop's: each loop edge's end chord ids (the
/// vertices' own points, bitwise, `crate::chords`), kept where
/// `is_singular` decides the point is one: [`AnalyticRow::is_singular`]
/// or [`CollapsedSides::holds`], each at the run's band, the decision the
/// loop's lift takes to turn the face there (`chart_table`'s module
/// docs), read on the same points, so the polygon's sides at a singular
/// point are the lift's.
///
/// # Errors
///
/// `SphereTrimShape { SingularUndecided }` at a vertex `is_singular`
/// cannot place on or off a singular point, read before the polygon is
/// walked.
fn singular_vertices(
    body: &Body<f64>,
    fk: FaceKey,
    lift: &FaceLift<f64>,
    chords: &ChordPass,
    shared: &[Point3<f64>],
    is_singular: impl Fn(Point3<f64>) -> Result<bool, geom_core::Indeterminate>,
) -> Result<HashSet<u32>, TessellateError> {
    let mut out = HashSet::new();
    for lifted in every_loop(lift).flat_map(Lift::rows) {
        let ek = body
            .get_half_edge(lifted.half_edge)
            .ok_or(TessellateError::MissingEntity { what: "half-edge" })?
            .edge;
        let ids = chords.ids.get(&ek).ok_or(TessellateError::MissingEntity {
            what: "edge chords",
        })?;
        for id in [ids[0], ids[ids.len() - 1]] {
            let p = *shared
                .get(id as usize)
                .ok_or(TessellateError::MissingEntity {
                    what: "vertex position",
                })?;
            match is_singular(p) {
                Ok(true) => {
                    out.insert(id);
                }
                Ok(false) => {}
                Err(_) => {
                    return Err(TessellateError::SphereTrimShape {
                        face: fk,
                        edge: ek,
                        cause: SphereTrimCause::SingularUndecided,
                    });
                }
            }
        }
    }
    Ok(out)
}

/// **A polygon on a chart with singular points** (`crate::chart_table`):
/// a singular point the loop passes through is a vertex where two of its
/// edges meet from different `u` (one of the `singular` ids), and the
/// polygon holds it twice, once at each ([`flat_points`]), so the point's
/// row is a side of the polygon. A CDT
/// triangle on two of that side's points has two corners on the one vertex
/// and the emit pass drops it. The triangles left there are manifold about
/// the vertex unless exactly one lattice column lies between the side's
/// ends (#678's shape), which [`repeat_columns`] keeps the lattice off.
///
/// Refused typed, each a shape the lane does not mesh:
/// - a point past a row that ends the chart's `v` domain
///   ([`SingularPoint::passed_by`]): an edge whose image runs through the
///   singular point mid-edge;
/// - points on both sides of a row inside the domain (`BothNappes`).
///
/// A mesh id at two chart locations off a singular vertex is admitted:
/// off a singular point a chart point is one surface point to a whole
/// period, so it is one vertex on the chart's cut met from both sides,
/// a seam or a wrap edge the loop walks out and back
/// (DESIGN `[topology]`, the seam clause). [`repeat_columns`] keeps
/// #678's other ingredient off it, as it does off a pole side.
///
/// A loop that winds about a singular point inside the face does not
/// close in the chart, and the door refuses it before any polygon is
/// drawn ([`TessellateError::DomainUnread`]). What is left is held by
/// the refusals here, not asserted beside them: past a row that ends the
/// chart's `v` domain no point is admitted (`PastPole`), so the open
/// region a closed loop bounds stops short of the row; and on both sides
/// of a row inside the domain no face is admitted (`BothNappes`), so a
/// cone's apex is at most a corner. A polygon these admit holds no
/// singular point strictly inside it, and a check of that would re-run
/// these two.
///
/// Each refusal is [`TessellateError::SphereTrimShape`] naming its
/// [`SphereTrimCause`] and the edge the offending point or side comes
/// from (`edges[i]` is point `i`'s, and side `i` runs from point `i` to
/// its successor on its loop). Every loop is read, a ring as the outer
/// loop.
fn singular_row_shape(
    fk: FaceKey,
    points: &[SingularPoint],
    singular: &HashSet<u32>,
    trim: &TrimPolygon,
) -> Result<(), TessellateError> {
    let (polygon, edges) = (trim.points.as_slice(), trim.edges.as_slice());
    let refuse = |i: usize, cause| -> Result<(), TessellateError> {
        Err(TessellateError::SphereTrimShape {
            face: fk,
            edge: edges[i],
            cause,
        })
    };
    if let Some(i) = polygon
        .iter()
        .position(|&(_, v, _)| points.iter().any(|r| r.passed_by(v)))
    {
        return refuse(i, SphereTrimCause::PastPole);
    }
    // A point inside the chart (the cone's apex) has a side either way
    // of its row, and a face keeps to one: its development is one
    // nappe's ([`nappe`]).
    for r in points.iter().filter(|r| r.end == RowEnd::Inside) {
        let off = |(_, v, id): (f64, f64, u32)| !singular.contains(&id) && v != r.v;
        let above = polygon.iter().position(|&p| off(p) && p.1 > r.v);
        let below = polygon.iter().position(|&p| off(p) && p.1 < r.v);
        if let (Some(a), Some(b)) = (above, below) {
            return refuse(a.max(b), SphereTrimCause::BothNappes);
        }
    }
    Ok(())
}

/// The lattice's column count over the trim box `(u0, u1)`: the least
/// count at or above `nu` at which no mesh id the polygon holds at two UV
/// locations ([`crate::cdt::ids_at_two_uvs`]) has exactly one lattice
/// column strictly between two of its `u`s — the shape #678's
/// non-manifold fan needs: that one column is the nearest of both
/// copies, the triangulation fans both over it, and the side from the
/// vertex to the column is used four times (`check_mesh` reports
/// `NonManifoldEdge`). With no column between them the copies fan over
/// the boundary, and with two or more each copy's nearest column
/// occludes the other's. The step bound sets the count; the guard only
/// keeps the lattice off a shape, so it adds no column past the first
/// count that clears it. Once the spacing is under half the shortest
/// span every span holds at least two columns, so the least clearing
/// count is at most the first count that small; [`ceil_count`] caps the
/// search.
///
/// Those ids are of two kinds. A singular vertex's copies (a pole side,
/// [`singular_row_shape`]) span any `u` interval, and the search is
/// what keeps one column off a short one. A vertex on the chart's cut met
/// from both sides (a seam or a wrap edge walked out and back) has copies
/// a whole period apart, `2π`, and every arm counts its columns as an
/// angular window (`sizing::turn_count`), so `nu ≥ 8` and seven columns
/// stand between them: for those the rule is the generic one, and the
/// angular cap is what holds it. Only `u` spans are read. Copies a `v`
/// period apart (a torus's) meet rows, not columns, and are held by the
/// same cap on its rows alone: `work/tesslane/a-torus-faces-v-period-copies-are-held-off-678-by-the-row-cap-alone.md`.
fn repeat_columns(
    trim: &TrimPolygon,
    (u0, u1): (f64, f64),
    mut nu: usize,
) -> Result<usize, TessellateError> {
    let repeated = crate::cdt::ids_at_two_uvs(trim.points.iter().copied());
    let mut us: HashMap<u32, Vec<f64>> = HashMap::new();
    for &(u, _, id) in &trim.points {
        if repeated.contains(&id) {
            us.entry(id).or_default().push(u);
        }
    }
    let spans: Vec<(f64, f64)> = us
        .values()
        .flat_map(|us| {
            us.iter().enumerate().flat_map(move |(i, &a)| {
                us[i + 1..]
                    .iter()
                    .filter(move |&&b| a != b)
                    .map(move |&b| (a.min(b), a.max(b)))
            })
        })
        .collect();
    let one_between = |nu: usize| {
        spans.iter().any(|&(a, b)| {
            (1..nu)
                .filter(|&i| {
                    #[allow(clippy::cast_precision_loss)]
                    let u = u0 + (u1 - u0) * (i as f64 / nu as f64);
                    u > a && u < b
                })
                .count()
                == 1
        })
    };
    while one_between(nu) {
        #[allow(clippy::cast_precision_loss)]
        let next = (nu + 1) as f64;
        nu = ceil_count(next, 1.0)?;
    }
    Ok(nu)
}

/// **The columns of an analytic arm's lattice over the window
/// `(u0, u1)`, and the step their nodes' clearance box reads on `u`**
/// ([`lay`]). On a face of a run, its division read in this chart
/// (`crate::division`, `division` the face's and its key), at the
/// division's step: not the tightest gap between two of the columns,
/// which a rim's end beside a division point makes as small as the merge
/// allows. Elsewhere the window counted at the angular width of the arm's
/// step `hu`, kept off #678's shape ([`repeat_columns`]), at the gap
/// between them. The cell bound reads neither: it is the arm's own step
/// (`arm_steps`), and the certificate each triangle's corners.
fn lattice_columns(
    a: &AnalyticRow<'_>,
    polygon: &TrimPolygon,
    (u0, u1): (f64, f64),
    division: Option<(&FaceDivision, FaceKey)>,
    hu: f64,
) -> Result<(Vec<f64>, f64), TessellateError> {
    Ok(match division {
        Some((d, fk)) => (
            d.columns((u0, u1), fk).into_iter().map(|c| c.u).collect(),
            d.step,
        ),
        None => {
            let nu = repeat_columns(
                polygon,
                (u0, u1),
                a.axis_count(geom_brep::ChartAxis::U, u1 - u0, hu)?,
            )?;
            #[allow(clippy::cast_precision_loss)]
            let columns: Vec<f64> = (1..nu)
                .map(|i| u0 + (u1 - u0) * (i as f64 / nu as f64))
                .collect();
            #[allow(clippy::cast_precision_loss)]
            (columns, (u1 - u0) / nu as f64)
        }
    })
}

/// The interior grid candidates of every analytic arm: each of
/// `columns`, interior to the trim box's `u` window, at each of `rows`
/// ([`AnalyticRow::lattice_rows`]), interior points only (the box
/// boundary is at or outside the trim polygon), each node's column step
/// `hu`. Generated in (v, u) row-major order; sorted anyway so every arm
/// hands the retry loop the same invariant.
///
/// With no column (or no row) the other axis' computed count is dropped
/// (issue 685): the candidates are seeds, and the per-triangle
/// certificate is the stated guarantee.
fn lattice_candidates(columns: &[f64], hu: f64, v: (f64, f64), rows: &[f64]) -> Vec<Node> {
    let mut cand = Vec::new();
    for (k, &vv) in rows.iter().enumerate() {
        // A row's own step: the smaller of its gaps to the lines beside
        // it, the box's ends among them. Uniform rows have one gap; the
        // cone's graded rows have two that differ, and the smaller is the
        // permissive choice (a smaller box, more nodes laid). No measured
        // body tells it from the larger: no mesh or digest of the suite
        // moves between them at this clearance.
        let below = if k == 0 { v.0 } else { rows[k - 1] };
        let above = rows.get(k + 1).copied().unwrap_or(v.1);
        let step = (hu, (vv - below).abs().min((above - vv).abs()));
        for &uu in columns {
            cand.push(Node {
                u: uu,
                v: vv,
                step,
                on_crease: false,
            });
        }
    }
    sort_nodes(&mut cand);
    cand
}

/// The NURBS lane's interior grid candidates: a **per-v-band
/// tensor** from the ONE shipped schedule derivation,
/// [`crate::nurbs_cert::NurbsCellGrid::band_schedule`] — per-band
/// `nuc × nvc` through the aspect-capped split selection
/// (TESS-SPLIT), each band at its own counts.
///
/// * Row lines land exactly on the cuts between bands (never through the
///   lerp, whose rounding would put two almost-coincident lines an ulp
///   apart on a shared boundary), so a grid triangle sits inside one
///   band, which is sized on the bound of all its cells. A cut line gets
///   points from BOTH adjacent bands' column schedules (their union —
///   the shared cut value is the same f64 either side, so the dedup
///   merges the line itself).
/// * Points on the trim box boundary are excluded exactly as the
///   uniform grid excluded its `i = 0, nu` indices.
///
/// Also returns the grid-cell count `Σ nuc·nvc` over the bands — the
/// budget meter's `grid_cells` column, read off the sizing that
/// actually ran. A STATED approximation (dual-review MIN): a shared
/// cut line carries the union of both bands' column points, so the
/// point set is slightly denser than any one band's `nuc` accounts
/// for — `grid_cells` counts schedule CELLS, the triangle count
/// carries the realised total, and the gate compares both.
fn per_cell_candidates(
    grid: &NurbsCellGrid,
    u: (f64, f64),
    v: (f64, f64),
    budget: f64,
    apex: Option<f64>,
) -> Result<(Vec<Node>, ScheduleStats), TessellateError> {
    let mut stats = ScheduleStats {
        grid_cells: 0,
        bands: 0,
        cap_bands: 0,
        realized_aspect: f64::NAN,
        metric: 1.0,
    };
    let du = u.1 - u.0;
    let schedule = grid.band_schedule(u, v, budget, apex)?;
    let mut cand: Vec<Node> = Vec::with_capacity(schedule.nodes);
    stats.metric = schedule.metric;
    for (k, b) in schedule.bands.iter().enumerate() {
        stats.grid_cells += b.nuc * b.nvc;
        stats.bands += 1;
        stats.cap_bands += usize::from(b.cap);
        // The emitted lattice's post-`ceil` parameter aspect `s_u/s_v`
        // in raw UV, max over bands. The NaN
        // seed means "no bands yet" and the first band overwrites it;
        // every band's aspect is a finite positive ratio (nonempty
        // extents over counts floored at one).
        let aspect = b.aspect(du);
        stats.realized_aspect = if stats.realized_aspect.is_nan() {
            aspect
        } else {
            stats.realized_aspect.max(aspect)
        };
        // Band-boundary indices reproduce the cut values EXACTLY.
        let at = |lo: f64, hi: f64, i: usize, n: usize| -> f64 {
            if i == 0 {
                lo
            } else if i == n {
                hi
            } else {
                #[allow(clippy::cast_precision_loss)]
                {
                    lo + (hi - lo) * (i as f64 / n as f64)
                }
            }
        };
        // A node on a cut line is laid by each band beside it, at that
        // band's steps.
        let step = schedule.clearing_step(k, du);
        for j in 0..=b.nvc {
            let vv = at(b.va, b.vb, j, b.nvc);
            if !(vv > v.0 && vv < v.1) {
                continue;
            }
            for i in 1..b.nuc {
                #[allow(clippy::cast_precision_loss)]
                let uu = u.0 + (u.1 - u.0) * (i as f64 / b.nuc as f64);
                cand.push(Node {
                    u: uu,
                    v: vv,
                    step,
                    on_crease: false,
                });
            }
        }
    }
    sort_nodes(&mut cand);
    Ok((cand, stats))
}

/// What one face's band schedule did, summarized for the budget meter
/// (`crate::budget`): the cell count the lane sized, and the
/// constraint-activity indicator TESS-SPLIT's spec demands — which
/// bands the aspect cap clamped, and the
/// worst realized lattice aspect the emitted schedule carries. Nothing
/// downstream can recover any of these (bands are not in the CSV, and
/// the selection rule lives only in `nurbs_cert`).
#[derive(Clone, Copy, Debug)]
struct ScheduleStats {
    /// `Σ nuc·nvc` over the clipped bands.
    grid_cells: usize,
    /// Bands in the schedule.
    bands: usize,
    /// Bands whose step selection the A cap clamped.
    cap_bands: usize,
    /// Max over bands of the post-`ceil` spacing ratio `s_u/s_v`.
    realized_aspect: f64,
    /// The schedule's lattice metric
    /// ([`crate::nurbs_cert::lattice_metric`]).
    metric: f64,
}

/// **A lattice node, with the steps of the lattice that lays it**
/// `(h_u, h_v)`, which [`lay`] measures the node's clearance in.
///
/// **"Its own step"**, said here once:
/// - on an analytic chart, the lattice's realized column step and the
///   row's own gap ([`lattice_candidates`]);
/// - on a spline chart, its band's steps. A location on a cut line that
///   two bands lay is two nodes, one at each band's steps, and it is laid
///   only where both clear ([`lay`]): the box that counts is the larger
///   on each axis. A strip that the trim leaves past a cut lays its nodes
///   at the steps of the band beside it, where those are the larger
///   ([`crate::nurbs_cert::BandSchedule::clearing_step`]);
/// - a crease's own node on a grid line is laid by each band that lays
///   that line, at that band's steps, under the same rule
///   ([`Creases::cut_candidates`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Node {
    u: f64,
    v: f64,
    step: (f64, f64),
    /// Laid on a crease line, as that crease's own point on a grid line
    /// ([`Creases::cut_candidates`]): held clear of the polygon, and not
    /// of the crease lines.
    on_crease: bool,
}

/// Row-major node order: by `v`, then `u`, then by step where two bands
/// lay one location. A total order (`total_cmp`), so the sort is
/// deterministic.
fn sort_nodes(nodes: &mut [Node]) {
    nodes.sort_unstable_by(|a, b| {
        a.v.total_cmp(&b.v)
            .then(a.u.total_cmp(&b.u))
            .then(a.step.0.total_cmp(&b.step.0))
            .then(a.step.1.total_cmp(&b.step.1))
            .then(a.on_crease.cmp(&b.on_crease))
    });
}

/// The orientation the outer loop's polygon HAS in the chart, which the
/// emit pass gives its triangles. On an analytic arm it is also CHECKED
/// against the one the face promises ([`PolygonOrientation::of_face`]):
/// a polygon that contradicts the sense bounds the face's complement,
/// and emitting by it would ship that complement as a closed manifold
/// mesh. The spline arm (`spline`) takes the polygon's unchecked:
/// its triangles follow the loop's stored traversal whatever the bit
/// says. Every ring is checked against the outer loop on every arm, by
/// the ring rule both lanes read before they fill
/// (`region::require_ring_against_outer`), each loop's orientation read
/// by [`PolygonOrientation::of_polygon`].
///
/// `None` where a loop's area reads no sign (`of_polygon`: an area of
/// zero, among others): it has no orientation. Whether such loops bound a
/// region at all is not this area's to say; the constraint pass decides
/// it on the boundary's parities (`region::require_a_region`), and a face
/// whose loops do bound one refuses for the orientation it lacks
/// (`TrimmedFace::attempt`).
///
/// # Errors
///
/// [`TessellateError::TrimLoopOrientation`] on an analytic arm whose
/// outer loop is oriented against its face, and on any arm for a ring
/// oriented with its outer loop.
fn trim_orientation(
    fk: FaceKey,
    sense: geom_brep::FaceSense,
    spline: bool,
    trim: &TrimPolygon,
) -> Result<Option<PolygonOrientation>, TessellateError> {
    let of = |points: &[(f64, f64, u32)]| {
        let poly2: Vec<[f64; 2]> = points.iter().map(|&(u, v, _)| [u, v]).collect();
        PolygonOrientation::of_polygon(&poly2)
    };
    let Some(orientation) = of(trim.outer()) else {
        return Ok(None);
    };
    if !spline && orientation != PolygonOrientation::of_face(sense) {
        return Err(TessellateError::TrimLoopOrientation { face: fk });
    }
    for ring in trim.rings() {
        match of(ring) {
            None => return Ok(None),
            Some(r) => crate::region::require_ring_against_outer(fk, orientation, r)?,
        }
    }
    Ok(Some(orientation))
}

/// **The one way a face's domain is walked**: the outer loop's lift, and
/// each ring's as the door placed it ([`topo::Body::face_lift`]), in the
/// face's order.
pub(crate) fn domain_loops(
    lift: &FaceLift<f64>,
) -> (&Lift<f64>, impl Iterator<Item = &Lift<f64>> + '_) {
    (
        lift.outer(),
        lift.rings().iter().map(topo::pcurves::PlacedRing::lift),
    )
}

/// Every loop of a face's domain, outer loop first ([`domain_loops`]).
pub(crate) fn every_loop(lift: &FaceLift<f64>) -> impl Iterator<Item = &Lift<f64>> + '_ {
    let (outer, rings) = domain_loops(lift);
    core::iter::once(outer).chain(rings)
}

/// The pcurve-driven UV polygon of the face's domain, every loop of it,
/// each as the door places it (`lift`, [`topo::Body::face_lift`]): per
/// half-edge, its two ends the lift's corners (`Lift::joint_point`,
/// `Lift::exit_point`) and `pcurve.eval` at the interior shared chord
/// parameters (module
/// docs; each traversal contributes all but its last point, and its last
/// point too where that is a `singular` vertex the next traversal leaves
/// from another chart location, so the singular point's row (a pole's
/// latitude, a collapsed side) is a side of the polygon
/// — [`singular_row_shape`]; a spline chart's collapsed side is then
/// walked through its vertex, [`SidePoints::along`]).
/// `spline` is the chart that a spline face is laid on, `None` on an
/// analytic one. A spline chart widens the accepted image forms to
/// `IsoLine`, `IsoArc`, `General` and `Fitted` (a fit read through its held
/// net, module docs). It is not a `Surface::Nurbs` test: the caller sets it
/// from [`ChartRow::Spline`], which an
/// approximating surface takes too (it meshes on its fit, and the fit
/// is a NURBS chart), so every "NURBS chart" below means "NURBS or
/// approximating chart".
///
/// Every point is on the chart the face is laid on ([`Lean::laid`]).
///
/// Beside each point, the edge its traversal walks: a refusal of the
/// polygon's shape names the edge that shows it.
fn trim_polygon(
    body: &Body<f64>,
    fk: FaceKey,
    lift: &FaceLift<f64>,
    chords: &ChordPass,
    spline: Option<Lean>,
    creases: Option<&Creases>,
    (singular, walk): (&HashSet<u32>, &SidePoints),
) -> Result<TrimPolygon, TessellateError> {
    let read = |lift: &Lift<f64>| {
        walk.along(loop_polygon(
            body, fk, lift, chords, spline, creases, singular,
        )?)
    };
    let (outer, rings) = domain_loops(lift);
    let mut trim = TrimPolygon::new(read(outer)?);
    for ring in rings {
        trim.push_ring(read(ring)?);
    }
    Ok(trim)
}

/// One loop's points and their edges ([`trim_polygon`]).
fn loop_polygon(
    body: &Body<f64>,
    fk: FaceKey,
    lift: &Lift<f64>,
    chords: &ChordPass,
    spline: Option<Lean>,
    creases: Option<&Creases>,
    singular: &HashSet<u32>,
) -> Result<LoopPoints, TessellateError> {
    if lift.is_empty() {
        unreachable!(
            "face {fk:?} of a finished body has an empty loop, which tier 2 refuses at rest"
        );
    }
    let mut travs: Vec<Vec<(f64, f64, u32)>> = Vec::with_capacity(lift.rows().len());
    let mut trav_edges: Vec<EdgeKey> = Vec::with_capacity(lift.rows().len());
    for row in lift.rows() {
        let (hek, image) = (row.half_edge, &row.image);
        let he = body
            .get_half_edge(hek)
            .ok_or(TessellateError::MissingEntity { what: "half-edge" })?;
        let edge = body
            .get_edge(he.edge)
            .ok_or(TessellateError::MissingEntity { what: "edge" })?;
        let forward = edge.he_plus == hek;
        // Trim-loop tessellation walks the forms whose UV steps the
        // chord pass can size (module docs): `Harmonic` on every
        // chart; `IsoLine`, `IsoArc`, `General` and `Fitted` on a spline
        // chart (NURBS or approximating — see the flag's doc). Each is
        // one mint's form: an `IsoLine` on a cylinder chart is not minted
        // at rest, the harmonic form with zero trigonometric channels
        // owns that image. A fit read beside its deck element is read at
        // its stored point plus the element's translation.
        match image.stored_form() {
            Pcurve::Harmonic { .. } => {}
            // The spiric's two images are closed forms of the
            // carrier's own parameter on every chart it lives on,
            // so the walk below — which samples the image at the
            // chord pass's parameters — reads them exactly as it reads
            // a harmonic one.
            Pcurve::Spiric { .. } => {}
            // A focal section's image is likewise a closed form of the
            // carrier's own parameter, read exactly at the chord pass's
            // parameters.
            Pcurve::FocalSection(_) => {}
            // A projected image is the chart's inverse of the carrier,
            // read exactly at the chord pass's parameters too.
            Pcurve::Projected(_) => {}
            Pcurve::IsoLine { .. } if spline.is_some() => {}
            // The arc rim is the NURBS chart's other minted closed
            // form (M8-3) — same boundary line, rational-quadratic
            // parameter. It has no meaning on an analytic chart.
            Pcurve::IsoArc { .. } if spline.is_some() => {}
            Pcurve::IsoArc { .. } => {
                return Err(TessellateError::UnsupportedCurve {
                    edge: he.edge,
                    note: "trimmed face half-edge carries an ARC-RIM pcurve on an \
                           analytic chart — the class is a NURBS chart's rational \
                           quadratic parameterization and no mint produces it \
                           elsewhere",
                });
            }
            Pcurve::IsoLine { .. } => {
                return Err(TessellateError::UnsupportedCurve {
                    edge: he.edge,
                    note: "trimmed face half-edge carries an ISO-LINE pcurve on an \
                           analytic chart — analytic charts mint the harmonic form \
                           for exactly this image, so this cache is not one the \
                           at-rest mint pass produces",
                });
            }
            // The two net arms (U2) on a spline chart, a stated net and a
            // fit alike: the image is a spline rather than a closed form, and the
            // walk needs neither — it reads `eval` at the SHARED chord
            // parameters, which `Pcurve::eval` answers for this
            // variant, and the chord pass sizes those parameters from
            // the image's own certified UV speed
            // (`geom_brep::Pcurve::speed_bound`).
            //
            // **Watertightness does not move.** The 3-D positions are
            // the carrier's chord points, minted once per edge and
            // consumed by both adjacent faces by ID; what this arm
            // adds is only THIS face's UV shape for those same ids, so
            // the neighbour's polyline still names the same vertices
            // in the same order. The corner's certificate is the
            // crate's documented `δ + ε`: the triangle corner sits at
            // `C(t_i)`, within the image's certified `envelope ≤ ε` of
            // `S(P(t_i))`: the envelope of a fit bounds how far another
            // admissible fit could lie, so the corner reads for every one
            // (DL5.2).
            net @ (Pcurve::General(_) | Pcurve::Fitted(_)) => {
                net_walks(net, spline.is_some()).map_err(|note| {
                    TessellateError::UnsupportedCurve {
                        edge: he.edge,
                        note,
                    }
                })?;
            }
        }
        let ids = chords
            .ids
            .get(&he.edge)
            .ok_or(TessellateError::MissingEntity {
                what: "edge chords",
            })?;
        let ts = chords
            .params
            .get(&he.edge)
            .ok_or(TessellateError::MissingEntity {
                what: "edge chord params",
            })?;
        // Traversal order: forward keeps he_plus order, reversed walks
        // backwards; drop the traversal's LAST entry (the next
        // traversal owns the junction). Its two ends are the lift's
        // corners (`Lift::joint_point`, `Lift::exit_point`); the image
        // is read at the interior chord parameters alone.
        let n = ids.len();
        let row_index = travs.len();
        let points: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let uv = if k == 0 {
                    row_ends(lift, row_index).0
                } else if k == n - 1 {
                    row_ends(lift, row_index).1
                } else {
                    image.eval(ts[if forward { k } else { n - 1 - k }])
                };
                let uv = spline.unwrap_or_default().laid((uv.x, uv.y));
                creases.map_or(uv, |c| c.snap(uv))
            })
            .collect();
        // A boundary chord crossing a crease between its points leaves
        // a triangle across it. The schedule lands on an arc rim's
        // joints and on every crossing it finds of another image
        // (`crate::chords::crease_crossings`), which the snap above puts
        // exactly on the crease; a crossing it did not find refuses
        // here, typed.
        if let Some(c) = creases
            && points.windows(2).any(|w| c.straddled(w[0], w[1]))
        {
            return Err(TessellateError::UnsupportedCurve {
                edge: he.edge,
                note: "trimmed NURBS face boundary crosses a C⁰ crease of the face \
                       between two chord points, at none of the crossings its chord \
                       schedule lands on",
            });
        }
        travs.push(
            points
                .iter()
                .enumerate()
                .map(|(k, &(u, v))| (u, v, ids[if forward { k } else { n - 1 - k }]))
                .collect(),
        );
        trav_edges.push(he.edge);
    }
    flatten_traversals(&travs, &trav_edges, singular)
}

/// The traversals joined into one loop's polygon: each contributes all but
/// its last point, and its last point too where that is a `singular`
/// vertex the next traversal leaves from another chart location, so the
/// singular point's row (a pole's latitude, a collapsed side) is a side of
/// the polygon ([`singular_row_shape`], [`SidePoints`]).
/// Beside it, the edge each point's traversal walks.
fn flatten_traversals(
    travs: &[Vec<(f64, f64, u32)>],
    edges: &[EdgeKey],
    singular: &HashSet<u32>,
) -> Result<LoopPoints, TessellateError> {
    if travs.iter().any(Vec::is_empty) {
        return Err(TessellateError::MissingEntity {
            what: "edge chords",
        });
    }
    Ok(flat_points(travs, singular)
        .map(|(k, p)| (p, edges[k]))
        .unzip())
}

/// [`flatten_traversals`]' points, each with its traversal's index.
/// Every traversal is non-empty (the caller's check).
fn flat_points<'t>(
    travs: &'t [Vec<(f64, f64, u32)>],
    singular: &'t HashSet<u32>,
) -> impl Iterator<Item = (usize, (f64, f64, u32))> + 't {
    let m = travs.len();
    (0..m).flat_map(move |k| {
        let trav = &travs[k];
        let last = trav[trav.len() - 1];
        let next = travs[(k + 1) % m][0];
        #[allow(clippy::float_cmp)]
        let side =
            last.2 == next.2 && singular.contains(&last.2) && (last.0, last.1) != (next.0, next.1);
        trav[..trav.len() - 1]
            .iter()
            .map(move |&p| (k, p))
            .chain(side.then_some((k, last)))
    })
}

/// **A spline chart's collapsed sides**: each side of the knot rectangle
/// whose boundary iso is one stored point, read from the one home
/// (`geom_brep::chart_singularity::singular_points`). Empty on an analytic
/// chart, whose singular points its row reads.
struct CollapsedSides(Vec<CollapsedSide>);

/// One collapsed side: which side, its one point, and the chart value
/// its fixed axis holds there (the knot rectangle's end).
#[derive(Clone, Copy, Debug)]
struct CollapsedSide {
    side: geom_brep::ChartSide,
    point: Point3<f64>,
    held: f64,
}

/// The `v` of the collapsed row that the spline face `fk` on `surface` is
/// to be triangulated along the rulings of ([`TrimmedFace::lay_rulings`]),
/// `None` where it is not: what the chord pass reads before the face has a
/// polygon, to chord its rims at the steps the face is sized at.
///
/// It is [`TrimPolygon::is_radial`] asked of the boundary's images: one
/// loop about an apex ([`CollapsedSides::apex_row`]) whose edges, as wide in
/// `u` as their images' boxes, are together as wide as the face. Where the
/// two part, the face has a lattice and its rims coarser chords than its
/// steps: the certificate reads the triangles that are there.
///
/// # Errors
///
/// `boundary::face_vertex_points`'.
pub(crate) fn spline_apex(
    body: &Body<f64>,
    fk: FaceKey,
    surface: &Surface<f64>,
    bounds: &FaceBounds,
    band: Band,
) -> Result<Option<f64>, TessellateError> {
    let (Some(grid), Some(face)) = (bounds.grid(fk), body.get_face(fk)) else {
        return Ok(None);
    };
    let held = CollapsedSides::of(surface).apex_row(body, fk, grid, band)?;
    if held.is_none() || !face.rings.is_empty() {
        return Ok(None);
    }
    let (mut lo, mut hi, mut round) = (f64::INFINITY, f64::NEG_INFINITY, 0.0);
    for (hek, ..) in crate::boundary::loop_half_edges(body, face.outer, fk)? {
        let Some(cache) = body.pcurve(hek) else {
            return Ok(None);
        };
        let (t0, t1) = cache.params();
        let window = match bounds.lifted(hek) {
            Some(image) => image.chart_box(t0, t1),
            None => geom_brep::LiftedImage::from(cache.pcurve().clone()).chart_box(t0, t1),
        };
        (lo, hi) = (lo.min(window.u_min), hi.max(window.u_max));
        round += window.u_max - window.u_min;
    }
    // Each image's box is wide of it by a rounding.
    Ok(held.filter(|_| round <= (hi - lo) * (1.0 + 1e-6)))
}

impl CollapsedSides {
    fn of(surface: &Surface<f64>) -> Self {
        use geom_brep::chart_singularity::{Singularity, singular_points};
        use geom_brep::{ChartAxis, ChartEnd};
        let Some(net) = surface.spline_chart() else {
            return Self(Vec::new());
        };
        Self(
            singular_points(surface)
                .into_iter()
                .filter_map(|(which, point)| match which {
                    Singularity::Side(side) => {
                        let (lo, hi) = match side.fixed {
                            ChartAxis::U => net.knot_values_u().domain(),
                            ChartAxis::V => net.knot_values_v().domain(),
                        };
                        let held = match side.end {
                            ChartEnd::Low => lo,
                            ChartEnd::High => hi,
                        };
                        Some(CollapsedSide { side, point, held })
                    }
                    _ => None,
                })
                .collect(),
        )
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether vertex position `p` is a collapsed side's point, decided at
    /// `band` by the one read of a vertex on a singular point
    /// (`crate::chart_table`'s `at_a_singular_point`, [`face_polygon`]).
    fn holds(&self, p: Point3<f64>, band: Band) -> Result<bool, Indeterminate> {
        at_a_singular_point(self.0.iter().map(|s| s.point), p, band)
    }

    /// **The collapsed row a face's development opens about**: the `v` of
    /// the one side that holds `v` fixed and has a `singular` vertex,
    /// where no other side has one at `band`. Asked of a patch affine in
    /// `v`, which is then a cone over its opposite side with its apex at
    /// that vertex: its columns are rulings, and the chart's own
    /// triangulation can join the vertex to two points of one ruling with
    /// no area between them (module docs, "The development").
    ///
    /// `None` leaves the face to the walk ([`Self::points`]), and so does a
    /// vertex the band cannot part from a second collapsed side's point.
    /// That refuses nothing here because it decides nothing about the
    /// face: the vertex is on the singular set either way
    /// ([`singular_vertices`]), the walk reads the same sides at the same
    /// band and walks no vertex that is not decided on one alone, and every
    /// triangle of the chart's lattice is certified or refused there.
    fn apex_row(
        &self,
        body: &Body<f64>,
        fk: FaceKey,
        grid: &NurbsCellGrid,
        band: Band,
    ) -> Result<Option<f64>, TessellateError> {
        let (cu, cv) = grid.creases();
        // Affine in `v`, by its certified bound: a cone over its side.
        #[allow(clippy::float_cmp)] // an exact zero is proved, never rounded to
        let cone = grid.patch().mvv == 0.0;
        if self.is_empty() || !cone || !cu.is_empty() || !cv.is_empty() {
            return Ok(None);
        }
        let mut held = None;
        for p in crate::boundary::face_vertex_points(body, fk)? {
            for side in &self.0 {
                match at_a_singular_point(core::iter::once(side.point), p, band) {
                    Ok(false) => {}
                    Ok(true) if side.side.fixed == geom_brep::ChartAxis::V => {
                        if held.is_some_and(|h: f64| h.to_bits() != side.held.to_bits()) {
                            return Ok(None);
                        }
                        held = Some(side.held);
                    }
                    Ok(true) | Err(_) => return Ok(None),
                }
            }
        }
        Ok(held)
    }

    /// The points along each side ([`SidePoints`]) at the face's chord
    /// steps `(h_u, h_v)`: every `singular` vertex decided on exactly one
    /// side, and clear of every other, walks it at the step of the axis the
    /// side runs along.
    fn points(
        &self,
        shared: &[Point3<f64>],
        singular: &HashSet<u32>,
        (hu, hv): (f64, f64),
        band: Band,
    ) -> SidePoints {
        use geom_brep::ChartAxis;
        let mut along = HashMap::new();
        for &id in singular {
            let p = *shared.get(id as usize).unwrap_or_else(|| {
                unreachable!(
                    "singular id {id} is a loop vertex's end chord id, which the chord \
                     pass mints into the shared positions"
                )
            });
            let reads: Vec<_> = self
                .0
                .iter()
                .map(|s| (s, at_a_singular_point(core::iter::once(s.point), p, band)))
                .collect();
            // A vertex the band leaves undecided against one side, or decides
            // on two, may stand at the sides' shared corner, where the loop's
            // path between its copies turns: it keeps its two copies and no
            // point between, a shape that is sound and coarse
            // (`work/tesslane/a-spline-vertex-on-two-collapsed-sides-keeps-its-polygons-copies-unwalked.md`).
            if reads.iter().any(|(_, r)| r.is_err()) {
                continue;
            }
            let mut on = reads
                .iter()
                .filter(|(_, r)| *r == Ok(true))
                .map(|(s, _)| *s);
            let (Some(s), None) = (on.next(), on.next()) else {
                continue;
            };
            let step = match s.side.fixed {
                ChartAxis::U => hv,
                ChartAxis::V => hu,
            };
            along.insert(
                id,
                Along {
                    fixed: s.side.fixed,
                    held: s.held,
                    step,
                },
            );
        }
        SidePoints { along }
    }
}

/// How one vertex's collapsed side is walked: the axis the side holds
/// fixed, the chart value it holds it at, and the face's chord step along
/// the other axis.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Along {
    fixed: geom_brep::ChartAxis,
    held: f64,
    step: f64,
}

/// **The points a spline chart's polygon walks a collapsed side through**,
/// by vertex id ([`Along`]).
///
/// A singular vertex the loop arrives at from one place on its side and
/// leaves from another is held twice ([`flat_points`]), and the polygon's
/// side between the copies is the collapsed side. The spline certificate
/// bounds a triangle by its chart box (`NurbsCellGrid::cert`), so a
/// triangle with a corner at one copy spans, in the chart, as far along
/// the side as that copy is from its other corners, however small it is
/// in space. The side is therefore walked as a rim is chorded
/// (`crates/mesh/README.md` `[mesh.sizing]`, "Rim chords use the face's
/// grid step"): its image moves at unit speed along its free axis, so it
/// takes `⌈span/h⌉` pieces, each point a copy of the vertex. That is as
/// fine as a strut on that column would be chorded, which is finer than
/// the certificate alone needs. Each point holds the side's fixed axis at
/// the side's own value, so it lies on the side, where the surface is the
/// vertex, and the corner a triangle holds there is the surface's point
/// at its chart corner: every kept triangle's certificate bounds its
/// points' distance from the surface.
///
/// **The triangles the walk leaves out.** A triangle on two copies has two
/// corners on one mesh vertex, and the emit pass drops it before any
/// certificate, as it drops a sphere's or a spindle's at a pole side: its
/// 3-D image is the segment from the vertex to its third corner, an edge
/// of kept, certified triangles, so it adds no point to the mesh and the
/// promise (every point of the mesh within δ of the surface) is not
/// reached by it. What the surface does over the dropped chart region,
/// against that segment, is measured and not proved: within 0.061 δ over
/// the 2,184 such triangles of the loft's class at four δ (the review of
/// PR 7517). The triangles left about the vertex are a fan, which the emit
/// pass's census of identified vertices re-derives.
///
/// Empty on every analytic chart: the sphere's and spindle's certificates
/// read the triangle in space and the cone's reads no azimuth at its
/// apex, so their pole sides hold no point between the copies.
#[derive(Default)]
struct SidePoints {
    along: HashMap<u32, Along>,
}

impl SidePoints {
    /// One loop's points with each walked side's points inserted between
    /// the copies that end it, each beside the edge of the copy it
    /// follows.
    ///
    /// # Errors
    ///
    /// [`ceil_count`]'s, on a side's count.
    fn along(&self, (points, edges): LoopPoints) -> Result<LoopPoints, TessellateError> {
        use geom_brep::ChartAxis;
        if self.along.is_empty() {
            return Ok((points, edges));
        }
        let n = points.len();
        let (mut out, mut out_edges) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for i in 0..n {
            let (a, b) = (points[i], points[(i + 1) % n]);
            out.push(a);
            out_edges.push(edges[i]);
            let Some(&Along { fixed, held, step }) = self.along.get(&a.2) else {
                continue;
            };
            let (fa, fb) = match fixed {
                ChartAxis::U => (a.1, b.1),
                ChartAxis::V => (a.0, b.0),
            };
            #[allow(clippy::float_cmp)] // two copies at one place on the side bound no piece
            if b.2 != a.2 || fa == fb {
                continue;
            }
            let pieces = ceil_count((fb - fa).abs(), step)?;
            for k in 1..pieces {
                #[allow(clippy::cast_precision_loss)]
                let free = fa + (fb - fa) * (k as f64 / pieces as f64);
                out.push(match fixed {
                    ChartAxis::U => (held, free, a.2),
                    ChartAxis::V => (free, held, a.2),
                });
                out_edges.push(edges[i]);
            }
        }
        Ok((out, out_edges))
    }
}

/// One loop's points, each its chart `(u, v)` and mesh id in walk order,
/// and beside them the edge each point's traversal walks.
type LoopPoints = (Vec<(f64, f64, u32)>, Vec<EdgeKey>);

/// **A face's trim polygon**: every loop of its domain, outer loop first
/// and then the rings in the face's order, each in walk order. The CDT
/// takes every loop's sides as constraints, and the even-odd reading
/// (`region::classify_faces`) is what makes a ring's inside a hole.
///
/// Built only by [`TrimPolygon::new`] and [`TrimPolygon::push_ring`], so
/// a point and its edge enter together and the loops are one list of
/// where each ends.
struct TrimPolygon {
    /// Each point's chart `(u, v)` and mesh id.
    points: Vec<(f64, f64, u32)>,
    /// The edge each point's traversal walks.
    edges: Vec<EdgeKey>,
    /// Where each loop ends in `points`, outer loop first: loop `k` is
    /// `ends[k − 1]..ends[k]`, the first from `0`.
    ends: Vec<usize>,
}

impl TrimPolygon {
    /// The polygon of the outer loop alone.
    fn new((points, edges): LoopPoints) -> Self {
        let ends = vec![points.len()];
        Self {
            points,
            edges,
            ends,
        }
    }

    /// **Whether the polygon is a graph over `u` about the points
    /// `at_apex` names**: one loop, its apex points in one run, and `u`
    /// never turning back over the rest. About the apex that is a boundary
    /// each ruling meets once, or runs along.
    fn is_radial(&self, at_apex: impl Fn(u32) -> bool) -> bool {
        let points = self.outer();
        let n = points.len();
        let Some(first) =
            (0..n).find(|&i| at_apex(points[(i + n - 1) % n].2) && !at_apex(points[i].2))
        else {
            return false;
        };
        let round = || (0..n).map(|k| points[(first + k) % n]);
        let open = round().take_while(|p| !at_apex(p.2)).count();
        let us: Vec<f64> = round().take(open).map(|p| p.0).collect();
        self.ends.len() == 1
            && round().skip(open).all(|p| at_apex(p.2))
            && (us.is_sorted() || us.is_sorted_by(|a, b| a >= b))
    }

    /// Appends a ring.
    fn push_ring(&mut self, (points, edges): LoopPoints) {
        self.points.extend(points);
        self.edges.extend(edges);
        self.ends.push(self.points.len());
    }

    /// The polygon of `outer` and then `rings`, every point's edge the
    /// default key: for the unit rows, whose shapes name no edge.
    #[cfg(test)]
    fn of_loops(outer: &[(f64, f64, u32)], rings: &[&[(f64, f64, u32)]]) -> Self {
        let edges = |l: &[(f64, f64, u32)]| vec![EdgeKey::default(); l.len()];
        let mut out = Self::new((outer.to_vec(), edges(outer)));
        for l in rings {
            out.push_ring((l.to_vec(), edges(l)));
        }
        out
    }

    /// Point `i`'s successor along its own loop: the next point, or its
    /// loop's first after its last.
    fn next(&self, i: usize) -> usize {
        let k = self.ends.partition_point(|&e| e <= i);
        let start = if k == 0 { 0 } else { self.ends[k - 1] };
        if i + 1 == self.ends[k] { start } else { i + 1 }
    }

    /// Point `i`'s predecessor along its own loop.
    fn prev(&self, i: usize) -> usize {
        let k = self.ends.partition_point(|&e| e <= i);
        let start = if k == 0 { 0 } else { self.ends[k - 1] };
        if i == start { self.ends[k] - 1 } else { i - 1 }
    }

    /// The outer loop's points.
    fn outer(&self) -> &[(f64, f64, u32)] {
        &self.points[..self.ends[0]]
    }

    /// Each loop's points, outer loop first.
    fn loops(&self) -> impl Iterator<Item = &[(f64, f64, u32)]> + '_ {
        let starts = core::iter::once(0).chain(self.ends.iter().copied());
        starts.zip(&self.ends).map(|(a, &b)| &self.points[a..b])
    }

    /// Each ring's points.
    fn rings(&self) -> impl Iterator<Item = &[(f64, f64, u32)]> + '_ {
        self.loops().skip(1)
    }
}

/// Chains the vertices `on` each crease into constraints, in order
/// along it ([`Creases::note`] records them), and answers the vertices
/// a link was realised THROUGH: each sits exactly on a link without
/// being one of its ends. `None` when spade refuses a link, which
/// crosses an existing constraint.
fn chain_creases(
    cdt: &mut ConstrainedDelaunayTriangulation<SpadePoint<f64>>,
    on: &mut [(f64, f64, FixedVertexHandle)],
) -> Option<Vec<FixedVertexHandle>> {
    on.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut through = Vec::new();
    for w in on.windows(2) {
        let ((ca, _, a), (cb, _, b)) = (w[0], w[1]);
        // Two entries at one handle (a vertex the walk meets twice) are
        // one vertex, and a vertex is no link.
        if ca != cb || a == b {
            continue;
        }
        let realised = cdt.try_add_constraint(a, b);
        if realised.is_empty() {
            return None;
        }
        for e in realised {
            let e = cdt.directed_edge(e);
            for vh in [e.from(), e.to()] {
                let h = vh.fix();
                if h != a && h != b {
                    through.push(h);
                }
            }
        }
    }
    Some(through)
}

/// **A NURBS face's C⁰ creases, as lines the triangulation is cut
/// along** (`work/tesslane/lofted-circle-sections-are-unmeshable-and-say-so-three-steps-late`).
///
/// At an interior knot of multiplicity at least the degree the
/// surface's first derivative jumps, and no second-derivative bound
/// certifies a triangle across it ([`NurbsCellGrid::cert`] answers
/// `+∞`). A lofted circle's wall has one in `u` per sub-arc joint.
/// This lane keeps every triangle on one side:
///
/// - a boundary point within rounding of a crease is snapped onto it
///   ([`Self::snap`]); an arc rim has one at each joint, by its chord
///   schedule, as another image has one at each crossing
///   ([`Self::crossings`]), and a boundary chord crossing a crease
///   anywhere else refuses typed ([`Self::straddled`]);
/// - no lattice node is laid within its clearance of a crease
///   ([`lay`]), and each grid line across a crease gains a point where
///   it meets it ([`Self::cut_candidates`]);
/// - the points exactly on a crease are chained into constraints in
///   order along it.
///
/// Creases in both directions refuse typed: their lines would cross
/// at a point no chord or grid schedule is built to place.
pub(crate) struct Creases {
    /// The chart coordinate the creases are values of: `0` for `u`,
    /// `1` for `v`.
    axis: usize,
    /// The crease values, ascending.
    at: Vec<f64>,
    /// Within this of a crease is within rounding of it:
    /// [`CREASE_MERGE`] of the chart's extent in `axis`.
    merge: f64,
}

/// The merge band, as a fraction of the chart's extent across the
/// creases: `2⁻⁴⁰`, about 9e-13, or 4096 ulps of an extent. An arc
/// rim's joint point evaluates its chart image to a few ulps of the
/// crease, and is the one point this band moves ([`Creases::snap`]).
const CREASE_MERGE: f64 = 1.0 / 1_099_511_627_776.0;

impl Creases {
    /// The creases of `grid`, the cell table of `chart`; `None` for a
    /// face with none.
    ///
    /// # Errors
    ///
    /// [`TessellateError::UnsupportedNurbsFace`] — creases in both
    /// directions.
    pub(crate) fn of(
        grid: &NurbsCellGrid,
        chart: &geom::NurbsSurface<f64>,
        fk: FaceKey,
    ) -> Result<Option<Self>, TessellateError> {
        Self::from_parts(
            grid.creases(),
            (
                chart.knot_values_u().domain(),
                chart.knot_values_v().domain(),
            ),
            fk,
        )
    }

    /// [`Self::of`] from the crease values and the chart's domain in
    /// each direction.
    ///
    /// # Errors
    ///
    /// As [`Self::of`].
    fn from_parts(
        (cu, cv): (&[f64], &[f64]),
        (du, dv): ((f64, f64), (f64, f64)),
        fk: FaceKey,
    ) -> Result<Option<Self>, TessellateError> {
        let (axis, at, (lo, hi)) = match (cu.is_empty(), cv.is_empty()) {
            (true, true) => return Ok(None),
            (false, true) => (0, cu, du),
            (true, false) => (1, cv, dv),
            (false, false) => {
                return Err(TessellateError::UnsupportedNurbsFace {
                    face: fk,
                    note: "NURBS face with sharp creases in both directions; the trimmed \
                           lane cuts its triangles along creases in one direction only. \
                           Recourse: split the face at the creases of one direction",
                });
            }
        };
        Ok(Some(Self {
            axis,
            at: at.to_vec(),
            merge: (hi - lo).abs() * CREASE_MERGE,
        }))
    }

    /// The crease within rounding of `x`, if any.
    fn near(&self, x: f64) -> Option<f64> {
        self.at
            .iter()
            .copied()
            .find(|c| (x - c).abs() <= self.merge)
    }

    /// `p` with its crease coordinate moved onto a crease within
    /// rounding of it.
    fn snap(&self, p: (f64, f64)) -> (f64, f64) {
        let x = if self.axis == 0 { p.0 } else { p.1 };
        match (self.near(x), self.axis) {
            (Some(c), 0) => (c, p.1),
            (Some(c), _) => (p.0, c),
            (None, _) => p,
        }
    }

    /// **Where a boundary image crosses a crease**, as parameters strictly
    /// inside `span`: each knot or crossing at which `image` steps from one
    /// side of a crease to the other, its point within rounding of the
    /// crease. The image is read at its `knots` and evenly between them, so
    /// one that crosses and returns between two reads is passed over, and
    /// [`Self::straddled`] refuses it where its chords do the same.
    pub(crate) fn crossings(
        &self,
        knots: Vec<f64>,
        (t0, t1): (f64, f64),
        image: impl Fn(f64) -> geom_core::Point2<f64>,
    ) -> Vec<f64> {
        const READS: u32 = 8;
        let at = |t: f64| {
            let p = image(t);
            if self.axis == 0 { p.x } else { p.y }
        };
        let mut ends: Vec<f64> = knots.into_iter().filter(|t| t0 < *t && *t < t1).collect();
        ends.extend([t0, t1]);
        ends.sort_unstable_by(f64::total_cmp);
        ends.dedup();
        let mut reads = vec![t0];
        for w in ends.windows(2) {
            let step = (w[1] - w[0]) / f64::from(READS);
            reads.extend((1..READS).map(|i| w[0] + step * f64::from(i)));
            reads.push(w[1]);
        }
        let mut cuts = Vec::new();
        for &c in &self.at {
            // Which side of the crease, `0` within rounding of it.
            let side = |t: f64| {
                let x = at(t) - c;
                if x.abs() <= self.merge {
                    0
                } else if x > 0.0 {
                    1
                } else {
                    -1
                }
            };
            let sides: Vec<(f64, i32)> = reads.iter().map(|&t| (t, side(t))).collect();
            for w in sides.windows(2) {
                let ((mut a, sa), (mut b, sb)) = (w[0], w[1]);
                if sa * sb < 0 {
                    loop {
                        let t = geom::mid_param(a, b);
                        if !(a < t && t < b) {
                            break;
                        }
                        match side(t) {
                            0 => {
                                (a, b) = (t, t);
                            }
                            s if s == sa => a = t,
                            _ => b = t,
                        }
                    }
                    cuts.push(b);
                } else if sa != 0 && sb == 0 && b < t1 {
                    cuts.push(b);
                } else if sa == 0 && sb != 0 && t0 < a {
                    cuts.push(a);
                }
            }
        }
        cuts.sort_unstable_by(f64::total_cmp);
        cuts.dedup();
        cuts
    }

    /// Whether the segment `a`–`b` crosses a crease strictly between
    /// its ends.
    fn straddled(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        let (xa, xb) = if self.axis == 0 {
            (a.0, b.0)
        } else {
            (a.1, b.1)
        };
        let (lo, hi) = (xa.min(xb), xa.max(xb));
        self.at.iter().any(|&c| lo < c && c < hi)
    }

    /// The lattice with its crease points: on each crease, a node at
    /// every grid line across it (a row for a `u` crease, a column for a
    /// `v` one), once for each band that lays that line, at that band's
    /// steps ([`Node`], "its own step"). No node is moved: one near a
    /// crease is not laid ([`lay`]), and the crease's own point on its
    /// line serves.
    ///
    /// # Errors
    ///
    /// [`TessellateError::ResolutionOverflow`] where the crease points and
    /// the lattice's together pass the cap.
    fn cut_candidates(&self, cand: &mut Vec<Node>) -> Result<(), TessellateError> {
        let line = |n: &Node| if self.axis == 0 { n.v } else { n.u };
        let mut lines: Vec<Node> = cand.clone();
        lines.sort_by(|a, b| {
            line(a)
                .total_cmp(&line(b))
                .then(a.step.0.total_cmp(&b.step.0))
                .then(a.step.1.total_cmp(&b.step.1))
        });
        lines.dedup_by(|b, a| line(a) == line(b) && a.step == b.step);
        crate::sizing::capped_product([(1, cand.len()), (self.at.len(), lines.len())].into_iter())?;
        for &c in &self.at {
            for n in &lines {
                cand.push(if self.axis == 0 {
                    Node {
                        u: c,
                        on_crease: true,
                        ..*n
                    }
                } else {
                    Node {
                        v: c,
                        on_crease: true,
                        ..*n
                    }
                });
            }
        }
        sort_nodes(cand);
        Ok(())
    }

    /// Records `h` at `p` in `on`, as `(crease, position along it,
    /// handle)`, when `p` is exactly on a crease.
    fn note<H>(&self, on: &mut Vec<(f64, f64, H)>, p: (f64, f64), h: H) {
        let (x, along) = if self.axis == 0 {
            (p.0, p.1)
        } else {
            (p.1, p.0)
        };
        if self.at.contains(&x) {
            on.push((x, along, h));
        }
    }
}

/// **A walked face's patch** (`crate::ruled_walk`): the walk of its two
/// rows, each triangle read as every triangle of this lane is: its winding
/// resolved and outward, its certificate within δ. A side this face and a
/// face across both make is split where the patches join (`crate::join`).
///
/// # Errors
///
/// The lane's per-triangle refusals: [`TessellateError::UnresolvedWinding`],
/// [`TessellateError::FoldedTriangle`],
/// [`TessellateError::CertificateExceeded`].
#[allow(clippy::too_many_arguments)] // the face, its domain, and what the run shares
fn walk_face(
    body: &Body<f64>,
    fk: FaceKey,
    row: &AnalyticRow<'_>,
    straight: &HashMap<EdgeKey, bool>,
    polygon: &TrimPolygon,
    singular: &HashSet<u32>,
    shared: &[Point3<f64>],
    tol: &SizingTols,
) -> Result<Patch, TessellateError> {
    let sense = body
        .get_face(fk)
        .ok_or(TessellateError::MissingEntity { what: "face" })?
        .sense;
    let points = &polygon.points;
    let line: Vec<bool> = (0..points.len())
        .map(|i| is_straight(straight, polygon, i))
        .collect();
    // `[failure.taxonomy]` row 4: the polygon is the loop [`walkable`]
    // read, with chord points added along its edges, and its sides and
    // apex are the ones it read (`straight`, `singular`).
    let Some(rows) = (polygon.ends.len() == 1)
        .then(|| crate::ruled_walk::Rows::of(points, &line, singular))
        .flatten()
    else {
        unreachable!(
            "face {fk:?}: the lane walks a face only where its outer lift, with no \
             ring, is lines and rims in the walk's shape (`walkable`), and the trim \
             polygon is that loop in order with chord points added along its edges, \
             its sides and apex the ones `walkable` read, so it reads as the same two \
             rows: here it has {} loop(s) and {} point(s)",
            polygon.ends.len(),
            points.len()
        );
    };
    // Each corner: its mesh vertex, its chart point, and whether it is the
    // apex.
    let corners: Vec<[(PatchVertex, [f64; 2], bool); 3]> = rows
        .walk(points)
        .into_iter()
        .map(|t| {
            t.map(|k| {
                let (u, v, id) = points[k];
                (PatchVertex::Shared(id), [u, v], singular.contains(&id))
            })
        })
        .collect();
    let interior: Vec<Point3<f64>> = Vec::new();
    let mut triangles = Vec::with_capacity(corners.len());
    let mut verdict = cert::FaceVerdict::new();
    let mut book = crate::join::Book::default();
    for c in corners {
        let ids = c.map(|c| c.0);
        let tri = ids.map(|id| id.position(shared, &interior));
        let normal = crate::validate::resolved_normal(tri).map_err(|unresolved| {
            TessellateError::UnresolvedWinding {
                face: fk,
                unresolved: Box::new(unresolved),
            }
        })?;
        if row.folded(sense, normal, tri, c.map(|c| c.2)) {
            return Err(TessellateError::FoldedTriangle { face: fk });
        }
        // Which corners are the apex: an apex corner's chart `u` is a copy's
        // (the polygon places the apex at the `u` of each ruling meeting
        // it), and the certificate reads such a corner as the apex itself,
        // a point at every `u`, not as `S(u, v)` at that copy's `u`
        // (`cert::cert_cone`'s `pole`), as the CDT arms read theirs. A cut
        // point is never the apex.
        verdict.read(row.cert(tri, c.map(|c| c.1), c.map(|c| c.2)), tol.delta);
        book.push(&mut triangles, ids, c.map(|c| c.1), c.map(|c| c.2));
    }
    verdict.refusal(fk, tol.delta)?;
    let splits = book.splits(&triangles);
    Ok(Patch {
        interior,
        triangles,
        splits,
    })
}

/// **Whether the trim walk takes a net image** (`Pcurve::General`, a
/// stated net, or `Pcurve::Fitted`, a fit), and the refusal's note where
/// not: on a spline chart both walk alike, since the walk reads `eval` at
/// the shared chord parameters and the corner's `δ + ε` charges the row's
/// envelope, which for a fit bounds how far another admissible fit could
/// lie (DL5.2). Off a spline chart the class has no meaning: no mint
/// produces a spline chart image for an analytic carrier, and
/// `EdgeDescriptionSpec::chart_image` is public, so this is what meets a
/// hand-declared cache.
///
/// No built body meshes a fit in the suites; the body that would is
/// `a_lofted_cylinder_less_a_ball_holds_its_volume`'s, whose cut walls
/// carry fits. Its row is `tests::a_fit_walks_as_a_stated_net_on_a_spline_chart`.
fn net_walks<T: geom_core::Real>(net: &Pcurve<T>, nurbs_chart: bool) -> Result<(), &'static str> {
    #[cfg(test)]
    if matches!(net, Pcurve::Fitted(_))
        && option_env!("PCERT_RADIAL_PAIR_MUTANT") == Some("mesh-fit-unwalked")
    {
        return Err("mutant: a fit refused by the trim walk");
    }
    let _ = net;
    if nurbs_chart {
        Ok(())
    } else {
        Err(
            "trimmed face half-edge carries a GENERAL or FITTED curve-in-UV pcurve on an \
             analytic chart — the class is a spline chart's image and no mint produces it \
             elsewhere",
        )
    }
}

#[cfg(test)]
#[path = "trimmed_collapsed_rows.rs"]
mod collapsed_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod tests {
    /// **A fit walks as a stated net on a spline chart, and refuses off
    /// one** ([`super::net_walks`]): the lane's fit of the diagonal of the
    /// bilinear identity patch, and a stated net of its numbers. Built
    /// with `PCERT_RADIAL_PAIR_MUTANT=mesh-fit-unwalked`, the fit refuses.
    #[test]
    fn a_fit_walks_as_a_stated_net_on_a_spline_chart() {
        use geom_core::Point3;
        use geom_core::spline::KnotVector;
        use std::sync::Arc;
        let unit = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let chart = geom::Surface::Nurbs(Arc::new(
            geom::NurbsSurface::new(
                unit(),
                unit(),
                [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
                    .map(|(x, y)| Point3::new(x, y, 0.0))
                    .to_vec(),
                vec![1.0; 4],
            )
            .unwrap(),
        ));
        let carrier = geom::Curve3::line(
            Point3::new(0.1, 0.1, 0.0),
            geom_core::UnitVec3::along(geom_core::Vec3::new(
                core::f64::consts::FRAC_1_SQRT_2,
                core::f64::consts::FRAC_1_SQRT_2,
                0.0,
            )),
        );
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let row = geom_brep::FittedLane::<f64>::certified()
            .general_image(&carrier, (0.0, 0.8), &chart, band)
            .expect("the lane fits the diagonal");
        let fit = row.pcurve();
        assert!(matches!(fit, geom_brep::Pcurve::Fitted(_)), "{fit:?}");
        let stated = geom_brep::Pcurve::General(Arc::clone(fit.net().unwrap()));
        for net in [fit, &stated] {
            assert_eq!(
                super::net_walks(net, true),
                Ok(()),
                "walks on a spline chart"
            );
            assert!(super::net_walks(net, false).is_err(), "refuses off one");
        }
    }

    use super::{
        ChordPass, Creases, FixedVertexHandle, Node, SpadePoint, TessellateError, TrimPolygon,
        chain_creases, one_location_per_branch,
    };

    /// **Mid-cure, only the cure's own debris is renamed the fold.** An
    /// `UnresolvedWinding` on the curing face refuses as `FoldedTriangle`;
    /// the same on another face, any other refusal, and any refusal while
    /// no fold is being cured keep their own type.
    ///
    /// *Breaks if* the rename reaches past its debris.
    #[test]
    fn mid_cure_renames_only_the_cures_own_debris() {
        let brick = sweep::test_support::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            geom_core::Tol::witness(),
        );
        let mut faces = brick.faces().map(|(k, _)| k);
        let (fk, other) = (faces.next().unwrap(), faces.next().unwrap());
        let unresolved = |face| TessellateError::UnresolvedWinding {
            face,
            unresolved: Box::new(crate::validate::Unresolved {
                corners: [[0.0; 3]; 3],
                height: 0.0,
                allowance: 1.0,
            }),
        };
        let missing = TessellateError::MissingEntity { what: "a row" };
        assert!(matches!(
            super::mid_cure(unresolved(fk), fk, true),
            TessellateError::FoldedTriangle { face } if face == fk
        ));
        assert!(matches!(
            super::mid_cure(unresolved(other), fk, true),
            TessellateError::UnresolvedWinding { face, .. } if face == other
        ));
        assert!(matches!(
            super::mid_cure(missing, fk, true),
            TessellateError::MissingEntity { .. }
        ));
        assert!(matches!(
            super::mid_cure(unresolved(fk), fk, false),
            TessellateError::UnresolvedWinding { .. }
        ));
    }

    /// Whether any mesh id appears at two DIFFERENT UV locations in the
    /// trim polygon — the second ingredient of #678's non-manifold fan
    /// ([`super::repeat_columns`] carries the argument; the first
    /// ingredient is a single interior column between them, which no
    /// lattice node of this lane's cylinder can make, since it lays none).
    ///
    /// The rule for "different" is spade's and is stated once, at
    /// `crate::cdt::ids_at_two_uvs`, which the lane's census calls; this
    /// is that set's emptiness, for the rows here that hold the rule's two
    /// edges (an ulp apart reads apart, `-0.0` against `0.0` does not).
    fn id_repeats_apart(polygon: &[(f64, f64, u32)]) -> bool {
        !crate::cdt::ids_at_two_uvs(polygon.iter().copied()).is_empty()
    }
    use crate::chart_table::SingularPoint;
    use geom_brep::PolygonOrientation;
    use spade::{ConstrainedDelaunayTriangulation, Triangulation};
    use std::collections::HashSet;
    use topo::FaceKey;

    /// The witness tolerance's band, the one the unit rows read lifts at.
    fn band() -> geom_core::predicate::Band {
        geom_core::predicate::Band::linear(geom_core::Tol::witness()).unwrap()
    }

    thread_local! {
        /// The fold budget, when a row sets it (`super::budget`).
        /// `cfg(test)` only. A row cannot do without it: the exhaustion
        /// refusal and "the correction has its own budget" are read
        /// through the real call path at a budget no body reaches by
        /// itself. The correction's seams are `correction::tests`'.
        pub(crate) static LAST_ATTEMPT: std::cell::Cell<Option<usize>> =
            const { std::cell::Cell::new(None) };
    }

    /// **A cone's development and its graded gaps are measured from its
    /// apex, wherever the cone is held**: from its apex and from a circle
    /// of its wall, one plane holds the wall's points at one place, and one
    /// window takes the same rows.
    #[test]
    fn a_cone_is_developed_about_its_apex_wherever_it_is_held() {
        use geom_core::{Point3, Tol, Vec3};
        let frame = |h: f64| {
            geom::Frame::new(
                Point3::new(0.0, 0.0, h),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        // The unit circle at the origin, and the apex `4` under it.
        let slope = geom::ConeSlope::fixture(0.25);
        let radius = geom::Radius::fixture(1.0, Tol::witness());
        let shift = geom::Surface::Cone(geom::Cone::at_circle(frame(0.0), radius, slope));
        let apex = geom::Surface::Cone(geom::Cone::at_apex(frame(-4.0), slope));
        let up = 1.0 / slope.sin();
        let read = |surface: &geom::Surface<f64>, rim: f64, mirror: f64| {
            let row = super::ChartRow::Analytic(
                crate::chart_table::AnalyticRow::new(surface, 1.0).unwrap(),
            );
            let at = |s: f64| rim + if mirror < 0.0 { -2.0 * up - s } else { s };
            let points = [(0.2, at(-4.1), 1), (0.9, at(-4.1), 2), (0.9, at(0.0), 3)];
            let polygon = super::TrimPolygon::of_loops(&points, &[]);
            let plane = super::CdtPlane::of(&row, 1.0, &polygon, &HashSet::new());
            let placed = points.map(|(u, v, _)| super::cdt_point(plane, u, v, false));
            let super::CdtPlane::Development {
                sin_alpha, nappe, ..
            } = plane
            else {
                panic!("a cone develops: {plane:?}")
            };
            assert_eq!(nappe, mirror);
            let (a, b) = (at(-4.1), at(0.0));
            let super::ChartRow::Analytic(row) = &row else {
                unreachable!("the row is the cone's")
            };
            let graded = super::reach_graded(
                (a.min(b), a.max(b)),
                &[at(-1.0)],
                (sin_alpha, row.development().unwrap().1),
                core::f64::consts::TAU,
                false,
            )
            .unwrap();
            let rows: Vec<f64> = graded.into_iter().map(|v| v - rim).collect();
            (placed, rows)
        };
        for mirror in [1.0, -1.0] {
            let (from_circle, circle_rows) = read(&shift, 0.0, mirror);
            let (from_apex, apex_rows) = read(&apex, up, mirror);
            for (p, q) in from_circle.iter().zip(&from_apex) {
                assert!(
                    (p.x - q.x).hypot(p.y - q.y) <= 1e-7,
                    "nappe {mirror}: {p:?} and {q:?}"
                );
            }
            assert!(circle_rows.len() >= 2, "{circle_rows:?}");
            assert_eq!(circle_rows.len(), apex_rows.len());
            for (p, q) in circle_rows.iter().zip(&apex_rows) {
                assert!((p - q).abs() <= 1e-12, "nappe {mirror}: {p} and {q}");
            }
        }
    }

    /// **A cone face's gaps are graded where its span lets a triangle
    /// reach far round, and only there** (`super::reach_graded`). On cones
    /// from a needle to near flat, over a window from `10⁻³` to `1` and its
    /// mirror on the other nappe, with rows like the certified rule's:
    ///
    /// - a face a quarter turn round or less keeps its rows bit for bit;
    /// - past that, the rows hold the given ones and ascend inside the
    ///   window; every gap from the window's end nearer the apex outward
    ///   is within [`super::gap_bound`]; and each given gap is split into
    ///   the fewest pieces that are, one fewer piece being past it;
    /// - a window whose loop reaches the apex lays no row below its first.
    #[test]
    fn a_cone_faces_gaps_are_graded_only_where_its_span_reaches_far_round() {
        use core::f64::consts::{FRAC_PI_2, PI, TAU};
        let given = [0.0125, 0.05, 0.2, 0.6];
        let (near, far) = (1e-3, 1.0);
        let mut split = 0usize;
        let apex = crate::chart_table::Apex { v: 0.0 };
        for sin_alpha in [0.002, 0.02, 0.4, 0.99] {
            let bound = super::gap_bound(sin_alpha);
            for span in [1.0, FRAC_PI_2, PI, 1.5 * PI, TAU] {
                for nappe in [1.0, -1.0] {
                    let window = if nappe > 0.0 {
                        (near, far)
                    } else {
                        (-far, -near)
                    };
                    let rows: Vec<f64> = if nappe > 0.0 {
                        given.to_vec()
                    } else {
                        given.iter().rev().map(|v| -v).collect()
                    };
                    for at_apex in [false, true] {
                        let what = format!(
                            "sin α {sin_alpha}, span {span}, nappe {nappe}, at the apex {at_apex}"
                        );
                        let got =
                            super::reach_graded(window, &rows, (sin_alpha, apex), span, at_apex)
                                .unwrap();
                        if span <= FRAC_PI_2 {
                            assert_eq!(got, rows, "{what}: a quarter turn keeps its rows");
                            continue;
                        }
                        let slants: Vec<f64> = got.iter().map(|v| v.abs()).collect();
                        let mut up = slants.clone();
                        up.sort_by(f64::total_cmp);
                        assert!(
                            got.windows(2).all(|w| w[0] < w[1])
                                && slants.iter().all(|&a| a > near && a < far)
                                && given.iter().all(|g| slants.contains(g)),
                            "{what}: the rows ascend inside the window and hold the given ones"
                        );
                        let first = if at_apex { given[0] } else { near };
                        assert!(
                            up.iter().all(|&a| a >= first),
                            "{what}: no row below {first:e}"
                        );
                        let stops: Vec<f64> = core::iter::once(first)
                            .chain(up.iter().copied().filter(|&a| a > first))
                            .chain(core::iter::once(far))
                            .collect();
                        assert!(
                            stops
                                .windows(2)
                                .all(|w| w[1] / w[0] <= bound * (1.0 + 1e-12)),
                            "{what}: a gap past {bound}"
                        );
                        let ends: Vec<f64> = core::iter::once(first)
                            .chain(given.iter().copied().filter(|&g| g > first))
                            .chain(core::iter::once(far))
                            .collect();
                        for pair in ends.windows(2) {
                            let (c, t) = (pair[0], pair[1]);
                            let pieces = stops.iter().filter(|&&a| a > c && a <= t).count();
                            #[allow(clippy::cast_precision_loss)]
                            let fewer = (t / c).powf(1.0 / (pieces as f64 - 1.0));
                            assert!(
                                pieces == 1 || fewer > bound,
                                "{what}: ({c:e}, {t:e}) in {pieces} pieces where fewer would do"
                            );
                            split += pieces - 1;
                        }
                    }
                }
            }
        }
        assert!(split > 0, "some gap is split");
    }

    /// **The MAJOR-1 backstop's end-to-end guard**: a face left with a
    /// sliver above δ refuses typed [`TessellateError::CertificateExceeded`]
    /// through `crate::tessellate`, not only at `cert::verdict`. No natural
    /// body is known to refuse, so this row lays no rows
    /// (`nurbs_cert::tests::ROWS_LAID`, test-only) on a wall that needs more
    /// than the correction's rounds can add: a lane that stopped consulting
    /// the verdict would mesh it silently.
    ///
    /// The face map runs on rayon, so the switch is set inside a one-thread
    /// pool, on the worker that runs the face.
    #[test]
    fn a_face_left_slivered_refuses_typed_through_tessellate() {
        use geom_core::Tol;
        let tau = core::f64::consts::TAU;
        let bulge = (tau / 16.0).tan();
        let section = |r: f64| {
            vec![profile::test_support::bulge_loop(
                (0..4)
                    .map(|k| {
                        let a = tau * f64::from(k) / 4.0;
                        (geom_core::Point2::new(r * a.cos(), r * a.sin()), bulge)
                    })
                    .collect(),
            )]
        };
        let body = sweep::loft_body::<f64>(
            &[section(1.0), section(1.4), section(1.0)],
            &sweep::test_support::stacked_at(&[0.0, 0.5, 1.0]),
            &sweep::LoftMatch::InOrder,
            2,
            Tol::witness(),
        )
        .expect("the barrel lofts")
        .body;
        let delta = 1e-3;
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("a one-thread pool");
        let (slivered, laid) = pool.install(|| {
            crate::nurbs_cert::tests::ROWS_LAID.with(|r| r.set(false));
            let slivered = crate::tessellate(&body, delta, Tol::witness());
            crate::nurbs_cert::tests::ROWS_LAID.with(|r| r.set(true));
            (slivered, crate::tessellate(&body, delta, Tol::witness()))
        });
        assert!(
            matches!(
                slivered,
                Err(TessellateError::CertificateExceeded { bound, requested, .. })
                    if bound > requested
            ),
            "no rows laid: the slivered face refuses typed, got {:?}",
            slivered.map(|m| m.patches.len())
        );
        assert!(laid.is_ok(), "its rows laid: the same face meshes");
    }

    /// Creases at `at` along `axis` on the unit square.
    fn creases(axis: usize, at: &[f64]) -> Creases {
        let (u, v) = if axis == 0 {
            (at, &[][..])
        } else {
            (&[][..], at)
        };
        Creases::from_parts((u, v), ((0.0, 1.0), (0.0, 1.0)), FaceKey::default())
            .unwrap()
            .unwrap()
    }

    /// The unit square's boundary with `k` points per side, plus a
    /// point on each side the creases cross, snapped as the lane snaps.
    fn square(c: &Creases, k: usize) -> Vec<(f64, f64)> {
        #[allow(clippy::cast_precision_loss)]
        let mut side: Vec<f64> = (0..k).map(|i| i as f64 / k as f64).collect();
        side.extend(c.at.iter().copied());
        side.sort_unstable_by(f64::total_cmp);
        side.dedup();
        let mut out = Vec::new();
        side.push(1.0);
        out.extend(side.iter().map(|&t| (t, 0.0)));
        out.extend(side.iter().skip(1).map(|&t| (1.0, t)));
        out.extend(side.iter().rev().skip(1).map(|&t| (t, 1.0)));
        out.extend(side.iter().rev().skip(1).map(|&t| (0.0, t)));
        out.pop();
        out.into_iter().map(|p| c.snap(p)).collect()
    }

    /// The lane's CDT steps on a square: boundary constraints and,
    /// when `cut`, the candidates cut at the creases and the crease
    /// lines chained. Answers the inner triangles' boxes along
    /// `c.axis`.
    fn triangulate(c: &Creases, cand: Vec<(f64, f64)>, cut: bool) -> Vec<(f64, f64)> {
        let boundary = square(c, 7);
        let cand = if cut {
            cut_and_laid(c, &boundary, &cand)
        } else {
            cand
        };
        let mut cdt: ConstrainedDelaunayTriangulation<SpadePoint<f64>> =
            ConstrainedDelaunayTriangulation::new();
        let mut on: Vec<(f64, f64, FixedVertexHandle)> = Vec::new();
        let mut handles = Vec::new();
        for &p in boundary.iter().chain(&cand) {
            let h = cdt.insert(SpadePoint::new(p.0, p.1)).unwrap();
            c.note(&mut on, p, h);
            handles.push(h);
        }
        for i in 0..boundary.len() {
            let (a, b) = (handles[i], handles[(i + 1) % boundary.len()]);
            assert_eq!(
                cdt.try_add_constraint(a, b).len(),
                1,
                "a boundary segment splits"
            );
        }
        if cut {
            let through = chain_creases(&mut cdt, &mut on).expect("every link realises");
            assert!(through.is_empty(), "a link ran through {through:?}");
        }
        cdt.inner_faces()
            .map(|f| {
                let xs = f.positions().map(|p| if c.axis == 0 { p.x } else { p.y });
                (xs[0].min(xs[1]).min(xs[2]), xs[0].max(xs[1]).max(xs[2]))
            })
            .collect()
    }

    /// `cand` as the lane lays it inside `boundary`: nodes of the step
    /// `STEP`, cut at the creases (`Creases::cut_candidates`) and kept
    /// clear of the boundary and the crease lines (`super::lay`).
    fn cut_and_laid(c: &Creases, boundary: &[(f64, f64)], cand: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let mut nodes: Vec<Node> = cand
            .iter()
            .map(|&(u, v)| Node {
                u,
                v,
                step: STEP,
                on_crease: false,
            })
            .collect();
        super::sort_nodes(&mut nodes);
        c.cut_candidates(&mut nodes).unwrap();
        #[allow(clippy::cast_possible_truncation)]
        let outer: Vec<(f64, f64, u32)> = boundary
            .iter()
            .enumerate()
            .map(|(i, &(u, v))| (u, v, i as u32))
            .collect();
        super::lay(
            &nodes,
            super::BOUNDARY_CLEARANCE,
            super::CdtPlane::Lattice { metric: 1.0 },
            &super::TrimPolygon::of_loops(&outer, &[]),
            &HashSet::new(),
            Some(c),
            false,
        )
        .0
    }

    /// The step the crease rows give their nodes: finer than any grid
    /// they lay, so a node is dropped only where it crowds a crease.
    const STEP: (f64, f64) = (1e-3, 1e-3);

    /// A uniform interior grid `nu × nv`, offset from the creases.
    fn grid(nu: usize, nv: usize) -> Vec<(f64, f64)> {
        #[allow(clippy::cast_precision_loss)]
        (1..nv)
            .flat_map(|j| (1..nu).map(move |i| (i as f64 / nu as f64, j as f64 / nv as f64)))
            .collect()
    }

    /// [`grid`] with `n_across` divisions across the crease direction
    /// `axis` and `n_along` along it.
    fn grid_on(axis: usize, n_across: usize, n_along: usize) -> Vec<(f64, f64)> {
        if axis == 0 {
            grid(n_across, n_along)
        } else {
            grid(n_along, n_across)
        }
    }

    /// The CDT row, in each direction alone: with the grid cut at the
    /// creases and the crease lines chained, no triangle's box strictly
    /// crosses a crease, on a square grid and on one dense across the
    /// creases and sparse along them; the uncut grid does cross.
    #[test]
    fn crease_lines_keep_every_triangle_on_one_side() {
        for axis in [0, 1] {
            let c = creases(axis, &[0.37, 0.61]);
            let crossing = |boxes: &[(f64, f64)]| {
                boxes
                    .iter()
                    .filter(|(lo, hi)| c.at.iter().any(|&x| *lo < x && x < *hi))
                    .count()
            };
            for (n_across, n_along) in [(9, 6), (40, 2)] {
                let cut = triangulate(&c, grid_on(axis, n_across, n_along), true);
                assert_eq!(
                    crossing(&cut),
                    0,
                    "axis {axis}: a triangle crosses a crease"
                );
            }
            // The lane before the crease lines, on the same grid, does
            // cross: the row reads the cut.
            let uncut = triangulate(&c, grid_on(axis, 9, 6), false);
            assert!(
                crossing(&uncut) > 0,
                "axis {axis}: the row cannot see a missing cut"
            );
        }
    }

    /// **The chain row: the crease line holds where Delaunay alone
    /// would cross it.** On grid rows the chain is redundant: every
    /// point beside a crease has a crease point on its own row
    /// ([`Creases::cut_candidates`]), so each link is a Gabriel edge
    /// and Delaunay realises it unconstrained. A trim loop's points
    /// have no rows: here two holes, one each side of the crease and
    /// `5e-3` off it, so the crease points are only the outer square's
    /// two, and the circle on that link holds every hole corner.
    /// Chained, no triangle crosses the crease; unchained, one does, so
    /// the row goes red if [`chain_creases`] stops adding its links.
    #[test]
    fn the_crease_chain_holds_beside_off_row_trim_points() {
        for axis in [0, 1] {
            let c = creases(axis, &[0.5]);
            let swap = |(x, y): (f64, f64)| if axis == 0 { (x, y) } else { (y, x) };
            let hole = |lo: f64, hi: f64| {
                [(lo, 0.4), (hi, 0.4), (hi, 0.6), (lo, 0.6)]
                    .map(swap)
                    .to_vec()
            };
            let loops = [square(&c, 1), hole(0.48, 0.495), hole(0.505, 0.52)];
            let crossing = |chained: bool| {
                let mut cdt: ConstrainedDelaunayTriangulation<SpadePoint<f64>> =
                    ConstrainedDelaunayTriangulation::new();
                let mut on: Vec<(f64, f64, FixedVertexHandle)> = Vec::new();
                for l in &loops {
                    let handles: Vec<_> = l
                        .iter()
                        .map(|&p| {
                            let h = cdt.insert(SpadePoint::new(p.0, p.1)).unwrap();
                            c.note(&mut on, p, h);
                            h
                        })
                        .collect();
                    for i in 0..handles.len() {
                        let (a, b) = (handles[i], handles[(i + 1) % handles.len()]);
                        assert_eq!(cdt.try_add_constraint(a, b).len(), 1);
                    }
                }
                assert_eq!(on.len(), 2, "axis {axis}: the square's two crease points");
                if chained {
                    let through = chain_creases(&mut cdt, &mut on).expect("the link realises");
                    assert!(through.is_empty(), "a link ran through {through:?}");
                }
                cdt.inner_faces()
                    .filter(|f| {
                        let xs = f.positions().map(|p| if axis == 0 { p.x } else { p.y });
                        let (lo, hi) = (xs[0].min(xs[1]).min(xs[2]), xs[0].max(xs[1]).max(xs[2]));
                        lo < 0.5 && 0.5 < hi
                    })
                    .count()
            };
            assert_eq!(
                crossing(true),
                0,
                "axis {axis}: a triangle crosses the chained crease"
            );
            assert!(
                crossing(false) > 0,
                "axis {axis}: the row cannot see a missing chain"
            );
        }
    }

    /// A boundary point one ulp off a crease snaps onto it, on either
    /// side, and a node one ulp off it is not laid: neither survives
    /// beside the crease line to cut a sliver, and the triangulation
    /// still keeps every triangle on one side.
    #[test]
    fn a_node_beside_a_crease_is_not_laid_and_a_boundary_point_snaps() {
        let x = 0.37f64;
        let (below, above) = (
            f64::from_bits(x.to_bits() - 1),
            f64::from_bits(x.to_bits() + 1),
        );
        for axis in [0, 1] {
            let c = creases(axis, &[x]);
            let along = |p: (f64, f64)| if axis == 0 { p.0 } else { p.1 };
            let at = |w: f64| if axis == 0 { (w, 0.5) } else { (0.5, w) };
            assert_eq!(along(c.snap(at(below))), x, "axis {axis}: below");
            assert_eq!(along(c.snap(at(above))), x, "axis {axis}: above");
            let mut cand = grid(9, 6);
            cand.extend([at(below), at(above)]);
            let cand = cut_and_laid(&c, &square(&c, 7), &cand);
            assert!(
                cand.iter()
                    .all(|&p| along(p) == x || (along(p) - x).abs() > 1e-6),
                "axis {axis}: a candidate survives beside the crease"
            );
            let boxes = triangulate(&c, cand, true);
            assert!(
                boxes.iter().all(|(lo, hi)| !(*lo < x && x < *hi)),
                "axis {axis}"
            );
        }
    }

    /// Creases in both directions refuse typed, naming the face.
    #[test]
    fn creases_in_both_directions_refuse() {
        let face = FaceKey::default();
        let r = Creases::from_parts((&[0.5], &[0.5]), ((0.0, 1.0), (0.0, 1.0)), face);
        assert!(
            matches!(r, Err(crate::TessellateError::UnsupportedNurbsFace { face: f, .. }) if f == face),
            "{:?}",
            r.err()
        );
    }

    /// The chord row, on the lofted cylinder: the loft cuts each
    /// semicircle's wall at its sub-arc joint, so every rim is one
    /// quarter arc whose chord schedule needs no joint point, and no
    /// wall's cell grid holds a crease, so the chart lane takes no
    /// crease line on any of them. The crease arm itself is pinned on
    /// hand-built grids (`creases_in_both_directions_refuse` and the
    /// `nurbs_cert` rows); no built face reaches it.
    #[test]
    fn the_lofted_cylinders_quarter_walls_carry_no_crease() {
        use std::collections::HashMap;
        let body = sweep::test_support::lofted_cylinder(1.0, geom_core::Tol::witness());
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(&body);
        crate::chords::tests::witness_chords(
            &body,
            5e-3,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let rims = body
            .edges()
            .filter(|(_, edge)| {
                let curve = body
                    .get_curve_geom(edge.curve)
                    .unwrap()
                    .certified()
                    .unwrap();
                matches!(curve.carrier(), geom::Curve3::Circle(..))
            })
            .count();
        assert_eq!(rims, 8, "four quarter arcs per section");
        let mut walls = 0;
        for (fk, _) in body.faces() {
            let surface = body.face_surface(fk).unwrap();
            let Some(chart) = surface.spline_chart() else {
                continue;
            };
            let grid = crate::nurbs_cert::face_cells(&bounds, fk).unwrap();
            assert_eq!(grid.creases(), (&[][..], &[][..]), "face {fk:?}");
            assert!(
                Creases::of(grid, chart, fk).unwrap().is_none(),
                "face {fk:?}: no crease line"
            );
            walls += 1;
        }
        assert_eq!(walls, 4, "four quarter walls");
    }

    /// The ingredient test #678's fan needs, pinned on its own: a mesh
    /// id at two DIFFERENT UV locations is the thing that can be
    /// fanned apart; the same id twice at the SAME location is one CDT
    /// vertex after spade's dedup and cannot be.
    ///
    /// **Both edges of "different" are here**, because the helper's
    /// only way to go quietly wrong is to disagree with spade about
    /// which pairs are one vertex: an ulp apart at seam magnitude is
    /// two spade vertices and must read APART, and `-0.0` against
    /// `0.0` is one spade vertex and must not — the case a `to_bits`
    /// spelling gets backwards.
    #[test]
    fn a_repeat_at_one_uv_is_not_a_repeat_apart() {
        let same = [(0.0, 0.0, 7u32), (1.0, 0.5, 8), (0.0, 0.0, 7)];
        assert!(!id_repeats_apart(&same), "one location, one CDT vertex");

        let apart = [(0.0, 0.0, 7u32), (1.0, 0.5, 8), (2.0, 0.0, 7)];
        assert!(id_repeats_apart(&apart), "the seam double-traversal shape");

        // An ulp at SEAM magnitude (2π), not at zero: near zero the
        // floor merges everything below 2⁻¹⁴² (`crate::cdt`'s rows).
        let seam = std::f64::consts::TAU;
        let ulp = [
            (0.0, 0.0, 7u32),
            (1.0, 0.5, 8),
            (f64::from_bits(seam.to_bits() + 1), 0.0, 7),
            (seam, 0.0, 7),
        ];
        assert!(
            id_repeats_apart(&ulp),
            "an ulp apart at 2pi is two CDT vertices, so it is apart"
        );

        // The other edge: spade compares positions with `==`, and
        // `-0.0 == 0.0`. One vertex, so NOT apart — a bitwise compare
        // would say the opposite.
        let signed_zero = [(0.0, 0.0, 7u32), (1.0, 0.5, 8), (-0.0, 0.0, 7)];
        assert!(
            !id_repeats_apart(&signed_zero),
            "-0.0 and 0.0 are one spade vertex"
        );

        // No repeat at all, and distinct ids at one location (a
        // self-touch) is not this shape either.
        let none = [(0.0, 0.0, 7u32), (0.0, 0.0, 8), (2.0, 0.0, 9)];
        assert!(!id_repeats_apart(&none), "distinct ids are not a repeat");
    }

    /// A vertex met again on one branch takes its first entry's UV, bit
    /// for bit; on another branch, or at a singular point, it keeps its
    /// own. The rounding is the measured shape: one cylinder vertex's two
    /// pcurve images at `u = -1.7e-18` and `u = 0`, and `0.9` an ulp
    /// apart.
    #[test]
    fn a_vertex_met_again_on_one_branch_is_one_uv_location() {
        let tau = std::f64::consts::TAU;
        let up = |x: f64| f64::from_bits(x.to_bits() + 1);
        let cylinder = Some((Some(geom_core::period::Period::angle()), None));
        let read = |outer: &[(f64, f64, u32)], periods, singular: &[u32]| {
            let singular = singular.iter().copied().collect();
            one_location_per_branch(TrimPolygon::of_loops(outer, &[]), periods, &singular).points
        };

        let rounded = [
            (-1.7e-18, 1.0, 7u32),
            (0.1, 0.5, 8),
            (0.0, up(1.0), 7),
            (0.9, 4.0, 9),
            (0.5, 0.0, 10),
            (up(0.9), 4.0, 9),
        ];
        let pinned = read(&rounded, cylinder, &[]);
        assert_eq!(
            (pinned[2], pinned[5]),
            ((-1.7e-18, 1.0, 7), (0.9, 4.0, 9)),
            "one branch: the first entry's UV"
        );
        assert!(!id_repeats_apart(&pinned), "pinned, no id is apart");
        assert!(id_repeats_apart(&rounded), "as walked, both are apart");

        let seam = [(0.0, 0.0, 7u32), (1.0, 0.5, 8), (tau, up(0.0), 7)];
        assert_eq!(
            read(&seam, cylinder, &[]),
            seam,
            "a whole turn away is the other branch"
        );
        assert_eq!(
            read(&rounded, cylinder, &[7, 9]),
            rounded,
            "a singular vertex keeps its copies"
        );
        assert_eq!(
            read(&rounded, None, &[]),
            rounded,
            "a spline chart is read as walked"
        );
        let torus = Some((
            Some(geom_core::period::Period::angle()),
            Some(geom_core::period::Period::angle()),
        ));
        let v_seam = [(0.0, 0.0, 7u32), (1.0, 0.5, 8), (up(0.0), tau, 7)];
        assert_eq!(
            read(&v_seam, torus, &[]),
            v_seam,
            "a whole turn away in v is the other branch"
        );
    }

    /// Each branch has its own first entry. A vertex met at `u = 0` and
    /// then twice a turn on, the two later entries rounding apart, is
    /// two UV locations, not three, in either walk order.
    #[test]
    fn a_vertex_met_twice_on_its_second_branch_is_one_location_there() {
        let tau = std::f64::consts::TAU;
        let up = |x: f64| f64::from_bits(x.to_bits() + 1);
        let cylinder = Some((Some(geom_core::period::Period::angle()), None));
        let read = |outer: &[(f64, f64, u32)]| {
            one_location_per_branch(TrimPolygon::of_loops(outer, &[]), cylinder, &HashSet::new())
                .points
        };
        let zero_first = [
            (0.0, 1.0, 7u32),
            (1.0, 0.5, 8),
            (tau, 1.0, 7),
            (5.0, 2.0, 9),
            (up(tau), up(1.0), 7),
            (3.0, 3.0, 10),
        ];
        let pinned = read(&zero_first);
        assert_eq!(
            (pinned[0], pinned[4]),
            ((0.0, 1.0, 7), (tau, 1.0, 7)),
            "the first branch keeps its entry; the third entry takes the second's UV"
        );
        let tau_first = [
            (tau, 1.0, 7u32),
            (1.0, 0.5, 8),
            (0.0, 1.0, 7),
            (5.0, 2.0, 9),
            (up(tau), up(1.0), 7),
            (3.0, 3.0, 10),
        ];
        let pinned = read(&tau_first);
        assert_eq!(
            (pinned[2], pinned[4]),
            ((0.0, 1.0, 7), (tau, 1.0, 7)),
            "walked from the second branch: the same two locations"
        );
    }

    /// Two unit balls 1.4 apart along `x`, poles on `y`, unioned: the
    /// radical circle is tilted against both charts, so each ball keeps
    /// sphere faces the sphere arm meshes.
    fn tilted_sphere_pair() -> topo::AtRestBody<f64> {
        use geom_core::{Tol, Vec3};
        let tol = Tol::witness();
        let ball = |c: Vec3<f64>| {
            sweep::test_support::finished(
                "the ball",
                sweep::test_support::ball_poled_y(1.0, c, tol),
                tol,
            )
        };
        topo::boolean::union(
            &ball(Vec3::new(0.0, 0.0, 0.0)),
            &ball(Vec3::new(1.4, 0.0, 0.0)),
            tol,
        )
        .expect("the pair unions")
        .body()
        .expect("a body")
        .body
        .clone()
    }

    /// **The sphere arm's chord-step bound, pinned.** On every boundary
    /// chord of every face the arm meshes, the image's UV step is within
    /// the arm's lattice steps `(h_u, h_v)` (`chords::tighten` on
    /// `geom_brep::Pcurve::speed_bound`), and on the worst chord it is more
    /// than half of them: the radical circle of this pair turns in
    /// latitude at `cos v = 0.7`, where its azimuth speed attains the
    /// bound `ρ_c/(r·cos v)`, so the bound is what sets the schedule
    /// there. A schedule at twice the step breaks the first assertion.
    #[test]
    fn the_sphere_arms_boundary_chords_step_within_its_lattice() {
        use std::collections::HashMap;
        let body = tilted_sphere_pair();
        let delta = 1e-2;
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(&body);
        let (chords, _): (ChordPass, _) = crate::chords::tests::witness_chords(
            &body,
            delta,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let (mut faces, mut worst) = (0, 0.0f64);
        for (fk, face) in body.faces() {
            let surface = body.face_surface(fk).unwrap();
            if !matches!(surface, geom::Surface::Sphere { .. })
                || routes.lane(fk).unwrap().is_none()
            {
                continue;
            }
            faces += 1;
            let row = crate::chart_table::AnalyticRow::of(&body, fk, surface).unwrap();
            let (hu, hv) = super::arm_steps(&row, delta);
            for (hek, ek, _) in crate::boundary::loop_half_edges(&body, face.outer, fk).unwrap() {
                let image = body.pcurve(hek).unwrap().pcurve();
                let uv: Vec<_> = chords.params[&ek].iter().map(|&t| image.eval(t)).collect();
                for w in uv.windows(2) {
                    let (du, dv) = ((w[1].x - w[0].x).abs(), (w[1].y - w[0].y).abs());
                    assert!(
                        du <= hu * (1.0 + 1e-9) && dv <= hv * (1.0 + 1e-9),
                        "face {fk:?} edge {ek:?}: a chord steps ({du}, {dv}) in UV, past the \
                         lattice's ({hu}, {hv})"
                    );
                    worst = worst.max(du / hu).max(dv / hv);
                }
            }
        }
        assert!(faces > 0, "the pair has sphere-arm faces");
        assert!(
            worst > 0.5,
            "the worst boundary chord steps {worst} of a lattice step: the bound does not \
             set the schedule, so this row cannot see it loosened"
        );
    }

    /// The bodies the reach probes close this lane's cone and torus arms
    /// on (`tests/reach_probes.rs`): the tour's torus-walled vessel and the
    /// klein elbow, each revolved a quarter turn and hollowed, whose cavity
    /// walls are torus faces bounded by spirics; and both frusta split by
    /// the tilted plane through `(0, 0.5, 0)`, whose cone faces are bounded
    /// by the section ellipse.
    fn cone_and_torus_bodies() -> Vec<(String, topo::Body<f64>)> {
        use geom_core::{Point2, Point3, Tol, Vec2, Vec3};
        use profile::path::{Start, start};
        use profile::{ArcSweep, Center, Profile, ProfileLoop, RawLoop as _, SketchPlane};
        use sweep::{Revolution, RevolveAxis, revolve};
        let tol = Tol::witness();
        let revolved = |lp: ProfileLoop<f64>, axis: RevolveAxis<f64>, turn| {
            let profile = Profile::new(SketchPlane::xy(), vec![lp])
                .validate(tol)
                .unwrap();
            revolve(&profile, axis, turn, tol).unwrap().body.into_body()
        };
        let y_axis = |x: f64, dir: f64| RevolveAxis {
            origin: Point2::new(x, 0.0),
            dir: Vec2::new(0.0, dir),
        };
        let at = |x: f64, y: f64| Point2::new(x / 64.0, y / 64.0);
        let vessel: ProfileLoop<f64> = start(at(0.0, 0.0))
            .line_to(at(5.0, 0.0), tol)
            .unwrap()
            .line_to(at(5.0, 4.0), tol)
            .unwrap()
            .line_to(at(9.0, 4.0), tol)
            .unwrap()
            .arc_to(
                Center {
                    c: at(6.0, 8.0),
                    winding: ArcSweep::Ccw,
                    p: at(9.0, 12.0),
                },
                tol,
            )
            .unwrap()
            .line_to(at(7.0, 12.0), tol)
            .unwrap()
            .line_to(at(7.0, 24.0), tol)
            .unwrap()
            .line_to(at(0.0, 24.0), tol)
            .unwrap()
            .line_to(Start, tol)
            .unwrap()
            .into();
        let disc = profile::test_support::bulge_loop(vec![
            (Point2::new(-0.275, 0.0), 1.0),
            (Point2::new(0.275, 0.0), 1.0),
        ]);
        let hollow = |body: topo::Body<f64>, t: f64| -> topo::Body<f64> {
            let at_rest = topo::test_support::finished("the operand", body, tol);
            topo::shell(&at_rest, t, tol, geom_core::WorkAllowance::ONE)
                .unwrap()
                .body
                .into_body()
        };
        let mut out = vec![
            (
                "the sectioned vessel".to_owned(),
                hollow(
                    revolved(
                        vessel,
                        y_axis(0.0, 1.0),
                        Revolution::Partial(core::f64::consts::FRAC_PI_2),
                    ),
                    1.0 / 128.0,
                ),
            ),
            (
                "the klein elbow".to_owned(),
                hollow(
                    revolved(
                        disc,
                        y_axis(1.2, -1.0),
                        Revolution::Partial(-core::f64::consts::FRAC_PI_2),
                    ),
                    0.02,
                ),
            ),
        ];
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 0.5, 0.0),
            Vec3::new(0.3f64.sin(), 0.3f64.cos(), 0.0),
            tol,
        );
        for (name, (r0, r1)) in [("narrowing", (1.0, 0.5)), ("widening", (0.5, 1.0))] {
            let frustum = revolved(
                profile::ProfileLoop::polygon(
                    [(0.0, 0.0), (r0, 0.0), (r1, 1.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)),
                ),
                y_axis(0.0, 1.0),
                Revolution::Full,
            );
            let frustum = topo::test_support::finished("the frustum", frustum, tol);
            let split = topo::splitting::split(&frustum, &plane, tol).unwrap();
            for (side, part) in [("above", &split.above), ("below", &split.below)] {
                let topo::splitting::SplitPart::Body(half) = part else {
                    panic!("the {name} frustum has material {side} the cut");
                };
                out.push((
                    format!("the {name} frustum, {side}"),
                    topo::Body::clone(half),
                ));
            }
        }
        out
    }

    /// **A cone face's window reads its widest edge, a circle or not**
    /// (`crate::sizing::cone_face_rho_max`, the radius its row's lattice
    /// steps are read at). On every cone face the chart lane meshes in
    /// [`cone_and_torus_bodies`], the window holds the largest radius
    /// sampled on the face's edges, and stays within a fifth of it, the
    /// looseness of the stored image's box. On the narrowing frustum's
    /// upper halves the section ellipse is wider than the top rim, so the
    /// window is the non-circle arm's, and an arm that skipped it would
    /// read the rim's narrower radius and red here. The same images read on
    /// the cone a unit radius wider at its held circle give the window of the radii
    /// they have there.
    #[test]
    fn a_cone_faces_window_reads_its_widest_edge() {
        let mut ellipse_widest = 0;
        for (name, body) in cone_and_torus_bodies() {
            let routes = crate::tessellate::Routes::witness(&body);
            for (fk, face) in body.faces() {
                let surface = body.face_surface(fk).unwrap();
                let geom::Surface::Cone(cone) = *surface else {
                    continue;
                };
                let (apex, axis) = (cone.apex(), cone.axis());
                if routes.lane(fk).unwrap().is_none() {
                    continue;
                }
                let window = crate::sizing::cone_face_rho_max(&body, fk, &cone).unwrap();
                let (mut widest, mut rim) = (0.0f64, 0.0f64);
                let mut unit_wider = 0.0f64;
                for (_, ek, _) in crate::boundary::loop_half_edges(&body, face.outer, fk).unwrap() {
                    let curve = body
                        .get_curve_geom(body.get_edge(ek).unwrap().curve)
                        .unwrap()
                        .certified()
                        .unwrap();
                    let (t0, t1) = curve.params();
                    for k in 0..=256 {
                        let w = curve.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 256.0) - apex;
                        let rho = (w - axis * w.dot(axis)).norm();
                        widest = widest.max(rho);
                        match curve.carrier() {
                            geom::Curve3::Circle(..) => {
                                rim = rim.max(rho);
                                unit_wider = unit_wider.max(rho);
                            }
                            geom::Curve3::Line(_) => {}
                            _ => {
                                let signed = rho.copysign(w.dot(axis));
                                unit_wider = unit_wider.max((1.0 + signed).abs());
                            }
                        }
                    }
                }
                assert!(
                    widest * (1.0 - 1e-12) <= window && window <= widest * 1.2,
                    "{name}, face {fk:?}: the window {window} holds the widest sampled \
                     radius {widest}, within a fifth"
                );
                let by_section = widest > rim * (1.0 + 1e-9);
                ellipse_widest += usize::from(by_section);
                if by_section {
                    let tol = geom_core::Tol::witness();
                    let one_more = geom::Radius::fixture(cone.radius() + 1.0, tol);
                    let wider = geom::Cone::at_circle(cone.held_frame(), one_more, cone.slope());
                    let read = crate::sizing::cone_face_rho_max(&body, fk, &wider).unwrap();
                    assert!(
                        unit_wider * (1.0 - 1e-12) <= read && read <= unit_wider + 0.2 * widest,
                        "{name}, face {fk:?}: a unit wider, the window {read} holds the widest \
                         sampled radius {unit_wider}"
                    );
                }
            }
        }
        assert!(
            ellipse_widest > 0,
            "some face's section is wider than its rim, so the non-circle arm decides"
        );
    }

    /// **The cone and torus arms' boundary chords step within their
    /// lattice.** On every boundary chord of every cone and torus face the
    /// chart lane meshes in [`cone_and_torus_bodies`], the image's UV step
    /// is within the arm's steps (`chords::tighten` on
    /// `geom_brep::Pcurve::speed_bound`, the spiric's and the focal
    /// section's), at the three δ the reach probes mesh at. Beside each
    /// edge it prints the chord count the edge is asked for, the count its
    /// speed bound asks of this face's lattice, and the count the image's
    /// sampled speed would ask (`--nocapture`), so an edge chorded past
    /// what its image needs is seen.
    #[test]
    fn the_cone_and_torus_arms_boundary_chords_step_within_their_lattice() {
        use std::collections::HashMap;
        let mut faces = 0;
        for (name, body) in cone_and_torus_bodies() {
            for delta in [5e-3, 1e-3, 2e-4] {
                let mut positions = Vec::new();
                let mut vids = HashMap::new();
                for (vk, p) in body.vertex_points() {
                    #[allow(clippy::cast_possible_truncation)]
                    vids.insert(vk, positions.len() as u32);
                    positions.push(p);
                }
                let mut bounds = crate::nurbs_cert::FaceBounds::new();
                let routes = crate::tessellate::Routes::witness(&body);
                let (chords, _): (ChordPass, _) = crate::chords::tests::witness_chords(
                    &body,
                    delta,
                    &routes,
                    &vids,
                    &mut positions,
                    &mut bounds,
                )
                .unwrap();
                for (fk, face) in body.faces() {
                    let surface = body.face_surface(fk).unwrap();
                    if !matches!(
                        surface,
                        geom::Surface::Cone(_) | geom::Surface::Torus { .. }
                    ) {
                        continue;
                    }
                    assert!(
                        routes.lane(fk).unwrap() == Some(crate::tessellate::Lane::Trimmed),
                        "{name}: every cone and torus face is meshed on the chart lane"
                    );
                    faces += 1;
                    let row = crate::chart_table::AnalyticRow::of(&body, fk, surface).unwrap();
                    let (hu, hv) = super::arm_steps(&row, delta);
                    for (hek, ek, _) in
                        crate::boundary::loop_half_edges(&body, face.outer, fk).unwrap()
                    {
                        let image = body.pcurve(hek).unwrap().pcurve();
                        let ts = &chords.params[&ek];
                        let (t0, t1) = (ts[0], ts[ts.len() - 1]);
                        let span = t1 - t0;
                        let ask = |(su, sv): (f64, f64)| {
                            let n =
                                |s: f64, h: f64| if s == 0.0 { 1.0 } else { (s * span / h).ceil() };
                            n(su, hu).max(n(sv, hv))
                        };
                        let bound = ask(image.speed_bound(t0, t1).unwrap());
                        let samples = 4096;
                        let mut sampled = (0.0f64, 0.0f64);
                        #[allow(clippy::cast_precision_loss)]
                        let at = |k: usize| image.eval(t0 + span * (k as f64 / samples as f64));
                        for k in 0..samples {
                            let (a, b) = (at(k), at(k + 1));
                            #[allow(clippy::cast_precision_loss)]
                            let dt = span / samples as f64;
                            sampled.0 = sampled.0.max((b.x - a.x).abs() / dt);
                            sampled.1 = sampled.1.max((b.y - a.y).abs() / dt);
                        }
                        // The carrier's own count at the edge's target, and
                        // the one its sampled second derivative would ask
                        // (`h²·sup|C″|/8 ≤ target`).
                        let carrier = body
                            .get_curve_geom(body.get_edge(ek).unwrap().curve)
                            .unwrap()
                            .certified()
                            .unwrap()
                            .carrier();
                        let target = delta;
                        let step = match *carrier {
                            geom::Curve3::Spiric { ring, offset, .. } => {
                                crate::sizing::spiric_step(
                                    target,
                                    ring.major_radius(),
                                    ring.minor_radius(),
                                    offset,
                                )
                            }
                            geom::Curve3::Ellipse(ref e) => crate::sizing::ellipse_step(target, e),
                            _ => f64::NAN,
                        };
                        #[allow(clippy::cast_precision_loss)]
                        let own =
                            crate::sizing::turn_count(span, step).map_or(f64::NAN, |n| n as f64);
                        let mut curvature = 0.0f64;
                        #[allow(clippy::cast_precision_loss)]
                        let c = |k: usize| carrier.eval(t0 + span * (k as f64 / samples as f64));
                        #[allow(clippy::cast_precision_loss)]
                        let dt = span / samples as f64;
                        for k in 1..samples {
                            let d2 = (c(k + 1) - c(k)) - (c(k) - c(k - 1));
                            curvature = curvature.max(d2.norm() / (dt * dt));
                        }
                        let own_sampled = (span * (curvature / (8.0 * target)).sqrt()).ceil();
                        eprintln!(
                            "{name}, δ {delta:e}, {:?} face {fk:?}, edge {ek:?} ({}): asked {}, \
                             its bound asks {bound}, its sampled speed {}; its carrier asks \
                             {own}, its sampled curvature {own_sampled}",
                            surface.kind(),
                            image_form(image),
                            ts.len() - 1,
                            ask(sampled)
                        );
                        let uv: Vec<_> = ts.iter().map(|&t| image.eval(t)).collect();
                        for w in uv.windows(2) {
                            let (du, dv) = ((w[1].x - w[0].x).abs(), (w[1].y - w[0].y).abs());
                            assert!(
                                du <= hu * (1.0 + 1e-9) && dv <= hv * (1.0 + 1e-9),
                                "{name}, δ {delta:e}, face {fk:?} edge {ek:?}: a chord steps \
                                 ({du}, {dv}) in UV, past the lattice's ({hu}, {hv})"
                            );
                        }
                    }
                }
            }
        }
        // Every cone and torus face of the bodies, at three δ.
        assert_eq!(faces, 3 * 10, "the bodies' cone and torus faces");
    }

    /// The form of a stored chart image, for a row's report.
    fn image_form(image: &geom_brep::Pcurve<f64>) -> &'static str {
        match image {
            geom_brep::Pcurve::Harmonic { .. } => "harmonic",
            geom_brep::Pcurve::Spiric { .. } => "spiric",
            geom_brep::Pcurve::FocalSection(_) => "focal section",
            geom_brep::Pcurve::Projected(_) => "projected",
            geom_brep::Pcurve::IsoLine { .. } => "iso line",
            geom_brep::Pcurve::IsoArc { .. } => "iso arc",
            geom_brep::Pcurve::Fitted(_) => "fitted",
            geom_brep::Pcurve::General(_) => "general",
        }
    }

    /// **The step is a first guess and the certificate decides**
    /// (`crates/mesh/README.md` `[mesh.sizing]`), through
    /// `crate::tessellate` on the tilted pair of balls at `δ = 10⁻²`. The
    /// face map runs on rayon, so the switches are set inside a one-thread
    /// pool, on the worker that runs the faces.
    ///
    /// - **A first guess that is too coarse is corrected.** With the
    ///   sphere arm's lattice and boundary steps doubled
    ///   (`correction::tests::forced`, test-only) its cells deviate by
    ///   about four times δ. The lane
    ///   adds a point at each triangle read over δ and the body meshes,
    ///   checks and encloses its volume, in at least one round and no
    ///   more than [`crate::correction::MAX_CORRECTION_ROUNDS`].
    /// - **With no correction round the same face refuses typed** (the
    ///   budget at zero): `CertificateExceeded`, so no triangle over δ is
    ///   returned on either path.
    /// - **The correction has its own budget.** With the fold and
    ///   shared-side budget at nothing (`LAST_ATTEMPT` at zero) and the
    ///   steps a quarter coarse, over δ without a round, the correction
    ///   still runs and the body meshes. At twice the steps the lattice
    ///   lays a pole's fan triangle through the axis, its corners on the
    ///   columns `±π/2`, wound with nothing (its normal's dot with the
    ///   face's is zero at every corner): a fold, which that budget cannot
    ///   cure.
    /// - **At its own steps the first guess stands, and it is sized at
    ///   δ**: no round is run, and some sphere triangle, sampled 45
    ///   times, stands farther than `δ/2` from its sphere and none past
    ///   δ. The reading is the mesh's own distance and not a ratio of two
    ///   of this lane's meshes: an arm sized at `δ/2` leaves no triangle
    ///   past `δ/2` and reds here.
    #[test]
    fn an_over_delta_first_guess_is_corrected_and_refuses_typed_without_the_correction() {
        use geom_core::Tol;
        let body = tilted_sphere_pair();
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("a one-thread pool");
        let run = |scale: f64, budget: Option<usize>, last: Option<usize>, delta: f64| {
            pool.install(|| {
                LAST_ATTEMPT.with(|a| a.set(last));
                let answer = crate::correction::tests::forced(scale, budget, || {
                    crate::tessellate(&body, delta, Tol::witness())
                });
                LAST_ATTEMPT.with(|a| a.set(None));
                answer
            })
        };
        let farthest =
            |mesh: &crate::Mesh| crate::correction::tests::farthest_from_its_sphere(&body, mesh);
        // Two unit balls 1.4 apart: twice the ball less their lens,
        // `π(4r + d)(2r − d)²/12`; two spheres less the cap each loses,
        // `2πrh` at `h = 1 − 0.7`.
        let pi = core::f64::consts::PI;
        let volume = 2.0 * 4.0 / 3.0 * pi - pi * 5.4 * 0.6f64.powi(2) / 12.0;
        let area = 8.0 * pi - 2.0 * 2.0 * pi * 0.3;
        let sound = |mesh: &crate::Mesh, what: &str| {
            crate::validate::check_mesh(mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            crate::validate::check_volume(mesh, volume, area, 1e-2)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        };

        let (uncorrected, _) = run(2.0, Some(0), None, 1e-2);
        assert!(
            matches!(
                uncorrected,
                Err(TessellateError::CertificateExceeded { bound, requested, .. })
                    if bound > requested
            ),
            "steps doubled, no correction round: the face refuses typed, got {:?}",
            uncorrected.map(|m| m.patches.len())
        );
        // The refusal comes on the second reading, the face raised on the
        // first, and on no third.
        let readings = pool.install(|| {
            crate::tessellate::patch_tests::READINGS.with(|r| r.set(0));
            let (refused, _) = crate::correction::tests::forced(2.0, Some(0), || {
                crate::tessellate(&body, 1e-2, Tol::witness())
            });
            (
                matches!(refused, Err(TessellateError::CertificateExceeded { .. })),
                crate::tessellate::patch_tests::READINGS.with(core::cell::Cell::get),
            )
        });
        assert_eq!(
            readings,
            (true, 2),
            "steps doubled, no correction round: refused typed on exactly the second reading"
        );
        let (corrected, rounds) = run(2.0, None, None, 1e-2);
        sound(
            &corrected.expect("steps doubled: the correction brings every triangle within δ"),
            "steps doubled, corrected",
        );
        assert!(
            (1..=crate::correction::MAX_CORRECTION_ROUNDS).contains(&rounds),
            "steps doubled: the correction ran {rounds} rounds, of a budget of {}",
            crate::correction::MAX_CORRECTION_ROUNDS
        );
        let (own_budget, rounds) = run(1.25, None, Some(0), 1e-2);
        sound(
            &own_budget.expect("the correction counts against its own budget alone"),
            "steps a quarter coarse, no fold or shared-side rebuild allowed",
        );
        assert!(
            rounds >= 1,
            "steps a quarter coarse, no fold or shared-side rebuild allowed: the correction ran, \
             {rounds} rounds"
        );

        let (sized, rounds) = run(1.0, None, None, 1e-2);
        let sized = sized.expect("at the arm's own steps the body meshes");
        sound(&sized, "at the arm's own steps");
        assert_eq!(rounds, 0, "at the arm's own steps no face is corrected");
        let far = farthest(&sized);
        assert!(
            far > 0.5 * 1e-2 && far <= 1e-2,
            "at the arm's own steps a sphere triangle stands {far:e} from its sphere: \
             past δ/2, which no arm sized at δ/2 leaves, and within δ"
        );
    }

    /// **A pole's fan triangle through the axis is a fold, and the fold
    /// cure meshes the face that lays it.** A pole and two corners π apart
    /// in azimuth span a meridian plane, so the triangle's normal is square
    /// to the face's outward normal at all three corners: every dot is
    /// zero but for the rounding of the corners, within the rounding of
    /// the normal itself, and the triangle is a fold
    /// (`crate::validate::folded`), wound either way. On the tilted pair
    /// of balls the dots are exactly zero on the ball at `x = 1.4`; on the
    /// ball at the origin `cos(π/2)` rounds the corners off the meridian
    /// plane, and the dots are `±2.5·10⁻¹⁷`: one winding is outward by
    /// rounding alone, and reads folded. At `δ = 10⁻²` with the sphere arm's steps
    /// doubled (`correction::tests::forced`) the lattice lays it, its
    /// columns on `±π/2`. With no fold rebuild (`LAST_ATTEMPT` at zero) the
    /// face refuses `FoldedTriangle`; with the shipped budgets the cure
    /// meshes the body closed.
    #[test]
    fn a_pole_triangle_through_the_axis_is_a_fold_the_cure_meshes() {
        use core::f64::consts::FRAC_PI_2;
        use geom::Surface;
        use geom_core::Tol;
        let body = tilted_sphere_pair();
        let lat = 1.178_272_400_451_276_8f64;
        let faces: Vec<(FaceKey, &Surface<f64>, geom_brep::FaceSense)> = body
            .faces()
            .filter_map(|(fk, face)| {
                let surface = body.face_surface(fk).ok()?;
                matches!(surface, Surface::Sphere { .. }).then_some((fk, surface, face.sense))
            })
            .collect();
        let mut origins: Vec<geom_core::Point3<f64>> = Vec::new();
        for &(_, surface, sense) in &faces {
            let Surface::Sphere { frame, .. } = surface else {
                unreachable!("filtered to spheres")
            };
            if origins.iter().any(|o| (*o - frame.origin()).norm() < 1e-9) {
                continue;
            }
            origins.push(frame.origin());
            let (a, b, pole) = (
                surface.eval(-FRAC_PI_2, lat),
                surface.eval(FRAC_PI_2, lat),
                surface.eval(0.0, FRAC_PI_2),
            );
            let row = crate::chart_table::AnalyticRow::new(surface, 1.0).expect("a sphere's row");
            for tri in [[a, b, pole], [b, a, pole]] {
                let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                let bound = crate::validate::normal_bound(tri);
                let dots = tri.map(|c| {
                    normal.dot(geom_brep::implicit_outward_normal(surface, sense, c).vec())
                });
                assert!(
                    row.folded(sense, normal, tri, [false, false, true]),
                    "the ball at {:?}: through the axis, dots {dots:?} within the bound {:e}, \
                     folded either way it is wound",
                    frame.origin(),
                    bound
                );
            }
        }
        assert_eq!(origins.len(), 2, "both balls read");
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("a one-thread pool");
        let run = |last: Option<usize>| {
            pool.install(|| {
                LAST_ATTEMPT.with(|a| a.set(last));
                let answer = crate::correction::tests::forced(2.0, None, || {
                    crate::tessellate(&body, 1e-2, Tol::witness())
                });
                LAST_ATTEMPT.with(|a| a.set(None));
                answer.0
            })
        };
        assert!(
            matches!(run(Some(0)), Err(TessellateError::FoldedTriangle { .. })),
            "no fold rebuild: the face refuses FoldedTriangle"
        );
        let mesh = run(None).expect("the shipped budgets: the cure meshes the body");
        crate::validate::check_mesh(&mesh).expect("and the mesh is closed");
    }

    /// **A face that takes both cures takes the fold first, on two
    /// counts.** The pair of unit balls whose section circle passes
    /// `10⁻³` from a pole (`sweep`'s
    /// `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta`)
    /// at `δ = 4·10⁻²` with the first guess twice coarse
    /// (`correction::tests::forced`): its sphere faces fold beside the
    /// pole and read over δ, so one face's rebuilds run fold, fold,
    /// correction, fold, then corrections. No face of the suites with its
    /// own first guess takes both cures, which is why the cell is forced.
    /// Read through the two budgets' seams and the rounds a face ran:
    ///
    /// - a fold budget of three and the shipped correction budget: the
    ///   body meshes and checks, some face having run three correction
    ///   rounds;
    /// - a fold budget of two: `FoldedTriangle`, one correction round
    ///   run. The third fold comes after a correction, so the cures
    ///   interleave, and at the fold budget's end the face refuses with
    ///   correction rounds left. A correction that also spends the fold
    ///   count, a correction tried first at the fold budget's end, and
    ///   the correction read ahead of the fold each mesh this cell;
    /// - a fold budget of nothing: `FoldedTriangle` with no correction
    ///   round run, though the certificate reads over δ: the fold is read
    ///   first;
    /// - a fold budget of three and a correction budget of two:
    ///   `CertificateExceeded` at two rounds. The budgets are two counts.
    #[test]
    fn a_face_takes_both_cures_fold_first_on_two_counts() {
        use geom_core::{Tol, Vec3};
        let tol = Tol::witness();
        let ball = |c: Vec3<f64>| {
            sweep::test_support::finished(
                "the ball",
                sweep::test_support::ball_poled_y(1.0, c, tol),
                tol,
            )
        };
        let c = Vec3::new(2.0, 2.0, 0.5);
        let s = 0.7f64 + 1e-3;
        let lean = Vec3::new(1.4 * (1.0 - s * s).sqrt(), 1.4 * s, 0.0);
        let body = topo::boolean::union(&ball(c), &ball(c + lean), tol)
            .expect("the pair unions")
            .body()
            .expect("a body")
            .body
            .clone();
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("a one-thread pool");
        let run = |folds: usize, corrections: Option<usize>| {
            pool.install(|| {
                LAST_ATTEMPT.with(|a| a.set(Some(folds)));
                let answer = crate::correction::tests::forced(2.0, corrections, || {
                    crate::tessellate(&body, 4e-2, tol)
                });
                LAST_ATTEMPT.with(|a| a.set(None));
                answer
            })
        };
        let (mesh, rounds) = run(3, None);
        let mesh = mesh.unwrap_or_else(|e| panic!("three fold rounds: meshes, got {e:?}"));
        crate::validate::check_mesh(&mesh).expect("and the mesh checks");
        assert_eq!(rounds, 3, "three fold rounds: the correction's rounds");
        let folded = |answer: Result<crate::Mesh, TessellateError>| {
            matches!(answer, Err(TessellateError::FoldedTriangle { .. }))
        };
        let (answer, rounds) = run(2, None);
        assert!(
            folded(answer) && rounds == 1,
            "two fold rounds: FoldedTriangle after one correction round, got {rounds} rounds"
        );
        let (answer, rounds) = run(0, None);
        assert!(
            folded(answer) && rounds == 0,
            "no fold round: FoldedTriangle with no correction tried, got {rounds} rounds"
        );
        let (answer, rounds) = run(3, Some(2));
        assert!(
            matches!(answer, Err(TessellateError::CertificateExceeded { .. })) && rounds == 2,
            "a correction budget of two: CertificateExceeded at two rounds, got {rounds}"
        );
    }

    /// **At one cell the rule meshes a body its two alternatives refuse.**
    /// The tilted pair of balls at `δ = 10⁻²` with the sphere arm's first
    /// guess four times coarse (`correction::tests::forced`): under the
    /// rule (the middle of the free side whose chord sags most) the body
    /// meshes within the budget and checks. With the point at the
    /// triangle's centroid, or at the middle of its longest free side,
    /// the same body is still over δ when the budget ends and refuses
    /// `CertificateExceeded`; either mutant reds here.
    ///
    /// **It is one cell of a grid.** It holds that the choice among sides
    /// reaches a body's answer, and that a change of rule is seen. Over
    /// the grid about it (this body at three δ and seven forced guesses,
    /// through the same seam) the rule meshes every cell either
    /// alternative meshes and cells neither does; at this δ the guesses
    /// four times coarse and coarser take the same rounds, so they are
    /// not independent cells. No natural face reads the difference
    /// (`work/tesslane/the-corrections-point-rule-is-not-shown-better-than-a-centroid.md`
    /// has the grid). The row holds the relation at its cell and no
    /// round count.
    #[test]
    fn a_first_guess_four_times_coarse_meshes_under_the_rule() {
        let body = tilted_sphere_pair();
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("a one-thread pool");
        let (mesh, rounds) = pool.install(|| {
            crate::correction::tests::forced(4.0, None, || {
                crate::tessellate(&body, 1e-2, geom_core::Tol::witness())
            })
        });
        let mesh = mesh.unwrap_or_else(|e| {
            panic!("four times coarse at δ 1e-2: the rule meshes it, got {e:?}")
        });
        crate::validate::check_mesh(&mesh).expect("and the mesh checks");
        assert!(
            (1..=crate::correction::MAX_CORRECTION_ROUNDS).contains(&rounds),
            "the correction ran {rounds} rounds, of a budget of {}",
            crate::correction::MAX_CORRECTION_ROUNDS
        );
    }

    /// **A singular vertex is a side of the polygon** (`crate::chart_table`,
    /// [`super::flat_points`]): a loop arriving at a singular vertex along
    /// one `u` and leaving along another keeps the vertex twice, once at
    /// each `u`; leaving along the same `u` it keeps it once; and the same
    /// turn at a vertex that is no singular point keeps it once. Keeping a
    /// point the next traversal starts from, or reading the turn alone,
    /// reds here.
    #[test]
    fn a_singular_vertex_is_kept_once_at_each_u() {
        let kept = |leave_u: f64, singular: &HashSet<u32>| {
            let travs = vec![
                vec![(0.3, 0.5, 1), (0.3, 0.0, 9)],
                vec![(leave_u, 0.0, 9), (leave_u, 0.5, 2)],
                vec![(leave_u, 0.5, 2), (0.3, 0.5, 1)],
            ];
            super::flat_points(&travs, singular)
                .filter(|(_, p)| p.2 == 9)
                .map(|(_, p)| (p.0, p.1))
                .collect::<Vec<_>>()
        };
        let at_apex: HashSet<u32> = [9].into_iter().collect();
        assert_eq!(
            kept(1.2, &at_apex),
            [(0.3, 0.0), (1.2, 0.0)],
            "a singular vertex at the arriving and the leaving u"
        );
        assert_eq!(
            kept(0.3, &at_apex),
            [(0.3, 0.0)],
            "leaving along the arriving u, the vertex once"
        );
        assert_eq!(
            kept(1.2, &HashSet::new()).len(),
            1,
            "a turn at a vertex that is no singular point is no side"
        );
    }

    /// **Whether a vertex is a singular point is decided at the band, in
    /// model space** ([`crate::chart_table::AnalyticRow::is_singular`]), on
    /// charts posed far from the origin and at scales from `1e-2` to `1e3`:
    /// the singular point itself and a point half the band's zero from it
    /// are it, and a point twice the band's escalation from it is not. A
    /// reading in the chart's `v`, or a threshold of its own, reds here at
    /// one scale or another (the cone's `v` is slant metres: a fixed
    /// threshold there is a size).
    #[test]
    fn a_singular_point_is_decided_at_the_band_at_every_scale_and_pose() {
        use crate::chart_table::Analytic;
        use geom::Surface;
        use geom_core::{Point3, Tol, Vec3, predicate::Band};
        let band = Band::linear(Tol::witness()).unwrap();
        let far = Point3::new(700.3, -577.7, 123.4);
        let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
        let u_ref = Vec3::new(2.0, -1.0, 0.0).normalize();
        let off = Vec3::new(0.0, 3.0, -2.0).normalize();
        let mut seen = 0;
        let cone = geom::Cone::at_apex(
            geom::Frame::new(far, axis, u_ref),
            geom::ConeSlope::fixture_half_angle(0.5),
        );
        for scale in [1e-2, 1.0, 1e3] {
            let surfaces = [
                (
                    Surface::Cone(cone),
                    Analytic::Cone {
                        cone,
                        rho_max: scale,
                    },
                ),
                (
                    Surface::Sphere {
                        frame: geom::Frame::new(far, axis, u_ref),
                        radius: geom::Radius::fixture(scale, geom_core::Tol::witness()),
                    },
                    Analytic::Sphere {
                        radius: scale,
                        widest: 1.0,
                    },
                ),
                (
                    Surface::Spheroid {
                        frame: geom::Frame::new(far, axis, u_ref),
                        radii: geom::SpheroidRadii::fixture(
                            scale,
                            3.0 * scale,
                            geom_core::Tol::witness(),
                        ),
                    },
                    Analytic::Spheroid {
                        radii: geom::SpheroidRadii::fixture(
                            scale,
                            3.0 * scale,
                            geom_core::Tol::witness(),
                        ),
                        latitudes: (1.0, 0.0),
                    },
                ),
                (
                    Surface::Spindle {
                        frame: geom::Frame::new(far, axis, u_ref),
                        sheet: geom::SpindleSheet::fixture(
                            -0.5 * scale,
                            scale,
                            geom_core::Tol::witness(),
                        ),
                    },
                    Analytic::Spindle {
                        major: -0.5 * scale,
                        minor: scale,
                    },
                ),
            ];
            for (surface, kind) in &surfaces {
                let row = crate::chart_table::AnalyticRow::new(surface, 1.0).unwrap();
                assert!(
                    !row.singular_points().is_empty(),
                    "{kind:?}: a chart with a singular point"
                );
                for s in row.singular_points() {
                    let p = s.point;
                    assert_eq!(
                        row.is_singular(p, band),
                        Ok(true),
                        "{kind:?}: the point itself"
                    );
                    assert_eq!(
                        row.is_singular(p + off * (0.5 * band.zero()), band),
                        Ok(true),
                        "{kind:?}: half the band's zero off it"
                    );
                    assert_eq!(
                        row.is_singular(p + off * (2.0 * band.escalate()), band),
                        Ok(false),
                        "{kind:?}: twice the band's escalation off it"
                    );
                    assert!(
                        row.is_singular(p + off * (0.5 * (band.zero() + band.escalate())), band)
                            .is_err(),
                        "{kind:?}: between the band's zero and its escalation, undecided, which \
                         `singular_vertices` refuses typed"
                    );
                    seen += 1;
                }
            }
            for (surface, kind) in [
                (
                    Surface::Cylinder {
                        frame: geom::Frame::new(far, axis, u_ref),
                        radius: geom::Radius::fixture(scale, geom_core::Tol::witness()),
                    },
                    Analytic::Cylinder { radius: scale },
                ),
                (
                    Surface::Torus {
                        frame: geom::Frame::new(far, axis, u_ref),
                        ring: geom::RingTorus::fixture(
                            2.0 * scale,
                            0.5 * scale,
                            geom_core::Tol::witness(),
                        ),
                    },
                    Analytic::Torus {
                        major: 2.0 * scale,
                        minor: 0.5 * scale,
                    },
                ),
            ] {
                assert!(
                    crate::chart_table::AnalyticRow::new(&surface, 1.0)
                        .unwrap()
                        .singular_points()
                        .is_empty(),
                    "{kind:?}: no singular point"
                );
            }
        }
        assert_eq!(
            seen,
            3 * (1 + 2 + 2 + 2),
            "the cone's apex, the sphere's and the spheroid's poles, the sheet's apexes"
        );
    }

    /// **`repeat_columns` answers the least count that clears #678's
    /// shape.** A pole side over `u ∈ [0.45, 0.55]` on a box `[0, 1]` has
    /// exactly one column strictly between its ends at every even count
    /// to 20 and none or two at every odd one from 3, so the count it
    /// answers is the next odd one: handed 2 it answers 3 (none between),
    /// handed 12 it answers 13 (two between) past 12 and before 14, both
    /// one between. A count that left one between, or one past the least
    /// that clears, fails here.
    ///
    /// A seam vertex's copies a period apart, at `u = 0` and `2π` on the
    /// box `[0, 2π]`, are read by the same rule: handed `nu = 2` (one
    /// column, at π) it answers 3; at the `nu = 8` every arm's angular
    /// count gives that box it is left as it is.
    #[test]
    fn repeat_columns_answers_the_least_count_that_clears() {
        let half_pi = core::f64::consts::FRAC_PI_2;
        let polygon = [
            (0.0, 0.0, 1u32),
            (0.45, half_pi, 7),
            (0.55, half_pi, 7),
            (1.0, 0.0, 2),
        ];
        let between = |nu: usize| {
            (1..nu)
                .filter(|&i| {
                    #[allow(clippy::cast_precision_loss)]
                    let u = i as f64 / nu as f64;
                    u > 0.45 && u < 0.55
                })
                .count()
        };
        assert_eq!(
            [2, 3, 12, 13, 14].map(between),
            [1, 0, 1, 2, 1],
            "the witness: one between at 2, 12 and 14, not at 3 or 13"
        );
        let polygon = super::TrimPolygon::of_loops(&polygon, &[]);
        for (start, least) in [(2, 3), (3, 3), (12, 13), (13, 13), (14, 15)] {
            assert_eq!(
                super::repeat_columns(&polygon, (0.0, 1.0), start).unwrap(),
                least,
                "handed {start}, the least count at or above it that clears"
            );
        }

        // A column ON a side's end is not between its ends. The side over
        // `[0.3, 0.5]` has its end on ½ at 2 and 4 columns, so it clears
        // at 2, and handed 3 (one column, at ⅓) the least count is 4, an
        // even one; the side over `[0.5, 0.7]` has its other end on ½.
        let side = |a: f64, b: f64| {
            super::TrimPolygon::of_loops(
                &[
                    (0.0, 0.0, 1u32),
                    (a, half_pi, 7),
                    (b, half_pi, 7),
                    (1.0, 0.0, 2),
                ],
                &[],
            )
        };
        for (a, b, start, least) in [(0.3, 0.5, 2, 2), (0.3, 0.5, 3, 4), (0.5, 0.7, 2, 2)] {
            assert_eq!(
                super::repeat_columns(&side(a, b), (0.0, 1.0), start).unwrap(),
                least,
                "a side over [{a}, {b}] handed {start}: a column on an end is not between"
            );
        }

        let tau = core::f64::consts::TAU;
        let band = [
            (0.0, 0.0, 1u32),
            (tau, 0.0, 1),
            (tau, 0.5, 2),
            (0.0, 0.5, 2),
        ];
        let band = super::TrimPolygon::of_loops(&band, &[]);
        assert_eq!(
            super::repeat_columns(&band, (0.0, tau), 2).unwrap(),
            3,
            "seam copies with one column between take one more"
        );
        let cap = crate::sizing::turn_count(tau, f64::INFINITY).unwrap();
        assert_eq!(cap, 8, "the angular cap's count over a whole turn");
        assert_eq!(
            super::repeat_columns(&band, (0.0, tau), 8).unwrap(),
            8,
            "at the step cap's count seam copies are left as they are"
        );
    }

    /// **A strip on one meridian is the floor's, and nothing else is.**
    /// The whole lemon's band: its wrap meridian at both ends of the box,
    /// the same mesh points at each, the poles among them. A point between
    /// the ends, or ends that are different points, is a face the steps
    /// size and the floor leaves alone; so is a box of no width.
    #[test]
    fn on_one_meridian_reads_both_ends_as_one_meridian() {
        use core::f64::consts::TAU;
        let band = [
            (0.0, -1.0, 0),
            (0.0, 0.0, 1),
            (0.0, 1.0, 2),
            (TAU, 1.0, 2),
            (TAU, 0.0, 1),
            (TAU, -1.0, 0),
        ];
        let at = |pts: &[(f64, f64, u32)]| {
            super::on_one_meridian(&TrimPolygon::of_loops(pts, &[]), (0.0, TAU))
        };
        assert!(at(&band), "the wrap meridian at both ends");
        let mut inside = band.to_vec();
        inside.insert(2, (1.0, 0.5, 3));
        assert!(!at(&inside), "a point between the ends");
        let mut other = band.to_vec();
        other[4].2 = 4;
        assert!(!at(&other), "the ends are different points");
        let line = TrimPolygon::of_loops(&band[..3], &[]);
        assert!(
            !super::on_one_meridian(&line, (0.0, 0.0)),
            "a box of no width"
        );
    }

    /// **`repeat_columns` holds every pole side the pole-side rule read**
    /// (`work/lathe/the-main-merge-drops-mains-pole-form-and-pole-side-column-intents.md`,
    /// item 3): no side of the polygon between two copies of one singular
    /// vertex has exactly one column strictly between its ends. Those two
    /// copies are one mesh id at two `u`s, so each such side is a span
    /// `repeat_columns` reads, among the spans it reads. On pole sides
    /// narrow and wide, single and several, at both ends of the box and
    /// beside seam copies a period apart, from every starting count to
    /// 16: the count `repeat_columns` answers leaves no pole side one
    /// column. That it is the least such count is the row above's.
    #[test]
    fn repeat_columns_holds_every_pole_side() {
        use core::f64::consts::{FRAC_PI_2, TAU};
        // The pole sides: the sides between two copies of a singular id
        // that sit at two `u`s.
        let pole_sides = |p: &super::TrimPolygon, singular: &HashSet<u32>| {
            (0..p.points.len())
                .map(|i| (p.points[i], p.points[p.next(i)]))
                .filter(|&(a, b)| a.2 == b.2 && singular.contains(&a.2) && a.0 != b.0)
                .map(|(a, b)| (a.0.min(b.0), a.0.max(b.0)))
                .collect::<Vec<_>>()
        };
        let between = |(u0, u1): (f64, f64), nu: usize, (a, b): (f64, f64)| {
            (1..nu)
                .filter(|&i| {
                    #[allow(clippy::cast_precision_loss)]
                    let u = u0 + (u1 - u0) * (i as f64 / nu as f64);
                    u > a && u < b
                })
                .count()
        };
        let pole = |u: f64, at: f64| [(u, at, 7u32)];
        type Case = (&'static str, (f64, f64), Vec<(f64, f64, u32)>);
        let cases: Vec<Case> = vec![
            (
                "one narrow pole side",
                (0.0, 1.0),
                [(0.0, 0.0, 1)]
                    .into_iter()
                    .chain(pole(0.45, FRAC_PI_2))
                    .chain(pole(0.55, FRAC_PI_2))
                    .chain([(1.0, 0.0, 2)])
                    .collect(),
            ),
            (
                "a pole side at each end of the box",
                (0.0, 1.0),
                vec![
                    (0.0, -FRAC_PI_2, 8),
                    (0.3, -FRAC_PI_2, 8),
                    (0.7, 0.0, 1),
                    (1.0, FRAC_PI_2, 7),
                    (0.93, FRAC_PI_2, 7),
                    (0.1, 0.0, 2),
                ],
            ),
            (
                "two pole sides of one pole",
                (0.0, 1.0),
                vec![
                    (0.0, 0.0, 1),
                    (0.2, FRAC_PI_2, 7),
                    (0.26, FRAC_PI_2, 7),
                    (0.5, 0.0, 3),
                    (0.61, FRAC_PI_2, 7),
                    (0.9, FRAC_PI_2, 7),
                    (1.0, 0.0, 2),
                ],
            ),
            (
                "a pole side beside a seam a period apart",
                (0.0, TAU),
                vec![
                    (0.0, 0.0, 1),
                    (TAU, 0.0, 1),
                    (TAU, 1.0, 2),
                    (3.3, FRAC_PI_2, 7),
                    (2.9, FRAC_PI_2, 7),
                    (0.0, 1.0, 2),
                ],
            ),
        ];
        let singular: HashSet<u32> = [7, 8].into_iter().collect();
        for (what, window, outer) in cases {
            let polygon = super::TrimPolygon::of_loops(&outer, &[]);
            let sides = pole_sides(&polygon, &singular);
            assert!(!sides.is_empty(), "{what}: the case holds a pole side");
            for start in 1..=16 {
                let nu = super::repeat_columns(&polygon, window, start).unwrap();
                assert!(
                    sides.iter().all(|&side| between(window, nu, side) != 1),
                    "{what}, from {start}: nu {nu} leaves a pole side one column"
                );
            }
        }
    }

    /// **The tilted pair's faces meet their poles as polygon sides, and
    /// the runs between the poles sit where the region is.** A ball's
    /// one-face remnant passes both chart poles at loop vertices
    /// (`y`-poled balls, seam meridians pole to pole), so its polygon
    /// carries two pole sides ([`super::flat_points`]) and the run
    /// between them sits where the loop's lift puts it, through the
    /// face's turn at each pole: every such face's equal-area shoelace
    /// is positive and under `4π`. Without the kept pole the polygon
    /// cuts the cap off the pole, and a run a whole turn off would bound
    /// the face's complement plus the cap past the pole.
    #[test]
    fn the_tilted_pairs_faces_keep_their_poles_as_sides() {
        use std::collections::HashMap;
        let body = tilted_sphere_pair();
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(&body);
        let (chords, _): (ChordPass, _) = crate::chords::tests::witness_chords(
            &body,
            1e-2,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let mut with_poles = 0;
        for (fk, face) in body.faces() {
            let surface = body.face_surface(fk).unwrap();
            if !matches!(surface, geom::Surface::Sphere { .. })
                || routes.lane(fk).unwrap().is_none()
            {
                continue;
            }
            let crate::chart_table::ChartRow::Analytic(row) =
                crate::chart_table::ChartRow::of(&body, fk, surface, &bounds).unwrap()
            else {
                panic!("a sphere face has an analytic row");
            };
            let lift = body.face_lift(fk, band()).unwrap();
            let singular = super::singular_vertices(&body, fk, &lift, &chords, &positions, |p| {
                row.is_singular(p, band())
            })
            .unwrap();
            let polygon = super::trim_polygon(
                &body,
                fk,
                &lift,
                &chords,
                None,
                None,
                (&singular, &super::SidePoints::default()),
            )
            .unwrap()
            .points;
            let n = polygon.len();
            let pole_sides = (0..n)
                .filter(|&i| {
                    let (a, b) = (polygon[i], polygon[(i + 1) % n]);
                    a.2 == b.2 && singular.contains(&a.2)
                })
                .count();
            let area = 0.5
                * (0..n)
                    .map(|i| {
                        let (a, b) = (polygon[i], polygon[(i + 1) % n]);
                        a.0 * b.1.sin() - b.0 * a.1.sin()
                    })
                    .sum::<f64>();
            let equal_area: Vec<[f64; 2]> = polygon.iter().map(|p| [p.0, p.1.sin()]).collect();
            assert_eq!(
                PolygonOrientation::of_polygon(&equal_area),
                Some(PolygonOrientation::of_face(face.sense)),
                "face {fk:?}: the polygon is oriented as its face's sense says ({area})"
            );
            assert!(
                area.abs() < 4.0 * core::f64::consts::PI,
                "face {fk:?}: equal-area {area}"
            );
            if pole_sides == 2 {
                with_poles += 1;
            }
        }
        assert!(
            with_poles >= 1,
            "a ball's one-face remnant passes both poles: {with_poles}"
        );
    }

    /// [`super::trim_orientation`]'s three answers, on polygons written
    /// out: the polygon's own orientation where it is the face's; a
    /// typed refusal where an analytic arm's contradicts its face, and
    /// the polygon's own on the spline arm, which does not compare; and
    /// no orientation on every arm for a polygon of no signed area (a
    /// figure-eight of equal lobes, three points on one line), which the
    /// lane then refuses by what its constraint pass reads.
    #[test]
    fn a_trim_polygon_is_oriented_as_read_and_one_of_no_area_has_none() {
        use PolygonOrientation::{Clockwise, CounterClockwise};
        let fk = FaceKey::default();
        let points = |uv: &[(f64, f64)]| -> Vec<(f64, f64, u32)> {
            uv.iter().map(|&(u, v)| (u, v, 0)).collect()
        };
        let poly = |uv: &[(f64, f64)]| super::TrimPolygon::of_loops(&points(uv), &[]);
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let ccw = poly(&square);
        let cw = poly(&square.iter().rev().copied().collect::<Vec<_>>());
        for (polygon, has) in [(&ccw, CounterClockwise), (&cw, Clockwise)] {
            let promised = geom_brep::FaceSense::of_same_sense(has == CounterClockwise);
            for nurbs_chart in [false, true] {
                assert_eq!(
                    super::trim_orientation(fk, promised, nurbs_chart, polygon).ok(),
                    Some(Some(has)),
                    "{has:?}, spline arm {nurbs_chart}: oriented as its face is"
                );
            }
            assert!(
                matches!(
                    super::trim_orientation(fk, !promised, false, polygon),
                    Err(TessellateError::TrimLoopOrientation { face }) if face == fk
                ),
                "{has:?}: an analytic arm refuses a polygon against its face"
            );
            assert_eq!(
                super::trim_orientation(fk, !promised, true, polygon).ok(),
                Some(Some(has)),
                "{has:?}: the spline arm takes the polygon's, whatever the bit"
            );
        }
        let eight = poly(&[(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0)]);
        let line = poly(&[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)]);
        // A ring winds against its outer loop on every arm: one wound with
        // it refuses, and one of no area has no orientation either.
        let outer = points(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]);
        let hole = points(&[(1.0, 1.0), (1.0, 2.0), (2.0, 2.0), (2.0, 1.0)]);
        let with = points(&[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)]);
        let flat = points(&[(1.0, 1.0), (2.0, 2.0), (3.0, 3.0)]);
        for nurbs_chart in [false, true] {
            assert_eq!(
                super::trim_orientation(
                    fk,
                    geom_brep::FaceSense::ALONG,
                    nurbs_chart,
                    &super::TrimPolygon::of_loops(&outer, &[&hole])
                )
                .ok(),
                Some(Some(CounterClockwise)),
                "spline arm {nurbs_chart}: a ring wound against its outer loop is the face's"
            );
            assert!(
                matches!(
                    super::trim_orientation(
                        fk,
                        geom_brep::FaceSense::ALONG,
                        nurbs_chart,
                        &super::TrimPolygon::of_loops(&outer, &[&hole, &with])
                    ),
                    Err(TessellateError::TrimLoopOrientation { face }) if face == fk
                ),
                "spline arm {nurbs_chart}: a ring wound with its outer loop refuses"
            );
            assert_eq!(
                super::trim_orientation(
                    fk,
                    geom_brep::FaceSense::ALONG,
                    nurbs_chart,
                    &super::TrimPolygon::of_loops(&outer, &[&flat])
                ),
                Ok(None),
                "spline arm {nurbs_chart}: a ring of no area has no orientation"
            );
        }
        for (name, polygon) in [("figure-eight", &eight), ("collinear", &line)] {
            for (sense, nurbs_chart) in [(true, false), (false, false), (true, true), (false, true)]
            {
                assert_eq!(
                    super::trim_orientation(
                        fk,
                        geom_brep::FaceSense::of_same_sense(sense),
                        nurbs_chart,
                        polygon
                    ),
                    Ok(None),
                    "{name}, sense {sense}, spline arm {nurbs_chart}: no area, no orientation"
                );
            }
        }
    }

    /// **Loops that bound a region, one of them with no orientation,
    /// refuse `TrimLoopOrientation`** on a chart, through the attempt: a
    /// ring retraced along itself has no area, so [`super::trim_orientation`]
    /// reads none; its sides are each traversed twice and the outer
    /// square's once, so the loops bound a region
    /// (`region::require_a_region`), and the attempt refuses for the
    /// orientation the polygon lacks rather than wind the face by a
    /// guess.
    #[test]
    fn a_retraced_ring_inside_a_square_refuses_for_its_orientation() {
        use geom_core::{Band, Point3, Tol, Vec3};
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let row = crate::chart_table::ChartRow::Analytic(
            crate::chart_table::AnalyticRow::new(&sphere, 1.0).unwrap(),
        );
        let tol = crate::sizing::SizingTols {
            delta: 1e-2,
            eps: crate::sizing::Eps::at(Tol::witness()),
            band: Band::linear(Tol::witness()).unwrap(),
        };
        let outer = [(0.5, 0.2, 0), (1.5, 0.2, 1), (1.5, 0.8, 2), (0.5, 0.8, 3)];
        let retraced = [(0.8, 0.4, 4), (1.2, 0.4, 5), (1.2, 0.6, 6), (1.2, 0.4, 5)];
        let polygon = super::TrimPolygon::of_loops(&outer, &[&retraced]);
        let orientation = super::trim_orientation(
            FaceKey::default(),
            geom_brep::FaceSense::ALONG,
            false,
            &polygon,
        );
        assert_eq!(
            orientation,
            Ok(None),
            "the retraced ring has no orientation"
        );
        let face = super::TrimmedFace {
            fk: FaceKey::default(),
            sense: geom_brep::FaceSense::ALONG,
            orientation: orientation.unwrap(),
            metric: 1.0,
            surface: &sphere,
            row: &row,
            singular: &HashSet::new(),
            polygon: &polygon,
            creases: None,
            shared: &[],
            tol: &tol,
            runs: &[],
            clearance: super::BOUNDARY_CLEARANCE,
            opens_in_rulings: false,
        };
        let refused = face.attempt(
            &mut super::Rounds::default(),
            &mut Vec::new(),
            &mut super::AttemptMeasure::fresh(),
            &mut super::Falsification {
                worst_ratio: 0.0,
                ratio_samples: 0,
            },
        );
        assert!(
            matches!(refused, Err(TessellateError::TrimLoopOrientation { .. })),
            "the loops bound a region and the ring has no orientation: {:?}",
            refused.err()
        );
    }

    /// The rod sliver (`sweep::test_support::rod_sliver`, its one home).
    pub(crate) fn a_rod_sliver() -> topo::AtRestBody<f64> {
        let tol = geom_core::Tol::witness();
        sweep::test_support::finished("the rod sliver", sweep::test_support::rod_sliver(tol), tol)
    }

    /// **A side two faces both make is split where the patches join, with
    /// no attempt of the lane's.** The rod sliver's cylinder face makes, on
    /// its first attempt, sides between two points of one ellipse arc that
    /// are not neighbours on it, which the plane face across that arc makes
    /// too. With both retry budgets set to none (`LAST_ATTEMPT`,
    /// test-only) the lane has no second attempt, and the body meshes, a
    /// closed manifold by `check_mesh`, at every δ: the join split each such
    /// side in both patches (`crate::join`). Set on a one-thread pool's
    /// worker, which runs the faces.
    #[test]
    fn a_side_two_faces_make_is_split_with_no_retry() {
        use geom_core::Tol;
        let body = a_rod_sliver();
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .expect("a one-thread pool");
        pool.install(|| {
            for delta in [5e-2, 2e-2] {
                LAST_ATTEMPT.with(|a| a.set(Some(0)));
                let first = crate::tessellate(&body, delta, Tol::witness());
                LAST_ATTEMPT.with(|a| a.set(None));
                let m = first.unwrap_or_else(|e| panic!("δ {delta:e}: on one attempt, {e:?}"));
                crate::validate::check_mesh(&m)
                    .unwrap_or_else(|e| panic!("δ {delta:e}: a closed manifold, got {e:?}"));
            }
        });
    }

    /// Whether the closed rectangle about `c`, `half` each way, meets the
    /// segment `a`–`b`, by clipping the segment to the rectangle's four
    /// sides in turn: the reference [`super::Side::meets`] is held to.
    fn clipped(c: (f64, f64), half: (f64, f64), a: (f64, f64), b: (f64, f64)) -> bool {
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (p, d, lo, hi) in [
            (a.0, b.0 - a.0, c.0 - half.0, c.0 + half.0),
            (a.1, b.1 - a.1, c.1 - half.1, c.1 + half.1),
        ] {
            if d == 0.0 {
                if p < lo || p > hi {
                    return false;
                }
                continue;
            }
            let (ta, tb) = ((lo - p) / d, (hi - p) / d);
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        t0 <= t1
    }

    /// **A crease lattice is held to the cap by its points**: 4200 creases
    /// and 4200 lines across them are each under it, and their 17.6 million
    /// points refuse before one is laid.
    ///
    /// *Breaks if* only the lattice before its creases is capped.
    #[test]
    fn a_crease_lattice_past_the_cap_refuses_by_its_points() {
        let node = |i: i32| Node {
            u: 0.5,
            v: f64::from(i) / 4200.0,
            step: (1.0, 1.0),
            on_crease: false,
        };
        let at: Vec<f64> = (0..4200).map(|i| f64::from(i) / 4200.0).collect();
        let mut nodes: Vec<Node> = (0..4200).map(node).collect();
        match creases(0, &at).cut_candidates(&mut nodes) {
            Err(TessellateError::ResolutionOverflow { count }) => {
                assert_eq!(count, 4200.0 * 4200.0 + 4200.0);
            }
            other => panic!("expected ResolutionOverflow, got {other:?}"),
        }
        assert_eq!(nodes.len(), 4200, "none is laid");
        creases(0, &at[..9]).cut_candidates(&mut nodes).unwrap();
        assert_eq!(nodes.len(), 42_000);
    }

    /// **A node is laid exactly where its box meets no side of any loop**
    /// ([`super::lay`], `crates/mesh/README.md` `[mesh.sizing]`): on an
    /// oblique quadrilateral holding a triangular ring, under a lattice
    /// whose steps differ by axis, the nodes laid are those whose box of
    /// `c` own steps each way no side clips, at the shipped clearance, at
    /// twice it and at four times. Every loop is read (a ring's sides drop nodes),
    /// the box is per axis (the steps differ), and a wider clearance lays
    /// no node a narrower one does not.
    #[test]
    fn a_node_is_laid_exactly_where_its_box_meets_no_side() {
        let outer = [(0.0, 0.0, 0), (4.0, 0.6, 1), (3.1, 3.0, 2), (0.4, 2.2, 3)];
        let ring = [(1.5, 1.0, 4), (2.5, 1.9, 5), (1.4, 1.7, 6)];
        let trim = super::TrimPolygon::of_loops(&outer, &[&ring]);
        let sides: Vec<((f64, f64), (f64, f64))> = (0..trim.points.len())
            .map(|i| (trim.points[i], trim.points[trim.next(i)]))
            .map(|(a, b)| ((a.0, a.1), (b.0, b.1)))
            .collect();
        #[allow(clippy::cast_precision_loss)]
        let rows: Vec<f64> = (1..23).map(|j| 3.0 * (j as f64 / 23.0)).collect();
        #[allow(clippy::cast_precision_loss)]
        let columns: Vec<f64> = (1..37).map(|i| 4.0 * (i as f64 / 37.0)).collect();
        let nodes = super::lattice_candidates(&columns, 4.0 / 37.0, (0.0, 3.0), &rows);
        let plane = super::CdtPlane::Lattice { metric: 1.0 };
        let mut before: Option<Vec<(f64, f64)>> = None;
        let shipped = super::BOUNDARY_CLEARANCE;
        for c in [4.0 * shipped, 2.0 * shipped, shipped] {
            let laid = super::lay(&nodes, c, plane, &trim, &HashSet::new(), None, false).0;
            let (mut near_outer, mut near_ring) = (0, 0);
            for n in &nodes {
                let half = (c * n.step.0, c * n.step.1);
                let near: Vec<bool> = sides
                    .iter()
                    .map(|&(a, b)| clipped((n.u, n.v), half, a, b))
                    .collect();
                near_outer += usize::from(near[..4].iter().any(|&x| x));
                near_ring += usize::from(near[4..].iter().any(|&x| x));
                assert_eq!(
                    laid.contains(&(n.u, n.v)),
                    !near.iter().any(|&x| x),
                    "clearance {c}: the node ({}, {}) is laid exactly when no side clips its box",
                    n.u,
                    n.v
                );
            }
            assert!(
                near_outer > 0 && near_ring > 0 && laid.len() > nodes.len() / 2,
                "clearance {c}: nodes are dropped beside the outer loop ({near_outer}) and \
                 beside the ring ({near_ring}), and most are laid ({})",
                laid.len()
            );
            if let Some(before) = &before {
                assert!(
                    before.iter().all(|p| laid.contains(p)) && before.len() < laid.len(),
                    "clearance {c}: a narrower clearance lays every node a wider one does, and more"
                );
            }
            before = Some(laid);
        }
    }

    /// **A crease's clearance is `c` of the node's own step across it, to
    /// the node** ([`super::lay`]): of four columns laid just inside and
    /// just outside `c·h` either side of a crease, the two inside are not
    /// laid and the two outside are, in each direction; and the crease's
    /// own points on those rows are laid on the line itself.
    #[test]
    fn a_node_is_laid_just_outside_a_creases_clearance_and_not_just_inside() {
        let (x, c) = (0.37f64, super::BOUNDARY_CLEARANCE);
        let h = 0.04;
        for axis in [0, 1] {
            let creases = creases(axis, &[x]);
            let offsets = [-1.01, -0.99, 0.99, 1.01].map(|k| k * c * h);
            let nodes: Vec<Node> = [0.3, 0.6]
                .into_iter()
                .flat_map(|along| offsets.map(|d| (x + d, along)))
                .map(|(across, along)| {
                    if axis == 0 {
                        (across, along)
                    } else {
                        (along, across)
                    }
                })
                .map(|(u, v)| Node {
                    u,
                    v,
                    step: (h, h),
                    on_crease: false,
                })
                .collect();
            let mut nodes = nodes;
            super::sort_nodes(&mut nodes);
            creases.cut_candidates(&mut nodes).unwrap();
            let outer = [(0.0, 0.0, 0), (1.0, 0.0, 1), (1.0, 1.0, 2), (0.0, 1.0, 3)];
            let laid = super::lay(
                &nodes,
                c,
                super::CdtPlane::Lattice { metric: 1.0 },
                &super::TrimPolygon::of_loops(&outer, &[]),
                &HashSet::new(),
                Some(&creases),
                false,
            )
            .0;
            let across = |p: &(f64, f64)| if axis == 0 { p.0 } else { p.1 };
            let mut got: Vec<f64> = laid.iter().map(|p| (across(p) - x) / (c * h)).collect();
            got.sort_by(f64::total_cmp);
            let want = [-1.01, -1.01, 0.0, 0.0, 1.01, 1.01];
            assert!(
                got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-9),
                "axis {axis}: laid at {got:?} clearances from the crease, want {want:?}"
            );
        }
    }

    /// **A location two bands lay is laid only where both clear**
    /// ([`super::Node`], "its own step"; [`super::lay`]): one location at
    /// a small step and at a large one, a side passing inside the large
    /// step's box and outside the small one's, is not laid; with the side
    /// outside both it is. A crease's own point follows the same rule,
    /// once for each band on its line ([`Creases::cut_candidates`]).
    #[test]
    fn a_location_two_bands_lay_is_laid_only_where_both_clear() {
        let c = super::BOUNDARY_CLEARANCE;
        let at = (0.5, 0.5);
        let copies = |crease| {
            let mut nodes: Vec<Node> = [0.1, 0.4]
                .into_iter()
                .map(|h| Node {
                    u: at.0,
                    v: at.1,
                    step: (h, h),
                    on_crease: crease,
                })
                .collect();
            super::sort_nodes(&mut nodes);
            nodes
        };
        // A triangle whose side `v = 0.5 + d` runs past the location.
        let polygon = |d: f64| {
            super::TrimPolygon::of_loops(
                &[(0.0, at.1 + d, 0), (1.0, at.1 + d, 1), (0.5, 3.0, 2)],
                &[],
            )
        };
        let lay = |nodes: &[Node], d: f64| {
            super::lay(
                nodes,
                c,
                super::CdtPlane::Lattice { metric: 1.0 },
                &polygon(d),
                &HashSet::new(),
                None,
                false,
            )
            .0
        };
        for crease in [false, true] {
            let nodes = copies(crease);
            let (between, outside) = (0.5 * (0.1 + 0.4) * c, 2.0 * 0.4 * c);
            assert_eq!(
                lay(&nodes, between),
                [],
                "crease {crease}: a side inside the larger box alone: not laid"
            );
            assert_eq!(
                lay(&nodes[..1], between),
                [at],
                "crease {crease}: the smaller band alone clears that side"
            );
            assert_eq!(
                lay(&nodes, outside),
                [at],
                "crease {crease}: a side outside both boxes: laid, once"
            );
        }
        // On a row two bands lay, the crease gains a point for each.
        let creases = creases(0, &[0.37]);
        let mut row = copies(false);
        creases.cut_candidates(&mut row).unwrap();
        assert_eq!(
            row.iter().filter(|n| n.on_crease && n.u == 0.37).count(),
            2,
            "a crease point at each band's steps: {row:?}"
        );
    }

    /// **On a cone face through its apex, a node is laid exactly where
    /// its sector meets no side** ([`super::lay`] against
    /// [`super::Side::meets`] read side by side with no window): a loop
    /// that keeps the apex once, up one ruling and back down another. A
    /// side with an end at the apex is met by every sector that reaches
    /// the origin, at any azimuth, so its search has no window in `u`.
    #[test]
    fn a_side_from_the_apex_is_searched_at_every_azimuth() {
        let plane = super::CdtPlane::Development {
            sin_alpha: 0.5f64.sin(),
            nappe: 1.0,
            apex: 0.0,
            stretch: 1.0,
        };
        let singular: HashSet<u32> = [0].into_iter().collect();
        let outer = [(1.0, 0.0, 0), (1.0, 2.0, 1), (2.0, 2.0, 2)];
        let trim = super::TrimPolygon::of_loops(&outer, &[]);
        // Rows down to the apex, the first within its own clearance of
        // it. Written out: the lane's own rows keep a gap from the box's
        // end, and no sector of theirs reaches the apex.
        let mut nodes: Vec<Node> = [0.05, 0.4, 0.8, 1.2, 1.6]
            .into_iter()
            .flat_map(|v| {
                (1..30).map(move |i| Node {
                    u: 0.1 * f64::from(i),
                    v,
                    step: (0.1, 0.4),
                    on_crease: false,
                })
            })
            .collect();
        super::sort_nodes(&mut nodes);
        let c = 0.25;
        let laid = super::lay(&nodes, c, plane, &trim, &singular, None, false).0;
        let mut beside_the_apex = 0;
        for n in &nodes {
            let meets = (0..3).any(|i| {
                super::Side::of(plane, outer[i], outer[(i + 1) % 3], &singular).meets(n, c)
            });
            assert_eq!(
                laid.contains(&(n.u, n.v)),
                !meets,
                "the node ({}, {}) is laid exactly when no side meets its sector",
                n.u,
                n.v
            );
            beside_the_apex += usize::from(meets && !(0.9..=2.1).contains(&n.u));
        }
        assert!(
            beside_the_apex > 0,
            "some node off the loop's azimuths holds the apex in its sector"
        );
    }

    /// Whether `p` is strictly inside the triangle `at`, by the predicate
    /// the lane's triangulation itself reads: spade's exact point location
    /// in the triangulation of the three corners. `None` where spade
    /// holds the corners as one line (no triangle to be inside).
    fn strictly_inside(at: [SpadePoint<f64>; 3], p: SpadePoint<f64>) -> Option<bool> {
        use spade::PositionInTriangulation as P;
        let mut cdt: ConstrainedDelaunayTriangulation<SpadePoint<f64>> =
            ConstrainedDelaunayTriangulation::new();
        for q in at {
            cdt.insert(q).ok()?;
        }
        (cdt.num_inner_faces() == 1).then(|| match cdt.locate(p) {
            P::OnFace(_) => true,
            P::OnVertex(_) | P::OnEdge(_) | P::OutsideOfConvexHull(_) | P::NoTriangulation => false,
        })
    }

    /// **A point the lane places inside a kept triangle is strictly inside
    /// it, down to a stated thinness** ([`super::TrimmedFace::inside_point`],
    /// held to spade's exact location, [`strictly_inside`]). An
    /// enumeration of needle triangles, each read where the CDT runs:
    ///
    /// - **In the chart**, at three lattice metrics, three places (the
    ///   last a thousand units out), two lengths, five directions and
    ///   three apex positions, heights from a tenth of the length down to
    ///   `10⁻¹⁵` of it: the point is strictly inside every triangle whose
    ///   height is at least four f64 epsilons of its largest coordinate.
    ///   (The misses of the table are all under half of one: triangles f64
    ///   does not hold as triangles.)
    /// - **In the cone's development**, at three half-angles on both
    ///   nappes, with two corners on one ruling, with an apex corner and
    ///   with neither: the point is strictly inside every triangle whose
    ///   developed height over its longest side is at least `2⁻²⁵` of its
    ///   farthest corner's radius, the bound [`super::developed`] states
    ///   for its own cut. **Under that it is not**: the point is read back
    ///   to the chart and developed again, and the cut can carry it onto a
    ///   side. The last assertion pins one such triangle, an apex corner
    ///   and a ruling `10⁻⁸` rad from its third corner, whose point lands
    ///   on an edge, where the lane refuses `Triangulation`
    ///   (`work/tesslane/a-point-placed-inside-a-developed-needle-triangle-can-land-on-its-side.md`).
    #[test]
    fn a_point_placed_inside_a_kept_triangle_is_strictly_inside_it() {
        let mut held = 0;
        for metric in [1.0, 1.0 / 32.0, 64.0] {
            let plane = super::CdtPlane::Lattice { metric };
            for (ax, ay) in [(0.1, 0.2), (3.0, -2.0), (1000.3, 500.1)] {
                for len in [1.0, 1e-3] {
                    for phi in [0.0f64, 0.3, 0.8, 1.2, core::f64::consts::FRAC_PI_2] {
                        for t in [0.03, 0.5, 0.97] {
                            for k in 1..=15 {
                                let h = len * 10f64.powi(-k);
                                let (c, sn) = (phi.cos(), phi.sin());
                                let uv = [
                                    [ax, ay],
                                    [ax + len * c, ay + len * sn],
                                    [ax + t * len * c - h * sn, ay + t * len * sn + h * c],
                                ];
                                let scale = uv.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
                                if h < 4.0 * f64::EPSILON * scale {
                                    continue;
                                }
                                let at = uv.map(|p| super::cdt_point(plane, p[0], p[1], false));
                                let (u, v) =
                                    super::TrimmedFace::inside_point(plane, &uv, at, [false; 3]);
                                assert_eq!(
                                    strictly_inside(at, super::cdt_point(plane, u, v, false)),
                                    Some(true),
                                    "the chart at metric {metric}: the point ({u}, {v}) of {uv:?}"
                                );
                                held += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(held > 3000, "the chart's table holds {held} triangles");
        let developed_at = |plane, uv: [[f64; 2]; 3], apex: [bool; 3]| {
            let at = [0, 1, 2].map(|i| super::cdt_point(plane, uv[i][0], uv[i][1], apex[i]));
            let (u, v) = super::TrimmedFace::inside_point(plane, &uv, at, apex);
            (at, (u, v))
        };
        let mut held = 0;
        for alpha in [0.02f64, 0.5, 1.4] {
            for nappe in [1.0, -1.0] {
                let plane = super::CdtPlane::Development {
                    sin_alpha: alpha.sin(),
                    nappe,
                    apex: 0.0,
                    stretch: 1.0,
                };
                for u0 in [0.1, 3.0, 6.0] {
                    for v0 in [1e-3, 0.4, 50.0] {
                        for (du, dv) in [(0.3, 1.0), (1.0, 0.3), (0.05, 0.05)] {
                            for t in [0.03, 0.5, 0.97] {
                                for k in 1..=15 {
                                    let f = 10f64.powi(-k);
                                    let far = v0 * (1.0 + t * dv);
                                    for (uv, apex) in [
                                        (
                                            [
                                                [u0, v0],
                                                [u0 + du, v0 * (1.0 + dv)],
                                                [u0 + t * du, far * (1.0 + f)],
                                            ],
                                            [false; 3],
                                        ),
                                        (
                                            [[u0, v0], [u0, v0 * (1.0 + dv)], [u0 + du * f, far]],
                                            [false; 3],
                                        ),
                                        (
                                            [[u0, 0.0], [u0, v0], [u0 + du * f, far]],
                                            [true, false, false],
                                        ),
                                    ] {
                                        let uv = uv.map(|p| [p[0], nappe * p[1]]);
                                        let (at, (u, v)) = developed_at(plane, uv, apex);
                                        let side = |a: SpadePoint<f64>, b: SpadePoint<f64>| {
                                            (a.x - b.x).hypot(a.y - b.y)
                                        };
                                        let longest = side(at[0], at[1])
                                            .max(side(at[1], at[2]))
                                            .max(side(at[2], at[0]));
                                        let twice_area = ((at[1].x - at[0].x)
                                            * (at[2].y - at[0].y)
                                            - (at[1].y - at[0].y) * (at[2].x - at[0].x))
                                            .abs();
                                        let radius = at
                                            .iter()
                                            .map(|q| q.x.hypot(q.y))
                                            .fold(0.0f64, f64::max);
                                        if twice_area / longest < radius / f64::from(1u32 << 25) {
                                            continue;
                                        }
                                        assert_eq!(
                                            strictly_inside(
                                                at,
                                                super::cdt_point(plane, u, v, false)
                                            ),
                                            Some(true),
                                            "the development at α {alpha}, nappe {nappe}: the point \
                                             ({u}, {v}) of {uv:?}"
                                        );
                                        held += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(
            held > 5000,
            "the development's table holds {held} triangles"
        );
        let plane = super::CdtPlane::Development {
            sin_alpha: 0.5f64.sin(),
            nappe: 1.0,
            apex: 0.0,
            stretch: 1.0,
        };
        let needle = [
            [6.0, 0.0],
            [6.0, 50.0],
            [6.000_000_01, 50.449_999_999_999_996],
        ];
        let (at, (u, v)) = developed_at(plane, needle, [true, false, false]);
        assert_eq!(
            strictly_inside(at, super::cdt_point(plane, u, v, false)),
            Some(false),
            "the needle {needle:?}: its point ({u}, {v}) is held strictly inside now; the \
             row's gap has closed, so widen the table and close its issue"
        );
    }

    /// **A straight rim is straight in the plane of a spline cone**: a chart
    /// point just inside the one chord across a wall's whole rim is on the
    /// apex's side of it, wherever along the chord, at either nappe, on a
    /// chart far from its origin and at any lattice metric; and the points
    /// of one ruling are on one line with the apex, exactly.
    ///
    /// *Breaks if* the sector is opened by as much as its angle of a radian:
    /// a hole beside the rim is then outside the polygon.
    #[test]
    fn a_straight_rim_is_straight_in_a_spline_cones_plane() {
        use spade::Point2 as P;
        let grid = crate::nurbs_cert::tests::unit_grid();
        let side =
            |a: P<f64>, b: P<f64>, p: P<f64>| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        for (apex, rim) in [(0.0, 1.0), (1.0, 0.0)] {
            for from in [0.0, 100.0] {
                for metric in [1.0 / 64.0, 1.0, 64.0] {
                    let row = super::ChartRow::Spline {
                        grid: &grid,
                        apex: Some(apex),
                    };
                    let corners = [(from, apex, 0), (from, rim, 1), (from + 1.0, rim, 2)];
                    let polygon = TrimPolygon::of_loops(&corners, &[]);
                    let singular: HashSet<u32> = [0].into_iter().collect();
                    let plane = super::CdtPlane::of(&row, metric, &polygon, &singular);
                    let at = |u: f64, v: f64| super::cdt_point(plane, u, v, false);
                    let (a, b) = (at(from, rim), at(from + 1.0, rim));
                    let origin = P::new(0.0, 0.0);
                    for k in 1..16 {
                        let u = from + f64::from(k) / 16.0;
                        let inside = at(u, rim + 1e-3 * (apex - rim));
                        assert!(
                            side(a, b, inside) * side(a, b, origin) > 0.0,
                            "apex {apex}, from {from}, metric {metric}: at {u}"
                        );
                        let (p, q) = (at(u, 0.3), at(u, 0.7));
                        assert_eq!(p.x * q.y, p.y * q.x, "one ruling at {u}");
                    }
                }
            }
        }
    }

    /// **Which polygons open in rulings** ([`TrimPolygon::is_radial`]): a
    /// graph over `u` about the apex's points, in either direction, from any
    /// first point, with points along its side rulings and a notch whose
    /// sides are rulings; not one that turns back, one with a ring, one whose
    /// apex points are in two runs, nor one with none.
    #[test]
    fn a_polygon_that_is_a_graph_over_its_angle_opens_in_rulings() {
        let radial = |outer: &[(f64, f64, u32)], rings: &[&[(f64, f64, u32)]]| {
            TrimPolygon::of_loops(outer, rings).is_radial(|id| id == 0)
        };
        let fan = [
            (0.0, 0.0, 0),
            (0.0, 0.5, 1),
            (0.0, 1.0, 2),
            (0.4, 1.0, 3),
            (0.4, 0.7, 4),
            (0.8, 0.9, 5),
            (1.0, 1.0, 6),
            (1.0, 0.0, 0),
        ];
        for first in 0..fan.len() {
            let mut turned = fan;
            turned.rotate_left(first);
            assert!(radial(&turned, &[]), "from point {first}");
            turned.reverse();
            assert!(radial(&turned, &[]), "reversed, from point {first}");
        }
        let ring: &[(f64, f64, u32)] = &[(0.4, 0.4, 7), (0.6, 0.4, 8), (0.5, 0.6, 9)];
        assert!(!radial(&fan, &[ring]), "a ring");
        let mut back = fan;
        back[4].0 = 0.3;
        assert!(!radial(&back, &[]), "a side that turns back");
        let mut twice = fan;
        twice[3].2 = 0;
        assert!(!radial(&twice, &[]), "the apex met twice");
        assert!(!radial(&fan[1..7], &[]), "no apex");
    }

    /// **In the cone's development a node's box is its sector**
    /// ([`super::Side::meets`]): the side is the straight segment between
    /// its ends' developed points, and the box the image of the node's
    /// chart rectangle. Held to the side sampled along its length and read
    /// back to the chart, over a lattice about it: a node whose rectangle
    /// holds a sample is not laid, and one not laid has a sample in its
    /// rectangle grown by a thousandth: the samples are `1.2·10⁻⁵` apart
    /// along the side, so a rectangle the side only clips at a corner can
    /// hold none of them, by under `6·10⁻⁶` against a half-height of
    /// `7.5·10⁻³`. The chart's own chord between the
    /// same ends is a different line (the developed side bows toward the
    /// apex), and a node between the two is read against the developed one.
    #[test]
    fn in_the_development_a_nodes_box_is_its_sector() {
        let (sin_alpha, nappe) = (0.5f64.sin(), 1.0);
        let plane = super::CdtPlane::Development {
            sin_alpha,
            nappe,
            apex: 0.0,
            stretch: 1.0,
        };
        let (a, b) = ((0.2, 1.0, 0u32), (2.6, 1.4, 1u32));
        let side = super::Side::of(plane, a, b, &HashSet::new());
        let (pa, pb) = (
            super::cdt_point(plane, a.0, a.1, false),
            super::cdt_point(plane, b.0, b.1, false),
        );
        const SAMPLES: usize = 200_000;
        #[allow(clippy::cast_precision_loss)]
        let samples: Vec<(f64, f64)> = (0..=SAMPLES)
            .map(|k| k as f64 / SAMPLES as f64)
            .map(|t| (pa.x + t * (pb.x - pa.x), pa.y + t * (pb.y - pa.y)))
            .map(|(x, y)| (x.atan2(y) / sin_alpha, x.hypot(y)))
            .collect();
        assert!(samples.is_sorted_by(|p, q| p.0 <= q.0));
        // A quarter of a step, whatever the lane ships: the row is about
        // which plane the box is read in.
        let c = 0.25;
        let step = (0.11, 0.03);
        let holds = |n: &Node, grow: f64| {
            let half = (c * step.0 * grow, c * step.1 * grow);
            // The samples run in order of `u`: those a step either side of the
            // rectangle hold every one in it.
            let from = samples.partition_point(|&(u, _)| u < n.u - step.0);
            samples[from..]
                .iter()
                .take_while(|&&(u, _)| u <= n.u + step.0)
                .any(|&(u, v)| (u - n.u).abs() <= half.0 && (v - n.v).abs() <= half.1)
        };
        let (mut met, mut bowed) = (0, 0);
        for j in 0..40 {
            for i in 0..30 {
                let n = Node {
                    u: 0.0 + f64::from(i) * step.0,
                    v: 0.8 + f64::from(j) * step.1 * 0.7,
                    step,
                    on_crease: false,
                };
                let meets = side.meets(&n, c);
                assert!(
                    !holds(&n, 1.0) || meets,
                    "the node ({}, {}) holds a point of the developed side and is laid",
                    n.u,
                    n.v
                );
                assert!(
                    !meets || holds(&n, 1.001),
                    "the node ({}, {}) is not laid and holds no point of the developed side",
                    n.u,
                    n.v
                );
                met += usize::from(meets);
                let chart = clipped((n.u, n.v), (c * step.0, c * step.1), (a.0, a.1), (b.0, b.1));
                bowed += usize::from(chart != meets);
            }
        }
        assert!(
            met > 10,
            "the side passes through the lattice ({met} nodes)"
        );
        assert!(
            bowed > 0,
            "some node tells the developed side from the chart's chord, so the row holds which \
             one is read"
        );
    }

    /// The `y`-poled unit ball united with the box over `x ∈ (0.5, 3)`,
    /// `z ∈ (0, 2)`: at `δ = 0.04` the section circle meets the equator
    /// at azimuth `π/3`, a lattice column of the sphere face, and a node
    /// of an unconditioned lattice lies `3·10⁻¹⁶` from the loop's vertex
    /// there
    /// (`work/tesslane/a-lattice-point-within-rounding-of-a-trim-chord-point-cuts-a-triangle-of-no-area.md`).
    fn ball_under_a_box_face() -> topo::AtRestBody<f64> {
        use geom_core::{Tol, Vec3};
        let tol = Tol::witness();
        let finished = sweep::test_support::finished;
        let ball = sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol);
        let brick = sweep::test_support::brick::<f64>((0.5, 3.0), (-2.0, 2.0), (0.0, 2.0), tol);
        topo::boolean::union(
            &finished("the box", brick, tol),
            &finished("the ball", ball, tol),
            tol,
        )
        .expect("the pair unions")
        .body()
        .expect("a body")
        .body
        .clone()
    }

    /// What the lane answers on each face of `body` it takes, at `delta`
    /// and the clearance `clearance`: the chord pass and the face's domain
    /// as `tessellate` hands them over, the lane called as it calls it.
    fn lane_answers(
        body: &topo::Body<f64>,
        delta: f64,
        clearance: f64,
    ) -> Vec<(FaceKey, Result<usize, TessellateError>)> {
        lane_answers_on(
            body,
            crate::tessellate::Routes::witness(body),
            delta,
            clearance,
        )
        .into_iter()
        .map(|(fk, answer)| (fk, answer.map(|triangles| triangles.len())))
        .collect()
    }

    /// **Each way the clearance's means keeps a line, read on `verdict`
    /// alone** (`crates/mesh/README.md` `[mesh.sizing]`, the clearance
    /// bullet). On the one-rim cell's division and edges, a side of a
    /// hand-laid polygon against a line at `u = 1`, a rim of the face
    /// carrying it: a side whose edge runs across the line keeps it
    /// (`Crosses`); a side whose edge meets no carrier keeps it
    /// (`MeetsNoCarrier`); a side beside the line whose edge meets the
    /// carrier keeps it with no fold of its point and the line (`NoFold`);
    /// with that fold the point is declined where the run can do without
    /// it (`Declines`) and kept where the bound forbids (`BoundForbids`).
    ///
    /// *Breaks if* any one of the four conditions is dropped from the
    /// verdict.
    #[test]
    fn the_means_keeps_a_line_in_each_way_it_names() {
        use super::{Corner, DeclineRead, TrimPolygon, Verdict, verdict};
        use crate::tessellate::PatchVertex;
        use std::collections::HashMap;
        let body = crate::division::tests::torus_less(0.1, 0.85, -2.0);
        let routes = crate::tessellate::Routes::witness(&body);
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let (_, division) = crate::chords::tests::witness_chords(
            &body,
            1e9,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let (fk, d) = body
            .faces()
            .find_map(|(fk, _)| division.face(fk).map(|d| (fk, d)))
            .expect("a face of a run");
        let rim = *d.carried.keys().next().expect("a rim of the face");
        let (r0, r1) = crate::chords::edge_ends(&body, rim).unwrap();
        let touches = |e: topo::EdgeKey| {
            let (a, b) = crate::chords::edge_ends(&body, e).unwrap();
            [a, b].iter().any(|v| *v == r0 || *v == r1)
        };
        let meeting = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| e != rim && touches(e))
            .expect("an edge meeting the rim");
        let apart = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| e != rim && !touches(e))
            .expect("an edge meeting no end of the rim");
        let u = 1.0;
        let read = |edge: topo::EdgeKey, span: (f64, f64), fold: bool, declinable: bool| {
            let polygon = TrimPolygon {
                points: vec![(span.0, 0.0, 100), (span.1, 0.0, 101)],
                edges: vec![edge, edge],
                ends: vec![2],
            };
            let corner = |id: u32, uv: [f64; 2]| Corner {
                id: PatchVertex::Shared(id),
                uv,
            };
            let folded = if fold {
                vec![[
                    corner(100, [span.0, 0.0]),
                    corner(7, [u, 0.3]),
                    corner(8, [u + 0.2, 0.1]),
                ]]
            } else {
                Vec::new()
            };
            verdict(
                &DeclineRead {
                    body: &body,
                    fk,
                    division: d,
                    window: (0.0, 2.0),
                    polygon: &polygon,
                    lattice: &[],
                    met: &[],
                    folded: &folded,
                },
                0,
                edge,
                u,
                &[rim],
                declinable,
            )
            .unwrap()
        };
        let beside = (u + 0.5, u + 0.7);
        assert_eq!(
            read(meeting, (u - 0.5, u + 0.5), true, true),
            Verdict::Crosses
        );
        assert_eq!(read(apart, beside, true, true), Verdict::MeetsNoCarrier);
        assert_eq!(read(meeting, beside, false, true), Verdict::NoFold);
        assert_eq!(read(meeting, beside, true, true), Verdict::Declines);
        assert_eq!(read(meeting, beside, true, false), Verdict::BoundForbids);
    }

    /// **What the lane answers on each face of a run, on its first
    /// meshing** (`Means::Read`, every division point laid): the division
    /// points it declines, none where it places a patch, or its refusal.
    #[allow(clippy::type_complexity)]
    pub(crate) fn first_answers(
        body: &topo::Body<f64>,
        delta: f64,
    ) -> Vec<(
        FaceKey,
        Result<Vec<crate::division::DivisionPoint>, TessellateError>,
    )> {
        use std::collections::HashMap;
        let witness = geom_core::Tol::witness();
        let routes = crate::tessellate::Routes::witness(body);
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let (chords, division): (ChordPass, _) = crate::chords::tests::witness_chords(
            body,
            delta,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let tol = crate::sizing::SizingTols {
            delta,
            eps: crate::sizing::Eps::at(witness),
            band: geom_core::Band::linear(witness).unwrap(),
        };
        body.faces()
            .filter_map(|(fk, _)| {
                let d = division.face(fk)?;
                let surface = body.face_surface(fk).unwrap();
                let lift = super::face_domain(body, fk, tol.band).unwrap();
                let answer = super::tessellate_trimmed(
                    body,
                    fk,
                    surface,
                    &chords,
                    &positions,
                    &tol,
                    &bounds,
                    &lift,
                    super::BOUNDARY_CLEARANCE,
                    Some((d, super::Means::Read)),
                );
                Some((
                    fk,
                    answer.map(|laid| match laid {
                        super::Laid::Declines(points) => points,
                        super::Laid::Patch(_) => Vec::new(),
                    }),
                ))
            })
            .collect()
    }

    /// [`lane_answers`] on the faces `routes` hands the lane, each answer
    /// its triangles' corners.
    #[allow(clippy::type_complexity)]
    fn lane_answers_on(
        body: &topo::Body<f64>,
        routes: crate::tessellate::Routes,
        delta: f64,
        clearance: f64,
    ) -> Vec<(
        FaceKey,
        Result<Vec<[geom_core::Point3<f64>; 3]>, TessellateError>,
    )> {
        use std::collections::HashMap;
        let witness = geom_core::Tol::witness();
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let (chords, division): (ChordPass, _) = crate::chords::tests::witness_chords(
            body,
            delta,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let tol = crate::sizing::SizingTols {
            delta,
            eps: crate::sizing::Eps::at(witness),
            band: geom_core::Band::linear(witness).unwrap(),
        };
        body.faces()
            .filter_map(|(fk, _)| {
                let surface = body.face_surface(fk).unwrap();
                (routes.lane(fk).unwrap() == Some(crate::tessellate::Lane::Trimmed)).then(|| {
                    let lift = super::face_domain(body, fk, tol.band).unwrap();
                    let answer = super::tessellate_trimmed(
                        body,
                        fk,
                        surface,
                        &chords,
                        &positions,
                        &tol,
                        &bounds,
                        &lift,
                        clearance,
                        division.face(fk).map(|d| (d, super::Means::Unread)),
                    );
                    (
                        fk,
                        answer.map(|laid| {
                            let super::Laid::Patch(patch) = laid else {
                                unreachable!("a face that reads no means declines nothing")
                            };
                            patch
                                .triangles
                                .iter()
                                .map(|t| t.map(|c| c.position(&positions, &patch.interior)))
                                .collect()
                        }),
                    )
                })
            })
            .collect()
    }

    /// **The clearance is what keeps a node off the boundary, and the
    /// lane refuses a triangle f64 cannot wind as soon as it holds one.**
    /// The ball under a box face at `δ = 0.0185`: at the shipped clearance
    /// the lane meshes its sphere face. Handed a clearance of zero, a
    /// node is kept off a side only where it lies on it exactly, the node
    /// within rounding of the loop's vertex is laid, and the triangle
    /// between the two has a height far inside its allowance: the lane
    /// answers `UnresolvedWinding` itself, naming that height, and does
    /// not read the noise as a fold to cure or as outward.
    ///
    /// The witness is a fixed one found by a scan, not written down: a
    /// node within rounding of a loop vertex, and not on it (on it, the
    /// node enters at an existing vertex and refuses `Triangulation`), on
    /// a lattice the trim box itself sizes, so moving the box to place the
    /// vertex moves the lattice too. The scan: the box face at `x ∈ {−0.25,
    /// 0.25, 0.3, 0.5, 0.6, 0.75}`, the ball poled `y` and `z`, `δ` from
    /// 0.02 to 0.1 in steps of 5e-4. One cell refused at clearance zero:
    /// `x = 0.5`, poled `y`, `δ = 0.037`. A change to the lattice or the
    /// chord schedule can lose it; then re-run that scan.
    #[test]
    fn a_lattice_laid_without_clearance_cuts_a_triangle_the_lane_refuses() {
        const DELTA: f64 = 0.0185;
        let body = ball_under_a_box_face();
        let shipped = lane_answers(&body, DELTA, super::BOUNDARY_CLEARANCE);
        assert!(
            !shipped.is_empty() && shipped.iter().all(|(_, answer)| answer.is_ok()),
            "at the shipped clearance every face the lane takes meshes: {shipped:?}"
        );
        let bare = lane_answers(&body, DELTA, 0.0);
        let unresolved: Vec<_> = bare
            .iter()
            .filter_map(|(_, answer)| match answer {
                Err(TessellateError::UnresolvedWinding { unresolved, .. }) => Some(**unresolved),
                _ => None,
            })
            .collect();
        assert!(
            !unresolved.is_empty()
                && unresolved
                    .iter()
                    .all(|u| u.height < 0.5 * u.allowance && u.allowance > 0.0),
            "clearance zero: the sphere face refuses on a triangle under half its \
             allowance high, got {bare:?}"
        );
    }

    /// **A sound triangle on a tube thinner than its sag does not read
    /// folded.** The torus of radii 10 and 0.05 revolved from a two-arc
    /// circle (`review_m2_pr6_errors`'s `extreme_torus`), each half-tube
    /// face handed to this lane: at every δ below the chords sag past the
    /// tube, so a lattice triangle's flat centroid lies past the core
    /// circle and a read at its foot on the carrier answers the far side
    /// of the tube. Read at its corners, both faces mesh at the pinned
    /// count, every triangle facing its face at each corner past
    /// the rounding of its normal. That the meshes are closed is the
    /// public-door row's (`sweep`'s `a_thin_tube_cut_by_a_brick_meshes`),
    /// which meshes the tube cut by a brick through `tessellate`.
    #[test]
    fn a_tube_thinner_than_its_sag_meshes_on_the_chart_lane() {
        use geom_core::{Point2, Tol, Vec2};
        let tol = Tol::witness();
        let circle = profile::test_support::bulge_loop(vec![
            (Point2::new(10.0, -0.05), 1.0),
            (Point2::new(10.0, 0.05), 1.0),
        ]);
        let profile = profile::Profile::new(profile::SketchPlane::xy(), vec![circle])
            .validate(tol)
            .unwrap();
        let axis = sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let body = sweep::revolve(&profile, axis, sweep::Revolution::Full, tol)
            .unwrap()
            .body
            .into_body();
        let tori: Vec<FaceKey> = body
            .faces()
            .map(|(fk, _)| fk)
            .filter(|&fk| matches!(body.face_surface(fk), Ok(geom::Surface::Torus { .. })))
            .collect();
        assert_eq!(tori.len(), 2, "two half-tube faces");
        for (delta, count) in [
            (3.0, 64),
            (1.4, 72),
            (0.7, 104),
            (0.35, 144),
            (0.18, 200),
            (0.09, 280),
        ] {
            let routes = crate::tessellate::Routes::witness(&body);
            let answers = lane_answers_on(&body, routes, delta, super::BOUNDARY_CLEARANCE);
            assert_eq!(answers.len(), 2, "δ {delta}: the lane takes both faces");
            for (fk, answer) in answers {
                let triangles = answer.unwrap_or_else(|e| panic!("δ {delta}, face {fk:?}: {e:?}"));
                assert_eq!(
                    triangles.len(),
                    count,
                    "δ {delta}, face {fk:?}: the pinned count"
                );
                let surface = body.face_surface(fk).unwrap();
                let sense = body.get_face(fk).unwrap().sense;
                for tri in triangles {
                    let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                    let bound = crate::validate::normal_bound(tri);
                    for c in tri {
                        let dot =
                            normal.dot(geom_brep::implicit_outward_normal(surface, sense, c).vec());
                        assert!(
                            dot > bound,
                            "δ {delta}, face {fk:?}, triangle {tri:?}: dot {dot:e} at {c:?}"
                        );
                    }
                }
            }
        }
    }

    /// Twelve distinct edge keys (a brick's), for rows that check which
    /// edge a refusal names.
    /// **On a face of a run the clearance box reads the division's step**
    /// (`lattice_columns`), not the tightest gap between its columns. On
    /// the quarter-tube torus less the box over `y > 0.3r` at 0.8798 (the
    /// fork's cells split on the inner equator, which took a fold round
    /// each with the box read from the tightest gap), each face's tightest
    /// gap is under the step, and each node's box reads the step.
    #[test]
    fn a_run_faces_clearance_box_reads_the_divisions_step() {
        let body = crate::division::tests::quarter_torus_less(0.05, 0.8798, 0.015);
        let routes = crate::tessellate::Routes::witness(&body);
        let mut positions = Vec::new();
        let mut vids = std::collections::HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let (_, division) = crate::chords::tests::witness_chords(
            &body,
            1e9,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let mut tighter = 0;
        for (fk, _) in body.faces() {
            let Some(d) = division.face(fk) else { continue };
            let surface = body.face_surface(fk).unwrap();
            let row = crate::chart_table::AnalyticRow::of(&body, fk, surface).unwrap();
            let lift = super::face_domain(&body, fk, routes.band()).unwrap();
            let us: Vec<f64> = super::every_loop(&lift)
                .flat_map(|l| {
                    (0..l.rows().len()).flat_map(move |i| {
                        let (a, b) = super::row_ends(l, i);
                        [a.x, b.x]
                    })
                })
                .collect();
            let window = us
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &u| {
                    (lo.min(u), hi.max(u))
                });
            let (hu, _) = super::arm_steps(&row, 1e9);
            let empty = super::TrimPolygon::new((Vec::new(), Vec::new()));
            let (columns, step) =
                super::lattice_columns(&row, &empty, window, Some((d, fk)), hu).unwrap();
            assert_eq!(step, d.step, "{fk:?}: the box reads the division's step");
            let tightest = std::iter::once(window.0)
                .chain(columns.iter().copied())
                .chain(std::iter::once(window.1))
                .collect::<Vec<_>>()
                .windows(2)
                .map(|w| w[1] - w[0])
                .fold(f64::INFINITY, f64::min);
            if tightest < 0.5 * step {
                tighter += 1;
            }
            let nodes = super::lattice_candidates(&columns, step, (0.0, 1.0), &[0.5]);
            assert!(
                nodes.iter().all(|n| n.step.0 == d.step),
                "{fk:?}: each node's box"
            );
        }
        assert!(
            tighter > 0,
            "a face whose tightest gap is under half the step"
        );
    }

    pub(super) fn twelve_edge_keys() -> Vec<topo::EdgeKey> {
        let brick: topo::Body<f64> = sweep::test_support::brick(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            geom_core::Tol::witness(),
        );
        brick.edges().map(|(k, _)| k).collect()
    }

    /// **`singular_row_shape` refuses each shape it names, at the edge
    /// that shows it.** Unit rows on the trim polygon: no body of the
    /// suite reaches these (the kernel's balls meet their poles at
    /// loop vertices), so the polygons are written out.
    #[test]
    fn the_sphere_shapes_refuse_by_cause_at_their_edge() {
        use crate::types::SphereTrimCause;
        let half_pi = core::f64::consts::FRAC_PI_2;
        let fk = FaceKey::default();
        let keys = twelve_edge_keys();
        #[allow(clippy::cast_possible_truncation)]
        let e = |i: u64| keys[i as usize];
        let cause = |poly: &[(f64, f64, u32)]| {
            let edges: Vec<_> = (0..poly.len() as u64).map(e).collect();
            let poles = [
                SingularPoint {
                    point: geom_core::Point3::new(0.0, 0.0, 1.0),
                    v: half_pi,
                    end: crate::chart_table::RowEnd::Top,
                },
                SingularPoint {
                    point: geom_core::Point3::new(0.0, 0.0, -1.0),
                    v: -half_pi,
                    end: crate::chart_table::RowEnd::Bottom,
                },
            ];
            let trim = super::TrimPolygon::new((poly.to_vec(), edges));
            match super::singular_row_shape(fk, &poles, &HashSet::new(), &trim) {
                Err(TessellateError::SphereTrimShape { edge, cause, .. }) => Some((edge, cause)),
                Ok(()) => None,
                Err(other) => panic!("not a shape refusal: {other:?}"),
            }
        };
        let square = [(0.0, 0.0, 1), (1.0, 0.0, 2), (1.0, 1.0, 3), (0.0, 1.0, 4)];
        assert_eq!(cause(&square), None, "a plain quad is the arm's");
        let past = [
            (0.0, 0.0, 1),
            (1.0, 0.0, 2),
            (1.0, half_pi + 1e-6, 3),
            (0.0, 1.0, 4),
        ];
        assert_eq!(cause(&past), Some((e(2), SphereTrimCause::PastPole)));
        let tau = core::f64::consts::TAU;
        let seam = [(0.0, 0.0, 1), (tau, 0.0, 1), (tau, 1.0, 2), (0.0, 1.0, 2)];
        assert_eq!(
            cause(&seam),
            None,
            "a band whose loop walks its seam both ways is the arm's"
        );
    }

    /// **A horn's rows guard its cusp at both copies**: the rows
    /// `AnalyticRow::new` builds for a horn are its cusp at `v = π` and at
    /// `v = −π`, so a point past either refuses `PastPole` and one on
    /// either row is admitted.
    #[test]
    fn a_horns_rows_guard_its_cusp_at_both_copies() {
        use crate::types::SphereTrimCause;
        let pi = core::f64::consts::PI;
        let horn = geom::Surface::Spindle {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            sheet: geom::SpindleSheet::fixture(1.0, 1.0, geom_core::Tol::witness()),
        };
        let row = crate::chart_table::AnalyticRow::new(&horn, f64::NAN).unwrap();
        let keys = twelve_edge_keys();
        let cause = |v: f64| {
            let poly = [(0.0, 0.0, 1), (1.0, 0.0, 2), (1.0, v, 3), (0.0, v / 2.0, 4)];
            let trim = super::TrimPolygon::new((poly.to_vec(), keys[..4].to_vec()));
            match super::singular_row_shape(
                FaceKey::default(),
                row.singular_points(),
                &HashSet::new(),
                &trim,
            ) {
                Err(TessellateError::SphereTrimShape { edge, cause, .. }) => Some((edge, cause)),
                Ok(()) => None,
                Err(other) => panic!("not a shape refusal: {other:?}"),
            }
        };
        for v in [pi, -pi] {
            assert_eq!(cause(v), None, "a point on the cusp's row at {v}");
            let past = v + v.signum() * 1e-6;
            assert_eq!(
                cause(past),
                Some((keys[2], SphereTrimCause::PastPole)),
                "a point past the cusp's row at {v}"
            );
        }
    }

    /// **`cdt_point` floors before it scales, and agrees with
    /// `ids_at_two_uvs` about which points are one.** At a metric above
    /// one (`v` grows) and below one (`u` grows): a sub-floor coordinate
    /// of either sign enters as `+0.0` on either axis, a legal value on
    /// the growing axis is multiplied exactly, the other axis passes
    /// bit-identical, and two chart points are equal after `cdt_point`
    /// exactly when [`crate::cdt::ids_at_two_uvs`] reads them as one
    /// location.
    #[test]
    fn cdt_point_floors_then_scales_the_growing_axis() {
        use core::f64::consts::TAU;
        use geom::Surface;
        use geom_core::{Band, Point3, Tol, Vec3};
        use spade::MIN_ALLOWED_VALUE as FLOOR;
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let row = crate::chart_table::ChartRow::Analytic(
            crate::chart_table::AnalyticRow::new(&sphere, 1.0).unwrap(),
        );
        let tol = crate::sizing::SizingTols {
            delta: 1e-2,
            eps: crate::sizing::Eps::at(Tol::witness()),
            band: Band::linear(Tol::witness()).unwrap(),
        };
        let dust = 4.838_220_930_617_058e-49;
        for k in [4.0, 0.25] {
            let face = super::TrimmedFace {
                fk: FaceKey::default(),
                sense: geom_brep::FaceSense::ALONG,
                orientation: Some(PolygonOrientation::of_face(geom_brep::FaceSense::ALONG)),
                metric: k,
                surface: &sphere,
                row: &row,
                singular: &HashSet::new(),
                polygon: &super::TrimPolygon::of_loops(&[], &[]),
                creases: None,
                shared: &[],
                tol: &tol,
                runs: &[],
                clearance: super::BOUNDARY_CLEARANCE,
                opens_in_rulings: false,
            };
            let bits = |p: SpadePoint<f64>| (p.x.to_bits(), p.y.to_bits());
            for c in [dust, -dust] {
                assert_eq!(
                    bits(face.cdt_point(c, 0.5)).0,
                    0.0f64.to_bits(),
                    "k = {k}: u = {c:e} enters as +0.0"
                );
                assert_eq!(
                    bits(face.cdt_point(0.5, c)).1,
                    0.0f64.to_bits(),
                    "k = {k}: v = {c:e} enters as +0.0"
                );
            }
            let p = face.cdt_point(FLOOR, FLOOR);
            let (grown, kept) = if k > 1.0 { (p.y, p.x) } else { (p.x, p.y) };
            assert_eq!(
                grown.to_bits(),
                (FLOOR * k.max(1.0 / k)).to_bits(),
                "k = {k}: the growing axis is multiplied exactly"
            );
            assert_eq!(
                kept.to_bits(),
                FLOOR.to_bits(),
                "k = {k}: the other axis passes bit-identical"
            );
            let pairs = [
                ((dust, 0.5), (0.0, 0.5)),
                ((0.5, -dust), (0.5, dust)),
                ((-0.0, 0.5), (0.0, 0.5)),
                ((FLOOR, 0.5), (0.0, 0.5)),
                ((0.5, FLOOR), (0.5, 0.0)),
                ((TAU, 0.5), (TAU.next_up(), 0.5)),
                ((0.3, 0.2), (0.3, 0.2)),
            ];
            for ((au, av), (bu, bv)) in pairs {
                let one_vertex = face.cdt_point(au, av) == face.cdt_point(bu, bv);
                let one_location =
                    crate::cdt::ids_at_two_uvs([(au, av, 7), (bu, bv, 7)]).is_empty();
                assert_eq!(
                    one_vertex, one_location,
                    "k = {k}: ({au:e}, {av:e}) and ({bu:e}, {bv:e}) — the CDT and \
                     ids_at_two_uvs must agree about whether they are one point"
                );
            }
        }
    }

    /// The cone row's development (`developed`).
    mod development_tests {
        use std::collections::HashSet;

        use geom::Surface;
        use geom_brep::PolygonOrientation;
        use geom_core::predicate::Band;
        use geom_core::{Point3, Tol, Vec3};
        use topo::FaceKey;

        use super::super::{CdtPlane, TrimmedFace, cdt_point, developed, significant};
        use crate::chart_table::{ChartRow, RowEnd, SingularPoint};
        use crate::types::{SphereTrimCause, TessellateError};

        fn cone(half_angle: f64) -> Surface<f64> {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom::ConeSlope::fixture_half_angle(half_angle),
            ))
        }

        /// **Which points are one CDT vertex in the development**
        /// (`TrimmedFace::insert_points`, condition 1 of the cone's map): on a
        /// face whose loop keeps the apex at two azimuths,
        ///
        /// - the two apex copies are one CDT point, and the face's plane is the
        ///   development;
        /// - every point of one chart column is an exact multiple of one
        ///   direction (each product is exact, `fma` reads no remainder), so
        ///   any two of them and the apex are collinear to spade's exact
        ///   predicate, and no triangle lies along a ruling;
        /// - a polygon point off the apex that would land on the apex's CDT
        ///   point (its development under spade's floor) is found before the
        ///   first attempt (`developed_runs`), where the face refuses typed
        ///   rather than merge two mesh vertices the chart keeps apart;
        /// - a lattice node there is not laid (`lay`: the apex is a point of
        ///   the polygon, and the node's sector holds it), and a point of the
        ///   mesher's entering at an existing vertex refuses: nothing is
        ///   merged.
        ///
        /// **The exactness cut is pinned here alone.** `developed` returning
        /// the plain `r·sin θ, r·cos θ` reds this row and no mesh row: the
        /// rounding it would leave makes three points of a ruling a sliver
        /// of about `1e-16` only where the triangulation is forced to join
        /// them (a ruling side chorded into several chords, a grid point on
        /// a ruling side), and no fixture here makes one.
        #[test]
        fn the_development_keeps_apex_copies_one_and_mesh_vertices_apart() {
            let surface = cone(0.3);
            let row =
                ChartRow::Analytic(crate::chart_table::AnalyticRow::new(&surface, 1.0).unwrap());
            let tol = crate::sizing::SizingTols {
                delta: 1e-2,
                eps: crate::sizing::Eps::at(Tol::witness()),
                band: Band::linear(Tol::witness()).unwrap(),
            };
            let singular: HashSet<u32> = [1].into_iter().collect();
            let face = |polygon| TrimmedFace {
                fk: FaceKey::default(),
                sense: geom_brep::FaceSense::ALONG,
                orientation: Some(PolygonOrientation::of_face(geom_brep::FaceSense::ALONG)),
                metric: 1.0,
                surface: &surface,
                row: &row,
                singular: &singular,
                polygon,
                creases: None,
                shared: &[],
                tol: &tol,
                runs: &[],
                clearance: super::super::BOUNDARY_CLEARANCE,
                opens_in_rulings: false,
            };
            let wedge = super::super::TrimPolygon::of_loops(
                &[(0.2, 0.0, 1), (0.9, 0.0, 1), (0.9, 1.0, 3), (0.2, 1.0, 2)],
                &[],
            );
            let wedge = face(&wedge);
            let plane = wedge.plane();
            assert!(
                matches!(plane, CdtPlane::Development { nappe, .. } if nappe == 1.0),
                "a cone face on the v > 0 nappe triangulates in its development: {plane:?}"
            );
            assert_eq!(
                cdt_point(plane, 0.2, 0.0, true),
                cdt_point(plane, 0.9, 0.0, true),
                "the apex copies are one CDT point"
            );
            let s = 0.3f64.sin();
            for u in [0.2, 0.55, 0.9] {
                let (sin, cos) = <f64 as geom_core::Real>::sin_cos(s * u);
                let (dx, dy) = (significant(sin, 26), significant(cos, 26));
                for v in [1e-3, 0.37, 1.0, 9.1e2] {
                    let r = significant(v, 27);
                    let (x, y) = developed(s, 1.0, u, v);
                    assert!(
                        r.mul_add(dx, -x) == 0.0 && r.mul_add(dy, -y) == 0.0,
                        "u = {u}, v = {v}: the developed point is an exact multiple of its column's \
                     direction"
                    );
                }
            }
            let step = (0.1, 0.1);
            let nodes = [(0.5, 0.0), (0.5, 0.5)].map(|(u, v)| super::super::Node {
                u,
                v,
                step,
                on_crease: false,
            });
            assert_eq!(
                wedge.lay(&nodes, false).0,
                [(0.5, 0.5)],
                "a node on the apex row is not laid: its sector holds the apex"
            );
            let at = wedge
                .insert_points(&[(0.5, 0.5)])
                .expect("the wedge's points enter the CDT");
            assert_eq!(
                at.meta.len(),
                3 + 1,
                "the apex and the two polygon points off it, and the one node off the apex"
            );
            assert!(
                matches!(
                    wedge.insert_points(&[(0.5, 0.0), (0.5, 0.5)]),
                    Err(TessellateError::Triangulation { .. })
                ),
                "a point of the mesher's at the apex's CDT point refuses: it is not merged"
            );
            let crushed = super::super::TrimPolygon::of_loops(
                &[
                    (0.2, 0.0, 1),
                    (0.5, 1e-60, 4),
                    (0.9, 0.0, 1),
                    (0.9, 1.0, 3),
                    (0.2, 1.0, 2),
                ],
                &[],
            );
            let crushed = face(&crushed);
            let no_line = |_: usize| false;
            assert_eq!(
                super::super::developed_runs(crushed.plane(), crushed.polygon, &singular, &no_line),
                Err(1),
                "a polygon point off the apex whose development lands on the apex's CDT point \
                 merges two mesh vertices; the face refuses there"
            );
            assert_eq!(
                super::super::developed_runs(wedge.plane(), wedge.polygon, &singular, &no_line),
                Ok(Vec::new()),
                "the apex copies alone share a point"
            );
        }

        /// **A run is read from the polygon's own order**
        /// ([`super::super::developed_runs`]). On a cone of half-angle 0.3,
        /// `(u, 1)` and `(u, 1 + 2⁻⁴⁰)` develop to one point (the slant
        /// radius is cut to 27 bits). Polygon points there are a run when
        /// they are consecutive on one loop along sides a line carries, with
        /// a neighbour reached along one too; the run is anchored by the
        /// first such neighbour. Every other merge refuses at its second
        /// point: a point merged with the apex, points of two sides or of
        /// two loops, a side wholly within the cut, points out of order
        /// along the ruling, one mesh vertex twice, sides no line carries,
        /// and a run whose two neighbours are one CDT point.
        #[test]
        fn a_run_is_read_from_the_polygons_order() {
            use super::super::{Anchor, Run, TrimPolygon, developed_runs};
            let plane = CdtPlane::Development {
                sin_alpha: 0.3f64.sin(),
                nappe: 1.0,
                apex: 0.0,
                stretch: 1.0,
            };
            let e = (0.5f64).powi(40);
            assert_eq!(
                cdt_point(plane, 0.2, 1.0, false),
                cdt_point(plane, 0.2, 1.0 + 2.0 * e, false),
                "the two radii are one after the cut"
            );
            let apex: HashSet<u32> = [9].into_iter().collect();
            let runs =
                |outer: &[(f64, f64, u32)], rings: &[&[(f64, f64, u32)]], lines: &[usize]| {
                    developed_runs(plane, &TrimPolygon::of_loops(outer, rings), &apex, &|i| {
                        lines.contains(&i)
                    })
                };
            let run = |members: &[usize], anchor| Run {
                members: members.to_vec(),
                anchor,
            };
            // A wall's quad, its ruling at u = 0.2 walked upward.
            let mid = [
                (0.2, 0.5, 1),
                (0.2, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.2, 1.5, 4),
                (0.9, 1.5, 5),
                (0.9, 0.5, 6),
            ];
            assert_eq!(
                runs(&mid, &[], &[0, 1, 2]),
                Ok(vec![run(&[1, 2], Anchor::Before)]),
                "two points inside a ruling side: anchored by the first neighbour"
            );
            let three = [
                (0.2, 0.5, 1),
                (0.2, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.2, 1.0 + 2.0 * e, 7),
                (0.2, 1.5, 4),
                (0.9, 1.5, 5),
                (0.9, 0.5, 6),
            ];
            assert_eq!(
                runs(&three, &[], &[0, 1, 2, 3]),
                Ok(vec![run(&[1, 2, 3], Anchor::Before)]),
                "a run of three"
            );
            let wrapped = [
                (0.2, 1.0 + e, 3),
                (0.2, 1.5, 4),
                (0.9, 1.5, 5),
                (0.9, 0.5, 6),
                (0.2, 0.5, 1),
                (0.2, 1.0, 2),
            ];
            assert_eq!(
                runs(&wrapped, &[], &[4, 5, 0]),
                Ok(vec![run(&[5, 0], Anchor::Before)]),
                "a run across the polygon's first point, in walk order"
            );
            // The ruling's lower end is the corner the rim arrives at.
            let corner_first = [
                (0.9, 1.0, 6),
                (0.2, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.2, 1.5, 4),
                (0.9, 1.5, 5),
            ];
            assert_eq!(
                runs(&corner_first, &[], &[1, 2]),
                Ok(vec![run(&[1, 2], Anchor::After)]),
                "a run starting at a corner: anchored by the neighbour after it"
            );
            let corner_last = [
                (0.2, 0.5, 1),
                (0.2, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.9, 1.0, 5),
                (0.9, 0.5, 6),
            ];
            assert_eq!(
                runs(&corner_last, &[], &[0, 1]),
                Ok(vec![run(&[1, 2], Anchor::Before)]),
                "a run ending at a corner"
            );
            let from_the_apex = [
                (0.2, 0.0, 9),
                (0.2, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.9, 1.0, 5),
            ];
            assert_eq!(
                runs(&from_the_apex, &[], &[0, 1]),
                Ok(vec![run(&[1, 2], Anchor::Before)]),
                "the apex is a neighbour like another: the side from it is a ruling"
            );

            let with_the_apex = [(0.5, 0.0, 9), (0.2, 1e-60, 2), (0.2, 1.0, 3), (0.9, 1.0, 5)];
            assert_eq!(
                runs(&with_the_apex, &[], &[0, 1]),
                Err(1),
                "a point merged with the apex is no run, though consecutive and on a ruling"
            );
            let two_sides = [
                (0.2, 1.0, 1),
                (0.9, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.9, 2.0, 4),
                (0.5, 2.0, 5),
            ];
            assert_eq!(
                runs(&two_sides, &[], &[0, 1, 2, 3, 4]),
                Err(2),
                "two points that are not consecutive: two sides"
            );
            let ring = [(0.2, 1.0 + e, 7), (0.4, 1.2, 8), (0.3, 1.3, 10)];
            assert_eq!(
                runs(&mid[..2], &[&ring], &[0, 1, 2, 3, 4]).err(),
                Some(2),
                "points of two loops"
            );
            let whole_side = [
                (0.9, 1.0, 6),
                (0.2, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.9, 1.5, 5),
            ];
            assert_eq!(
                runs(&whole_side, &[], &[1]),
                Err(2),
                "a ruling side wholly within the cut: no neighbour is on the ruling"
            );
            let out_of_order = [
                (0.2, 0.5, 1),
                (0.2, 1.0, 2),
                (0.2, 1.0 + 2.0 * e, 7),
                (0.2, 1.0 + e, 3),
                (0.2, 1.5, 4),
                (0.9, 1.5, 5),
                (0.9, 0.5, 6),
            ];
            assert_eq!(
                runs(&out_of_order, &[], &[0, 1, 2, 3]),
                Err(2),
                "points out of order along the ruling"
            );
            let mut twice = mid;
            twice[2].2 = 2;
            assert_eq!(
                runs(&twice, &[], &[0, 1, 2]),
                Err(2),
                "one mesh vertex at two points"
            );
            assert_eq!(
                runs(&mid, &[], &[0, 2]),
                Err(2),
                "a side between the two that no line carries"
            );
            let closed = [(0.2, 1.0, 2), (0.2, 1.0 + e, 3), (0.9, 1.0, 5)];
            assert_eq!(
                runs(&closed[..2], &[], &[0, 1]).err(),
                Some(1),
                "the whole loop at one point"
            );
            let pinched = [
                (0.9, 1.0, 5),
                (0.2, 1.0, 2),
                (0.2, 1.0 + e, 3),
                (0.9, 1.0, 6),
                (0.5, 2.0, 7),
            ];
            assert_eq!(
                runs(&pinched, &[], &[0, 1, 2]).err(),
                Some(2),
                "a run whose two neighbours are one point"
            );
        }

        /// **A CDT triangle at a run's vertex is cut by the run's anchor**
        /// ([`super::super::cut_along_runs`]). Two runs of one ruling side
        /// in a row, `R` then `T`, each anchored by the point before it, at
        /// CDT vertices 1 and 2 beside their neighbour at 0:
        ///
        /// - the triangle on `R`'s anchored side stands on `R`'s first
        ///   point, and the triangle added is `R`'s two points and the third
        ///   corner, in the slots of the neighbour and the run;
        /// - any other triangle at `R`'s vertex stands on its last point and
        ///   adds nothing;
        /// - the triangle of the neighbour, `R` and `T` (three vertices of
        ///   one ruling, which the CDT makes of no three points of one
        ///   column) has `T` anchored by `R`'s own vertex for `R`'s third
        ///   corner, and refuses at `R`'s first point.
        #[test]
        fn a_triangle_at_a_runs_vertex_is_cut_by_its_anchor() {
            use std::collections::HashMap;

            use spade::handles::FixedVertexHandle;

            use super::super::{Corner, Run, TrimPolygon, cut_along_runs, developed_runs};
            use crate::tessellate::PatchVertex;

            let plane = CdtPlane::Development {
                sin_alpha: 0.3f64.sin(),
                nappe: 1.0,
                apex: 0.0,
                stretch: 1.0,
            };
            let e = (0.5f64).powi(40);
            let polygon = TrimPolygon::of_loops(
                &[
                    (0.2, 0.5, 1),
                    (0.2, 1.0, 2),
                    (0.2, 1.0 + e, 3),
                    (0.2, 1.25, 4),
                    (0.2, 1.25 + e, 5),
                    (0.2, 1.5, 6),
                    (0.9, 1.5, 7),
                    (0.9, 0.5, 8),
                ],
                &[],
            );
            let runs = developed_runs(plane, &polygon, &HashSet::new(), &|i| i < 5).unwrap();
            let [r, t] = runs.as_slice() else {
                panic!("two runs, got {runs:?}");
            };
            assert_eq!((&r.members[..], &t.members[..]), (&[1, 2][..], &[3, 4][..]));
            let handles: Vec<FixedVertexHandle> = [0, 1, 1, 2, 2, 3, 4, 5]
                .map(FixedVertexHandle::from_index)
                .to_vec();
            let run_at: HashMap<usize, &Run> = [(1, r), (2, t)].into_iter().collect();
            let cut = |hs: [usize; 3]| {
                let mut corners = hs.map(|h| Corner {
                    #[allow(clippy::cast_possible_truncation)]
                    id: PatchVertex::Shared(100 + h as u32),
                    uv: [0.0; 2],
                });
                let ids = |t: [Corner; 3]| t.map(|c| c.id);
                cut_along_runs(&polygon, &handles, &run_at, hs, &mut corners).map(|between| {
                    (
                        ids(corners),
                        between.into_iter().map(ids).collect::<Vec<_>>(),
                    )
                })
            };
            let s = PatchVertex::Shared;
            assert_eq!(
                cut([0, 1, 5]),
                Ok(([s(100), s(2), s(105)], vec![[s(2), s(3), s(105)]])),
                "on the anchored side: the run's first point, and one triangle added"
            );
            assert_eq!(
                cut([1, 5, 4]),
                Ok(([s(3), s(105), s(104)], vec![])),
                "any other triangle: the run's last point, nothing added"
            );
            assert_eq!(
                cut([0, 1, 2]),
                Err(1),
                "the neighbour and two runs of its ruling in one triangle"
            );
        }

        /// **A split seam's close points are a run on each of its two rays.**
        /// A wall whose outer face is a draft cone, one face a full turn, so
        /// its loop walks the seam ruling twice, once on each bounding ray
        /// of its development. The seam split three times a gap apart at its
        /// middle: the three vertices are one run of three on each ray, the
        /// same mesh vertices in opposite orders, each inside a ruling side.
        /// Split `10⁻⁵` of its length from its start: the split vertex and
        /// the seam's end are a run of two on each ray, at a corner of the
        /// polygon, so one is anchored by the neighbour before it and the
        /// other by the one after.
        ///
        /// **By ε.** A cone of 0.1° and a gap of `10⁻⁶` at the default ε
        /// and `10⁻¹²`. At `10⁻⁶` a split is a split from `10⁻⁵`, three of
        /// which that cone does not merge: the cone is 0.01° and the gap
        /// `10⁻⁵`.
        #[test]
        fn a_split_seams_close_points_are_a_run_on_each_ray() {
            use std::collections::HashMap;

            use geom_core::{Point2, Vec2};
            use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane};
            use sweep::{Revolution, RevolveAxis, revolve};

            use topo::construction::Construct as _;

            use super::super::{Anchor, developed_runs};

            let tol = Tol::witness();
            let band = Band::linear(tol).unwrap();
            let (alpha, gap) = if tol.eps() > geom_core::tolerance::DEFAULT_EPS {
                (0.01f64, 1e-5)
            } else {
                (0.1f64, 1e-6)
            };
            let t = alpha.to_radians().tan();
            let lp = ProfileLoop::polygon(
                [(1.0, 0.0), (2.0 + t, 0.0), (2.0, 1.0), (1.0, 1.0)]
                    .map(|(x, y)| Point2::new(x, y)),
            );
            let profile = Profile::new(SketchPlane::xy(), vec![lp])
                .validate(tol)
                .unwrap();
            let axis = RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            };
            let wall = revolve(&profile, axis, Revolution::Full, tol)
                .unwrap()
                .body
                .into_body();
            let ends = |body: &topo::Body<f64>, ek| {
                let c = body
                    .get_curve_geom(body.get_edge(ek).unwrap().curve)
                    .unwrap()
                    .certified()
                    .unwrap();
                let (t0, t1) = c.params();
                (c.carrier().eval(t0), c.carrier().eval(t1), (t0, t1))
            };
            // The cone face's seam: the line edge whose ends differ in radius.
            let seam = wall
                .edges()
                .map(|(ek, _)| ek)
                .find(|&ek| {
                    let (a, b, _) = ends(&wall, ek);
                    !wall
                        .get_curve_geom(wall.get_edge(ek).unwrap().curve)
                        .unwrap()
                        .certified()
                        .unwrap()
                        .carrier()
                        .is_curved()
                        && (a.x.hypot(a.z) - b.x.hypot(b.z)).abs() > 1e-6
                })
                .expect("the cone face's seam");
            let runs_of = |fracs: &[f64]| {
                let mut body = wall.clone();
                let (_, _, (t0, t1)) = ends(&body, seam);
                for &f in fracs {
                    body.split_edge(seam, t0 + (t1 - t0) * f, tol).unwrap();
                }
                let mut positions = Vec::new();
                let mut vids = HashMap::new();
                for (vk, p) in body.vertex_points() {
                    #[allow(clippy::cast_possible_truncation)]
                    vids.insert(vk, positions.len() as u32);
                    positions.push(p);
                }
                let mut bounds = crate::nurbs_cert::FaceBounds::new();
                let routes = crate::tessellate::Routes::witness(&body);
                let (chords, _) = crate::chords::tests::witness_chords(
                    &body,
                    1e-2,
                    &routes,
                    &vids,
                    &mut positions,
                    &mut bounds,
                )
                .unwrap();
                let (fk, surface) = body
                    .faces()
                    .map(|(fk, _)| (fk, body.face_surface(fk).unwrap()))
                    .find(|(_, surface)| matches!(surface, Surface::Cone(_)))
                    .expect("the cone face");
                let row = ChartRow::of(&body, fk, surface, &bounds).unwrap();
                let ChartRow::Analytic(ref analytic) = row else {
                    panic!("a cone face has an analytic row");
                };
                let lift = body.face_lift(fk, band).unwrap();
                let singular =
                    super::super::singular_vertices(&body, fk, &lift, &chords, &positions, |p| {
                        analytic.is_singular(p, band)
                    })
                    .unwrap();
                let polygon = super::super::trim_polygon(
                    &body,
                    fk,
                    &lift,
                    &chords,
                    None,
                    None,
                    (&singular, &super::super::SidePoints::default()),
                )
                .unwrap();
                let plane = CdtPlane::of(&row, 1.0, &polygon, &singular);
                let straight = super::super::straight_sides(&body, &lift).unwrap();
                let runs = developed_runs(plane, &polygon, &singular, &|i| {
                    super::super::is_straight(&straight, &polygon, i)
                })
                .expect("every merge of the face is a run");
                runs.into_iter()
                    .map(|run| {
                        let ids: Vec<u32> =
                            run.members.iter().map(|&i| polygon.points[i].2).collect();
                        (ids, run.anchor)
                    })
                    .collect::<Vec<_>>()
            };
            let mid = runs_of(&[0.5 + 2.0 * gap, 0.5 + gap, 0.5]);
            let [(one, Anchor::Before), (other, Anchor::Before)] = mid.as_slice() else {
                panic!("three close splits: a run inside a ruling side on each ray, got {mid:?}");
            };
            assert_eq!(one.len(), 3, "a run of three");
            assert_eq!(
                one.iter().rev().collect::<Vec<_>>(),
                other.iter().collect::<Vec<_>>(),
                "the two rays hold the same mesh vertices, walked opposite ways"
            );
            let end = runs_of(&[1e-5]);
            let [(one, a), (other, b)] = end.as_slice() else {
                panic!("a split beside the seam's end: a run of two on each ray, got {end:?}");
            };
            assert_eq!((one.len(), other.len()), (2, 2));
            assert_eq!(
                one.iter().rev().collect::<Vec<_>>(),
                other.iter().collect::<Vec<_>>()
            );
            assert!(
                matches!(
                    (a, b),
                    (Anchor::Before, Anchor::After) | (Anchor::After, Anchor::Before)
                ),
                "at a corner one run is reached along the ruling and the other leaves along it: \
                 {a:?}, {b:?}"
            );
        }

        /// **The development keeps the chart's orientation on either nappe, and
        /// a whole turn's seam is two rays.** A small chart square's developed
        /// signed area has the chart's sign at `σ = ±1`, and the seam ruling at
        /// `u = 0` and at `u = 2π` develops to two distinct directions at every
        /// half-angle from a needle's to a near-flat cone's (`sin α < 1`).
        #[test]
        fn the_development_keeps_orientation_and_a_whole_turns_seam_apart() {
            use core::f64::consts::TAU;
            for alpha in [0.02, 0.3, 1.0, 1.5] {
                let s = <f64 as geom_core::Real>::sin(alpha);
                for nappe in [1.0, -1.0] {
                    let chart = [(0.4, 0.5), (0.5, 0.5), (0.5, 0.6), (0.4, 0.6)]
                        .map(|(u, v): (f64, f64)| (u, nappe * v));
                    let area = |p: [(f64, f64); 4]| -> f64 {
                        (0..4)
                            .map(|i| {
                                let (a, b) = (p[i], p[(i + 1) % 4]);
                                a.0 * b.1 - b.0 * a.1
                            })
                            .sum()
                    };
                    let developed_area = area(chart.map(|(u, v)| developed(s, nappe, u, v)));
                    assert!(
                        developed_area.signum() == area(chart).signum(),
                        "α = {alpha}, σ = {nappe}: a chart square develops with its orientation, \
                     got {developed_area:e} for {:e}",
                        area(chart)
                    );
                }
                assert_ne!(
                    developed(s, 1.0, 0.0, 1.0),
                    developed(s, 1.0, TAU, 1.0),
                    "α = {alpha}: the seam's two sides develop to two rays"
                );
            }
        }

        /// **A cone face on both nappes refuses typed**: no door builds one
        /// (a profile crossing the axis refuses at validation, and the union
        /// of two cones apex to apex keeps one face a nappe), and the
        /// development is one nappe's, so `singular_row_shape` refuses it
        /// `BothNappes` before the plane is chosen.
        #[test]
        fn a_cone_face_on_both_nappes_refuses_typed() {
            let apex = [SingularPoint {
                point: Point3::new(0.0, 0.0, 0.0),
                v: 0.0,
                end: RowEnd::Inside,
            }];
            let singular: HashSet<u32> = [1].into_iter().collect();
            let edges: Vec<topo::EdgeKey> = super::twelve_edge_keys();
            let cause = |poly: &[(f64, f64, u32)]| match super::super::singular_row_shape(
                FaceKey::default(),
                &apex,
                &singular,
                &super::super::TrimPolygon::new((poly.to_vec(), edges[..poly.len()].to_vec())),
            ) {
                Err(TessellateError::SphereTrimShape { cause, .. }) => Some(cause),
                Ok(()) => None,
                Err(other) => panic!("not a shape refusal: {other:?}"),
            };
            let one = [(0.2, 0.0, 1), (0.9, 0.0, 1), (0.9, 1.0, 3), (0.2, 1.0, 2)];
            assert_eq!(cause(&one), None, "a wedge on one nappe is the arm's");
            let below = [(0.2, 0.0, 1), (0.9, 0.0, 1), (0.9, -1.0, 3), (0.2, -1.0, 2)];
            assert_eq!(cause(&below), None, "and so is one on the other");
            let both = [(0.2, 1.0, 2), (0.5, 0.0, 1), (0.2, -1.0, 3), (0.1, 0.0, 4)];
            assert_eq!(cause(&both), Some(SphereTrimCause::BothNappes));
        }
    }
}
