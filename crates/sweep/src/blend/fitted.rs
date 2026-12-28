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
//!   and in the half-plane of the seam ([`geom_brep::blend_fit`]'s
//!   `blend_across`), which holds the foot as well. The fit's first section
//!   is the band's own there, so its end is the seam's point;
//! - at any other seam, it is where the fit's boundary row, the trim's own
//!   carrier, crosses that half-plane, read by the crossing reader
//!   (`curve_face::cross`), which answers with every crossing. Exactly one
//!   may lie on the seam.
//!
//! The support with no seam at a crossing is cut there only to be joined
//! again: its trim runs through.
//!
//! **The witness** of the description, which says which of the crossing
//! offsets' paths the band is on, is the closure's centre, and is held to
//! lie in one of the growth's sections.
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

use geom::{BlendForm, BlendSupport, Curve3, NormalSide, NurbsSurface, Surface};
use geom_brep::curve_face::{MeetingKind, OnSpan, Pose, cross};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_brep::nurbs_iso::boundary_iso_v;
use geom_brep::{
    BlendFitError, BlendFoot, FaceSense, OffsetFitLaneOf, SpineStretch, StatedCurve, StretchEnd,
    SurfaceSide,
};
use geom_core::interval::{certified_hi, certified_lo, middle_of};
use geom_core::{Band, Bounds, Decide, Point3, Tol, Vec3};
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
    point_of, split_param_in_span, surface_missed, unbuilt_chain, unbuilt_geometry, unresolved,
    unwalked,
};
use super::{BlendError, BlendKind, BlendSite, carrier_frame_refused};

/// The feet by the supports' places.
const FEET: [BlendFoot; 2] = [BlendFoot::First, BlendFoot::Second];

/// A crossing of the run: its vertex and the seam that ends there on each
/// support.
#[derive(Clone, Copy)]
struct At {
    vertex: VertexKey,
    seams: [Option<EdgeKey>; 2],
}

/// Half a plane about a support's axis, the one its seam lies in.
struct HalfPlane<T: geom_core::Real> {
    frame: geom::Frame<T>,
    /// From the axis toward the seam, square to it.
    radial: Vec3<T>,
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
        let plan = plan(body, run, verdict, (band, tol))?;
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
    let mut held = Vec::with_capacity(runs.len());
    for run in runs {
        let mut supports: [Vec<FaceKey>; 2] = [Vec::new(), Vec::new()];
        let mut edges = Vec::with_capacity(run.parts.len());
        for part in &run.parts {
            // A chain's carve takes a feature wholly inside its band with
            // it, edges and all.
            if body.get_edge(part.edge).is_none() {
                return Err(unbuilt_chain(
                    part.edge,
                    "another band of the request takes this edge with its material",
                ));
            }
            edges.push(part.edge);
            for (faces, f) in supports.iter_mut().zip(part.faces) {
                if !faces.contains(&f) {
                    faces.push(f);
                }
            }
        }
        held.push((run, edges, supports));
    }
    let bands: Vec<GrownBand<'_>> = held
        .iter()
        .map(|(run, edges, supports)| GrownBand {
            growth: &run.growth,
            named: edges[0],
            edges,
            supports: [&supports[0], &supports[1]],
            convexity: run.footing.convexity,
        })
        .collect();
    grown_reach(body, &bands, band)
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
        let mut seams = [None; 2];
        for e in fan.into_iter().filter(|&e| !run.holds(e)) {
            let (a, b) = topo::readback::edge_sides(body, e)
                .map_err(|_| unresolved(EntityId::Edge(e), "a seam meridian's two faces"))?
                .surfaces();
            let side = run.footing.supports.iter().position(|&s| s == a && s == b);
            // The battery grew the run through this vertex over its own two
            // supports, so any third edge there is a cut of one of them.
            let Some(slot) = side.map(|side| &mut seams[side]) else {
                return Err(unbuilt_chain(
                    part.edge,
                    "an edge that is no seam of a support meets a closed run",
                ));
            };
            if slot.replace(e).is_some() {
                return Err(unbuilt_chain(
                    part.edge,
                    "two seams of one support meet a closed run at one vertex",
                ));
            }
        }
        if seams == [None; 2] {
            return Err(unbuilt_chain(
                part.edge,
                "a closed run has a vertex where neither support has a seam",
            ));
        }
        out.push(At { vertex, seams });
    }
    Ok(out)
}

/// The half-plane of `seam` about the axis of the support `surface`.
fn half_plane<T: Decide>(
    body: &Body<T>,
    surface: &Surface<T>,
    seam: EdgeKey,
    named: EdgeKey,
    band: Band,
) -> Result<HalfPlane<T>, BlendError> {
    let axis = surface.axis_line().ok_or_else(|| {
        unbuilt_geometry(
            EntityId::Edge(seam),
            "a cut in a support that is no surface of revolution, at a fitted band",
        )
    })?;
    let (carrier, t0, t1) = carrier_of(body, seam)?;
    let on = carrier.mid_point(t0, t1);
    let dir = axis.dir.get();
    let out = on - axis.origin;
    let radial = out - dir * out.dot(dir);
    let frame = frame_along(axis.origin, dir.cross(radial), dir, band).map_err(
        carrier_frame_refused(BlendSite::edge(named), EntityId::Edge(seam)),
    )?;
    Ok(HalfPlane { frame, radial })
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a pick
impl<T: Decide + Bounds> HalfPlane<T> {
    /// Whether `p`, a point of the whole plane, is on this half of it. A
    /// pick between two azimuths half a turn apart: a point not surely on
    /// this half is taken for the other's.
    fn holds(&self, p: Point3<T>) -> bool {
        certified_lo((p - self.frame.origin()).dot(self.radial)) > 0.0
    }
}

/// **Plan one run** against `body`: the band's description and its fit from
/// the closure, each crossing's place along the band, and the trims.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a bracket read
// only to pick among readings a certificate decides after
fn plan<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    run: &GrownRun,
    verdict: &BatteryVerdict<T>,
    (band, tol): (Band, Tol),
) -> Result<Plan<T>, BlendError> {
    let size = verdict.size;
    let footing = run.footing;
    let crossed = crossings(body, run)?;
    // The closure: a crossing one seam meets, where there is one, so the
    // slit's end there is that seam's alone.
    let closure = crossed
        .iter()
        .position(|c| c.seams.iter().flatten().count() == 1)
        .unwrap_or(0);
    let turned = |i: usize| (i + closure) % crossed.len();
    let parts: Vec<Part> = (0..crossed.len()).map(|i| run.parts[turned(i)]).collect();
    let crossed: Vec<At> = (0..crossed.len()).map(|i| crossed[turned(i)]).collect();
    let (Some(first), Some(start)) = (parts.first().copied(), crossed.first().copied()) else {
        unreachable!("a grown run has at least the edge it was grown from")
    };
    let named = first.edge;
    let unfitted = |refusal: BlendFitError| BlendError::Unfitted {
        edge: named,
        refusal: Box::new(refusal),
    };
    // The battery hands on a run only where the scalar holds the fit.
    let no_fit = || {
        unbuilt_geometry(
            EntityId::Edge(named),
            "a band with no closed form at a scalar that derives no fit",
        )
    };
    let lane = T::offset_fit_lane().ok_or_else(no_fit)?;

    // ---- The description, its witness the closure's centre. ----
    let support = |i: usize| -> Result<Surface<T>, BlendError> {
        body.face_surface(first.faces[i])
            .cloned()
            .map_err(|m| surface_missed(first.faces[i], "a grown run's support", m))
    };
    let supports = [support(0)?, support(1)?];
    let Some(on) = (0..2).find(|&i| start.seams[i].is_some()) else {
        unreachable!("every crossing has a seam (`crossings`)")
    };
    let planes = |at: &At| -> Result<[Option<HalfPlane<T>>; 2], BlendError> {
        let mut planes = [None, None];
        for (i, plane) in planes.iter_mut().enumerate() {
            if let Some(seam) = at.seams[i] {
                *plane = Some(half_plane(body, &supports[i], seam, named, band)?);
            }
        }
        Ok(planes)
    };
    let closing = planes(&start)?;
    let Some(plane) = &closing[on] else {
        unreachable!("a half-plane was made for every seam")
    };
    let corner = point_of(body, start.vertex)
        .ok_or_else(|| unresolved(EntityId::Vertex(start.vertex), "a rim vertex"))?;
    let near = nearest_center(run, corner)
        .ok_or_else(|| disagrees(EntityId::Edge(named), "a growth holds its own sections"))?;
    let form = match verdict.kind {
        BlendKind::Fillet => BlendForm::Ball,
        BlendKind::Chamfer => BlendForm::Chamfer,
    };
    let described = [0, 1].map(|i| BlendSupport {
        surface: supports[i].clone(),
        side: match ball_side(footing.convexity, footing.senses[i]) {
            SurfaceSide::Inner => NormalSide::Against,
            SurfaceSide::Outer => NormalSide::Along,
        },
    });
    let description = lane
        .blend_across(
            form,
            described,
            size.get(),
            near,
            (plane.frame.origin(), plane.frame.axis()),
        )
        .map_err(unfitted)?;
    let witness = description.witness;
    // The witness is on the edge's own branch where it lies on the path
    // through one of the growth's sections.
    if !in_a_section(run, witness) {
        return Err(unfitted(BlendFitError::SpineLost {
            at: near.to_array(),
        }));
    }

    // ---- The fit, once round from there. ----
    let (carrier, t0, t1) = carrier_of(body, first.edge)?;
    let along = if first.forward {
        carrier.deriv(t0)
    } else {
        -carrier.deriv(t1)
    };
    let stretch = SpineStretch {
        start: witness,
        along,
        end: StretchEnd::Closes,
    };
    let spec = lane
        .fit_blend_spec(Arc::new(description), stretch, tol)
        .map_err(unfitted)?;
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

    // ---- Where each crossing is along each support's row: at the seam's
    // half-plane, and on a support with no seam there, beside the other's.
    // The closure is the row's two ends. ----
    let mut places: Vec<[T; 2]> = Vec::with_capacity(parts.len() + 1);
    for (ix, at) in crossed.iter().enumerate() {
        let planes = planes(at)?;
        let mut own = [None, None];
        for i in 0..2 {
            if let (Some(plane), Some(seam)) = (&planes[i], at.seams[i]) {
                let named = parts[ix].edge;
                own[i] = Some(crossing(
                    body,
                    &rows[i],
                    plane,
                    (seam, named),
                    ix == 0,
                    band,
                )?);
            }
        }
        places.push(match own {
            [Some(a), Some(b)] => [a, b],
            [Some(a), None] | [None, Some(a)] => [a, a],
            [None, None] => unreachable!("every crossing has a seam (`crossings`)"),
        });
    }
    places.push([T::one(); 2]);
    for (pair, part) in places.windows(2).zip(&parts) {
        for (from, to) in pair[0].iter().zip(&pair[1]) {
            // A pick's check: the crossings come in the run's order along
            // the band, or the reading is another rim's.
            if certified_lo(*to - *from) <= 0.0 {
                return Err(disagrees(
                    EntityId::Edge(part.edge),
                    "a fitted band's crossings out of the run's order",
                ));
            }
        }
    }

    // ---- The carve. Each trim runs with its support's loop, as the
    // edge's own half there does. ----
    let mut arcs = Vec::with_capacity(parts.len());
    let mut trims = Vec::with_capacity(parts.len());
    for (ix, part) in parts.iter().enumerate() {
        let (plus, minus) = halves_of(body, part.edge)
            .ok_or_else(|| unresolved(EntityId::Edge(part.edge), "a rim arc"))?;
        let halves = if body.face_of_half_edge(plus) == Some(part.faces[0]) {
            [plus, minus]
        } else {
            [minus, plus]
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
        .zip(&parts)
        .map(|((at, places), part)| {
            let foot = |i: usize| {
                let from =
                    at.seams[i].map_or(Side::Strut, |live| Side::Seam { live, source: None });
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
    let sense = sense(body, &fit, first.faces, &rows, named)?;
    Ok(Plan {
        cycle: Cycle {
            arcs,
            crossings: planned,
            closure: 0,
            supports: faces,
            size,
            ring: None,
        },
        slot,
        sense,
        fit,
        trims,
    })
}

/// The middle of the growth's section whose centre is nearest `corner`, a
/// proposal for the ball's centre beside it.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a proposal
fn nearest_center<T: Decide + Bounds>(run: &GrownRun, corner: Point3<T>) -> Option<Point3<f64>> {
    let corner = [corner.x, corner.y, corner.z].map(middle_of);
    let far = |p: &Point3<f64>| {
        let d = [p.x - corner[0], p.y - corner[1], p.z - corner[2]];
        d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
    };
    run.growth
        .sections()
        .iter()
        .map(|s| {
            Point3::new(
                middle_of(s.center.x),
                middle_of(s.center.y),
                middle_of(s.center.z),
            )
        })
        .min_by(|a, b| far(a).total_cmp(&far(b)))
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

/// **Where a support's row crosses the half-plane of its `seam`**, on the
/// seam: the one crossing whose point the seam's own span holds. At the
/// closure that is the row's two ends, and the answer the first.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a bracket read
// only to pick the crossing on the seam
fn crossing<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    row: &Curve3<T>,
    plane: &HalfPlane<T>,
    (seam, named): (EdgeKey, EdgeKey),
    closes: bool,
    band: Band,
) -> Result<T, BlendError> {
    let at = EntityId::Edge(seam);
    let span = Span::new(row, (T::zero(), T::one()));
    let surface = Surface::Plane { frame: plane.frame };
    let read = cross(&span, &surface, band)
        .map_err(|_| unbuilt_geometry(at, "where a fitted band's edge crosses a support's seam"))?;
    if !matches!(read.pose, Pose::Apart | Pose::Isolated(_)) {
        return Err(unbuilt_geometry(
            at,
            "a fitted band's edge that runs along a support's seam",
        ));
    }
    let (mut inside, mut ends) = (Vec::new(), Vec::new());
    for met in &read.meetings {
        let (t, end) = match met.on_span {
            OnSpan::Inside => {
                let stored = met.place.stored(&span, &surface, band).map_err(|_| {
                    unbuilt_geometry(at, "where a fitted band's edge crosses a support's seam")
                })?;
                (stored.at(), None)
            }
            OnSpan::End(end) | OnSpan::Joined { end, .. } => (
                match end {
                    SpanEnd::Start => T::zero(),
                    SpanEnd::Stop => T::one(),
                },
                Some(end),
            ),
        };
        let p = row.eval(t);
        if !plane.holds(p) || split_param_in_span(body, seam, p)?.is_none() {
            continue;
        }
        if matches!(met.kind, MeetingKind::Touch { .. }) {
            return Err(unbuilt_geometry(
                at,
                "a fitted band's edge that touches a support's seam",
            ));
        }
        match end {
            Some(end) => ends.push(end),
            None => inside.push(t),
        }
    }
    match (closes, &inside[..], &ends[..]) {
        // The row is closed, so its two ends are one point, which the
        // reader may tell as either or as both.
        (true, [], [_, ..]) => Ok(T::zero()),
        (false, [t], []) => Ok(*t),
        _ => Err(unbuilt_chain(
            named,
            "a support's seam does not cross the band's edge on it exactly once",
        )),
    }
}

/// The band face's sense: the fit's chart normal beside the material, read
/// at the closure's middle, where the two supports' outward normals sum to
/// a direction out of the solid. The fit's own normal is never far enough
/// from the band's for the sign to turn.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a pick, refused
// where it is not certain
fn sense<T: Decide + Bounds>(
    body: &Body<T>,
    fit: &NurbsSurface<T>,
    faces: [FaceKey; 2],
    rows: &[StatedCurve<T>; 2],
    named: EdgeKey,
) -> Result<FaceSense, BlendError> {
    let out = |i: usize| {
        outward(body, faces[i], rows[i].eval(T::zero()))
            .map_err(|m| surface_missed(faces[i], "a grown run's support", m))
    };
    let out = out(0)? + out(1)?;
    let jet = fit.ders(T::zero(), T::from_f64(0.5));
    let along = jet.du.cross(jet.dv).dot(out);
    if certified_lo(along) > 0.0 {
        Ok(FaceSense::ALONG)
    } else if certified_hi(along) < 0.0 {
        Ok(!FaceSense::ALONG)
    } else {
        Err(unbuilt_geometry(
            EntityId::Edge(named),
            "which way a fitted band's chart looks",
        ))
    }
}
