//! Reduction step (ch. 14 `splitgenerate`, re-derived): the operand
//! gate (F5 → the C5 table, M5 PR 5), the cached vertex-vs-plane
//! trilean sweep (F6), and crossing insertion through the certified
//! `split_edge` lane, at the meetings the curve × face crossing reading
//! finds.

use geom_brep::curve_face::{CrossWhy, OnSpan, Pose, cross};
use geom_brep::curve_pair::{MeetFault, Span};
use geom_core::{Band, Decide, Margin, Point3, Sign, Tol};
use slotmap::SecondaryMap;
use std::collections::BTreeMap;

use super::{PlaneSide, SplitPlane, SplitReduceError};
use crate::body::Body;
use crate::entity::{EdgeKey, VertexKey};
use crate::geometry::PointKey;
use crate::null::CurveGeom;
use crate::validate::decide;
use crate::vertex_section::VertexRefusal;

/// **The carrier gate, scoped to what the plane can reach** (C12.1:
/// the gate retires per arm, never wholesale).
///
/// A face passes if the split pipeline executes its `(kind × plane)`
/// arm — `Plane`, `Cylinder` and `Cone` ([`armed`]). A face of any other kind
/// (`Sphere`, `Torus`, `Nurbs`, `Approx`) refuses typed only when the
/// plane MAY meet it: when its padded reach along the plane's normal
/// (`census::face_reach_toward`, the face's cover at this body's
/// scalar, with a sphere face's pole-side cut along the normal) is not
/// definitely on one side of the plane
/// ([`reach_clears`]). Behind a reach that clears, the face has no
/// vertex on or across the plane, no edge crossing it and no section
/// through it, so every later stage carries it through whole. The
/// reach is the face's STORED locus, so an `Approx` face clears by its
/// fit, which is the geometry there is to cut; one the plane may meet
/// refuses by kind, since an arm executed against the fit would cut
/// the approximation, not the surface the modeller described.
///
/// The reach is read along the plane's normal, never in the world's
/// axes, so whether a cut clears a face is a fact about the two of
/// them and not about how the body is turned.
///
/// Edge carriers: `Line`, `Circle`, `Ellipse` and `Spiric` pass. A
/// spline carrier refuses typed only when the plane may meet it
/// ([`edge_clears`]). A face whose surface key, or an edge whose curve
/// key, does not resolve is a torn body and panics (the operand is a
/// public body, at rest), and so does a null edge: every door that
/// reaches here holds its body tier-2 clean first (a finished operand,
/// or a test-support door's own read), and tier 2 refuses one.
pub(super) fn carrier_gate<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    band: Band,
) -> Result<(), SplitReduceError> {
    for face in body.face_views() {
        let face_key = face.key();
        // The split's one read of every face's surface: a pending slot
        // is refused here, so no reader past the gate meets one.
        let surface = face
            .surface()
            .map_err(|crate::Pending| SplitReduceError::PendingFace { face: face_key })?;
        let kind = surface.kind();
        if !armed(kind)
            && !reach_clears(
                crate::census::face_reach_toward(body, face_key, band, plane.normal),
                plane,
                band,
            )
        {
            return Err(SplitReduceError::CurvedBooleanUnsupported {
                face: face_key,
                kind,
            });
        }
    }
    for view in body.edge_views() {
        let edge_key = view.key();
        match view.curve() {
            CurveGeom::Certified(curve) => match curve.carrier() {
                geom::Curve3::Line(_)
                | geom::Curve3::Circle(..)
                | geom::Curve3::Ellipse(..)
                | geom::Curve3::Spiric { .. } => {}
                // No crossing-root arm reads a spline.
                geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
                    if !edge_clears(body, edge_key, plane, band) {
                        return Err(SplitReduceError::CurvedEdgeUnsupported { edge: edge_key });
                    }
                }
            },
            CurveGeom::NullScaffold(_) => unreachable!(
                "{edge_key:?} is a null edge, and every door reaching here holds its body tier-2 \
                 clean, which refuses a null edge at rest"
            ),
        }
    }
    Ok(())
}

/// **Whether the split executes a face's `(kind × plane)` arm**: a
/// plane, a cylinder or a cone, which [`carrier_gate`] lets the plane
/// cut. Every other kind passes the gate only clear of the plane.
///
/// The finish's half-space postcondition reads the same set
/// (`super::finish::held_in_half_space`): each armed kind is ruled, its
/// offset from a plane affine along each ruling, so a face of it is read
/// by its edges, and a face of any other kind by its reach. A kind armed
/// here must therefore be ruled, or that read reads it wrongly.
pub(super) const fn armed(kind: geom::SurfaceKind) -> bool {
    match kind {
        geom::SurfaceKind::Plane | geom::SurfaceKind::Cylinder | geom::SurfaceKind::Cone => true,
        geom::SurfaceKind::Sphere
        | geom::SurfaceKind::Torus
        | geom::SurfaceKind::Spindle
        | geom::SurfaceKind::Nurbs
        | geom::SurfaceKind::Approx => false,
    }
}

/// Whether the plane certainly misses an edge: behind its own reach
/// (its cover's, `boolean::crate::cover::edge_cover`) or behind the reach of
/// either face it
/// bounds, since an edge lies on both its faces. A spline edge's own
/// reach is its control net's hull (its cover), which its faces'
/// reaches may beat. Each reach is read along the plane's normal.
///
/// `edge` is one the gate's arena walk read out of the at-rest operand,
/// so it is proven, and its halves and their faces are links, which
/// panic on a miss ([`crate::live::OPERATORS_KEEP_LINKS`]).
fn edge_clears<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    plane: &SplitPlane<T>,
    band: Band,
) -> bool {
    let e = crate::live::proven(&body.edges, edge, crate::entity::EntityId::Edge);
    let reach = crate::cover::edge_cover(body, edge)
        .ok()
        .map(|cover| cover.range_along(plane.normal.get()));
    reach_clears(reach, plane, band)
        || [e.he_plus, e.he_minus].into_iter().any(|he| {
            let face = body.face_of_linked(he);
            reach_clears(
                crate::census::face_reach_toward(body, face, band, plane.normal),
                plane,
                band,
            )
        })
}

/// K name: an unarmed entity's padded reach, its distance from the
/// split plane along the plane's normal (metres).
const SPLIT_GATE_BOX_SIDE: &str = "split_gate_box_side";

/// Whether the plane certainly misses a reach along its normal, bounds
/// on `n·p`: the reach's gap from the plane's own offset along that
/// normal, less the boolean sweep's pad, decided definitely positive.
/// No reach (an entity the reach lane cannot bound) answers `false`.
fn reach_clears<T: Decide>(reach: Option<(T, T)>, plane: &SplitPlane<T>, band: Band) -> bool {
    reach_gaps(reach, plane, band).is_some_and(|(above, below)| {
        matches!(
            decide(SPLIT_GATE_BOX_SIDE, Margin::of(above.max(below)), band),
            Ok(Sign::Positive)
        )
    })
}

/// K name: a finished side's face reach, its gap from the split plane on
/// the side's side (metres).
const SPLIT_SIDE_FACE_REACH: &str = "split_side_face_reach";

/// Whether the plane certainly misses a reach on `side`, the reach lying
/// wholly there: [`reach_clears`] read toward that side alone. `On`
/// clears nothing.
pub(super) fn reach_clears_on<T: Decide>(
    reach: Option<(T, T)>,
    plane: &SplitPlane<T>,
    side: PlaneSide,
    band: Band,
) -> bool {
    let gap = reach_gaps(reach, plane, band).and_then(|(above, below)| match side {
        PlaneSide::Above => Some(above),
        PlaneSide::Below => Some(below),
        PlaneSide::On => None,
    });
    gap.is_some_and(|gap| {
        matches!(
            decide(SPLIT_SIDE_FACE_REACH, Margin::of(gap), band),
            Ok(Sign::Positive)
        )
    })
}

/// A reach's gaps from the plane above and below it, each less the
/// boolean sweep's pad.
fn reach_gaps<T: Decide>(
    reach: Option<(T, T)>,
    plane: &SplitPlane<T>,
    band: Band,
) -> Option<(T, T)> {
    let (lo, hi) = reach?;
    let pad = crate::boxes::sweep_pad_width(band).at::<T>();
    // The reach is `n·p`, and the world origin's own offset from the
    // plane turns it into `n·(p − q)`.
    let origin = geom::plane_offset(
        plane.origin,
        plane.normal.get(),
        Point3::new(T::zero(), T::zero(), T::zero()),
    );
    Some((lo + origin - pad, T::zero() - (hi + origin) - pad))
}

/// F6: classify every vertex against the plane through the
/// `split_vertex_side` trilean (margin = signed distance in meters,
/// linear band), then each vertex that reads ON against the sections
/// the plane ends at it ([`crate::vertex_section`]), its walk reading
/// the far vertices' offset verdicts. One offset evaluation per vertex
/// (the book recomputes per incident edge). In-band ⇒ typed
/// [`SplitReduceError::SliverVertex`] (the offset) or
/// [`SplitReduceError::SliverSection`] (the section), never a snap.
pub(super) fn classify_vertices<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    band: Band,
) -> Result<RecordedSides, SplitReduceError> {
    let tips = crate::sector_shape::SlitTips::of(body);
    classify_vertices_margined(body, plane, &tips, band)
        .map(|(sides, on, _, on_plane)| (sides, on, on_plane))
}

/// Each vertex's side, the ON vertices in arena order, and the vertices
/// whose offset from the plane was decided Zero ([`classify_vertices`]).
pub(super) type RecordedSides = (
    SecondaryMap<VertexKey, PlaneSide>,
    Vec<VertexKey>,
    SecondaryMap<VertexKey, ()>,
);

/// Each vertex's side, the ON vertices in arena order, the margin each
/// ON vertex was decided Zero on, and the vertices whose offset from the
/// plane was decided Zero, the record [`insert_crossings`] reads ahead of
/// the crossing reading ([`classify_vertices_margined`]).
pub(super) type MarginedSides = (
    SecondaryMap<VertexKey, PlaneSide>,
    Vec<VertexKey>,
    SecondaryMap<VertexKey, geom_core::MarginDiag>,
    SecondaryMap<VertexKey, ()>,
);

/// [`classify_vertices`], with the margin each ON vertex was decided
/// Zero on: the coincidence a pinch records ([`crate::coincidence`]) —
/// its section reading where one was read, else its offset. `tips` are
/// `body`'s slit tips.
pub(super) fn classify_vertices_margined<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    plane: &SplitPlane<T>,
    tips: &crate::sector_shape::SlitTips,
    band: Band,
) -> Result<MarginedSides, SplitReduceError> {
    let side_of = PlaneSide::of_sign;
    let mut offsets = SecondaryMap::new();
    let mut zero = Vec::new();
    for (vertex_key, p) in body.vertex_points() {
        let offset = geom::plane_offset_rounded(plane.origin, plane.normal.get(), p);
        let decided = crate::validate::decide_reported(
            "split_vertex_side",
            geom_core::Margin::of(offset.value),
            band,
        )
        .map_err(|diag| SplitReduceError::SliverVertex {
            vertex: vertex_key,
            diag,
        })?;
        if decided.sign == Sign::Zero {
            zero.push((vertex_key, p, offset, decided));
        }
        offsets.insert(vertex_key, side_of(decided.sign));
    }
    let mut sides = offsets.clone();
    let on_plane: SecondaryMap<VertexKey, ()> = zero.iter().map(|z| (z.0, ())).collect();
    let mut on_vertices = Vec::new();
    let mut on_margins = SecondaryMap::new();
    let section_plane = || {
        Ok(crate::vertex_section::SectionPlane {
            origin: plane.origin,
            normal: plane.normal,
            reference: geom_brep::ReferenceNormal::of_split_plane(plane.normal.get()),
        })
    };
    for (vertex_key, p, offset, on_plane) in zero {
        let far =
            |far| {
                offsets.get(far).copied().ok_or(VertexRefusal::Walk(
                    SplitReduceError::UnrecordedSide { vertex: far },
                ))
            };
        let decided = crate::vertex_section::read_sections(
            (body, tips),
            (vertex_key, p),
            section_plane,
            (
                crate::vertex_section::Offset {
                    value: offset,
                    normal: plane.normal.get(),
                },
                on_plane,
                far,
            ),
            band,
        )
        .map_err(|refusal| match refusal {
            VertexRefusal::Offset(diag) => SplitReduceError::SliverVertex {
                vertex: vertex_key,
                diag,
            },
            VertexRefusal::Section(diag) => SplitReduceError::SliverSection {
                vertex: vertex_key,
                diag,
            },
            VertexRefusal::Walk(e) => e,
            VertexRefusal::Star(fault) => fault.split_refusal(vertex_key, band),
            VertexRefusal::Side { face, diag } => SplitReduceError::SliverSector {
                vertex: vertex_key,
                face,
                reading: crate::splitting::SectorReading::Escalated(diag),
            },
            VertexRefusal::Plane(what) => unreachable!(
                "{vertex_key:?}: the split plane reads into the table whole, yet {what}"
            ),
        })?;
        if decided.sign == Sign::Zero {
            on_vertices.push(vertex_key);
            on_margins.insert(vertex_key, decided.margin);
        }
        sides.insert(vertex_key, side_of(decided.sign));
    }
    Ok((sides, on_vertices, on_margins, on_plane))
}

/// **Crossing insertion**: every edge's carrier read against the plane
/// by the curve × face crossing reading ([`cross()`]), independent of the
/// vertex sides:
///
/// - `Lies` and `Apart` insert nothing: an edge in the plane has its
///   ends ON through the vertex sides.
/// - Each meeting strictly inside the span, a crossing or the pose's
///   touch, splits the edge, ascending: the first split leaves the parent
///   with `[t₀, tₐ]` and mints the trailing child `[tₐ, t₁]`, on which
///   the next lies. A touch leaves a same-side ON contact for the sector
///   classification (the graze net).
/// - The vertex sides are a record ([`classify_vertices`]), read ahead of
///   the crossing reading. A line's residual is affine, so a line with an
///   end recorded ON the plane has its one root there and is not read. A
///   vertex whose offset from the plane is decided zero holds
///   the carrier's root at that end: a meeting there, or a window the
///   placement reads at it, and nothing is inserted there.
/// - Vertex sides decided opposite past the band, while the reading
///   finds no meeting inside the span and none at an end, contradict
///   each other ([`MeetFault::Contradiction`]): a kernel fault, never a
///   pose.
/// - A spline carrier's span is read by the table's ring composite, and
///   each crossing it stores is admitted at the store
///   ([`stored_crossing`]).
/// - Any window is [`SplitReduceError::CrossingEscalated`].
/// - Two line edges ending on one pair of point keys are one segment by
///   structure, so they cross the plane at one point: the later crossing
///   lands on the earlier's point and shares its key, as an op's copies
///   of one vertex do. Each half-pair then ends on one key at both
///   bounds, and the census infers no record from shared bounds, so the
///   operand's `EdgeEdge` record of the pair is owed on both half-pairs,
///   carried through the split's lineage.
///
/// Every split is certified by `split_edge` itself (the span's place of
/// the parameter and the children's re-certification). New vertices are
/// ON by the decision that placed them: a crossing root lies on the
/// plane, and a touch within the band of it by the pose's `Tangent`.
/// Their verdicts are cached without re-measuring. Returns each piece a
/// split minted with the edge it was split from, `(new edge,
/// divided-from edge)` in mint order, each checked as it was minted
/// ([`SplitReduceError::LineageRow`] where an earlier row names it), and
/// each edge the reading found lying in the plane with the margin that
/// decided it (`Pose::Lies`), which the split's row of the edge carries
/// (`super::edge_in_plane`).
pub(super) fn insert_crossings<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    plane: &SplitPlane<T>,
    (sides, on_vertices, on_plane): (
        &mut SecondaryMap<VertexKey, PlaneSide>,
        &mut Vec<VertexKey>,
        &SecondaryMap<VertexKey, ()>,
    ),
    tol: Tol,
) -> Result<
    (
        crate::lineage::SplitEdgeDivisions,
        BTreeMap<crate::entity::EdgeKey, geom_core::MarginDiag>,
    ),
    SplitReduceError,
> {
    let mut lies = BTreeMap::new();
    let mut pieces =
        crate::lineage::SplitEdgeDivisions::new(crate::lineage::LineageRows::EdgeDivisions(None));
    let band = geom_core::Band::linear(tol)?;
    let surface = plane.surface();
    // Snapshot: splitting adds edges; only operand edges can cross (a
    // split child's remaining crossing is handled through the parent's
    // root list below).
    let snapshot: Vec<_> = body.edges().map(|(k, e)| (k, e.clone())).collect();
    // The crossing minted on each segment, by its two ends' point keys:
    // a later line edge on the segment lands its crossing on that
    // vertex's point key.
    let mut segment_crossings: BTreeMap<[PointKey; 2], VertexKey> = BTreeMap::new();
    for (edge_key, edge) in snapshot {
        let start = |body: &Body<T>, he, slot| {
            crate::live::linked(
                &body.half_edges,
                he,
                crate::entity::EntityId::HalfEdge,
                crate::entity::EntityId::Edge(edge_key),
                slot,
            )
            .start
        };
        let u = start(body, edge.he_plus, "he_plus");
        let v = start(body, edge.he_minus, "he_minus");
        // The snapshot's record is the live one: no `split_edge` before
        // this one touched this edge. So the edge resolves and its curve
        // is a link, and a miss panics (`live::OPERATORS_KEEP_LINKS`).
        let curve = match body.proven_edge(edge_key).curve() {
            CurveGeom::Certified(c) => c.clone(),
            CurveGeom::NullScaffold(_) => unreachable!(
                "{edge_key:?} is a null edge, and every door reaching here holds its body tier-2 \
                 clean, which refuses a null edge at rest"
            ),
        };
        let params = curve.params();
        let refused = |fault| SplitReduceError::CrossingEscalated {
            edge: edge_key,
            fault,
        };
        // Whether each end's vertex is recorded on the plane, the start's
        // first, and whether either is.
        let ends_recorded = (on_plane.contains_key(u), on_plane.contains_key(v));
        let recorded = ends_recorded.0 || ends_recorded.1;
        let opposite_sides = matches!(
            (sides[u], sides[v]),
            (PlaneSide::Above, PlaneSide::Below) | (PlaneSide::Below, PlaneSide::Above)
        );
        // A line's residual is affine: an end recorded ON the plane is its
        // one root.
        if matches!(curve.carrier(), geom::Curve3::Line(_))
            && (sides[u] == PlaneSide::On || sides[v] == PlaneSide::On)
        {
            continue;
        }
        let (roots, at_end) =
            match edge_roots(curve.carrier(), params, &surface, ends_recorded, band) {
                Ok(Err(margin)) => {
                    lies.insert(edge_key, margin);
                    continue;
                }
                Ok(Ok(found)) => found,
                Err(fault) => return Err(refused(fault)),
            };
        // Sides decided opposite past the band: both offsets read off the
        // plane, not a section's side of a vertex on it.
        let opposite = !recorded && opposite_sides;
        if opposite && roots.is_empty() && !at_end {
            return Err(refused(CrossWhy::Method {
                door: geom_brep::curve_face::Door::PlaneCrossing,
                fault: MeetFault::Contradiction {
                    readings: "an edge's vertices decided on opposite sides of the split plane, \
                               and its carrier meeting the plane nowhere on its span",
                },
            }));
        }
        // A line edge's two ends' point keys, where it crosses once and
        // they are two.
        let segment = match (curve.carrier(), roots.len()) {
            (geom::Curve3::Line(_), 1) => {
                let key = |vk: VertexKey| {
                    body.get_vertex(vk)
                        .unwrap_or_else(|| unreachable!("{vk:?} ends a live edge"))
                        .point
                };
                let mut ends = [key(u), key(v)];
                ends.sort();
                (ends[0] != ends[1]).then_some(ends)
            }
            _ => None,
        };
        let mut target = edge_key;
        let span = Span::new(curve.carrier(), params);
        for place in roots {
            let t = stored_crossing(&place, &span, &surface, band).map_err(refused)?;
            // Any refusal here (in practice the certification lane's
            // strict-row ResidualExceeded) gets the crossing site
            // attached; the typed Euler error stays nested whole.
            let landing = segment.and_then(|ends| segment_crossings.get(&ends).copied());
            let created = match landing {
                Some(onto) => body.split_edge_onto(target, t, onto, tol),
                None => body.split_edge(target, t, tol),
            }
            .map_err(|source| SplitReduceError::CrossingInsertion {
                edge: target,
                endpoints: (u, v),
                source: Box::new(source.from_driver()),
            })?;
            if let (None, Some(ends)) = (landing, segment) {
                segment_crossings.insert(ends, created.vertex);
            }
            sides.insert(created.vertex, PlaneSide::On);
            on_vertices.push(created.vertex);
            pieces
                .push((created.new_edge, target))
                .map_err(SplitReduceError::LineageRow)?;
            target = created.new_edge;
        }
    }
    Ok((pieces, lies))
}

/// **A crossing the split stores**: a solved root as the table read it,
/// and a proposed one through the storing door
/// ([`geom_brep::curve_face::StoresCrossing`], DUAL-DESIGN DL5.2):
/// admitted by the scalar's own check where it certifies, and at a dual
/// by its base's on the value channel, with the tangent of the equation
/// the root solves. Which it is is
/// the place's shape, whatever the carrier's kind.
fn stored_crossing<T: Decide + geom_brep::curve_face::StoresCrossing>(
    place: &geom_brep::curve_face::Place<T>,
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<T, CrossWhy> {
    use geom_brep::curve_face::{Place, StoreRefusal};
    use geom_core::solved::Unadmitted;
    let fault = |door, fault| CrossWhy::Method { door, fault };
    place
        .stored(span, surface, band)
        // Inside the span at every candidate within its reach, by the
        // table's placement: the split's interiority follows, and the
        // bound is dropped.
        .map(|stored| stored.into_parts().0)
        .map_err(|why| {
            let door = match place {
                Place::Proposed(found) => found.door(),
                // A solved place is stored as it is.
                Place::Solved { .. } => geom_brep::curve_face::Door::PlaneCrossing,
            };
            match why {
                StoreRefusal::Unadmitted(Unadmitted::Undecided(diag))
                | StoreRefusal::FlatSlope(Some(diag))
                | StoreRefusal::Unbracketed(Some(diag)) => fault(door, MeetFault::Escalated(diag)),
                StoreRefusal::FlatSlope(None) => fault(
                    door,
                    MeetFault::Unsettled(geom_brep::roots::Unsettled::Tangency),
                ),
                StoreRefusal::Unadmitted(Unadmitted::Off { row, .. }) => fault(
                    door,
                    MeetFault::Unsettled(geom_brep::roots::Unsettled::Meter { row }),
                ),
                StoreRefusal::Unadmitted(Unadmitted::Unbounded { .. }) => fault(
                    door,
                    MeetFault::Unsettled(geom_brep::roots::Unsettled::Reach),
                ),
                StoreRefusal::NoFoot | StoreRefusal::NotBuilt { .. } => fault(
                    door,
                    MeetFault::Unsupported {
                        pose: "a searched crossing is not stored at this scalar: its side of \
                               the storing door is not built",
                    },
                ),
                StoreRefusal::Desync => fault(door, MeetFault::Desync),
                StoreRefusal::OutsideBracket { .. } | StoreRefusal::Unbracketed(None) => fault(
                    door,
                    MeetFault::Contradiction {
                        readings: StoreRefusal::UNHELD,
                    },
                ),
            }
        })
}

/// [`edge_roots`]'s answer: each meeting strictly inside the span at its
/// place, and whether a meeting sits at an end.
type EdgeRoots<T> = (Vec<geom_brep::curve_face::Place<T>>, bool);

/// **An edge's meetings with the split plane** ([`insert_crossings`]):
/// `Err` of the deciding margin where the carrier lies in the plane; else
/// the parameters strictly inside the span, ascending, and whether a
/// meeting sits at an end. With an end `recorded` on the plane, a
/// placement window at an end (a root in band of it, or two roots in band
/// of each other there: the window's centre the span reads at an end or
/// in band of one) is that vertex's, read by its record, and the
/// meetings outside the windows stand. A meeting the span's end rule
/// gives an end by a run decided on the plane
/// (`geom_brep::curve_face::OnSpan::Joined`) is that end's vertex's by
/// that vertex's own record (`ends_recorded`, the start's first); without
/// it the run contradicts the vertex's reading, and refuses.
fn edge_roots<T: geom_brep::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    params: (T, T),
    surface: &geom::Surface<T>,
    ends_recorded: (bool, bool),
    band: Band,
) -> Result<Result<EdgeRoots<T>, geom_core::MarginDiag>, CrossWhy> {
    let recorded = ends_recorded.0 || ends_recorded.1;
    let read = |meetings: Vec<geom_brep::curve_face::Meeting<T>>, at_end: bool| {
        let mut roots = Vec::new();
        let mut at_end = at_end;
        for m in meetings {
            match m.on_span {
                OnSpan::Inside => roots.push(m.place),
                // An end's meeting by its run stands on that end of the
                // carrier being on the plane, which is that end's own
                // vertex's record here: the other end's says nothing of it.
                OnSpan::Joined { end, .. }
                    if !match end {
                        geom_brep::curve_pair::SpanEnd::Start => ends_recorded.0,
                        geom_brep::curve_pair::SpanEnd::Stop => ends_recorded.1,
                    } =>
                {
                    return Err(CrossWhy::Method {
                        door: geom_brep::curve_face::route(carrier.kind(), surface.kind()).door,
                        fault: MeetFault::Contradiction {
                            readings: "an edge's carrier reaching the split plane along a run \
                                       from its end, and that end's vertex not recorded on the \
                                       plane",
                        },
                    });
                }
                OnSpan::End(_) | OnSpan::Joined { .. } => at_end = true,
            }
        }
        Ok(Ok((roots, at_end)))
    };
    match cross(&Span::new(carrier, params), surface, band) {
        Ok(found) => match found.pose {
            Pose::Lies(margin) => Ok(Err(margin)),
            // No meeting: sides decided opposite across it contradict it.
            Pose::Apart => Ok(Ok((Vec::new(), false))),
            Pose::Tangent(_) | Pose::Isolated(_) | Pose::Through(_) => read(found.meetings, false),
        },
        Err(refusal) => {
            let span = Span::new(carrier, params);
            let at_an_end = |w: &geom_brep::curve_face::Undecided<T, CrossWhy>| {
                geom_brep::curve_face::window_at_an_end(&span, w, band)
            };
            if recorded && refusal.windows.iter().all(&at_an_end) {
                return read(refusal.found, true);
            }
            let Some(why) = refusal
                .windows
                .iter()
                .find(|w| !(recorded && at_an_end(w)))
                .map(|w| w.why)
            else {
                unreachable!("a crossing refusal holds a window")
            };
            Err(why)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_brep::curve_face::{CrossWhy, PoseRefusal, PoseRung, cross};
    use geom_brep::curve_pair::Span;
    use geom_core::{Band, Point3, Vec3};

    /// **A run-joined end is its own vertex's, by that vertex's record.**
    /// A line whose start stands `0.5ε` off a plane it crosses `K/2·ε`
    /// along: the crossing is the start's meeting, by its run. With the
    /// start's vertex recorded on the plane it is that vertex's, and
    /// nothing is inserted. With only the stop's recorded, the run's end
    /// has no record, and the two readings contradict. Red where any
    /// recorded end stands for the joined one.
    #[test]
    fn a_joined_end_is_read_by_its_own_vertexs_record() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (zero, k) = (band.zero(), band.k());
        let along = 0.5 * k * zero;
        let sin = 0.5 * zero / along;
        let line = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.5 * zero),
            geom_core::UnitVec3::squared(Vec3::new(f64::sqrt(1.0 - sin * sin), 0.0, -sin)),
        );
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let read = |recorded| super::edge_roots(&line, (0.0, 1.0), &plane, recorded, band);
        let own = read((true, false));
        assert!(
            matches!(&own, Ok(Ok((roots, true))) if roots.is_empty()),
            "the start's vertex recorded: {own:?}"
        );
        for recorded in [(false, true), (false, false)] {
            let other = read(recorded);
            assert!(
                matches!(
                    other,
                    Err(CrossWhy::Method {
                        fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                        ..
                    })
                ),
                "the ends recorded {recorded:?}: {other:?}"
            );
        }
    }

    /// **The ring composite's in-band meeting is no ordering question at
    /// the split** ([`super::super::window_reading`]): its `Touch` is a
    /// stretch where a spline edge meets the plane in band, not two roots
    /// the band cannot order, so the split asks whether the plane cuts the
    /// edge, grazes it or misses it and ends on its own lever, with no
    /// declaration. The same fault at the plane-crossing door stays the
    /// ordering question.
    #[test]
    fn the_composites_in_band_meeting_asks_the_graze_at_the_split() {
        use geom_core::Decide;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let diag = 3e-9_f64.sign_within(band).unwrap_err();
        let render = |door| {
            super::SplitReduceError::CrossingEscalated {
                edge: crate::entity::EdgeKey::default(),
                fault: CrossWhy::Method {
                    door,
                    fault: geom_brep::curve_pair::MeetFault::Touch(diag),
                },
            }
            .render(geom_brep::recourse::Reading::Build)
        };
        let composite = render(geom_brep::curve_face::Door::SplineComposite);
        assert!(
            composite.starts_with(&format!(
                "whether a plane cuts a curved edge, grazes it or misses it is undecided: {}. ",
                diag.payload()
            )) && composite.ends_with(&format!("Recourse: {}", geom_core::SPLIT_PLANE_RECOURSE))
                && !composite.contains("declare"),
            "{composite}"
        );
        let plane = render(geom_brep::curve_face::Door::PlaneCrossing);
        assert!(
            plane.starts_with("which of two crossings on an edge comes first is undecided: "),
            "{plane}"
        );
    }

    /// **A composite window is the recorded end's only when it is read
    /// about that end throughout**
    /// ([`geom_brep::curve_face::window_at_an_end`]). On a unit segment, a
    /// tangency window reaching from before the start to
    /// `0.6` has its centre at the start: the plane-crossing door's
    /// window, a band's reach about a root, is the start's, but the
    /// composite's, a stretch, reaches inside the span and is not. A
    /// stretch in band of the start is the start's at either door, and
    /// one from end to end is neither end's.
    #[test]
    fn a_composite_stretch_into_the_span_is_no_ends_window() {
        use geom_brep::curve_face::{Door, Undecided, window_at_an_end};
        let carrier = geom::Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        });
        let span = Span::new(&carrier, (0.0, 1.0));
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let at = |door, window| {
            window_at_an_end(
                &span,
                &Undecided {
                    window,
                    why: CrossWhy::Method {
                        door,
                        fault: geom_brep::curve_pair::MeetFault::Unsettled(
                            geom_brep::roots::Unsettled::Tangency,
                        ),
                    },
                },
                band,
            )
        };
        let reach = (-0.6, 0.6);
        assert!(
            at(Door::PlaneCrossing, reach),
            "the placement's window is the start's"
        );
        assert!(
            !at(Door::SplineComposite, reach),
            "the stretch reaches inside the span"
        );
        let near = (0.0, 1e-12);
        assert!(at(Door::PlaneCrossing, near) && at(Door::SplineComposite, near));
        let whole = (0.0, 1.0);
        assert!(!at(Door::PlaneCrossing, whole) && !at(Door::SplineComposite, whole));
    }

    /// **Vertex sides decided opposite where the carrier meets the plane
    /// nowhere contradict.** A unit cube with one top corner's point moved
    /// up to `z = 2`, off its edges' carriers, against the plane
    /// `z = 1.5`: each edge at that corner has its ends decided either side
    /// of the plane, while its stored line stays below it, a root past the
    /// span or parallel to the plane. The split refuses
    /// [`MeetFault::Contradiction`](geom_brep::curve_pair::MeetFault::Contradiction),
    /// a kernel fault; reading the sides' interpolation instead would
    /// split the edge at a root its carrier does not have.
    #[test]
    fn sides_opposite_with_no_crossing_contradict() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let top = body
            .vertices
            .iter()
            .map(|(_, v)| v.point)
            .find(|&k| {
                let p = body.points[k];
                p.x > 0.5 && p.y > 0.5 && p.z > 0.5
            })
            .unwrap();
        body.points[top].z = 2.0;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 1.5),
            Vec3::unit_z(),
            tol,
        );
        let (mut sides, mut on, on_plane) = super::classify_vertices(&body, &plane, band).unwrap();
        let got = super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol);
        assert!(
            matches!(
                got,
                Err(crate::SplitReduceError::CrossingEscalated {
                    fault: CrossWhy::Method {
                        fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                        ..
                    },
                    ..
                })
            ),
            "the sides contradict the carrier: {got:?}"
        );
    }

    /// **Sides decided opposite across a carrier apart from the plane
    /// contradict.** A unit cube with both ends of its edge over `(1, 1)`
    /// moved to `z = 1.2`, against the plane `z = 1.1`: that edge has both
    /// ends above and its line below, apart and on one side. Each of the
    /// four edges leaving those corners keeps its line in `z = 0` or
    /// `z = 1`, apart from the plane, with one end above it and one below.
    /// Those are the only edges whose sides are opposite, and their pose is
    /// `Apart`: [`MeetFault::Contradiction`](geom_brep::curve_pair::MeetFault::Contradiction),
    /// on an edge whose line is parallel to the plane, never an edge passed
    /// over.
    #[test]
    fn sides_opposite_across_an_apart_carrier_contradict() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let moved: Vec<_> = body
            .vertices
            .iter()
            .map(|(_, v)| v.point)
            .filter(|&k| {
                let p = body.points[k];
                p.x > 0.5 && p.y > 0.5
            })
            .collect();
        assert_eq!(moved.len(), 2, "the edge over (1, 1)");
        for k in moved {
            body.points[k].z = 1.2;
        }
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 1.1),
            Vec3::unit_z(),
            tol,
        );
        let (mut sides, mut on, on_plane) = super::classify_vertices(&body, &plane, band).unwrap();
        let lines: Vec<_> = body
            .edge_views()
            .map(|e| (e.key(), e.certified().map(|c| c.carrier().clone())))
            .collect();
        let got = super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol);
        let Err(crate::SplitReduceError::CrossingEscalated {
            edge,
            fault:
                CrossWhy::Method {
                    fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                    ..
                },
        }) = got
        else {
            panic!("the sides contradict the apart carrier: {got:?}")
        };
        let Some((_, Some(geom::Curve3::Line(line)))) = lines.iter().find(|(k, _)| *k == edge)
        else {
            panic!("{edge:?} is a line edge of the cube")
        };
        assert!(
            line.dir.get().z.abs() < 1e-12,
            "{edge:?} lies parallel to the plane"
        );
    }

    /// **A root in band of a vertex on the plane is the vertex's; one in
    /// band of a vertex off it refuses.** A unit cylinder-wall sheet over
    /// `u ∈ [4.2, 4.4]`, and a plane through `0.5ε` off its corner `P` at
    /// `u = 4.2`, at a slope of `0.15` along the rim there: each rim
    /// crosses the plane about `3.3ε` from `P` by its chord, in the band's
    /// gap, along a run from the rim's start that is on the plane
    /// throughout: the start's meeting, by the span's end rule. With `P`
    /// on the plane by its offset the meeting is `P`'s record and nothing
    /// is inserted. With `P`'s point moved `100Kε` off the plane (so its
    /// offset is decided off it) and the carrier left where it was, the
    /// run's end has no record on the plane, and the split refuses the
    /// two readings as a contradiction.
    #[test]
    fn a_window_at_a_vertex_on_the_plane_is_the_vertexs_and_elsewhere_refuses() {
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let u0: f64 = 4.2;
        let p = Point3::new(u0.cos(), u0.sin(), 0.0);
        let n = (Vec3::new(-u0.sin(), u0.cos(), 0.0) * 0.15
            + Vec3::new(u0.cos(), u0.sin(), 0.0) * (1.0f64 - 0.15 * 0.15).sqrt())
        .normalize();
        let plane = crate::test_support_fixtures::split_plane(p + n * (0.5 * band.zero()), n, tol);
        let read = |moved: bool| {
            let mut body = crate::body::Body::<f64>::new();
            crate::test_support_fixtures::unit_cyl_sheet(
                &mut body,
                None,
                (u0, u0 + 0.2),
                (0.0, 1.0),
                true,
                tol,
            );
            if moved {
                let k = body
                    .vertices
                    .iter()
                    .map(|(_, v)| v.point)
                    .find(|&k| (body.points[k] - p).norm() < 1e-9)
                    .unwrap();
                body.points[k] = p + n * (100.0 * band.escalate());
            }
            let (mut sides, mut on, on_plane) =
                super::classify_vertices(&body, &plane, band).unwrap();
            let edges = body.edges().count();
            super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol)
                .map(|_| body.edges().count() - edges)
        };
        let on = read(false);
        assert!(matches!(on, Ok(0)), "P on the plane: {on:?}");
        let off = read(true);
        assert!(
            matches!(
                off,
                Err(crate::SplitReduceError::CrossingEscalated {
                    fault: CrossWhy::Method {
                        fault: geom_brep::curve_pair::MeetFault::Contradiction { .. },
                        ..
                    },
                    ..
                })
            ),
            "P off the plane: {off:?}"
        );
    }

    /// **A graze's side is read on its far extreme, and a belly in the
    /// gap keeps its margin, each door that reads the fault ending on it.**
    /// A circle in a plane square to the query plane, at K = 2.
    ///
    /// - Radius 2ε, its centre ε off: the parallel gate passes `R = 2ε`,
    ///   the belly decides the graze (`R − |D| = ε`), and its side is the
    ///   far extreme's sign, `±3ε`, past the band: one touch at the
    ///   nearer extreme, `ε` the other side of the plane. (Read until
    ///   PR 7543's fix pass on the centre's height `D = ±ε`, which decided
    ///   zero and refused; the far extreme stands at least `R` past the
    ///   plane, and the parallel gate passed `R`, so the side no longer
    ///   escalates.)
    /// - Radius 4ε, its centre 2.5ε off: the belly `R − |D| = 1.5ε` lies in
    ///   the gap and refuses, carrying it. Read as a margin, it ends as one:
    ///   the split's lever; the Boolean's edge-on-plane gap with its
    ///   tighter tolerance; the census's coincidence menu, not the defect
    ///   ending a poisoned margin takes.
    ///
    /// At every ε a run at K = 2 admits, either side, either normal.
    #[test]
    fn a_graze_side_is_read_on_its_far_extreme_and_a_belly_in_the_gap_keeps_its_margin() {
        use crate::boolean::refusal_routes::{BooleanDecision, DeclarationRead};
        let circle = |radius: f64, centre: f64| {
            geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, centre),
                    Vec3::unit_x(),
                    Vec3::unit_z(),
                ),
                geom_core::Size::fixture(radius),
                geom_core::Size::fixture(radius),
            ))
        };
        for e in [1e-3, 1e-6, 1e-9, 1e-11] {
            let band = Band::new(e, 2.0 * e).unwrap();
            for (off, nz) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let label = format!("ε = {e:e}, centre {off}·ε, normal {nz}·z");
                let plane = crate::test_support_fixtures::split_plane(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, nz),
                    geom_core::Tol::witness(),
                );
                // The graze: one touch, at the extreme nearer the plane.
                let carrier = circle(2.0 * e, off * e);
                let got = cross(
                    &Span::new(&carrier, (0.0, core::f64::consts::TAU)),
                    &plane.surface(),
                    band,
                )
                .unwrap_or_else(|r| panic!("{label}: the graze refused, {:?}", r.windows[0].why));
                let [touch] = got.meetings.as_slice() else {
                    panic!("{label}: {got:?}");
                };
                assert!(
                    (touch.place.point().z + off * e).abs() <= 1e-6 * e,
                    "{label}: the touch at {:?}, not at the nearer extreme {:e}",
                    touch.place.point(),
                    -off * e
                );
                // The belly in the gap.
                let carrier = circle(4.0 * e, 2.5 * off * e);
                let got = cross(
                    &Span::new(&carrier, (0.0, core::f64::consts::TAU)),
                    &plane.surface(),
                    band,
                );
                let fault = match &got {
                    Err(refusal) => refusal.windows[0].why,
                    Ok(read) => panic!("{label}: {read:?}"),
                };
                let CrossWhy::Pose(PoseRefusal::InBand {
                    rung: PoseRung::BellyGraze,
                    diag,
                }) = fault
                else {
                    panic!("{label}: {got:?}");
                };
                assert_eq!(
                    diag.predicate,
                    Some("curve_face_pose_belly_graze"),
                    "{label}"
                );
                let geom_core::ErrorTextReading::Value(belly) =
                    diag.margin.diagnostic_f64_for_error_text()
                else {
                    panic!("{label}: {diag:?}");
                };
                assert!(
                    (belly - 1.5 * e).abs() <= 1e-6 * e,
                    "{label}: the belly {belly:e}"
                );
                let split = crate::SplitReduceError::CrossingEscalated {
                    edge: crate::EdgeKey::default(),
                    fault,
                }
                .render(geom_brep::recourse::Reading::Build);
                assert!(
                    split.contains("inside the ambiguity band")
                        && split
                            .ends_with(&format!(". Recourse: {}", geom_core::SPLIT_PLANE_RECOURSE)),
                    "{label}: the split's lever: {split}"
                );
                let boolean = crate::BooleanError::Escalated {
                    decision: BooleanDecision::of_plane_coincidence(DeclarationRead::Moot),
                    diag,
                }
                .render(geom_brep::recourse::Reading::Build);
                assert!(
                    boolean.contains("if this gap is intended, tighten the tolerance below")
                        && !boolean.contains("unreadable"),
                    "{label}: the Boolean's sized ending: {boolean}"
                );
                let census = crate::ValidationError::CensusEscalated { cause: diag }
                    .render(geom_brep::recourse::Reading::AtRest);
                assert!(
                    census.ends_with(&format!("Recourse: {}", geom_core::COINCIDENCE_RECOURSE))
                        && !census.contains("defect"),
                    "{label}: the census's coincidence menu: {census}"
                );
            }
        }
    }
}

/// **A crossing past the band of a thin ellipse's fast end splits**
/// (`work/onecopy/a-plane-crossing-past-the-band-of-a-thin-ellipses-fast-end-read-at-the-end.md`,
/// `work/onecopy/the-euler-splits-interiority-gate-meters-an-end-gap-at-the-speed-floor.md`).
/// A planar cap on the half of a 1000 × 1 ellipse (the unit cylinder cut
/// by a plane `cos φ = 10⁻³` off its axis) from one minor vertex to the
/// other, through its major end: its two ends are its fast ends, where it
/// runs 1000 m/rad. A plane square to the major axis, `s` along it from
/// the ends (50, 500 and 5000 zeros), crosses the arc `s` (by chord) from
/// each end. Three readings of the speed floor (1 m/rad), which reads
/// `s/1000` at the end or in band, stood between the crossing and its
/// split, one after the other:
/// - main's plane door placed the root at the end and dropped it;
/// - PR 6687's door placed it inside, and `split_edge`'s interiority gate
///   refused;
/// - with that gate on the span's reading, certification's check 2
///   refused the child from the end to the root (`IntervalNotForward`).
///
/// Each now reads the chord. A cut 10⁵ zeros in splits too, as a control.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod thin_ellipse_rows {
    use geom::{Curve3, Surface};
    use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::body::Body;
    use crate::construction::FaceSurface;
    use crate::euler::{MefSite, MevSite};

    /// The cap, and the ellipse's major direction.
    fn thin_cap(tol: Tol) -> (Body<f64>, Vec3<f64>) {
        let c = 1e-3_f64;
        let s = (1.0 - c * c).sqrt();
        let (axis, major) = (Vec3::new(-s, 0.0, c), Vec3::new(c, 0.0, s));
        let carrier = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), axis, major),
            geom_core::Size::fixture(1.0 / c),
            geom_core::Size::fixture(1.0),
        ));
        let half = core::f64::consts::FRAC_PI_2;
        let span = (half, 3.0 * half);
        let (p0, p1) = (carrier.eval(span.0), carrier.eval(span.1));
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(p0, true).unwrap();
        let wall = body.add_surface(Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        });
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), axis, major),
        });
        let arc = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p1,
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(wall, plane),
                        selector: CurveSelector::Witness(carrier.eval(2.0 * half)),
                    },
                    carrier,
                    param_start: span.0,
                    param_end: span.1,
                },
                tol,
            )
            .unwrap();
        body.mef(
            MefSite::Chords {
                he1: arc.he_minus,
                he2: arc.he_plus,
            },
            EdgeCurveSpec::line_between(p1, p0),
            FaceSurface::Shared {
                key: plane,
                sense: true,
            },
            tol,
        )
        .unwrap();
        (body, major)
    }

    #[test]
    fn a_crossing_at_a_thin_ellipses_fast_end_splits() {
        splits_at_this_runs_band();
    }

    /// The row at ε 1e-12 and 1e-6 whatever ε this run reads: each in a
    /// child process of this test binary at that ε (the child row
    /// [`a_crossing_at_a_thin_ellipses_fast_end_splits_child`]), so a run
    /// at the default ε holds the band's two ends too.
    #[test]
    fn a_crossing_at_a_thin_ellipses_fast_end_splits_at_the_bands_ends() {
        let row = "splitting::classify::thin_ellipse_rows::a_crossing_at_a_thin_ellipses_fast_end_splits_child";
        for eps in [1e-12, 1e-6] {
            let exe = std::env::current_exe().expect("a running test binary has a path");
            let out = std::process::Command::new(&exe)
                .args([row, "--exact", "--ignored", "--test-threads=1"])
                .env(geom_core::tolerance::ENV_EPS, format!("{eps:e}"))
                .env_remove("CAD_AMBIGUITY_K")
                .output()
                .expect("the child row spawns");
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && stdout.contains("1 passed"),
                "at ε = {eps:e} the child row failed or did not run:\n{stdout}\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    /// The child the row above runs at each ε: the row itself.
    #[test]
    #[ignore = "child row: run at a stated ε by a_crossing_at_a_thin_ellipses_fast_end_splits_at_the_bands_ends"]
    fn a_crossing_at_a_thin_ellipses_fast_end_splits_child() {
        splits_at_this_runs_band();
    }

    /// The cuts and the control at the run's own band.
    fn splits_at_this_runs_band() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let cut = |s: f64| {
            let (mut body, major) = thin_cap(tol);
            let plane = crate::test_support_fixtures::split_plane(
                Point3::origin() + major * (-s),
                major,
                tol,
            );
            let (mut sides, mut on, on_plane) =
                super::classify_vertices(&body, &plane, band).unwrap();
            let edges = body.edges().count();
            super::insert_crossings(&mut body, &plane, (&mut sides, &mut on, &on_plane), tol)
                .map(|_| body.edges().count() - edges)
        };
        // The chord past the band; its gap at the floor, `s/1000`, at a
        // twentieth of the zero, half of it, and in the band's gap.
        for s in [50.0, 500.0, 5000.0].map(|k| k * band.zero()) {
            match cut(s) {
                Ok(pieces) => assert_eq!(pieces, 2, "s = {s:e}: both crossings split"),
                Err(e) => panic!("s = {s:e}: both crossings split, not {e:?}"),
            }
        }
        assert_eq!(
            cut(1e5 * band.zero()).unwrap(),
            2,
            "a hundred thousand zeros in, both crossings split"
        );
    }
}

/// **A torn curve panics at the split gate and at the crossing
/// insertion**: the miss is a kernel defect, never an operand's
/// scaffolding.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_rows {
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::entity::EntityId;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    #[test]
    fn a_torn_curve_panics_at_the_gate_and_the_crossing_insertion() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            tol,
        );
        let (edge, curve) = body.edges().next().map(|(k, e)| (k, e.curve)).unwrap();
        let (mut sides, mut on, on_plane) = super::classify_vertices(&body, &plane, band).unwrap();
        body.curves.remove(curve);
        let named = format!("{}'s curve names", EntityId::Edge(edge));
        assert_torn_op_panics("carrier_gate", &mut body, &[&named, ROW_FOUR], |b| {
            super::carrier_gate(b, &plane, band)
        });
        assert_torn_op_panics("insert_crossings", &mut body, &[&named, ROW_FOUR], |b| {
            super::insert_crossings(b, &plane, (&mut sides, &mut on, &on_plane), tol)
        });
    }

    /// **The gate's reads past a face it walked panic on a torn link.**
    /// `edge_clears` reads both faces of an edge the plane crosses, and a
    /// half whose loop was dropped panics naming it, where a read of the
    /// miss as no face would clear the edge on its other face alone.
    /// The gate's face reach (`census::face_reach_toward`) reads the
    /// face's surface, and a dropped one panics naming it, where a read
    /// of the miss as no claim to make would clear the face.
    #[test]
    fn the_gate_panics_on_a_torn_face_of_an_edge_and_a_torn_surface() {
        use crate::live::OPERATORS_KEEP_LINKS;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let fresh = || crate::test_support_fixtures::geometric_cube::<f64>(tol).body;
        let plane = crate::test_support_fixtures::split_plane(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            tol,
        );
        let mut body = fresh();
        let crosses = |b: &crate::body::Body<f64>, e| {
            let (u, v) = b.edge_vertices(e).unwrap();
            let z = |w| b.get_point(b.get_vertex(w).unwrap().point).unwrap().z;
            (z(u) - 0.5) * (z(v) - 0.5) < 0.0
        };
        let (edge, data) = body
            .edges()
            .find(|&(k, _)| crosses(&body, k))
            .map(|(k, e)| (k, e.clone()))
            .unwrap();
        assert!(
            !super::edge_clears(&body, edge, &plane, band),
            "the plane meets an edge it crosses"
        );
        let lost = body.get_half_edge(data.he_plus).unwrap().parent_loop;
        body.loops.remove(lost);
        let named = format!(
            "{}'s parent_loop names {}",
            EntityId::HalfEdge(data.he_plus),
            EntityId::Loop(lost)
        );
        assert_torn_op_panics(
            "edge_clears",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| super::edge_clears(b, edge, &plane, band),
        );

        let mut body = fresh();
        let (face, surface) = body.faces().next().map(|(k, f)| (k, f.surface)).unwrap();
        assert!(
            crate::census::face_reach_toward(&body, face, band, plane.normal).is_some(),
            "a sound face has a reach"
        );
        body.surfaces.remove(surface);
        let named = format!("{}'s surface names", EntityId::Face(face));
        assert_torn_op_panics(
            "face_reach_toward",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| crate::census::face_reach_toward(b, face, band, plane.normal),
        );
    }
}

/// **A ring composite's refusal at an end is read as the end's meeting
/// only where it sits at the end**: review r1's `ulp-start torus`
/// carrier, a straight cubic `LEN` long crossing a ring of 100 × 0.1 at
/// the sine `10⁻²`, read from every float step about `t = 0.37` with its
/// start's vertex recorded. Its crossing stands where geom-brep's exact
/// oracle pins it (`curve_face::composite::end_window_rows`'s `ROOT`),
/// 2.4 bands inside every such span at `2·10⁻¹³`.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod end_window_rows {
    use geom::{NurbsCurve3, Surface};
    use geom_brep::curve_face::{CrossWhy, Door, cross};
    use geom_brep::curve_pair::Span;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// geom-brep's exact oracle's root, closed on adjacent `f64`s.
    const ROOT: (f64, f64) = (0.370_000_000_009_704_34, 0.370_000_000_009_704_4);
    const LEN: f64 = 0.05;

    fn unit(v: Vec3<f64>) -> Vec3<f64> {
        v * (1.0 / v.norm())
    }

    fn thin_ring() -> (geom::Curve3<f64>, Surface<f64>) {
        let (major, minor, sin, t_star) = (100.0, 0.1, 1e-2, 0.37);
        let q = Point3::new(0.13, -0.27, 0.41);
        let d = unit(Vec3::new(0.61, 0.33, -0.2));
        let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
        let n = unit(d * sin + side * (1.0f64 - sin * sin).sqrt());
        let across = unit(n.cross(Vec3::unit_z()));
        let ring = Surface::Torus {
            frame: geom::Frame::new(q - n * (major + minor), across, n),
            ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
        };
        let (a, b) = (q - d * (t_star * LEN), q + d * ((1.0 - t_star) * LEN));
        let control = (0..=3)
            .map(|i| a + (b - a) * (f64::from(i) / 3.0))
            .collect();
        let net = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
            control,
            vec![1.0; 4],
        )
        .unwrap();
        (geom::Curve3::Nurbs(std::sync::Arc::new(net)), ring)
    }

    fn steps() -> impl Iterator<Item = f64> {
        let mut t = 0.37f64;
        for _ in 0..40 {
            t = t.next_down();
        }
        (0..80).map(move |_| {
            let here = t;
            t = t.next_up();
            here
        })
    }

    /// **The crossing inside the span is read or refused typed, never
    /// dropped as the start's meeting.** Where `cross` refuses, `edge_roots`
    /// answers the ring composite's refusal, a crossing inside the span,
    /// or the start's meeting only where the oracle's root lies within the
    /// band of the start. With nothing refused (the crossing found, or the
    /// start's own meeting), the record reads as the walk answered: at
    /// `10⁻⁹` the root stands `5·10⁻⁴` bands from every start, the start's
    /// meeting. Red where a refused end's window is the end alone.
    #[test]
    fn a_crossing_bands_inside_a_refused_start_is_never_read_as_the_starts() {
        let (carrier, ring) = thin_ring();
        for zero in [1e-9, 1e-12, 2e-13] {
            let band = Band::linear_at(Tol::witness(), zero).unwrap();
            let (mut refused, mut at_start) = (0, 0);
            for t0 in steps() {
                let answer = super::edge_roots(&carrier, (t0, 1.0), &ring, (true, false), band);
                if let Ok(Ok((roots, true))) = &answer
                    && roots.is_empty()
                {
                    at_start += 1;
                }
                if cross(&Span::new(&carrier, (t0, 1.0)), &ring, band).is_ok() {
                    continue;
                }
                refused += 1;
                let within = (ROOT.0 - t0) * LEN <= zero;
                match answer {
                    Err(CrossWhy::Method {
                        door: Door::SplineComposite,
                        ..
                    }) => {}
                    Ok(Ok((roots, end))) if !roots.is_empty() || (end && within) => {}
                    other => panic!(
                        "ε {zero:e}, start {t0}: the crossing {ROOT:?} inside the span is \
                         answered {other:?}"
                    ),
                }
            }
            if zero == 1e-9 {
                assert_eq!(at_start, 80, "ε {zero:e}: the start's meeting, read");
            }
            if zero == 2e-13 {
                assert!(
                    refused >= 3,
                    "ε {zero:e}: {refused} refusals, the row's mode"
                );
            }
        }
    }
}

/// Review probe of PR 9249: an edge that stops a float step from its
/// shallow crossing of a 1 km cylinder, its stop's vertex recorded, at
/// the default band.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
mod review_end_window_rows {
    use geom::{NurbsCurve3, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol, Vec3};

    fn unit(v: Vec3<f64>) -> Vec3<f64> {
        v * (1.0 / v.norm())
    }

    /// A straight cubic `len` long through `q` at the share `0.37`,
    /// meeting a cylinder of `radius` there at the sine `sin`.
    fn wall(radius: f64, sin: f64, len: f64) -> (geom::Curve3<f64>, Surface<f64>) {
        let q = Point3::new(0.13, -0.27, 0.41);
        let d = unit(Vec3::new(0.61, 0.33, -0.2));
        let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
        let n = unit(d * sin + side * (1.0f64 - sin * sin).sqrt());
        let a = unit(n.cross(Vec3::unit_z()));
        let surface = Surface::Cylinder {
            frame: geom::Frame::new(q - n * radius, a, n),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        };
        let (p0, p1) = (q - d * (0.37 * len), q + d * (0.63 * len));
        let control = (0..=3)
            .map(|i| p0 + (p1 - p0) * (f64::from(i) / 3.0))
            .collect();
        let net = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
            control,
            vec![1.0; 4],
        )
        .unwrap();
        (geom::Curve3::Nurbs(std::sync::Arc::new(net)), surface)
    }

    /// The exact-rational oracle (geom-brep's `exact_side`, bisected to
    /// adjacent floats) puts this carrier's crossing between
    /// `0.36999862008351364` and `0.36999862008351386`: every stop below
    /// is within three float steps of it, `10⁻⁷` bands by the chord, so
    /// each is the stop's own meeting. Green at the base `af8135f30`
    /// (the point window is read as the recorded stop's), red at
    /// `e84f3d669` (the run, `10⁵` bands long, is never read as an
    /// end's).
    #[test]
    fn review_red_a_recorded_stop_a_float_step_from_its_shallow_crossing_is_the_stops() {
        let (carrier, surface) = wall(1000.0, 1e-4, 0.002);
        let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
        let mut refused = Vec::new();
        for t1 in [
            0.369_998_620_083_513_2,
            0.369_998_620_083_513_4,
            0.369_998_620_083_513_64,
            0.369_998_620_083_513_86,
            0.369_998_620_083_514_1,
            0.369_998_620_083_514_3,
        ] {
            let answer = super::edge_roots(&carrier, (0.0, t1), &surface, (false, true), band);
            println!("REVIEW|stop {t1:?}|{answer:?}");
            if !matches!(&answer, Ok(Ok((roots, true))) if roots.is_empty()) {
                refused.push(t1);
            }
        }
        assert!(
            refused.is_empty(),
            "the recorded stop's meeting is not read at {refused:?}"
        );
    }
}
