//! **The carve of a grown run**: a closed run of edges that no arm covers,
//! filleted by a band fitted to its description
//! (`geom_brep::blend_fit`). What the band is and that it exists is the
//! battery's verdict ([`super::grown`]); the moves are [`super::cycle`]'s,
//! a rim's own. What is here is where the trims lie.
//!
//! **One band face, whatever the seams cut.** Faces and edges are maximal
//! (`docs/DESIGN.md`, `[topology.conventions]`), so the edges a wall's seam
//! cuts a rim into bear one face, as a rim of exact arms does. The band's
//! chart runs once round it, and its slit is the one place the chart
//! closes.
//!
//! **Where the walls' seams meet it.** A seam of a support ends on the
//! band's trim there, at a vertex on the seam, on the band, and on both of
//! the support's pieces. That vertex is an intersection, and not a sample:
//!
//! - at the closure, the ball's centre is solved on both supports' offsets
//!   and in the seam's plane ([`geom_brep::blend_fit`]'s `blend_across`),
//!   which holds the foot as well. The fit's first section is the band's
//!   own there, so its end is the seam's point;
//! - at any other seam, it is where the fit's boundary row, the trim's own
//!   carrier, crosses that plane, read by the crossing reader
//!   (`curve_face::cross`), which answers with every crossing. Exactly one
//!   may lie on the seam.
//!
//! **A seam's plane** is the one that holds the seam and the support's
//! normals along it. A seam has one, since it is where a wall of revolution
//! is its own mirror image: a ruling, a meridian, or the outer equator of a
//! ring, which has a seam of each of the last two kinds. So the plane is
//! read off the seam's direction and the normal at one of its points, and
//! never off the wall's kind. It meets the wall again elsewhere, on the
//! wall's other side, where a point is not on the seam ([`on_seam`]).
//!
//! The support with no seam at a crossing is cut there only to be joined
//! again: its trim runs through. So that cut may stand anywhere between the
//! seams that do meet the trim, and is spread evenly there ([`places`]).
//! The closure's may not: the slit is a column of the chart, whose two ends
//! are the two rows'.
//!
//! **Where the slit starts.** The two trims are not the edge: across a band
//! the seam of one wall can fall on the other side of a seam of the other
//! wall than it does on the edge. The carve takes the crossings in the
//! edge's order, so the slit starts at a crossing about which each trim
//! meets its own support's seams in that order, each clear of the next by a
//! length that an edge can have: the first of the run's for which that
//! holds. What one start's seams or fit refuse is that start's, and the
//! next is tried.
//!
//! **The witness** of the description, which says which of the crossing
//! offsets' paths the band is on, is the closure's centre. A seam's plane may
//! hold several centres, a seam beside the rim's side two close together.
//! The one taken lies in one of the growth's sections, and so on the edge's
//! own branch, and touches the support on the seam's own piece
//! ([`described`]).
//!
//! **The order.** Every chain with an arm is carved and described first, on
//! the same clone, and the reach of the grown bands is read on that body
//! ([`grown_reach`]). So a band beside a chain's meets it as a face, and a
//! trim of a chain's on a shared support is an edge there. The chains' own
//! reach, read on the operand, never sees a grown band; this reading is
//! the one between them.
//!
//! **A run's carve changes what a rim's does** ([`super::surgery`], "Rims
//! of one call share faces freely"), the moves being the same: its own edges
//! and vertices, the cycles that held them, and the seams that run off its
//! vertices, each cut through [`super::surgery::split_fragment`]. So a run
//! carved after another finds the piece of a seam that is left.

use std::sync::Arc;

use geom::carrier_speed::speed_inf;
use geom::{BlendForm, BlendSupport, Curve3, NormalSide, NurbsSurface, Surface};
use geom_brep::curve_face::{MeetingKind, OnSpan, Pose, cross};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_brep::nurbs_iso::boundary_iso_v;
use geom_brep::{
    BlendFitError, BlendFoot, FaceSense, OffsetFitLaneOf, SpineStretch, StatedCurve, StretchEnd,
    SurfaceSide,
};
use geom_core::interval::{certified_hi, certified_lo, middle_of};
use geom_core::{Band, Bounds, Decide, Point3, Share, Tol, Vec3};
use topo::construction::{Construct, FaceSurface};
use topo::{Body, EdgeKey, EntityId, FaceKey, SurfaceSlot, VertexKey};

use super::arms::frame_along;
use super::battery::{BatteryVerdict, ball_side, carrier_of, outward};
use super::build::fan_at;
use super::chain::LinkAt;
use super::cycle::{self, Crossing, Cycle, Side};
use super::grown::{GrownRun, Part};
use super::naming::BlendNaming;
use super::reach::{GrownBand, grown_reach};
use super::surgery::{
    ContactCarrier, SourceFaces, attach_contact, disagrees, halves_of, invariant_broken, op,
    point_of, split_param_in_span, surface_missed, unbuilt_geometry, unresolved, unwalked,
};
use super::{BlendError, BlendKind, BlendSite, UnbuiltRun, carrier_frame_refused};

/// How many times the shortest length that is told from none each piece of
/// a trim is. Its mint needs one. The rest of a closed trim, which stops
/// short of its wall's whole turn by the piece, is told from the turn by
/// boxes: at a tee, a shaft and holes of other sizes it was told at two and
/// not at 1.8.
const CLEAR: f64 = 3.0;

/// The feet by the supports' places.
const FEET: [BlendFoot; 2] = [BlendFoot::First, BlendFoot::Second];

/// A crossing of the run: its vertex and the seam that ends there on each
/// support.
#[derive(Clone, Copy)]
struct At {
    vertex: VertexKey,
    seams: [Option<Seam>; 2],
}

/// A support's seam at one of its ends, on the run.
#[derive(Clone, Copy)]
struct Seam {
    edge: EdgeKey,
    /// Whether that end is the edge's start.
    starts: bool,
    /// Whether its other end is on the run too.
    comes_back: bool,
}

/// A grown run, planned: its carve, and the band.
struct Plan<T: geom_core::Real> {
    cycle: Cycle<T>,
    slot: SurfaceSlot<T>,
    sense: FaceSense,
    fit: NurbsSurface<T>,
    /// Each arc's trims, host and mate.
    trims: Vec<[ContactCarrier<T>; 2]>,
}

/// **Carve every grown run of the verdict** into `body`, whose chains are
/// carved (module docs). Returns their band faces, in the verdict's order.
///
/// # Errors
///
/// [`grown_reach`]'s; [`BlendError::Unfitted`] where a band has no fit
/// within the tolerance; a refusal of the plan or of the carve.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the reach and the plan that do
pub(super) fn carve<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    verdict: &BatteryVerdict<T>,
    sources: &SourceFaces,
    rec: &mut BlendNaming,
    (band, tol): (Band, Tol),
) -> Result<Vec<FaceKey>, BlendError> {
    if verdict.grown.is_empty() {
        return Ok(Vec::new());
    }
    // Read on a copy with its images complete: a band carved above has none
    // yet, and the reach would meet the whole torus where the band is.
    let read = topo::completed_to_read(body, tol)
        .map_err(|findings| BlendError::NotFinished { findings })?;
    reach(&read, &verdict.grown, band)?;
    let mut faces = Vec::with_capacity(verdict.grown.len());
    for run in &verdict.grown {
        // Planned against the body as the runs before it left it: they
        // share no edge, and a seam one of them split is read as it is.
        let mut plan = plan(body, run, verdict, (band, tol))?;
        for (side, _) in plan.cycle.crossings.iter_mut().flat_map(|c| &mut c.feet) {
            if let Side::Seam { live, source } = side {
                *source = Some(rec.source_of(*live));
            }
        }
        let carved = cycle::carve(body, &plan.cycle, sources, rec, tol)?;
        let sense = plan.sense;
        body.set_face_surface(
            carved.face,
            FaceSurface::Slot {
                slot: plan.slot,
                sense,
            },
        )
        .map_err(|e| op("grown band surface", e))?;
        for ((arc, made), carriers) in plan.cycle.arcs.iter().zip(&carved.trims).zip(plan.trims) {
            for (edge, carrier) in made.iter().zip(carriers) {
                attach_contact(body, *edge, carrier, LinkAt::edge(arc.edge), band, tol)?;
            }
        }
        let closing = LinkAt::edge(plan.cycle.crossings[plan.cycle.closure].named);
        let slit = ContactCarrier::Column(Box::new(plan.fit));
        let Some(edge) = carved.slit else {
            unreachable!("a fitted band's cycle is planned with a slit (`Cycle::ring`)")
        };
        attach_contact(body, edge, slit, closing, band, tol)?;
        faces.push(carved.face);
    }
    Ok(faces)
}

/// The runs' reach, each against the body and against the others.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the reach that does
fn reach<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    runs: &[GrownRun],
    band: Band,
) -> Result<(), BlendError> {
    let mut bands = Vec::with_capacity(runs.len());
    for run in runs {
        let edges: Vec<EdgeKey> = run.parts.iter().map(|p| p.edge).collect();
        // A chain's carve takes a feature wholly inside its band with it,
        // edges and all.
        if let Some(&gone) = edges.iter().find(|&&e| body.get_edge(e).is_none()) {
            return Err(unbuilt(gone, EntityId::Edge(gone), UnbuiltRun::Taken));
        }
        bands.push(GrownBand::of(body, (edges[0], &edges), &run.growth, band)?);
    }
    grown_reach(body, &bands, band)
}

/// The run of `edge` meets its supports at `at` in a way not built.
fn unbuilt(edge: EdgeKey, at: EntityId, why: UnbuiltRun) -> BlendError {
    BlendError::UnbuiltRun { edge, at, why }
}

/// The run's crossings, each at the start of the part of its place.
fn crossings<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    run: &GrownRun,
) -> Result<Vec<At>, BlendError> {
    let mut out = Vec::with_capacity(run.parts.len());
    for part in &run.parts {
        let vertex = part.ends[0];
        let fan = fan_at(body.edges_of_vertex(vertex))
            .ok_or_else(|| unwalked(EntityId::Vertex(vertex), "a rim vertex's edge orbit"))?;
        let mut seams: [Option<Seam>; 2] = [None; 2];
        for e in fan.into_iter().filter(|&e| !run.holds(e)) {
            let (a, b) = topo::readback::edge_sides(body, e)
                .map_err(|_| unresolved(EntityId::Edge(e), "a seam meridian's two faces"))?
                .surfaces();
            let side = run.footing.supports.iter().position(|&s| s == a && s == b);
            // The battery grew the run through this vertex over its own two
            // supports, so any third edge there is a cut of one of them.
            let Some(slot) = side.map(|side| &mut seams[side]) else {
                return Err(unbuilt(
                    part.edge,
                    EntityId::Vertex(vertex),
                    UnbuiltRun::OtherEdge,
                ));
            };
            let (start, end) = body
                .edge_vertices(e)
                .ok_or_else(|| unwalked(EntityId::Edge(e), "a seam's two ends"))?;
            let starts = start == vertex;
            let other = if starts { end } else { start };
            let seam = Seam {
                edge: e,
                starts,
                comes_back: run.parts.iter().any(|part| part.ends[0] == other),
            };
            if slot.replace(seam).is_some() {
                return Err(unbuilt(
                    part.edge,
                    EntityId::Vertex(vertex),
                    UnbuiltRun::TwoSeams,
                ));
            }
        }
        if seams.iter().all(Option::is_none) {
            return Err(unbuilt(
                part.edge,
                EntityId::Vertex(vertex),
                UnbuiltRun::NoSeam,
            ));
        }
        out.push(At { vertex, seams });
    }
    Ok(out)
}

/// The plane of `seam`, a seam of the support of `face`: through the seam,
/// and through the support's normals along it (module docs, "A seam's
/// plane").
fn seam_plane<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    seam: EdgeKey,
    named: EdgeKey,
    band: Band,
) -> Result<geom::Frame<T>, BlendError> {
    let (carrier, t0, t1) = carrier_of(body, seam)?;
    let t = geom::mid_param(t0, t1);
    let (on, along) = (carrier.eval(t), carrier.deriv(t).normalize());
    let normal =
        outward(body, face, on).map_err(|m| surface_missed(face, "a grown run's support", m))?;
    frame_along(on, along.cross(normal), normal, band).map_err(carrier_frame_refused(
        BlendSite::edge(named),
        EntityId::Edge(seam),
    ))
}

/// Where `p`, a point of a support and of the plane of its `seam`, is on the
/// seam: on its span, and within the band of it, by the seam's parameter.
/// The plane meets the support elsewhere too, no nearer than the wall is
/// wide, so this is a pick between places far apart: a point surely off the
/// seam is the other's.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a pick
fn on_seam<T: Decide + Bounds>(
    body: &Body<T>,
    seam: EdgeKey,
    p: Point3<T>,
    band: Band,
) -> Result<Option<T>, BlendError> {
    let Some(t) = split_param_in_span(body, seam, p)? else {
        return Ok(None);
    };
    let (carrier, ..) = carrier_of(body, seam)?;
    Ok((certified_lo((carrier.eval(t) - p).norm()) <= band.escalate()).then_some(t))
}

/// **Plan one run** against `body`, from the first crossing that a slit can
/// start at (module docs, "Where the slit starts").
///
/// # Errors
///
/// The first crossing's own reason where no crossing serves.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the plan that does
fn plan<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    run: &GrownRun,
    verdict: &BatteryVerdict<T>,
    at_rest: (Band, Tol),
) -> Result<Plan<T>, BlendError> {
    let crossed = crossings(body, run)?;
    let mut first = None;
    for closure in 0..crossed.len() {
        let turned = |i: usize| (i + closure) % crossed.len();
        let parts: Vec<Part> = (0..crossed.len()).map(|i| run.parts[turned(i)]).collect();
        let at: Vec<At> = (0..crossed.len()).map(|i| crossed[turned(i)]).collect();
        match plan_from(body, run, (&parts, &at), verdict, at_rest) {
            Ok(plan) => return Ok(plan),
            // What this start's seams or its fit refuse, another's may not.
            Err(refusal @ (BlendError::UnbuiltRun { .. } | BlendError::Unfitted { .. })) => {
                first = first.or(Some(refusal));
            }
            Err(refusal) => return Err(refusal),
        }
    }
    let Some(refusal) = first else {
        unreachable!("a grown run has at least the edge it was grown from")
    };
    Err(refusal)
}

/// The plan whose slit starts at the first of the crossings, or why it
/// cannot start there.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads no
// bracket, and carries the bound to the readings that do
fn plan_from<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    run: &GrownRun,
    (parts, crossed): (&[Part], &[At]),
    verdict: &BatteryVerdict<T>,
    (band, tol): (Band, Tol),
) -> Result<Plan<T>, BlendError> {
    let first = parts[0];
    let named = first.edge;
    let support = |i: usize| -> Result<Surface<T>, BlendError> {
        body.face_surface(first.faces[i])
            .cloned()
            .map_err(|m| surface_missed(first.faces[i], "a grown run's support", m))
    };
    let supports = [support(0)?, support(1)?];
    // The battery hands on a run only where the scalar holds the fit.
    let no_fit = || {
        unbuilt_geometry(
            EntityId::Edge(named),
            "a band with no closed form at a scalar that derives no fit",
        )
    };
    let lane = T::offset_fit_lane().ok_or_else(no_fit)?;
    let description = described(body, run, (&first, &crossed[0]), &supports, verdict, band)?;

    // ---- The fit, once round from the witness. ----
    let (carrier, t0, t1) = carrier_of(body, first.edge)?;
    let along = if first.forward {
        carrier.deriv(t0)
    } else {
        -carrier.deriv(t1)
    };
    let stretch = SpineStretch {
        start: description.witness,
        along,
        end: StretchEnd::Closes,
    };
    let spec = lane
        .fit_blend_spec(Arc::new(description), stretch, tol)
        .map_err(|refusal| unfitted(named, refusal))?;
    let fit = spec.fit.clone();
    let slot = SurfaceSlot::certify_where_held(spec, Some(lane), tol)
        .ok_or_else(no_fit)?
        .map_err(|_| {
            invariant_broken(
                EntityId::Edge(named),
                "a band's fit does not certify, though the fit ends only where it does",
            )
        })?;
    let row = |i: usize| -> Result<StatedCurve<T>, BlendError> {
        boundary_iso_v(&fit, i == 1)
            .map(|c| StatedCurve::new(Curve3::Nurbs(Arc::new(c))))
            .map_err(|_| disagrees(EntityId::Edge(named), "a fitted band's boundary row"))
    };
    let rows = [row(0)?, row(1)?];
    let places = places(body, (parts, crossed), &rows, band)?;

    // ---- The carve. Each trim runs with its support's loop, as the
    // edge's own half there does. ----
    let mut arcs = Vec::with_capacity(parts.len());
    let mut trims = Vec::with_capacity(parts.len());
    for (ix, part) in parts.iter().enumerate() {
        let (plus, minus) = halves_of(body, part.edge)
            .ok_or_else(|| unresolved(EntityId::Edge(part.edge), "a rim arc"))?;
        let on = [plus, minus].map(|half| body.face_of_half_edge(half));
        let halves = if on == part.faces.map(Some) {
            [plus, minus]
        } else if on == [part.faces[1], part.faces[0]].map(Some) {
            [minus, plus]
        } else {
            return Err(disagrees(
                EntityId::Edge(part.edge),
                "a rim arc's two halves on the run's two supports",
            ));
        };
        let trim = |i: usize| {
            let back = (halves[i] == plus) != part.forward;
            let (a, b) = (places[ix][i], places[ix + 1][i]);
            ContactCarrier::Row {
                row: if back {
                    rows[i].reversed()
                } else {
                    rows[i].clone()
                },
                window: if back { (-b, -a) } else { (a, b) },
                foot: FEET[i],
                back,
            }
        };
        trims.push([trim(0), trim(1)]);
        arcs.push(cycle::Arc {
            edge: part.edge,
            halves,
            trims: [None, None],
        });
    }
    let planned = crossed
        .iter()
        .zip(&places)
        .zip(parts)
        .map(|((at, places), part)| {
            let foot = |i: usize| {
                let from = at.seams[i].map_or(Side::Strut, |seam| Side::Seam {
                    live: seam.edge,
                    source: None,
                });
                (from, rows[i].eval(places[i]))
            };
            Crossing {
                vertex: at.vertex,
                feet: [foot(0), foot(1)],
                named: part.edge,
            }
        })
        .collect();
    let mut faces: Vec<FaceKey> = parts.iter().flat_map(|p| p.faces).collect();
    faces.sort_unstable();
    faces.dedup();
    let sense = sense(body, first.faces, &rows, along, named)?;
    Ok(Plan {
        cycle: Cycle {
            arcs,
            crossings: planned,
            closure: 0,
            supports: faces,
            size: verdict.size,
            ring: None,
        },
        slot,
        sense,
        fit,
        trims,
    })
}

fn unfitted(edge: EdgeKey, refusal: BlendFitError) -> BlendError {
    BlendError::Unfitted {
        edge,
        refusal: Box::new(refusal),
    }
}

/// **The band's description, its witness the ball's centre at the closure**
/// `at` (module docs, "The witness"): solved from the growth's own centres,
/// the nearest to the vertex first, until one has its foot on the seam.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a bracket read
// only to pick among readings a certificate decides after
fn described<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    run: &GrownRun,
    (first, at): (&Part, &At),
    supports: &[Surface<T>; 2],
    verdict: &BatteryVerdict<T>,
    band: Band,
) -> Result<geom::BlendDescription<T>, BlendError> {
    let named = first.edge;
    let footing = run.footing;
    let Some((on, seam)) = (0..2).find_map(|i| at.seams[i].map(|seam| (i, seam.edge))) else {
        unreachable!("every crossing has a seam (`crossings`)")
    };
    let plane = seam_plane(body, first.faces[on], seam, named, band)?;
    let corner = point_of(body, at.vertex)
        .ok_or_else(|| unresolved(EntityId::Vertex(at.vertex), "a rim vertex"))?;
    let form = match verdict.kind {
        BlendKind::Fillet => BlendForm::Ball,
        BlendKind::Chamfer => BlendForm::Chamfer,
    };
    let sides = [0, 1].map(|i| ball_side(footing.convexity, footing.senses[i]));
    let described = [0, 1].map(|i| BlendSupport {
        surface: supports[i].clone(),
        side: match sides[i] {
            SurfaceSide::Inner => NormalSide::Against,
            SurfaceSide::Outer => NormalSide::Along,
        },
    });
    let lane = T::offset_fit_lane().ok_or_else(|| {
        unbuilt_geometry(
            EntityId::Edge(named),
            "a band with no closed form at a scalar that derives no fit",
        )
    })?;
    let size = verdict.size.get();
    let (mut unsolved, mut off_the_seam) = (None, false);
    for near in centers_from(run, corner) {
        let across = (plane.origin(), plane.axis());
        let description = match lane.blend_across(form, described.clone(), size, near, across) {
            Ok(description) => description,
            Err(refusal) => {
                unsolved = unsolved.or(Some(refusal));
                continue;
            }
        };
        let centre = description.witness;
        // The plane holds other centres: one at a drill's other mouth,
        // whose foot is on the same seam, which the growth's sections tell;
        // and one at another crossing of the same edge, whose foot is on
        // another piece, which the foot tells. They save a fit: the trims of
        // a wrong centre miss the seams ([`crossing`]), or the finish
        // refuses the body. Where that crossing is the only start, bodies
        // that build turn on the foot. None is known that turns on the
        // sections.
        if !in_a_section(run, centre) {
            continue;
        }
        let foot = foot_of(&supports[on], sides[on], centre, size);
        // question-mark: not-a-search — a seam that does not read is refused at every centre
        if on_seam(body, seam, foot, band)?.is_some() {
            return Ok(description);
        }
        off_the_seam = true;
    }
    Err(match unsolved {
        Some(refusal) if !off_the_seam => unfitted(named, refusal),
        _ => unbuilt(named, EntityId::Edge(seam), UnbuiltRun::SeamShort),
    })
}

/// Where a ball of radius `size` about `centre` touches `support`, resting on
/// its `side`: a side by the chart's normal, whichever side of the wall the
/// material is on.
fn foot_of<T: Decide>(
    support: &Surface<T>,
    side: SurfaceSide,
    centre: Point3<T>,
    size: T,
) -> Point3<T> {
    let normal = geom_brep::implicit_outward_normal(support, FaceSense::ALONG, centre).vec();
    match side {
        SurfaceSide::Inner => centre + normal * size,
        SurfaceSide::Outer => centre - normal * size,
    }
}

/// **Where each crossing is along each support's row**, and the closure
/// once more at the end: at the seam's plane, and on a support with no
/// seam there between the row's own neighbouring crossings.
///
/// # Errors
///
/// [`BlendError::UnbuiltRun`] where the slit cannot start at the closure.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a bracket read
// only to pick among readings a certificate decides after
fn places<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    (parts, crossed): (&[Part], &[At]),
    rows: &[StatedCurve<T>; 2],
    band: Band,
) -> Result<Vec<[T; 2]>, BlendError> {
    let n = crossed.len();
    let mut own = vec![[None, None]; n + 1];
    own[n] = [Some(T::one()); 2];
    for (ix, at) in crossed.iter().enumerate() {
        let named = parts[ix].edge;
        for i in 0..2 {
            let Some(seam) = at.seams[i] else {
                continue;
            };
            let plane = seam_plane(body, parts[ix].faces[i], seam.edge, named, band)?;
            own[ix][i] = Some(
                match (ix, crossing(body, &rows[i], &plane, (seam, named), band)?) {
                    (0, None) => T::zero(),
                    (0, Some(_)) => {
                        return Err(unbuilt(
                            named,
                            EntityId::Vertex(at.vertex),
                            UnbuiltRun::SeamsPart,
                        ));
                    }
                    (_, Some(t)) => t,
                    // On the slit's own column.
                    (_, None) => {
                        return Err(unbuilt(
                            named,
                            EntityId::Edge(seam.edge),
                            UnbuiltRun::SeamsPass,
                        ));
                    }
                },
            );
        }
    }
    own[0] = [Some(T::zero()); 2];
    let mut places = vec![[T::zero(); 2]; n + 1];
    for i in 0..2 {
        let (mut from, mut start) = (0, T::zero());
        for ix in 1..=n {
            let Some(to) = own[ix][i] else { continue };
            for (k, place) in places[from..=ix].iter_mut().enumerate() {
                let part = T::share(Share::of(k, ix - from));
                place[i] = if from + k == ix {
                    to
                } else {
                    start + (to - start) * part
                };
            }
            (from, start) = (ix, to);
        }
    }
    // Each trim's piece runs forward, over a length that the carve and the
    // finish can read: a wrong order here is a wrong solid, and not a refusal.
    for (i, row) in rows.iter().enumerate() {
        let rate = speed_inf(row);
        for (ix, part) in parts.iter().enumerate() {
            let long = rate.to_meters(places[ix + 1][i] - places[ix][i]);
            if certified_lo(long) <= CLEAR * band.escalate() {
                return Err(unbuilt(
                    part.edge,
                    EntityId::Edge(part.edge),
                    UnbuiltRun::SeamsPass,
                ));
            }
        }
    }
    Ok(places)
}

/// The middles of the growth's centres, the nearest to `corner` first: the
/// proposals for the ball's centre beside it.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a proposal
fn centers_from<T: Decide + Bounds>(run: &GrownRun, corner: Point3<T>) -> Vec<Point3<f64>> {
    let corner = [corner.x, corner.y, corner.z].map(middle_of);
    let far = |p: &Point3<f64>| {
        let d = [p.x - corner[0], p.y - corner[1], p.z - corner[2]];
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
    };
    let mut centers: Vec<_> = run
        .growth
        .sections()
        .iter()
        .map(|s| {
            Point3::new(
                middle_of(s.center.x),
                middle_of(s.center.y),
                middle_of(s.center.z),
            )
        })
        .collect();
    centers.sort_by(|a, b| far(a).total_cmp(&far(b)));
    centers
}

/// Whether `p` lies in the centre's box of one of the growth's sections.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a containment
// read of an enclosure
fn in_a_section<T: Decide + Bounds>(run: &GrownRun, p: Point3<T>) -> bool {
    run.growth.sections().iter().any(|s| {
        [(p.x, s.center.x), (p.y, s.center.y), (p.z, s.center.z)]
            .into_iter()
            .all(|(x, held)| {
                held.ends()
                    .is_some_and(|e| certified_lo(x) >= e.lo() && certified_hi(x) <= e.hi())
            })
    })
}

/// **Where a support's row crosses the plane of its `seam`**, on the
/// seam: the crossing whose point the seam's own span holds, `None` where
/// that is the row's two ends. A seam that runs from one place of the run
/// to another, as a ring's equator does round a hole in it, crosses the row
/// beside each, and the one asked for is the first along it from its end
/// here.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a bracket read
// only to pick the crossing on the seam
fn crossing<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    row: &Curve3<T>,
    plane: &geom::Frame<T>,
    (seam, named): (Seam, EdgeKey),
    band: Band,
) -> Result<Option<T>, BlendError> {
    let refused = |why| unbuilt(named, EntityId::Edge(seam.edge), why);
    let span = Span::new(row, (T::zero(), T::one()));
    let surface = Surface::Plane { frame: *plane };
    let read = cross(&span, &surface, band).map_err(|_| refused(UnbuiltRun::SeamUnread))?;
    if !matches!(read.pose, Pose::Apart | Pose::Isolated(_)) {
        return Err(refused(UnbuiltRun::SeamAlong));
    }
    // Each crossing on the seam: where along the seam, and along the row,
    // `None` for the row's end.
    let mut met_at: Vec<(T, Option<T>)> = Vec::new();
    for met in &read.meetings {
        let (t, end) = match met.on_span {
            OnSpan::Inside => {
                let stored = met
                    .place
                    .stored(&span, &surface, band)
                    .map_err(|_| refused(UnbuiltRun::SeamUnread))?;
                (stored.at(), false)
            }
            OnSpan::End(end) | OnSpan::Joined { end, .. } => (
                match end {
                    SpanEnd::Start => T::zero(),
                    SpanEnd::Stop => T::one(),
                },
                true,
            ),
        };
        let Some(along) = on_seam(body, seam.edge, row.eval(t), band)? else {
            continue;
        };
        if matches!(met.kind, MeetingKind::Touch { .. }) {
            return Err(refused(UnbuiltRun::SeamAlong));
        }
        // The row is closed, so its two ends are one point, which the reader
        // may tell as either or as both.
        let place = (!end).then_some(t);
        if place.is_some() || met_at.iter().all(|(_, at)| at.is_some()) {
            met_at.push((along, place));
        }
    }
    let sooner = |a: T, b: T| {
        let (a, b) = if seam.starts { (a, b) } else { (b, a) };
        certified_hi(a) < certified_lo(b)
    };
    match met_at[..] {
        [] => Err(refused(UnbuiltRun::SeamShort)),
        [(_, place)] => Ok(place),
        [(a, first), (b, second)] if seam.comes_back => {
            if sooner(a, b) {
                Ok(first)
            } else if sooner(b, a) {
                Ok(second)
            } else {
                Err(refused(UnbuiltRun::SeamUnread))
            }
        }
        _ => Err(refused(UnbuiltRun::SeamTwice)),
    }
}

/// **The band face's sense**: which side of its chart the material is not
/// on, read off no normal of the fit. The chart runs across from the first
/// support's foot to the second's, and round the way that `along` has a
/// part in, since that is how the fit picks its way round. Out of the solid
/// is where the supports' outward normals at the feet sum to. That sum and
/// the feet's chord are both square to the spine, so the sign here is that
/// of `along` on the spine, whatever its lean.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a pick, refused
// where it is not certain
fn sense<T: Decide + Bounds>(
    body: &Body<T>,
    faces: [FaceKey; 2],
    rows: &[StatedCurve<T>; 2],
    along: Vec3<T>,
    named: EdgeKey,
) -> Result<FaceSense, BlendError> {
    let feet = [0, 1].map(|i| rows[i].eval(T::zero()));
    let out = |i: usize| {
        outward(body, faces[i], feet[i])
            .map_err(|m| surface_missed(faces[i], "a grown run's support", m))
    };
    let out = out(0)? + out(1)?;
    let looks = along.cross(feet[1] - feet[0]).dot(out);
    if certified_lo(looks) > 0.0 {
        Ok(FaceSense::ALONG)
    } else if certified_hi(looks) < 0.0 {
        Ok(!FaceSense::ALONG)
    } else {
        // The growth holds the two contacts apart.
        Err(invariant_broken(
            EntityId::Edge(named),
            "a grown band whose two contacts are one, or opposite",
        ))
    }
}

#[cfg(test)]
mod tests {
    use geom::{Frame, Radius, Surface};
    use geom_brep::SurfaceSide;
    use geom_core::{Point3, Tol, Vec3};

    use super::foot_of;

    /// **A ball's foot is on the wall, on either side of it**: a ball of
    /// radius 1 mm, 4 mm from the axis of a wall of 3 mm, which is a peg or a
    /// drilled hole, and one 2 mm from it, inside. *Breaks if* the foot is
    /// taken along the material's normal, which on a hole's wall points at
    /// the axis.
    #[test]
    fn a_balls_foot_is_on_the_wall_whatever_side_its_material_is_on() {
        let wall = Surface::Cylinder {
            frame: Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: Radius::fixture(0.003, Tol::witness()),
        };
        for (off, side) in [(0.004, SurfaceSide::Outer), (0.002, SurfaceSide::Inner)] {
            let foot = foot_of(&wall, side, Point3::new(0.0, off, 0.007), 0.001);
            let wanted = Point3::new(0.0, 0.003, 0.007);
            assert!((foot - wanted).norm() < 1e-17, "{side:?}: {foot:?}");
        }
    }
}
