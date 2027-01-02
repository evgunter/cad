//! `offset_planes_together` — the SIMULTANEOUS offset door, planar
//! corners.
//!
//! # Why this exists
//!
//! [`crate::replace_faces_offset`] moves ONE chart and re-describes its
//! boundary against neighbours that did not move. Composing it over
//! every chart of a body cannot produce an offset body at an OBLIQUE
//! junction, and the reason is arithmetic rather than a posture:
//!
//! The corner an offset body needs where planes `n₁, n₂, n₃` meet is
//! the old one moved by the `x` with `nᵢ·x = dᵢ` for every `i` at once. A
//! rigid transport of it by each chart's own `d·nᵢ` accumulates
//! `Σ dᵢ·nᵢ`, which agrees exactly when the normals are mutually
//! perpendicular and diverges otherwise: on a regular hexagonal prism
//! at `t = 0.02` it lands 11.5 mm from the true corner. This door
//! solves it ONCE, against every moved plane meeting it, and re-derives
//! each edge as the intersection of its TWO MOVED planes: the closed
//! form of [`crate::offset_surfaces_together`] on an all-planar solid.
//!
//! # Scope, stated as a gate rather than as a hope
//!
//! **Every face of every SOLID the moves touch must be planar and must
//! be in the moving set, and no solid may be touched in part.** Both
//! are checked and refused typed
//! ([`ReplaceFaceError::TogetherNonPlanar`],
//! [`ReplaceFaceError::TogetherPartialSet`]) — a planar face this door
//! moves has corners it cannot solve without every other chart at that
//! corner, and a partially moving solid has corners whose answer
//! depends on faces it was not told about.
//! A solid with a curved face goes through
//! [`crate::offset_surfaces_together`] instead.
//!
//! **The unit is the SOLID, not the body.** A corner is the meeting of
//! charts that belong to one solid — two solids share no vertex, no
//! edge and no face, though two of their vertices may share a point key
//! where a boolean decided them one point — so a body of several solids is several
//! independent corner problems, and this door solves the ones it was
//! given. Every entity it reads and every entity it writes lies on a
//! solid the moves name; the rest of the body is bitwise untouched.
//!
//! # Charts, not material
//!
//! Each move's distance is along its chart's stored normal, and no
//! face's sense decides the move: its argument is stated against charts
//! alone, so it takes construction state, a [`Body`] tier 2 in and
//! tier 2 out, where a door whose argument means something about
//! material takes an [`crate::AtRestBody`] (`crates/topo/README.md`,
//! "Shell and offset surgery"). Its result becomes finished only
//! through [`crate::AtRestBody::validate`]: on an inside-out solid the
//! charts move as they would on any other, and the result refuses
//! there as the operand would, `NegativeVolume`.
//!
//! # What every step is, exactly
//!
//! Two planes translate, so the line they meet in keeps its direction and
//! translates too, and that is what keeps the door closed-form:
//!
//! 1. **the corner** — its move `x`, `nᵢ·x = dᵢ` over the distinct moved
//!    planes at the vertex, solved on the first well-conditioned
//!    triple in ORBIT order — the order the vertex's own fan is walked,
//!    which is what makes the choice reproducible, not the face
//!    arena's — and then asked on every plane that meets there
//!    ([`ReplaceFaceError::TogetherCorner`] when it is off one, which is
//!    the valence-past-3 shape);
//! 2. **the edge** — its own line, translated perpendicular to itself
//!    by however far the two moved planes carried it, with the
//!    endpoints re-read because the third plane at each corner is
//!    moving too and slides them ALONG it; or, where two near-parallel
//!    planes hold that line too loosely for it to pass both corners, the
//!    line between the two corners (`line_of_two_planes`). The old
//!    carrier's conventional data survives the first (a `t = 0` anchor on
//!    a line is conventional, D2), which is what keeps an unmoved
//!    corner's edge carrier bit-identical; a seam between two faces of
//!    ONE chart is not an intersection at all and translates with its own
//!    plane;
//! 3. **the description** (`offset_restate::restate`) — an
//!    intrinsic one re-points at the new surface keys and re-states its
//!    witness at the new mid-parameter. A chart image in a plane that
//!    holds while the edge's other side moves becomes the section of
//!    the two; any other image is derived afresh from the moved carrier
//!    where the edge slides within its chart (two distinct planes, one
//!    moving), and kept where it does not (a seam, whose plane is
//!    re-minted with the same in-plane frame, or two planes that both
//!    hold). A declaration translates by the edge's own displacement,
//!    the same rigid vector the carrier moved by.
//!
//! The conditioning of step 1 is metered, not assumed. A corner's
//! solve amplifies each plane's position error by `1/|det|`, and
//! `|det|` — a triple product of UNIT normals — is a pure number, which
//! no band in meters can classify. Its arm is the corner's OWN
//! geometry: the EDGES that end there ([`Margin::levered`]'s
//! documented shape, a dimensionless quantity times a length). The
//! question the margin asks is whether the displacement `ε/|det|`
//! induced by a plane's own tolerance stays below the lengths that make
//! this a corner at all.
//!
//! **It is deliberately NOT levered by the offset.** That would make
//! the verdict a statement about the REQUEST wearing the words of a
//! statement about the geometry: a cube's corner would read "singular"
//! at a small enough thickness, and a near-degenerate prism would build
//! at a large enough one. A corner asked to move nothing is answered
//! before any meter runs — it does not move — so the only shape that
//! reaches the word "singular" is one that is.

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Tol, UnitVec3, Vec3};

use slotmap::SecondaryMap;

use crate::attach::{Rechart, Redescription};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, SolidKey, VertexKey};
use crate::geometry::SurfaceKey;
use crate::live::{BoundaryMember, NAMES_ONLY_LIVE, linked, proven};
use crate::offset_restate::chart_moves;
use crate::replace_face::{ReplaceFaceError, Then};

geom_core::decisions! {
    /// What an offset of planes together reads of its corners.
    pub enum OffsetTogetherRead {
        /// A moved corner is on a line offered for an edge that ends there, or
        /// on a plane of that edge. A pick between two lines or two ways to
        /// place the corner, which refuses nothing.
        CarriedLine,
        /// A plane is asked to move.
        Request,
        /// Three planes meet at an angle at the corner.
        Corner,
        /// The corner found is on a plane that meets there.
        Concurrence,
    }
}

/// One chart's move: the faces wearing it, and the signed distance
/// along its stored normal.
///
/// Both structural preconditions — the faces share ONE surface key,
/// and no face is named twice across the whole call — are ENFORCED at
/// the door ([`ReplaceFaceError::TogetherChartMixed`],
/// [`ReplaceFaceError::TogetherFaceRepeated`]). They were documented
/// and unenforced once, and a violation then arrived as a loud but
/// MISATTRIBUTED refusal from somewhere downstream; an arena scan is
/// cheap and names the true cause.
pub struct ChartMove<T: Real> {
    /// The faces wearing the chart. They share one surface key.
    pub faces: Vec<FaceKey>,
    /// The signed offset along the chart's normal AT THESE FACES. On a
    /// cone's mirror nappe that is the negation of the stored `v > 0`
    /// field, and the door turns it (`crate::offset_nappe`) before the
    /// mint sees it.
    pub distance: T,
}

/// A moved plane, resolved once and read many times.
struct MovedPlane<T: Real> {
    old_key: SurfaceKey,
    normal: UnitVec3<T>,
    /// The rigid displacement the plane itself underwent.
    delta: Vec3<T>,
    /// The signed offset along the stored normal — the caller's number.
    distance: T,
    /// The move it is, in the caller's list.
    of_move: usize,
}

impl<T: Real> MovedPlane<T> {
    /// Whether `other` is this plane moved by the same move: faces of
    /// two solids may wear one chart and move apart.
    fn same_move(&self, other: &Self) -> bool {
        self.old_key == other.old_key && self.of_move == other.of_move
    }
}

/// **Offset every chart of `body` at once** (module docs).
///
/// `moves` names each chart and its signed distance. Every face of
/// every SOLID the moves touch must appear exactly once across them,
/// and no solid may be touched in part; a solid the moves do not name
/// is not offset and its geometry is not written.
///
/// **What it READS is not as tight as what it writes**, and the whole
/// account — which reads are scope-sized and which still read the whole
/// body — is [`Scope`]'s, stated
/// there once for both doors.
///
/// The door **ends with the join** (`docs/DESIGN.md`, maximal edges):
/// the moved body is joined on the clone before it is adopted, and the
/// joins are returned ([`crate::replace_face::OffsetOutcome`]).
///
/// # Errors
///
/// [`ReplaceFaceError`], the body untouched on every one: the whole
/// plan is decided before anything is written, and the writes go to a
/// clone that replaces `body` only on success.
// pcurve-posture: Transfers — re-charts and re-describes through `set_face_surfaces_describing`, on
// that entry's terms
// tier1: survives — a pipeline of asserting operators: runs `offset_planes_together_staged`, whose
// asserting door works on a staging clone that `join_edges` finishes before it is adopted
pub fn offset_planes_together<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    moves: &[ChartMove<T>],
    band: Band,
    tol: Tol,
) -> Result<crate::replace_face::OffsetOutcome, ReplaceFaceError<T>> {
    let source = crate::SourceGeometry::of(body);
    let joins = offset_planes_together_staged(body, moves, band, tol, Then::Done)?;
    Ok(crate::replace_face::OffsetOutcome::of(
        source,
        crate::replace_face::StagedMove::asking_nothing_of_the_factor(
            joins,
            crate::MovedCells::default(),
        ),
    ))
}

/// [`offset_planes_together`], ending as `then` says. Under [`Then::Shell`] the
/// result is construction state a later step must join: the shell's
/// cavity and lift offsets, which key their naming rows by the moved
/// body's cells.
pub(crate) fn offset_planes_together_staged<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    moves: &[ChartMove<T>],
    band: Band,
    tol: Tol,
    then: Then,
) -> Result<Vec<crate::EdgeJoin>, ReplaceFaceError<T>> {
    // ---- Decide: the chart moves are well formed. ----
    let seen = well_formed(body, moves)?;

    // ---- Decide: the scope gate (`covers_its_solids`). ----
    let scope = scope_of_moves(body, moves)?;
    let mut planes: Vec<(FaceKey, MovedPlane<T>)> = Vec::new();
    for (of_move, m) in moves.iter().enumerate() {
        for &face in &m.faces {
            let data = body
                .face(face)
                .ok_or(ReplaceFaceError::StaleFace { face })?;
            let surface = data
                .surface()
                .map_err(|_| ReplaceFaceError::PendingSurface { face })?;
            let Surface::Plane { frame, .. } = surface else {
                return Err(ReplaceFaceError::TogetherNonPlanar {
                    face,
                    kind: surface.kind(),
                });
            };
            let normal = frame.axis_unit();
            let delta = normal.get() * m.distance;
            planes.push((
                face,
                MovedPlane {
                    old_key: data.record().surface,
                    normal,
                    delta,
                    distance: m.distance,
                    of_move,
                },
            ));
        }
    }
    covers_its_solids(body, &scope, &seen)?;
    // `well_formed` refused a face named twice, so each face has one row.
    let plane_row: SecondaryMap<FaceKey, usize> = planes
        .iter()
        .enumerate()
        .map(|(i, &(face, _))| (face, i))
        .collect();
    let plane_of = |face: FaceKey| plane_row.get(face).map(|&i| &planes[i].1);

    // ---- Decide: every corner, before anything is written. ----
    //
    // A corner whose planes the moves leave in place is not moved, and
    // keeps its point. The moved corners on one point — an op's copies
    // of one vertex — are solved ONCE, over every plane meeting any of
    // them, and move together (`replace_face::group_by_point`): the
    // copies stay on one point, or the solve refuses because their
    // planes no longer concur. Where the corners are two solids' (a
    // split's halves, or two corners a boolean decided touch) and their
    // planes no longer concur, each solid's corner is solved alone and
    // they part (`replace_face::split_by_solid`). Each corner is asked
    // first where its own planes alone take it (`replace_face::touching`).
    let mut at_vertex = Vec::new();
    for (vertex, _) in body.vertices() {
        if !scope.holds_vertex(vertex) {
            continue;
        }
        let mut at: Vec<&MovedPlane<T>> = Vec::new();
        for face in body.faces_of_vertex_linked(vertex) {
            let p = plane_of(face).unwrap_or_else(|| unmoved_in_scope(face));
            if !at.iter().any(|q| q.same_move(p)) {
                at.push(p);
            }
        }
        let here = body.point_of(vertex, proven(&body.vertices, vertex, EntityId::Vertex));
        at_vertex.push((vertex, here, at));
    }
    let mut position: Vec<(VertexKey, Point3<T>)> = Vec::new();
    let mut asked: Vec<VertexKey> = Vec::new();
    for (vertex, here, at) in &at_vertex {
        if asked_to_move(at, band)? {
            asked.push(*vertex);
        } else {
            position.push((*vertex, *here));
        }
    }
    let corner_row: SecondaryMap<VertexKey, usize> = at_vertex
        .iter()
        .enumerate()
        .map(|(i, &(v, ..))| (v, i))
        .collect();
    let solve = |group: &[VertexKey]| {
        let mut at: Vec<&MovedPlane<T>> = Vec::new();
        let mut arms: Vec<geom_core::Lever<T>> = Vec::new();
        let mut anchor: Option<Point3<T>> = None;
        // The group's corners in vertex-arena order, as `at_vertex` holds them.
        let mut rows: Vec<usize> = group
            .iter()
            .filter_map(|&v| corner_row.get(v).copied())
            .collect();
        rows.sort_unstable();
        rows.dedup();
        for (vertex, here, planes) in rows.into_iter().map(|i| &at_vertex[i]) {
            anchor.get_or_insert(*here);
            for p in planes {
                if !at.iter().any(|q| q.same_move(p)) {
                    at.push(p);
                }
            }
            arms.extend(corner_arms(body, *vertex).map_err(|edge| {
                ReplaceFaceError::CarrierLaneUnsupported {
                    edge,
                    what: "it has no curve to lever its corner by",
                }
            })?);
        }
        let planes: Vec<(UnitVec3<T>, T)> = at.iter().map(|p| (p.normal, p.distance)).collect();
        let anchor = anchor.unwrap_or_else(|| {
            unreachable!("a group `group_by_point` answers holds the vertex it was asked about")
        });
        solve_planar_corner(anchor, &planes, &arms, band)
            .map_err(|miss| miss.at_an_offset(group[0], planes.len()))
    };
    let mut moved: Vec<(Vec<VertexKey>, Point3<T>)> = Vec::new();
    let mut work = crate::replace_face::group_by_point(body, asked);
    work.reverse();
    while let Some(group) = work.pop() {
        use crate::replace_face::{Touching, touching};
        let solved = match touching(body, &group, band, |part| solve(part).ok()) {
            // One solid does not part, so its planes here share no point.
            Touching::Torn { vertex, .. } => {
                let planes = corner_row.get(vertex).map_or(0, |&i| at_vertex[i].2.len());
                return Err(CornerMiss::NotConcurrent.at_an_offset(vertex, planes));
            }
            Touching::Undecided(source) => return Err(ReplaceFaceError::Escalated { source }),
            Touching::One(point) => Ok(point),
            Touching::Apart(parts) => {
                work.extend(parts.into_iter().rev());
                continue;
            }
            Touching::Unread => solve(&group),
        };
        let point = match solved {
            Ok(point) => point,
            // Only a corner the planes definitely leave without a point
            // parts; an escalated joint solve is undecided, not refused,
            // and propagates.
            Err(refused @ ReplaceFaceError::TogetherCorner { .. }) => {
                let parts = crate::replace_face::split_by_solid(body, &group);
                if parts.len() < 2 {
                    return Err(refused);
                }
                work.extend(parts.into_iter().rev());
                continue;
            }
            Err(other) => return Err(other),
        };
        position.extend(group.iter().map(|&v| (v, point)));
        moved.push((group, point));
    }
    let mut placed: SecondaryMap<VertexKey, Point3<T>> = SecondaryMap::new();
    for &(v, p) in &position {
        if let Some(entry) = placed.entry(v) {
            entry.or_insert(p);
        }
    }
    let point_at = |v: VertexKey| placed.get(v).copied();

    // ---- Decide: every edge's carrier and description. ----
    let mut specs: Vec<(EdgeKey, Redescription<T>)> = Vec::new();
    for view in body.edge_views() {
        let (edge, edge_data) = (view.key(), view.record());
        if !scope.holds_edge(edge) {
            continue;
        }
        let (fa, fb) = crate::readback::edge_sides_of(body, edge, edge_data).faces();
        let (pa, pb) = (
            plane_of(fa).unwrap_or_else(|| unmoved_in_scope(fa)),
            plane_of(fb).unwrap_or_else(|| unmoved_in_scope(fb)),
        );
        let (start, end) = crate::query::edge_ends(body, edge);
        let (p_start, p_end) = (
            point_at(start).unwrap_or_else(|| unplaced_in_scope(start)),
            point_at(end).unwrap_or_else(|| unplaced_in_scope(end)),
        );
        let Some(curve) = view.certified() else {
            return Err(ReplaceFaceError::CarrierLaneUnsupported {
                edge,
                what: "it has no curve to move",
            });
        };
        let old_carrier = curve.stored_carrier();
        let (t0_old, t1_old) = curve.params();
        let description = curve.description().clone();
        let authority = curve.authority();
        let old_start = old_carrier.eval(t0_old);

        // A SEAM between two faces of one chart is not an intersection
        // of two planes — the two are the same plane — so it moves with
        // that plane and keeps its parameters. Every other edge is the
        // line the two moved planes meet in.
        let (carrier, t0, t1) = if pa.old_key == pb.old_key {
            (
                crate::replace_face::translate_curve(old_carrier, pa.delta),
                t0_old,
                t1_old,
            )
        } else {
            let Some(old) = old_carrier.as_line() else {
                return Err(ReplaceFaceError::CarrierLaneUnsupported {
                    edge,
                    what: "it joins two flat faces but is not straight",
                });
            };
            // Every corner here is one that `solve_planar_corner` placed, or
            // one whose planes do not move.
            let line = line_of_two_planes(old, old_start, (p_start, p_end), || true, band);
            (Curve3::Line(line), line.param(p_start), line.param(p_end))
        };
        crate::replace_face::corners_in_order(body, edge, (&carrier, (t0, t1)), point_at, band)?;

        let displacement = p_start - old_start;
        let sides = [
            (pa.old_key, chart_moves(pa.distance, band)?),
            (pb.old_key, chart_moves(pb.distance, band)?),
        ];
        // An image SLIDES within its chart exactly when the edge lies
        // between two distinct planes and one of them moves: the
        // section then moves within each plane. A seam's carrier
        // translates rigidly with its one plane, which is re-minted
        // with the same in-plane frame, so its image is still exact.
        // An edge whose planes both hold runs on in both of them, and
        // moves only as its corners do, so an image in either keeps its
        // plane.
        let slides = pa.old_key != pb.old_key && (sides[0].1 || sides[1].1);
        let carried = |mc| {
            crate::offset_restate::carried_record(
                mc,
                Some(displacement),
                (&carrier, t0, t1),
                edge,
                band,
            )
        };
        // The edge's two planes as the door leaves them.
        let moved = |p: &MovedPlane<T>| match body.get_surface(p.old_key) {
            Ok(&Surface::Plane {
                frame: carrier_frame,
            }) => Surface::Plane {
                frame: carrier_frame.with_origin(carrier_frame.origin() + p.delta),
            },
            _ => unreachable!("{:?} was read a plane in this call's plan phase", p.old_key),
        };
        let (sa, sb) = (moved(pa), moved(pb));
        specs.push((
            edge,
            Redescription::TakesCurve(EdgeCurveSpec {
                description: crate::offset_restate::restate(
                    description,
                    authority,
                    sides,
                    slides,
                    (&carrier, t0, t1),
                    carried,
                    |declared| {
                        crate::offset_restate::re_ask_on_pair(
                            edge,
                            [(pa.old_key, &sa), (pb.old_key, &sb)],
                            &carrier,
                            (t0, t1),
                            crate::wedge_reach(
                                body,
                                crate::edge_faces(body, edge),
                                &carrier,
                                (t0, t1),
                                band,
                            )
                            .bounds(),
                            declared,
                            band,
                        )
                    },
                    || {
                        crate::offset_restate::re_ask_chart(
                            edge,
                            [(pa.old_key, &sa), (pb.old_key, &sb)],
                            &carrier,
                            (t0, t1),
                            crate::wedge_reach(
                                body,
                                crate::edge_faces(body, edge),
                                &carrier,
                                (t0, t1),
                                band,
                            )
                            .bounds(),
                            band,
                        )
                    },
                )?,
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: t0,
                param_end: t1,
            }),
        ));
    }

    // ---- Mutation, on a clone (every decision is done). ----
    //
    // Under a surgery scope for the whole of it: the setters below are
    // this door's operator sequence, and the tier-2 gate the clone is
    // adopted on is the door's own whole-body check.
    let mut staged = body.clone();
    let mut work = staged.begin_surgery();
    let mut charts: Vec<Rechart<T>> = Vec::new();
    for m in moves {
        let Some(&first) = m.faces.first() else {
            return Err(ReplaceFaceError::EmptyGroup);
        };
        let p = plane_of(first).unwrap_or_else(|| unmoved_in_scope(first));
        let face = work.proven_face(first);
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = face.expect_described().clone()
        else {
            unreachable!("{first:?}'s chart was read a plane in this call's plan phase")
        };
        charts.push(crate::replace_face::offset_rechart(
            &work,
            crate::SurfaceSlot::of(crate::replace_face::exact_offset(
                first,
                Surface::Plane {
                    frame: carrier_frame.with_origin(carrier_frame.origin() + p.delta),
                },
            )?),
            &m.faces,
        )?);
    }
    crate::replace_face::move_points_then_rechart(&mut work, &moved, charts, &specs, tol)?;
    // Tiers 1 and 2 over the WHOLE clone, in one walk (`Scope`'s docs
    // carry the account of what stays linear in the body).
    work.close_gated("offset_planes_together")
        .map_err(|errors| ReplaceFaceError::ResultNotClosed { errors })?;
    crate::replace_face::moved_boundary_holds(&staged, specs.iter().map(|&(e, _)| e), band)?;
    let cells = crate::MovedCells::default();
    crate::replace_face::adopt_moved(body, (staged, &cells), then, tol, &|v| {
        scope.holds_vertex(v)
    })
}

/// **The line of a moved edge between two planes**, whose corners moved
/// `from..to`: the `old` line, through its point `at`, moved square to itself
/// onto the start corner, where the end corner is on that too.
///
/// Two planes translate, so the line they meet in keeps its direction, and
/// the old line's anchor and direction are still valid data. Carrying them
/// keeps the edge of corners that did not move bit-identical.
///
/// Two near-parallel planes hold their line's direction only as closely as a
/// corner's stand-off over their sine. The stored direction is one of those,
/// and the corners were placed by the planes' normals, which hold another. So
/// where the end corner is off the carried line and `held`, the edge runs from
/// corner to corner instead, the way the old one ran. `held` says that each
/// corner is on both planes, and so this line is too. It is a pick between two
/// lines of the same planes: in the band either serves. Where `held` says no,
/// neither serves: the carried line is answered although it misses the end
/// corner, and the edge's certificate refuses it there.
pub(crate) fn line_of_two_planes<T: Decide>(
    old: geom::Line<T>,
    at: Point3<T>,
    (from, to): (Point3<T>, Point3<T>),
    held: impl FnOnce() -> bool,
    band: Band,
) -> geom::Line<T> {
    let through = geom::Line {
        origin: at,
        dir: old.dir,
    };
    let carried = geom::Line {
        origin: old.origin + through.offset(from),
        dir: old.dir,
    };
    if passes(carried.foot(to).distance(to), band) || !held() {
        return carried;
    }
    geom::Line {
        origin: from,
        dir: UnitVec3::along((to - from).turned_toward(old.dir.get())),
    }
}

/// **Whether a line or a plane passes a corner that is `gap` off it**: decided
/// zero, as the certificate of an edge on it will ask of the edge's end
/// (`geom_brep::CertifyRead::EndpointStart`). A gap in the band does not pass.
pub(crate) fn passes<T: Decide>(gap: T, band: Band) -> bool {
    let read = decide(OffsetTogetherRead::CarriedLine, Margin::of(gap), band);
    matches!(read, Ok(Sign::Zero))
}

/// Whether the moves ask the corner on `at`'s planes to move —
/// decided from the request (how far its planes are offset), before
/// any meter runs on the corner. Metering a motion of zero would call
/// every corner of a stationary body singular, and the refusals' own
/// words have to stay true.
fn asked_to_move<T: Decide>(
    at: &[&MovedPlane<T>],
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    let requested = at.iter().fold(T::zero(), |acc, p| acc + p.delta.norm());
    match decide(OffsetTogetherRead::Request, Margin::of(requested), band) {
        Ok(Sign::Zero) => Ok(false),
        Ok(_) => Ok(true),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// **Why planes give a corner no point** ([`solve_planar_corner`]): the
/// fact alone, which each door that places a corner says in its own
/// words, since an offset's planes translate and a draft's turn.
pub(crate) enum CornerMiss {
    /// Fewer than three distinct planes meet at the corner.
    TooFewPlanes,
    /// No three of the planes resolve a point against the edges that end
    /// at the corner: they share a line or a plane.
    Unresolved,
    /// Three of the planes resolve a point, and it is off one of the planes
    /// of the corner.
    NotConcurrent,
    /// A margin of the solve is in the band.
    Undecided(geom_core::Indeterminate),
}

impl CornerMiss {
    /// The miss as an offset door's refusal at `vertex`, where `planes`
    /// distinct planes meet.
    pub(crate) fn at_an_offset<T: Real>(
        self,
        vertex: VertexKey,
        planes: usize,
    ) -> ReplaceFaceError<T> {
        let what = match self {
            Self::TooFewPlanes => {
                "fewer than three distinct planes meet here, so no point is determined"
            }
            Self::Unresolved => {
                "no triple of the planes here resolves this corner against the edges that end at \
                 it — they share a line or a plane"
            }
            Self::NotConcurrent => {
                "the planes meeting here do not concur after the offset, so this corner has no \
                 offset point"
            }
            Self::Undecided(source) => return ReplaceFaceError::Escalated { source },
        };
        ReplaceFaceError::TogetherCorner {
            vertex,
            planes,
            what,
        }
    }
}

/// The corner solve itself, shared with the axial door, whose all-planar
/// corners are exactly this problem, and with the draft door
/// ([`crate::draft`]), whose planes turn rather than translate.
///
/// **`at` is each plane's normal and how far the move takes the corner along
/// it**, and the answer is `anchor`, the corner before, moved by the one vector
/// that goes so far along each. What the corner stood off its planes before is
/// no part of it: a body holds its corners on their planes to ε, and between
/// two planes whose sine is `s` that much on one side slides the corner by
/// `ε/s`, however short the move.
///
/// **The point found is asked on every plane**, the three that placed it with
/// the rest. That it is on each is what the answer says, and not that the
/// planes concur: three planes that nearly hold one line are left by a rounding
/// over their small determinant ([`UnitVec3::meet`]). The move alone is asked,
/// so each operation may add up to ε to what a corner stands off a plane, until
/// a reader of the body refuses it.
///
/// Where along two near-parallel planes the corner is, the answer does not say.
/// They hold their line only to their stand-off over their sine, and a point
/// slid along them by that leaves neither by more than the stand-off. What
/// reads the place is the edges that end there: whether one still runs its own
/// way ([`crate::replace_face::corners_in_order`]), and the line it runs on
/// ([`line_of_two_planes`]).
///
/// The zero-move short-circuit is the CALLER's: only the caller knows
/// what motion was asked for, and metering a motion of zero here would
/// call a stationary body's every corner singular.
pub(crate) fn solve_planar_corner<T: Decide>(
    anchor: Point3<T>,
    at: &[(UnitVec3<T>, T)],
    arms: &[geom_core::Lever<T>],
    band: Band,
) -> Result<Point3<T>, CornerMiss> {
    if at.len() < 3 {
        return Err(CornerMiss::TooFewPlanes);
    }
    // The first well-conditioned triple in ORBIT order (the order
    // `Body::faces_of_vertex_linked` walks the vertex's own fan, which makes
    // the choice reproducible — not the face arena's).
    //
    // **The conditioning arm is the corner's OWN geometry, never the
    // request.** A triple product of unit normals is dimensionless and
    // the solve amplifies each plane's ε by `1/|det|`, so the question
    // is whether that induced displacement stays below a length at
    // which this is still a corner — and the lengths that answer it are
    // the EDGES that end here. Levering by the offset instead would
    // make the verdict depend on how far the body was asked to move: a
    // cube's corner would read "singular" at a small enough thickness
    // and a near-degenerate prism would build at a large enough one,
    // which is a statement about the request wearing the words of a
    // statement about the geometry.
    let mut solved = None;
    'triples: for (i, a) in at.iter().enumerate() {
        for (j, b) in at.iter().enumerate().skip(i + 1) {
            for c in at.iter().skip(j + 1) {
                // question-mark: which — the corner is the first triple's that resolves it, and one
                // in the band may be the first.
                if corner_resolves(a.0.get().dot(b.0.cross(c.0)), arms, band)? {
                    solved = Some(UnitVec3::meet([a.0, b.0, c.0], [a.1, b.1, c.1]));
                    break 'triples;
                }
            }
        }
    }
    let moved = solved.ok_or(CornerMiss::Unresolved)?;
    on_every_plane(at, moved, band)?;
    Ok(anchor + moved)
}

/// Whether `sine`, the one that a corner's solve divides by, resolves the
/// corner against every edge that ends at it: `arms` are those edges' lengths.
///
/// # Errors
///
/// [`CornerMiss::Undecided`] where an arm's margin is in the band.
fn corner_resolves<T: Decide>(
    sine: T,
    arms: &[geom_core::Lever<T>],
    band: Band,
) -> Result<bool, CornerMiss> {
    for &arm in arms {
        let margin = Margin::levered(sine.abs(), arm);
        match decide(OffsetTogetherRead::Corner, margin, band) {
            Ok(Sign::Positive) => {}
            Ok(Sign::Zero | Sign::Negative) => return Ok(false),
            Err(source) => return Err(CornerMiss::Undecided(source.erased())),
        }
    }
    Ok(true)
}

/// That a corner moved by `moved` went as far along each plane's normal as `at`
/// asks. Verified and never assumed: where more than three planes meet they
/// need not concur, and a guessed point there is how a wrong body gets built.
///
/// # Errors
///
/// [`CornerMiss::NotConcurrent`], and [`CornerMiss::Undecided`] where a
/// plane's margin is in the band.
fn on_every_plane<T: Decide>(
    at: &[(UnitVec3<T>, T)],
    moved: Vec3<T>,
    band: Band,
) -> Result<(), CornerMiss> {
    for (normal, distance) in at {
        let residual = Margin::of(normal.get().dot(moved) - *distance);
        match decide(OffsetTogetherRead::Concurrence, residual, band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Err(CornerMiss::NotConcurrent),
            Err(source) => return Err(CornerMiss::Undecided(source.erased())),
        }
    }
    Ok(())
}

/// **A corner carried along an edge that stays**: `anchor` moved along `dir`
/// until each plane of `moving` has moved by its distance, and none of the
/// `still` ones, which hold `dir`. The planes, `arms` and the reads are
/// [`solve_planar_corner`]'s.
///
/// **It goes as far as the moving plane that `dir` crosses most steeply says**,
/// and the others are asked there. The planes agree to ε each, and one that runs
/// close to `dir` takes that much over its sine along it, where a steeper plane
/// is not. A box that does not tell which is the steepest holds the places of
/// each that may be, and so each member's corner.
///
/// # Errors
///
/// [`CornerMiss::TooFewPlanes`] for fewer than three; [`CornerMiss::Unresolved`]
/// where nothing moves, or `dir` runs in every moving plane;
/// [`CornerMiss::NotConcurrent`] where another plane is not where the corner
/// goes.
pub(crate) fn carried_along<T: Decide>(
    anchor: Point3<T>,
    dir: UnitVec3<T>,
    moving: &[(UnitVec3<T>, T)],
    still: &[(UnitVec3<T>, T)],
    arms: &[geom_core::Lever<T>],
    band: Band,
) -> Result<Point3<T>, CornerMiss> {
    if moving.len() + still.len() < 3 {
        return Err(CornerMiss::TooFewPlanes);
    }
    let steep = |&(normal, distance): &(UnitVec3<T>, T)| {
        let sine = normal.get().dot(dir.get());
        (sine.abs(), distance / sine)
    };
    let Some((first, others)) = moving.split_first() else {
        return Err(CornerMiss::Unresolved);
    };
    // The first of equals.
    let (sine, run) = others.iter().map(steep).fold(steep(first), |best, next| {
        let less = next.0 - best.0;
        (best.0.max(next.0), less.select_le_zero(best.1, next.1))
    });
    if !corner_resolves(sine, arms, band)? {
        return Err(CornerMiss::Unresolved);
    }
    let moved = dir.get() * run;
    on_every_plane(moving, moved, band)?;
    on_every_plane(still, moved, band)?;
    Ok(anchor + moved)
}

/// How far every edge ending at a vertex reaches from it — the lengths
/// the corner's conditioning is levered by (see
/// [`solve_planar_corner`]), each read off the edge's cover from below
/// ([`crate::cover::edge_reach_bounds`]): a corner is resolved only on a
/// definite sign.
///
/// **The axial door keeps its own copy** (`offset_axial::corner_arms`):
/// its edges include closed ones, a chart with ONE seam closing on
/// itself, and its line and circle arms read lengths of their own. Here
/// every edge is a straight segment, whose reach from its end is its
/// length, so no edge reads zero.
///
/// # Errors
///
/// The edge, where one has no certified curve: no cover bounds its
/// reach.
pub(crate) fn corner_arms<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
) -> Result<Vec<geom_core::Lever<T>>, EdgeKey> {
    let here = body.point_of(vertex, proven(&body.vertices, vertex, EntityId::Vertex));
    body.vertex_orbit_linked(vertex)
        .into_iter()
        .map(|he| {
            let key = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
            let edge = body.linked_edge(key, EntityId::HalfEdge(he), "edge");
            // cover-reader: two-sided — each edge's reach from the corner, from below, levers the corner's determinant, which resolves only on a definite sign: on a line edge the cover is the reach itself, so a looser one lengthens the arm and resolves a corner sooner
            crate::cover::edge_reach_bounds(body, edge, here)
                .map(geom_brep::LeverBounds::below)
                .ok_or(key)
        })
        .collect()
}

/// The panic for an in-scope face no move names: the scope gate
/// refused every scoped face missing from the moves before this is
/// asked, and a face meeting a scoped vertex or edge lies on the same
/// solid on a tier-1-valid body.
#[track_caller]
pub(crate) fn unmoved_in_scope(face: FaceKey) -> ! {
    unreachable!(
        "{face:?} meets an entity of the scope and no move names it: the scope gate covers \
         every face of a scoped solid, and {NAMES_ONLY_LIVE}"
    )
}

/// The panic for an in-scope edge's endpoint the corner solve did not
/// place: every vertex of a scoped edge is a scoped vertex, and each
/// of those was solved or kept.
#[track_caller]
pub(crate) fn unplaced_in_scope(vertex: VertexKey) -> ! {
    unreachable!(
        "{vertex:?} ends an edge of the scope and the corner pass did not place it: every \
         scoped vertex is solved or kept, and {NAMES_ONLY_LIVE}"
    )
}

/// **The solids a simultaneous door works over.**
///
/// A corner is the meeting of charts that belong to ONE solid — two
/// solids of a body share no vertex, no edge and no face (a point key,
/// where a boolean decided two corners one point, is not a vertex) — so the
/// coherent unit for a simultaneous solve is the solid, not the body.
/// A scope names the solids the move set touches, and it is what both
/// doors SOLVE and WRITE over: the coverage gate asks that every face
/// of every named solid appear in the moves, the corner walk visits
/// the named solids' vertices, and the edge walk their edges, so no
/// entity outside the scope is offset or re-authored.
///
/// # What a scoped call reads — the whole account, stated once
///
/// Both doors point here rather than restating it, because the two
/// statements were byte-identical twins and a fact spelled twice is a
/// fact that drifts.
///
/// **Narrowed to the scope, and only this.** The partition:
/// `of_solids` walks the named solids' shells and nothing else, so
/// another solid's shells, faces, loops and half-edges are not read at
/// all.
///
/// **Everything else a door does reads the whole body:**
///
/// - **The clone** each door writes to.
/// - **One tiers-1-and-2 walk over that clone**, when the door's
///   surgery scope ([`crate::surgery`]) closes
///   ([`Surgery::close_gated`](crate::construction::Surgery::close_gated)). Inside
///   the scope `set_face_surface` and `set_edge_curve` check their own
///   arena deltas and nothing else; the close derives tier 1 once, a
///   tier-1 finding panics naming the door
///   (`scope_walks::the_door_panics_on_an_out_of_scope_malformed_solid`),
///   and a tier-2 finding is the typed `ResultNotClosed`. Tier 1's
///   passes are global by construction — ownership partitions, the
///   edge ↔ half-edge bijection, orphan-geometry refcounts and
///   edge-adjacency shell coherence are statements about the whole
///   arena, and evaluating them over a shell subset reports every
///   entity outside the subset as unowned or orphaned — so there is no
///   restriction of them that is the same check narrowed rather than a
///   different one. Built with the `per-op-postcondition` feature,
///   every setter sweeps the whole body as well.
/// - **One more tier-1 walk where the door joins anything**
///   ([`Then::Done`], as every public door does). The join
///   (`replace_face::staged_join` → [`Body::join_edges_within`](crate::construction::Construct::join_edges_within)) runs
///   on the staged body after the gated scope has closed, in a scope
///   of its own: its kills (`kev_describing`) check their arena deltas,
///   and the join's close sweeps tier 1 once however many vertices it
///   joined, and not at all where it joined none.
/// - **Three whole-arena iterations in each door's decide phase**,
///   filtered by `holds_face` / `holds_vertex` / `holds_edge`: the
///   plane (or chart) sweep, the corner walk and the edge walk visit
///   every entity of the body and skip the ones the scope does not
///   hold. `axial_frame` sweeps `body.vertices()` the same way. The
///   maps make the ANSWER scoped; the iteration is not
///   (`work/shell/offset-doors-take-solids-and-a-per-chart-rule.md`).
///
/// So a scoped call is **linear in the whole body, not in its scope**:
/// what the scope buys is which entities are WRITTEN and which
/// failures are this call's — not the asymptotics. Nothing pins the
/// whole-body cost; what does pin is that the WRITE side is driven by
/// the writes (`attach`'s orphan pass, counted by
/// `attach::tests::orphan_sweep_scales_with_the_writes`).
///
/// **Tier 2 is the whole contract on the result, and it is tier 2
/// only.** A door returns `Ok` on a body that then fails
/// `validate_geometric` or refuses to tessellate because of a solid it
/// was never asked about — that solid's state is the operand's, and no
/// tier-3 claim is made about it or about the result.
///
/// The scope is total on the entities a shell owns, lone vertices
/// included: an empty loop's vertex is reached through the loop's own
/// face rather than through an orbit it has no half-edge for. It is
/// **not** total on a body whose shells are not all owned: the walk
/// runs solids → shells, so a shell no solid claims is in no scope,
/// [`Scope::whole`] included. Such a body is tier-1 invalid (a shell's
/// `solid` back-pointer and its owner's list are validated against
/// each other), so no valid body has one.
///
/// **[`SolidOwners`](crate::SolidOwners) is the same owner index as a
/// public door**, built from [`Scope::whole`]. Nor is
/// [`Body::faces_of_solid`] a home for the walk's face half: it reads
/// the faces' own back-pointers where this walk reads the solids' shell
/// lists, answers for one solid per whole-arena scan, and drops a face
/// whose shell does not resolve where this walk panics.
#[derive(Clone)]
pub(crate) struct Scope {
    /// The solids in scope. A `Vec` and a linear `contains`, like
    /// `built` below: both hold the solids of ONE body — single digits
    /// on every fixture this workspace builds — and a set would cost
    /// more to build than the scans it saves.
    solids: Vec<SolidKey>,
    /// The solids whose shells have been walked into the maps. A
    /// superset of `solids` after a re-scope down, and what makes a
    /// re-scope UP a walk of the difference rather than a lie.
    built: Vec<SolidKey>,
    faces: SecondaryMap<FaceKey, SolidKey>,
    edges: SecondaryMap<EdgeKey, SolidKey>,
    vertices: SecondaryMap<VertexKey, SolidKey>,
}

impl Scope {
    /// The whole body: every solid it holds, in slot order.
    #[track_caller]
    pub(crate) fn whole<T: Real>(body: &Body<T>) -> Self {
        let solids: Vec<SolidKey> = body.solids().map(|(k, _)| k).collect();
        Self::of_solids(body, &solids)
    }

    /// The named solids, each one this call resolved or read out of a
    /// record. A solid not named is not walked, so its state is not
    /// read; a named solid's records all resolve on a tier-1-valid
    /// body, and a miss panics naming the record ([`Scope::walk`]).
    #[track_caller]
    pub(crate) fn of_solids<T: Real>(body: &Body<T>, solids: &[SolidKey]) -> Self {
        let mut scope = Self {
            solids: solids.to_vec(),
            built: Vec::new(),
            faces: SecondaryMap::new(),
            edges: SecondaryMap::new(),
            vertices: SecondaryMap::new(),
        };
        scope.walk(body, solids);
        scope
    }

    /// The owner of each face and of each vertex the scope holds — the
    /// maps [`SolidOwners`](crate::SolidOwners) answers from.
    pub(crate) fn into_owners(
        self,
    ) -> (
        SecondaryMap<FaceKey, SolidKey>,
        SecondaryMap<VertexKey, SolidKey>,
    ) {
        (self.faces, self.vertices)
    }

    /// Walks the shells of every solid of `solids` the maps do not
    /// already hold, extending them. Idempotent: a solid already in
    /// `built` costs nothing. Every hop is a link of the record before
    /// it, so a miss is a kernel bug and panics naming the record.
    #[track_caller]
    fn walk<T: Real>(&mut self, body: &Body<T>, solids: &[SolidKey]) {
        for &solid in solids {
            if self.built.contains(&solid) {
                continue;
            }
            for &shell in &proven(&body.solids, solid, EntityId::Solid).shells {
                let holder = EntityId::Solid(solid);
                for &face in &linked(&body.shells, shell, EntityId::Shell, holder, "shells").faces {
                    self.faces.insert(face, solid);
                    let holder = EntityId::Shell(shell);
                    let f = body.linked_face(face, holder, "faces");
                    for member in f.boundary() {
                        self.vertices.insert(member.vertex(), solid);
                        if let BoundaryMember::Edge { edge, .. } = member {
                            let ek = edge.key();
                            self.edges.insert(ek, solid);
                        }
                    }
                }
            }
            self.built.push(solid);
        }
    }

    /// Every face of every solid this scope names.
    ///
    /// **In face-arena order**, and that is a contract, not an
    /// accident: it is read off the partition the walk already built,
    /// whose `SecondaryMap` iterates in key-slot order, so this is
    /// exactly the body's own face order restricted to the scope. No
    /// second walk of the body, and nothing here can
    /// fail — the entities were resolved when the scope was built.
    pub(crate) fn faces_in_scope(&self) -> Vec<FaceKey> {
        self.faces
            .iter()
            .filter(|(_, solid)| self.solids.contains(solid))
            .map(|(face, _)| face)
            .collect()
    }

    /// The solid `face` belongs to as recorded by the walk: `Some` for
    /// any face of a solid this scope has walked — which for a
    /// [`Scope::whole`] is every face of the body, in or out of scope —
    /// and `None` for a face of a solid it never visited.
    pub(crate) fn solid_of(&self, face: FaceKey) -> Option<SolidKey> {
        self.faces.get(face).copied()
    }

    /// The same partition, re-aimed at `solids`, walking any of them
    /// the maps do not already hold. Re-scoping DOWN — the shell verb's
    /// case, a scope built over every solid and then narrowed — is a
    /// swap of one `Vec`; re-scoping up to a solid never walked extends
    /// the maps rather than answering `false` about entities that are
    /// in scope.
    ///
    /// **Extending rather than refusing, deliberately**: it makes "a
    /// scope whose maps do not cover its own solids" unrepresentable
    /// instead of typed, so no caller has a wrong answer to mishandle.
    /// Nothing in the crate re-scopes UP today — the verb only narrows
    /// from [`Scope::whole`] — so the arm is exercised by its pin
    /// alone, `scope_walks::a_re_scope_up_holds_the_solid_it_was_aimed_at`,
    /// which reds if this becomes a bare `Vec` swap.
    #[track_caller]
    pub(crate) fn re_scope<T: Real>(&mut self, body: &Body<T>, solids: &[SolidKey]) {
        self.walk(body, solids);
        self.solids.clear();
        self.solids.extend_from_slice(solids);
    }

    /// Is `face` on a solid this scope names?
    pub(crate) fn holds_face(&self, face: FaceKey) -> bool {
        self.faces
            .get(face)
            .is_some_and(|s| self.solids.contains(s))
    }

    /// Is `edge` on a solid this scope names?
    pub(crate) fn holds_edge(&self, edge: EdgeKey) -> bool {
        self.edges
            .get(edge)
            .is_some_and(|s| self.solids.contains(s))
    }

    /// Is `vertex` on a solid this scope names?
    pub(crate) fn holds_vertex(&self, vertex: VertexKey) -> bool {
        self.vertices
            .get(vertex)
            .is_some_and(|s| self.solids.contains(s))
    }
}

/// **The chart moves are well formed**: each names at least one face,
/// every face resolves, a move's faces share ONE surface key
/// ([`ReplaceFaceError::TogetherChartMixed`]), and no face is named twice
/// across the call ([`ReplaceFaceError::TogetherFaceRepeated`]). Every
/// simultaneous door checks this first, so a caller's mistake is named
/// rather than surfacing downstream as a refusal about something else.
/// The faces named, in the order named.
pub(crate) fn well_formed<T: Decide>(
    body: &Body<T>,
    moves: &[ChartMove<T>],
) -> Result<Vec<FaceKey>, ReplaceFaceError<T>> {
    let mut seen: Vec<FaceKey> = Vec::new();
    for m in moves {
        let Some(&first) = m.faces.first() else {
            return Err(ReplaceFaceError::EmptyGroup);
        };
        let key = body
            .get_face(first)
            .ok_or(ReplaceFaceError::StaleFace { face: first })?
            .surface;
        for &face in &m.faces {
            let data = body
                .get_face(face)
                .ok_or(ReplaceFaceError::StaleFace { face })?;
            if data.surface != key {
                return Err(ReplaceFaceError::TogetherChartMixed { face, other: first });
            }
            if seen.contains(&face) {
                return Err(ReplaceFaceError::TogetherFaceRepeated { face });
            }
            seen.push(face);
        }
    }
    crate::replace_face::supports_no_blend(body, &seen)?;
    Ok(seen)
}

/// **No solid is touched in part**: every face of every solid `scope`
/// names is one of the faces `seen` the moves name
/// ([`ReplaceFaceError::TogetherPartialSet`]). A corner belongs to one
/// solid, so a solid named in part has corners whose answer depends on
/// faces the door was not told about, while a solid named not at all
/// has no corner the call can disturb.
pub(crate) fn covers_its_solids<T: Real>(
    body: &Body<T>,
    scope: &Scope,
    seen: &[FaceKey],
) -> Result<(), ReplaceFaceError<T>> {
    match body
        .faces()
        .find(|(face, _)| scope.holds_face(*face) && !seen.contains(face))
    {
        Some((face, _)) => Err(ReplaceFaceError::TogetherPartialSet { face }),
        None => Ok(()),
    }
}

/// The scope a move set names: the solids its faces lie on, in the
/// order the moves first reach them.
pub(crate) fn scope_of_moves<T: Real>(
    body: &Body<T>,
    moves: &[ChartMove<T>],
) -> Result<Scope, ReplaceFaceError<T>> {
    // A face names its solid in two pointer hops, so the solids are
    // read off the moves themselves and the ONE structural walk that
    // follows covers those solids alone.
    //
    // The two hops are spelled out rather than read through
    // [`Body::solid_of_face`] because they answer differently: a key the
    // caller handed over names ITSELF (`StaleFace`), while the face's
    // `shell` is a link its record holds, so a miss there is a torn
    // body and panics naming it. `the_two_hops_answer_differently` reds
    // on a fold that collapses them.
    let mut solids: Vec<SolidKey> = Vec::new();
    for m in moves {
        for &face in &m.faces {
            let shell = body
                .get_face(face)
                .ok_or(ReplaceFaceError::StaleFace { face })?
                .shell;
            let solid = linked(
                &body.shells,
                shell,
                EntityId::Shell,
                EntityId::Face(face),
                "shell",
            )
            .solid;
            linked(
                &body.solids,
                solid,
                EntityId::Solid,
                EntityId::Shell(shell),
                "solid",
            );
            if !solids.contains(&solid) {
                solids.push(solid);
            }
        }
    }
    Ok(Scope::of_solids(body, &solids))
}

#[cfg(test)]
mod scope_walks {
    //! The scope walk and the doors over it, pinned on a two-solid
    //! body: the scope's construction and re-scoping, and what a door
    //! does with a solid outside its scope that is malformed.

    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{ChartMove, Scope, offset_planes_together, scope_of_moves};
    use crate::body::Body;
    use crate::entity::{EntityId, HalfEdgeKey, LoopBoundary, ShellKey, SolidKey};
    use crate::replace_face::ReplaceFaceError;
    use crate::test_support_fixtures::UNIT_SQUARE;
    use crate::test_support_fixtures::quad_prism;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// Two unit boxes, ten apart, as two solids of one body — grafted
    /// through the public disjoint-graft door, so the operand is one a
    /// caller could hold.
    fn two_boxes() -> (Body<f64>, SolidKey, SolidKey) {
        let tol = Tol::witness();
        let mut body = quad_prism(&UNIT_SQUARE, 1.0, tol);
        let first = body.solids().next().unwrap().0;
        let other = quad_prism(&UNIT_SQUARE, 1.0, tol);
        let placed = crate::transform_rigid(
            &other,
            &geom_core::RigidMotion::translation(Vec3::new(10.0, 0.0, 0.0)).unwrap(),
        )
        .unwrap();
        let second = crate::graft_disjoint(&mut body, &placed).unwrap();
        assert!(crate::validate::validate_closed(&body).is_ok());
        (body, first, second)
    }

    /// Every chart of `solid`, as a move of `distance`. A zero distance
    /// is a legal move set — the corner solve answers an unmoved corner
    /// before any meter runs — and it is what these rows use, so that
    /// what they measure is the BOOKKEEPING around the solve.
    fn moves_of(body: &Body<f64>, solid: SolidKey, distance: f64) -> Vec<ChartMove<f64>> {
        let faces = body.faces_of_solid(solid).expect("a live solid");
        crate::chart_groups::ChartGroups::within(body, faces)
            .expect("a live solid's faces resolve")
            .iter()
            .map(|(_, faces)| ChartMove {
                faces: faces.to_vec(),
                distance,
            })
            .collect()
    }

    /// Breaks `solid`'s first loop cycle: one half-edge's `next` is
    /// re-pointed at a key no arena holds, so the walk is `Broken`.
    fn break_a_loop(body: &mut Body<f64>, solid: SolidKey) {
        let face = body.faces_of_solid(solid).expect("a live solid")[0];
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("a box face bounds a cycle");
        };
        body.get_half_edge_mut(first).unwrap().next = HalfEdgeKey::default();
    }

    /// **The scope is the named solids' entities and no others.** The
    /// maps answer about the solid the moves name and are silent about
    /// the other — which is what `holds_*` already reported, and is now
    /// also what was walked.
    #[test]
    fn a_scope_holds_only_the_solids_it_names() {
        let (body, first, second) = two_boxes();
        let seconds = body.faces_of_solid(second).expect("a live solid");
        let scope = Scope::of_solids(&body, &[first]);
        for f in body.faces_of_solid(first).expect("a live solid") {
            assert_eq!(scope.solid_of(f), Some(first));
            assert!(scope.holds_face(f));
        }
        for &f in &seconds {
            assert_eq!(scope.solid_of(f), None, "an unwalked solid's face");
            assert!(!scope.holds_face(f));
        }
        // The whole body, for contrast: one walk, both solids.
        let whole = Scope::whole(&body);
        for &f in &seconds {
            assert_eq!(whole.solid_of(f), Some(second));
        }
    }

    /// **An out-of-scope solid's structural corruption is not this
    /// call's to find.** `Scope::whole` — the shell verb's walk —
    /// panics on this body, naming the loop walk that does not close;
    /// the walk a move set naming the SOUND solid takes never reads it.
    ///
    /// **The door as a whole is not** — and the row stops at the scope
    /// deliberately. A structurally corrupt body is caught by the
    /// door's closing walk, which is arena-global and downstream of the
    /// scope: tiers 1 and 2 derived once over the staged clone when its
    /// surgery scope closes, a tier-1 finding a panic rather than a
    /// refusal (compiled into this workspace's release profile too).
    /// Driving the door here would measure that, not this; it is pinned
    /// by `the_door_panics_on_an_out_of_scope_malformed_solid` below.
    /// The narrowing is the pair of walks above.
    #[test]
    fn an_out_of_scope_solids_corruption_does_not_refuse_the_scope_walk() {
        let (mut body, first, second) = two_boxes();
        break_a_loop(&mut body, second);

        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = Scope::whole(&body);
        }));
        assert!(
            report.contains("the loop walk from") && report.contains(crate::body::WALKS_CLOSE),
            "the whole-body walk panics naming the walk the corrupt solid breaks: {report}"
        );
        let moves = moves_of(&body, first, 0.0);
        let scope = scope_of_moves(&body, &moves).expect("the sound solid's scope builds");
        // `faces_in_scope` is face-arena order by contract and
        // `Body::faces_of_solid` answers in it, so this is an equality
        // of sequences, not of sets.
        assert_eq!(
            scope.faces_in_scope(),
            body.faces_of_solid(first).expect("a live solid")
        );
        for f in body.faces_of_solid(second).expect("a live solid") {
            assert!(!scope.holds_face(f));
        }
    }

    /// **A corner levered by an edge with no curve refuses, naming the
    /// lever.** The first box with one of its edges null scaffolding: the
    /// corner solve reads each edge's reach from its corner, and the
    /// scaffold has none, so the door refuses before it moves anything.
    #[test]
    fn a_corner_on_an_edge_with_no_curve_refuses_its_lever() {
        let tol = Tol::witness();
        let (mut body, first, _) = two_boxes();
        let face = body.faces_of_solid(first).expect("a live solid")[0];
        let he = body.face(face).unwrap().cycles().next().unwrap().1[0];
        let edge = body.get_half_edge(he).unwrap().edge;
        let (below_end, above_end) = body.edge_vertices(edge).unwrap();
        let curve = body.get_edge(edge).unwrap().curve;
        body.curves[curve] = crate::null::CurveGeom::NoCarrier(crate::null::NoCarrier::Null(
            crate::null::NullEdge {
                below_end,
                above_end,
            },
        ));
        let moves = moves_of(&body, first, 0.1);
        let got =
            offset_planes_together(&mut body.clone(), &moves, Band::linear(tol).unwrap(), tol);
        assert!(
            matches!(
                got,
                Err(ReplaceFaceError::CarrierLaneUnsupported {
                    what: "it has no curve to lever its corner by",
                    ..
                })
            ),
            "the corner's lever refuses on the scaffold edge, got {:?}",
            got.map(|_| ())
        );
    }

    /// The scope walk's two hops answer DIFFERENTLY, and that is why it
    /// is spelled out instead of read through [`Body::solid_of_face`].
    /// A face key the CALLER handed over is named back to it
    /// ([`ReplaceFaceError::StaleFace`]); a shell back-pointer the BODY
    /// owns is a torn body, and the walk panics naming the face's
    /// `shell` link (D2 row 4). An `Option` door raises one value for
    /// both, so a fold onto it has to pick one of the two answers and
    /// tell the other caller something false.
    #[test]
    fn the_two_hops_answer_differently() {
        let (mut body, first, _second) = two_boxes();

        // Hop 1 — a key the caller handed over. The refusal names it,
        // so the caller can say WHICH of its faces went stale. The
        // witness is a face that LIVED and was killed through the
        // public operators, not a never-minted `FaceKey::default()`:
        // a stale key is the case this door promises to catch, and a
        // foreign key is the case it documents that it does not, so
        // only the first witnesses the refusal under test.
        let scratch = body
            .mvfs(Point3::new(0.0, 0.0, 9.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let dead = scratch.face;
        body.kvfs(scratch.solid)
            .expect("the scratch solid dies whole");
        assert!(
            body.get_face(dead).is_none(),
            "the witness is a real face key the body has since killed"
        );
        let moves = vec![ChartMove {
            faces: vec![dead],
            distance: 0.0,
        }];
        let Err(err) = scope_of_moves(&body, &moves) else {
            panic!("a stale face key refuses the scope walk")
        };
        assert!(
            matches!(err, ReplaceFaceError::StaleFace { face } if face == dead),
            "hop 1 names the caller's own key: {err:?}"
        );

        // Hop 2 — a live face of that same body whose `shell`
        // back-pointer is not. Every key the caller holds is good, so
        // the panic names the record, not an argument.
        let live = body.faces_of_solid(first).expect("a live solid")[0];
        let moves = vec![ChartMove {
            faces: vec![live],
            distance: 0.0,
        }];
        assert!(
            scope_of_moves(&body, &moves).is_ok(),
            "the same face and the same body build a scope before the corruption"
        );
        body.get_face_mut(live).expect("the face is live").shell = ShellKey::default();
        let report = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = scope_of_moves(&body, &moves);
        }));
        let premise = format!(
            "{}'s shell names {}, which does not resolve",
            EntityId::Face(live),
            EntityId::Shell(ShellKey::default())
        );
        assert!(
            report.contains(&premise) && report.contains(crate::live::NAMES_ONLY_LIVE),
            "hop 2 is a torn body and panics naming the face's shell link: {report}"
        );
    }

    /// **The door PANICS, it does not refuse**, on a body whose
    /// out-of-scope solid is structurally malformed: the scope walk
    /// accepts it (`an_out_of_scope_solids_corruption_does_not_refuse_the_scope_walk`),
    /// and the door's own whole-body tier-1 postcondition asserts.
    /// Compiled into release too (`debug-assertions = true` in the
    /// workspace profile).
    ///
    /// **Where it fires is the door, not the setter.** D1's tier-1
    /// sweep runs once per public door (`crate::surgery`), so the
    /// setters inside this door's surgery scope check their arena
    /// deltas and nothing else; the whole-body re-derivation is the
    /// close. The corruption is planted before the door is entered and
    /// is caught before the door returns, which is the property this
    /// row is about — and the close's tier-2 half, which shares its
    /// walk, does not turn it into a `ResultNotClosed`: a kernel bug
    /// still panics, naming the door, rather than becoming an error
    /// return.
    #[test]
    #[cfg_attr(
        feature = "per-op-postcondition",
        ignore = "pinned red: work/topo/two-topo-rows-assume-the-default-build-under-the-per-op-scalpel"
    )]
    #[should_panic(expected = "offset_planes_together postcondition: result is not tier-1 valid")]
    fn the_door_panics_on_an_out_of_scope_malformed_solid() {
        let (mut body, first, second) = two_boxes();
        break_a_loop(&mut body, second);
        let moves = moves_of(&body, first, 0.0);
        let tol = Tol::witness();
        let mut work = body.clone();
        let _ = offset_planes_together(&mut work, &moves, Band::linear(tol).unwrap(), tol);
    }

    /// **A re-scope UP walks the difference** — the only path on which
    /// a `re_scope` that merely swapped the `Vec` answers wrongly. The
    /// verb only ever re-scopes DOWN from `Scope::whole`, so nothing
    /// else in the crate reaches it.
    #[test]
    fn a_re_scope_up_holds_the_solid_it_was_aimed_at() {
        let (body, first, second) = two_boxes();
        let firsts = body.faces_of_solid(first).expect("a live solid");
        let seconds = body.faces_of_solid(second).expect("a live solid");
        let mut scope = Scope::of_solids(&body, &[first]);
        for &f in &seconds {
            assert!(!scope.holds_face(f));
            assert_eq!(scope.solid_of(f), None);
        }
        scope.re_scope(&body, &[second]);
        for &f in &seconds {
            assert!(
                scope.holds_face(f),
                "a re-scope UP holds the new solid's faces"
            );
            assert_eq!(scope.solid_of(f), Some(second));
        }
        for &f in &firsts {
            assert!(!scope.holds_face(f), "and no longer names the old one");
            assert_eq!(
                scope.solid_of(f),
                Some(first),
                "though its maps still hold it"
            );
        }
        assert_eq!(scope.faces_in_scope(), seconds);
    }
}

#[cfg(test)]
mod corner_solve {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::{CornerMiss, carried_along, line_of_two_planes, solve_planar_corner};
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

    /// Two walls bent by `lean`, turned off the axes, and a cap: their unit
    /// normals, and one between the first wall and the cap, square to the
    /// direction in which the walls slide a corner.
    fn bend(lean: f64) -> ([UnitVec3<f64>; 3], UnitVec3<f64>) {
        let wall = UnitVec3::along(Vec3::new(0.3, -0.5, 0.7)).get();
        let (along, up) = wall.orthonormal_basis();
        let unit = UnitVec3::along;
        (
            [unit(wall), unit(wall + along * lean), unit(up)],
            unit(wall + up * 0.7),
        )
    }

    /// **Three planes place a corner, and a fourth refuses it where it misses**,
    /// between walls just past parallel as at a right angle, whichever is walked
    /// first. The fourth holds the direction in which the two walls slide a
    /// corner, so what it asks of the move is known without the solve.
    #[test]
    fn a_fourth_plane_is_asked_of_the_corner_that_three_place() {
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let arms = [geom_core::test_support::fixture_lever(1.0)];
        let before = Point3::new(10.0, -20.0, 15.0);
        for lean in [40.0 * eps, 1e4 * eps, 1.0] {
            let (three, fourth) = bend(lean);
            let [wall, _, cap] = three.map(UnitVec3::get);
            let moved = wall * 0.1 + cap * 0.1;
            for turn in 0..3 {
                for (past, concurs) in [(0.0, true), (200.0 * eps, false)] {
                    let mut planes: Vec<_> = (0..3)
                        .map(|i| three[(i + turn) % 3])
                        .map(|n| (n, n.get().dot(moved)))
                        .collect();
                    planes.push((fourth, fourth.get().dot(moved) + past));
                    let got = solve_planar_corner(before, &planes, &arms, band);
                    assert!(
                        match got {
                            Ok(_) => concurs,
                            Err(CornerMiss::NotConcurrent) => !concurs,
                            Err(_) => false,
                        },
                        "lean {lean:e}, turn {turn}, past {past:e}"
                    );
                }
            }
        }
    }

    /// **A corner goes along the edge that stays, by what its own wall
    /// moves**: the bend's two walls hold the edge they share, and a leaning
    /// cap moves. The corner stays on the edge at any bend, to a roundoff. A
    /// plane that does not hold the edge is refused, and so is a cap that the
    /// edge runs in. Red where the point is placed by the walls' own crossing.
    #[test]
    fn a_corner_goes_along_the_edge_that_stays() {
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let arms = [geom_core::test_support::fixture_lever(1.0)];
        let before = Point3::new(10.0, -20.0, 15.0);
        for lean in [40.0 * eps, 1e4 * eps, 1.0] {
            let ([a, b, along], cap) = bend(lean);
            let go = |planes: &[_]| {
                carried_along(before, along, &planes[..1], &planes[1..], &arms, band)
            };
            let Ok(placed) = go(&[(cap, 0.1), (a, 0.0), (b, 0.0)]) else {
                panic!("lean {lean:e}: the walls hold the edge");
            };
            let (moved, along) = (placed - before, along.get());
            let off = (moved - along * moved.dot(along)).norm();
            assert!(off < 1e-13, "lean {lean:e}: {off:e} off the edge");
            let by = moved.dot(cap.get());
            assert!((by - 0.1).abs() < 1e-13, "lean {lean:e}: moved by {by}");
            assert!(matches!(
                go(&[(cap, 0.1), (a, 0.0), (b, 200.0 * eps)]),
                Err(CornerMiss::NotConcurrent)
            ));
            assert!(matches!(
                go(&[(a, 0.1), (cap, 0.0), (b, 0.0)]),
                Err(CornerMiss::Unresolved)
            ));
            assert!(matches!(
                go(&[(cap, 0.1), (a, 0.0)]),
                Err(CornerMiss::TooFewPlanes)
            ));
        }
    }

    /// **A box holds each member's corner where it does not tell the steepest
    /// wall**: two walls that cross the edge alike, to within the box, and ask
    /// 0.4 ε apart, which is 8 ε along the edge. The members at the box's two
    /// ends go by different walls. Red where the box goes by the steeper at its
    /// middle.
    #[test]
    fn a_boxed_corner_holds_its_members_between_two_walls_as_steep() {
        use geom_core::interval::{Interval, certified_hi, certified_lo};
        fn placed<T: geom_core::Decide>(by: T) -> Point3<T> {
            let eps = Tol::witness().eps();
            let band = Band::linear(Tol::witness()).expect("the witness band");
            let arms = [geom_core::test_support::fixture_lever(T::one())];
            let (sine, run, zero) = (T::from_f64(0.05), T::from_f64(0.1), T::zero());
            let unit = UnitVec3::along;
            let along = Vec3::new(zero, zero, T::one());
            let moving = [
                (Vec3::new(T::one(), zero, sine + by), 0.0),
                (Vec3::new(zero, T::one(), sine - by), 0.4 * eps),
            ]
            .map(|(n, short)| (unit(n), unit(n).get().dot(along) * run - T::from_f64(short)));
            let still = [(unit(Vec3::new(T::one(), T::one(), zero)), zero)];
            carried_along(Point3::origin(), unit(along), &moving, &still, &arms, band)
                .unwrap_or_else(|_| panic!("the walls agree to half an ε"))
        }
        let eps = Tol::witness().eps();
        let wide = 0.5 * eps;
        let members = [-wide, 0.0, wide].map(placed::<f64>);
        let parted = members[0].distance(members[2]);
        assert!(parted > 7.0 * eps, "the ends go by one wall: {parted:e}");
        let whole = placed(Interval::from_bounds(-wide, wide));
        for member in members {
            for (at, over) in [
                (member.x, whole.x),
                (member.y, whole.y),
                (member.z, whole.z),
            ] {
                assert!(
                    certified_lo(over) <= at && at <= certified_hi(over),
                    "{member:?} outside {whole:?}"
                );
            }
        }
    }

    /// **A corner that comes back is on the three planes that placed it**, where
    /// they nearly hold one line and so far off that a rounding over their
    /// determinant is past the band. Red where the three are not asked.
    #[test]
    fn a_needles_tip_that_misses_its_own_planes_is_refused() {
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let arms = [geom_core::test_support::fixture_lever(1.0)];
        let up = UnitVec3::along(Vec3::new(0.3, -0.5, 0.7)).get();
        let (across, beside) = up.orthonormal_basis();
        let lean = 40.0 * eps;
        let normals = [0.0, 2.1, 4.2].map(|turn: f64| {
            let side = across * libm::cos(turn) + beside * libm::sin(turn);
            UnitVec3::along(side + up * lean)
        });
        // The rounding is some `u·far/lean`: a thousand ε of it.
        let far = 1e3 * eps * lean / f64::EPSILON;
        let mut refused = 0;
        for i in 0..32 {
            let turn = f64::from(i);
            let moved = (across * libm::cos(turn) + beside * libm::sin(turn)) * far;
            let planes = normals.map(|n| (n, n.get().dot(moved)));
            match solve_planar_corner(Point3::origin(), &planes, &arms, band) {
                Ok(at) => {
                    for (n, by) in planes {
                        let off = n.get().dot(at - Point3::origin()) - by;
                        assert!(off.abs() < 1.1 * eps, "turn {turn}: {off:e} off");
                    }
                }
                Err(CornerMiss::NotConcurrent | CornerMiss::Undecided(_)) => refused += 1,
                Err(_) => panic!("turn {turn}: the three place a corner"),
            }
        }
        assert!(refused > 0, "none of the tips misses");
    }

    /// **An edge whose corners pass each other runs backwards on its new line
    /// too**, for the doors to refuse
    /// ([`crate::replace_face::corners_in_order`]): with the far corner a
    /// thousand bands beside the carried line, the line goes through both
    /// corners, and the far one is ahead of the near one only where it is so
    /// along the old edge. Where a corner is not known to be on both planes, or
    /// the far one is on the carried line, that line is kept, its direction to
    /// the bit. Red where the new line is run from one corner to the other
    /// whichever way that goes.
    #[test]
    fn an_edge_whose_corners_pass_runs_backwards_on_its_new_line() {
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let old = geom::Line {
            origin: Point3::new(1.0, 2.0, 3.0),
            dir: UnitVec3::along(Vec3::new(0.3, -0.5, 0.7)),
        };
        let (side, _) = old.dir.get().orthonormal_basis();
        let from = old.origin + old.dir.get() * 0.2 + side * 0.1;
        for run in [0.4, 1e-3, -1e-3, -0.4] {
            for aside in [0.0, 1e4 * eps] {
                let to = from + old.dir.get() * run + side * aside;
                for held in [true, false] {
                    let at = old.origin;
                    let new = line_of_two_planes(old, at, (from, to), || held, band);
                    let what = format!("run {run}, aside {aside:e}, held {held}");
                    let ahead = new.param(to) - new.param(from);
                    assert!((ahead > 0.0) == (run > 0.0), "{what}: {ahead:e}");
                    assert!(new.foot(from).distance(from) < 1e-14, "{what}");
                    let off = new.foot(to).distance(to);
                    if held {
                        assert!(off < 1e-14, "{what}: {off:e}");
                    }
                    if !held || aside == 0.0 {
                        assert_eq!(
                            new.dir.get().x.to_bits(),
                            old.dir.get().x.to_bits(),
                            "{what}"
                        );
                    }
                }
            }
        }
    }
}
