//! The partial (θ < 2π) revolve: an extrude-shaped wedge sweep
//! (Mäntylä §12.3's pattern under our CCW convention) with plane wedge
//! caps and the axis-contact special classes handled in-line — on-axis
//! vertices get no strut (rotation fixes them), on-axis segments get
//! no wall (the edge is shared by the two caps). See the module docs
//! for the ratified case split.
//!
//! Phase order (fixed, D9): start lamina (outer chain + closing `mef`
//! carrying the start cap's plane, the sketch frame), holes (bridge `mev` +
//! `kemr` + chain + closing `mef` + same-shell `kfmrh` — extrude's
//! shape), per-loop sweep (struts at off-axis vertices, one wall per
//! off-axis segment, latitude-join classification), end cap plane, then
//! the upgrade pass (cap–wall meridians, cap–cap axis edges). Every
//! phase builds the loops with their runs collapsed ([`Collapsed`]), so
//! a station inside a run has no entity.

use geom_core::{Band, Decide, Point2, Point3, Real, Sign};
use profile::SegmentKind;
use topo::construction::Construct;
use topo::construction::{FaceSurface, MevSite};
use topo::{Body, EdgeKey, FaceKey};

use super::axis::{AxisFrame, LoopClasses, WallClass};
use super::chain::build_chain;
use super::runs::{Collapsed, collapse_runs};
use super::surfaces::{revolved_strut_spec, wall_surface};
use super::turn::{TurnEnds, sweep_turn};
use super::upgrade::upgrade_intersection;
use super::{RevolveError, Revolved, RevolvedKind, SweptSeg};
use crate::swept::{CapEnd, Placing, cap_plane, face_surface_key, placed_segment_spec};
use geom_core::Tol;

/// Builds the wedge solid (file docs). `reverse` is the already-decided
/// sign class of θ (`true` ⇔ θ definitely positive — module docs'
/// winding convention); it selects the θ-signed rim-carrier axis
/// structurally (no re-inspection of θ).
pub(super) fn build_partial<T: Decide + topo::AtRestPolicy>(
    frame: &AxisFrame<T>,
    loops: &[Vec<SweptSeg<T>>],
    classes: &[LoopClasses<T>],
    theta: T,
    reverse: bool,
    band: Band,
    tol: Tol,
) -> Result<Revolved<T, Body<T>>, RevolveError> {
    let far = Placing::turned(frame.motion, frame.origin3, frame.axis, theta)
        .map_err(RevolveError::Turn)?;
    // The θ sign of the latitude carriers' axis ([`crate::swept::turn_negates`]'s).
    let axis_c = if reverse {
        Sign::Positive
    } else {
        Sign::Negative
    };

    // Each loop with its runs collapsed: a station inside a run has no
    // entity, so a cap carries a run as one meridian edge.
    let cols = loops
        .iter()
        .zip(classes)
        .enumerate()
        .map(|(li, (segs, cls))| collapse_runs(segs, cls, li, band))
        .collect::<Result<Vec<_>, _>>()?;
    let loops: Vec<&[SweptSeg<T>]> = cols.iter().map(|c| &c.segs[..]).collect();

    // World points: start chain, and end chain (pinned vertices are
    // fixed by the rotation — their end point IS the start point, so
    // no drift enters the shared entities).
    let points: Vec<Vec<Point3<T>>> = loops
        .iter()
        .map(|segs| segs.iter().map(|s| frame.world(s.a)).collect())
        .collect();
    let rpoints: Vec<Vec<Point3<T>>> = cols
        .iter()
        .map(|col| {
            col.segs
                .iter()
                .enumerate()
                .map(|(j, s)| {
                    if col.cls.verts[j].pinned {
                        frame.world(s.a)
                    } else {
                        far.point(s.a)
                    }
                })
                .collect()
        })
        .collect();

    // ---- Phase 1: start lamina (outer loop; extrude's shape). ----
    let outer = loops[0];
    let qs = &points[0];
    // One surgery scope for the whole build (`topo::surgery`): tier 1
    // is this door's postcondition and the tier-2 check below subsumes
    // it. The guard owns the borrow, so a refusal on the way closes
    // the scope by dropping it.
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    // A one-segment loop (D1's full turn) is swept whole in phases 1–2,
    // far end first (`turn::sweep_turn`), so its seed is the far vertex.
    let ends = |li: usize| TurnEnds {
        near: points[li][0],
        far: rpoints[li][0],
        place_far: far,
    };
    let seed = body.mvfs(
        if profile::is_full_turn(outer) {
            rpoints[0][0]
        } else {
            qs[0]
        },
        true,
    )?;
    // The joint centre `revolved_caps` reports: the outer section's
    // centre, in the sketch.
    let joint = section_centre(outer);
    // Start cap plane: derived from the sketch data alone — it reads no
    // entity and mints none — so the closing surface can be in hand
    // before the chain that will carry it.
    let start_cap = FaceSurface::New {
        surface: cap_plane(frame.motion, reverse, CapEnd::Start),
        sense: true,
    };
    let mut swept_early: Vec<Option<LoopSwept>> = (0..loops.len()).map(|_| None).collect();
    let mut bases = Vec::with_capacity(loops.len());
    let mut verts = Vec::with_capacity(loops.len());
    let (start_face, anchor) = if profile::is_full_turn(outer) {
        let (turn, swept) = sweep_turn(
            &mut body,
            frame,
            &cols[0].cls,
            &outer[0],
            seed.r#loop,
            &ends(0),
            theta,
            axis_c,
            start_cap,
            tol,
        )?;
        bases.push(vec![turn.near_in_wall]);
        verts.push(vec![he_start(&body, turn.near_in_wall)]);
        swept_early[0] = Some(swept);
        (turn.near_face, turn.far_kept)
    } else {
        let start = build_chain(
            &mut body,
            frame,
            seed.r#loop,
            seed.vertex,
            outer,
            qs,
            start_cap,
            tol,
        )?;
        let anchor = start.hes[0];
        bases.push(start.hes);
        verts.push(start.verts);
        (start.face, anchor)
    };
    let end_face = seed.face;
    let start_surface = face_surface_key(&body, start_face);

    // ---- Phase 2: holes (rings in the seed face + kfmrh into the
    // start cap; extrude's shape — hole vertices are never on-axis for
    // a validated profile, so the generic sweep handles them). ----
    for (li, segs) in loops.iter().enumerate().skip(1) {
        let hq = &points[li];
        if profile::is_full_turn(segs) {
            let (turn, swept) = crate::swept::full_turn_hole(
                &mut body,
                anchor,
                rpoints[li][0],
                start_face,
                tol,
                |b, ring, disc| {
                    sweep_turn(
                        b,
                        frame,
                        &cols[li].cls,
                        &segs[0],
                        ring,
                        &ends(li),
                        theta,
                        axis_c,
                        disc,
                        tol,
                    )
                },
            )?;
            bases.push(vec![turn.near_in_wall]);
            verts.push(vec![he_start(&body, turn.near_in_wall)]);
            swept_early[li] = Some(swept);
            continue;
        }
        let (ring, ring_vertex) = crate::swept::plant_hole_ring(&mut body, anchor, hq[0], tol)?;
        let hole = build_chain(
            &mut body,
            frame,
            ring,
            ring_vertex,
            segs,
            hq,
            crate::swept::transient_disc(start_surface),
            tol,
        )?;
        body.kfmrh(start_face, hole.face)?;
        bases.push(hole.hes);
        // The chain's vertices are recorded for EVERY loop, holes
        // included, though a validated profile's hole vertices are
        // never on-axis (the phase note above), so the pole export
        // reads none of these today. The uniformity is the point: the
        // assembly stays one loop keyed on `pinned`, which is the real
        // discriminator, and a hole that ever reached the axis would
        // export its pole rather than silently lose it.
        verts.push(hole.verts);
    }

    // ---- Phase 3: sweep each loop (struts, walls, latitude joins).
    // ----
    let mut walls_all: Vec<Vec<Option<FaceKey>>> = Vec::with_capacity(loops.len());
    let mut rims_all: Vec<Vec<Option<EdgeKey>>> = Vec::with_capacity(loops.len());
    let mut tops_all: Vec<Vec<Option<EdgeKey>>> = Vec::with_capacity(loops.len());
    for (li, (col, hes)) in cols.iter().zip(&bases).enumerate() {
        let swept = match swept_early[li].take() {
            Some(swept) => swept,
            None => sweep_loop(
                &mut body,
                li,
                col,
                hes,
                &rpoints[li],
                frame,
                theta,
                axis_c,
                far,
                band,
                tol,
            )?,
        };
        walls_all.push(swept.faces);
        rims_all.push(swept.rims);
        tops_all.push(swept.tops);
    }

    // ---- Phase 4: the swept face survives as the end cap. ----
    let end_surface = body.set_face_surface(
        end_face,
        FaceSurface::New {
            surface: cap_plane(far.frame(), reverse, CapEnd::End),
            sense: true,
        },
    )?;

    // ---- Phase 5: rim upgrades (both cap planes exist): loops in
    // canonical order, segments in swept order; per walled segment the
    // start rim then the end rim; on-axis segments classify the two
    // caps against each other (module docs). ----
    let coplanar_caps = finish_partial(
        &mut body,
        &cols,
        &bases,
        &walls_all,
        &tops_all,
        start_surface,
        end_surface,
        band,
        tol,
    )?;

    body.close_already_checked();
    let body = built;
    #[cfg(debug_assertions)]
    debug_assert_eq!(
        topo::validate_closed(&body),
        Ok(()),
        "revolve (partial) postcondition: result is not tier-2 valid (kernel bug)",
    );

    // ---- Assembly: canonical-indexed key bundle. ----
    let mut walls_c = Vec::with_capacity(loops.len());
    let mut rims_c = Vec::with_capacity(loops.len());
    let mut start_mer = Vec::with_capacity(loops.len());
    let mut end_mer = Vec::with_capacity(loops.len());
    let mut poles_c = Vec::with_capacity(loops.len());
    for (li, col) in cols.iter().enumerate() {
        let n = col.n_canon;
        let mut wc = vec![None; n];
        let mut rc = vec![None; n];
        let mut sm = vec![None; n];
        let mut em = vec![None; n];
        let mut pc = vec![None; n];
        for (j, s) in col.segs.iter().enumerate() {
            rc[s.canonical_vertex] = rims_all[li][j];
            // A pinned vertex is fixed by the rotation, so its start-
            // chain vertex IS the end chain's: the pole.
            if col.cls.verts[j].pinned {
                pc[s.canonical_vertex] = Some(verts[li][j]);
            }
            let bottom = he_edge(&body, bases[li][j]);
            for &m in &col.members[j] {
                wc[m] = walls_all[li][j];
                sm[m] = Some(bottom);
                em[m] = Some(tops_all[li][j].unwrap_or(bottom));
            }
        }
        walls_c.push(super::bands_of(&wc, &col.members));
        rims_c.push(rc);
        poles_c.push(pc);
        start_mer.push(sm);
        end_mer.push(em);
    }

    let revolved = Revolved {
        body,
        solid: seed.solid,
        shell: seed.shell,
        cavities: Vec::new(),
        bands: walls_c,
        rims: rims_c,
        poles: poles_c,
        kind: RevolvedKind::Partial {
            start_cap: start_face,
            end_cap: end_face,
            start_meridians: start_mer,
            end_meridians: end_mer,
            closing_merge: None,
            joints: [frame.world(joint), far.point(joint)],
        },
        scalar: core::marker::PhantomData,
    };
    closing_merge(revolved, coplanar_caps, tol)
}

/// **A partial turn ends with the merge** (`docs/DESIGN.md`, maximal
/// faces; Ev's PR 7891 ruling: every door that can leave a pair the
/// merge would glue ends with it, reported). Where an axis edge joins
/// the caps smoothly (`caps`, a half turn) they are one plane facing one
/// way on one record, and the merge makes them one cap; walls the turn
/// built on one record from arcs of one circle are glued too. Where the
/// merge acted it is reported as [`RevolvedKind::Partial`]'s
/// `closing_merge` ([`super::ClosingMerge`]), and every key the revolve names
/// is read through the merge's lineage onto the cell that holds it now:
/// both caps name the one cap, walls glued into one name it alike, a
/// rim the merge killed between them is no rim, an axis edge the merge
/// killed is no meridian, a meridian the join made one with its twin across a pole
/// names the joined edge, and a pole the join took is no pole.
///
/// # Errors
///
/// [`RevolveError::MergeUndecided`]: the merge reads a pair of the
/// turn's faces, or the join a vertex, inside the band;
/// [`RevolveError::RunUnheld`]: no record holds a run the merge reads.
///
/// # Panics
///
/// Where the merge's lineage sends a face, a wall's rim or a meridian
/// anywhere but a cell of its own dimension or the one cap: the merge
/// glues faces, and the join it ends with joins edges across a vertex.
/// On any other refusal of the merge: the turn's body is tier-2 valid,
/// and its caps are two simple regions of one record either side of
/// axis edges, which the merge's planar inventory takes.
fn closing_merge<T: Decide + topo::AtRestPolicy>(
    revolved: Revolved<T, Body<T>>,
    caps: Option<topo::Coincidence>,
    tol: Tol,
) -> Result<Revolved<T, Body<T>>, RevolveError> {
    use topo::Cell;
    let Revolved {
        mut body,
        solid,
        shell,
        cavities,
        bands,
        rims,
        poles,
        kind,
        scalar,
    } = revolved;
    let RevolvedKind::Partial {
        start_cap,
        end_cap,
        start_meridians,
        end_meridians,
        closing_merge: None,
        joints,
    } = kind
    else {
        unreachable!("the partial build reports a partial revolve, its caps not yet merged")
    };
    let outcome =
        body.merge_coplanar_faces(tol)
            .map_err(|refusal| match refusal {
                topo::MergeCoplanarError::Escalated { .. }
                | topo::MergeCoplanarError::Join { .. } => RevolveError::MergeUndecided {
                    refusal: Box::new(refusal),
                },
                topo::MergeCoplanarError::RunUnheld { faces, undecided } => {
                    RevolveError::RunUnheld { faces, undecided }
                }
                refusal => unreachable!(
                    "a partial turn's closing merge refuses a tier-2-valid turn whose runs are \
                     simple regions of one record each: {refusal:?}"
                ),
            })?;
    if caps.is_none() && outcome.groups.is_empty() && outcome.joins.is_empty() {
        // Nothing merged and nothing joined: every key stands.
        return Ok(Revolved {
            body,
            solid,
            shell,
            cavities,
            bands,
            rims,
            poles,
            kind: RevolvedKind::Partial {
                start_cap,
                end_cap,
                start_meridians,
                end_meridians,
                closing_merge: None,
                joints,
            },
            scalar,
        });
    }
    let lineage = outcome.lineage();
    let one = |cell: Cell| match lineage.images(cell)[..] {
        [image] => image,
        ref images => unreachable!("the merge holds {cell:?} in one cell, not {images:?}"),
    };
    let face = |f: FaceKey| match one(Cell::Face(f)) {
        Cell::Face(kept) => kept,
        image => unreachable!("the merge holds face {f:?} in a face, not {image:?}"),
    };
    let edge = |e: EdgeKey| match one(Cell::Edge(e)) {
        Cell::Edge(kept) => Some(kept),
        Cell::Face(_) => None,
        Cell::Vertex(_) => unreachable!("the merge holds edge {e:?} in an edge or a face"),
    };

    let meridians = |chains: Vec<Vec<Option<EdgeKey>>>| -> Vec<Vec<Option<EdgeKey>>> {
        chains
            .into_iter()
            .map(|chain| chain.into_iter().map(|m| m.and_then(edge)).collect())
            .collect()
    };
    let caps = caps.map(|mut coincidence| {
        for cell in &mut coincidence.cells {
            if let topo::RowCell::Result { cell } = cell {
                *cell = one(*cell);
            }
        }
        coincidence
    });
    let bands = bands
        .into_iter()
        .map(|walls| {
            walls
                .into_iter()
                .map(|wall| super::BandWall {
                    face: face(wall.face),
                    ..wall
                })
                .collect()
        })
        .collect();
    let rims = rims
        .into_iter()
        .map(|vs| vs.into_iter().map(|r| r.and_then(edge)).collect())
        .collect();
    let poles = poles
        .into_iter()
        .map(|vs| {
            vs.into_iter()
                .map(|p| {
                    p.and_then(|v| match one(Cell::Vertex(v)) {
                        Cell::Vertex(kept) => Some(kept),
                        Cell::Edge(_) | Cell::Face(_) => None,
                    })
                })
                .collect()
        })
        .collect();
    Ok(Revolved {
        body,
        solid,
        shell,
        cavities,
        bands,
        rims,
        poles,
        kind: RevolvedKind::Partial {
            start_cap: face(start_cap),
            end_cap: face(end_cap),
            start_meridians: meridians(start_meridians),
            end_meridians: meridians(end_meridians),
            closing_merge: Some(super::ClosingMerge {
                caps,
                merge: Box::new(outcome),
            }),
            joints,
        },
        scalar,
    })
}

/// The start vertex of `he`, a half-edge the calling driver minted.
///
/// # Panics
///
/// If `he` is not live: every caller passes a half-edge its own driver
/// minted and reads it before any step that kills it.
#[track_caller]
fn he_start<T: Decide>(body: &Body<T>, he: topo::HalfEdgeKey) -> topo::VertexKey {
    body.get_half_edge(he)
        .unwrap_or_else(|| {
            unreachable!(
                "half-edge {he:?} was minted by this driver and is read before any kill of it"
            )
        })
        .start
}

/// The edge of `he`, a chain half-edge the calling driver minted.
///
/// # Panics
///
/// If `he` is not live: every caller passes a half-edge its own driver
/// minted and reads it before any step that kills it.
#[track_caller]
pub(super) fn he_edge<T: Decide>(body: &Body<T>, he: topo::HalfEdgeKey) -> EdgeKey {
    body.get_half_edge(he)
        .unwrap_or_else(|| {
            unreachable!(
                "half-edge {he:?} was minted by this driver and is read before any kill of it"
            )
        })
        .edge
}

/// The rim-upgrade pass (phase 5): per walled segment the start-chain
/// then end-chain meridian upgrades to `Intersection { cap, wall }`;
/// per on-axis segment the shared edge classifies the two caps against
/// each other — `Intersection { start, end }` when definitely
/// transverse (θ ≠ π), conventional when definitely smooth (θ = π),
/// where the caps are one carrier. Every edge is read on the records the
/// build wrote; only then do the smooth verdicts leave the caps on one
/// record ([`topo::Body::one_record_across`]), so no reading names a
/// record an earlier act retired. Every smooth axis edge joins the same
/// start cap to the same end cap (checked per verdict), so the first act
/// moves the end cap onto the start cap's record and records the row,
/// and the rest find them on one record already.
///
/// # Panics
///
/// Where two smooth axis edges join different cap pairs, or a later act
/// moves a record after the first: a partial revolve has one start cap
/// and one end cap, so either is a kernel defect.
#[allow(clippy::too_many_arguments)] // one internal call site.
fn finish_partial<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    cols: &[Collapsed<T>],
    bases: &[Vec<topo::HalfEdgeKey>],
    walls_all: &[Vec<Option<FaceKey>>],
    tops_all: &[Vec<Option<EdgeKey>>],
    start_surface: topo::SurfaceKey,
    end_surface: topo::SurfaceKey,
    band: Band,
    tol: Tol,
) -> Result<Option<topo::Coincidence>, RevolveError> {
    let mut smooth_joins = Vec::new();
    for (li, col) in cols.iter().enumerate() {
        for (j, seg) in col.segs.iter().enumerate() {
            let segment_index = seg.canonical_segment;
            let sliver = |escalation| RevolveError::SliverRim {
                loop_index: li,
                segment_index,
                escalation,
            };
            let bottom = he_edge(body, bases[li][j]);
            match walls_all[li][j] {
                Some(wall_face) => {
                    let wall = face_surface_key(body, wall_face);
                    upgrade_intersection(body, bottom, start_surface, wall, band, sliver, tol)?;
                    if let Some(top) = tops_all[li][j] {
                        upgrade_intersection(body, top, end_surface, wall, band, sliver, tol)?;
                    }
                }
                None => {
                    debug_assert!(matches!(col.cls.walls[j], WallClass::OnAxis));
                    let smooth = upgrade_intersection(
                        body,
                        bottom,
                        start_surface,
                        end_surface,
                        band,
                        sliver,
                        tol,
                    )?;
                    if let Some(verdict) = smooth {
                        let caps = [
                            face_wearing(body, bottom, start_surface),
                            face_wearing(body, bottom, end_surface),
                        ];
                        if let Some(&(_, first)) = smooth_joins.first() {
                            assert_eq!(
                                caps, first,
                                "axis edge {bottom:?} joins caps {caps:?}, but an earlier axis \
                                 edge joined {first:?}: a partial revolve has one start cap \
                                 and one end cap"
                            );
                        }
                        smooth_joins.push((verdict, caps));
                    }
                }
            }
        }
    }
    let mut coplanar = None;
    for (k, (verdict, [start_cap, _])) in smooth_joins.into_iter().enumerate() {
        let row = body
            .one_record_across(verdict, start_cap, band, tol)
            .map_err(|refusal| match refusal {
                topo::AcrossRefusal::Unheld { undecided } => RevolveError::CapsUnheld { undecided },
                topo::AcrossRefusal::Op(error) => error.into(),
            })?;
        match (k, row) {
            (0, row) => coplanar = row,
            (_, None) => {}
            (_, Some(row)) => unreachable!(
                "smooth axis verdict {k} moved a record after the first had left the caps \
                 on one: {row:?}"
            ),
        }
    }
    Ok(coplanar)
}

/// The face of `edge` that wears `surface`.
///
/// # Panics
///
/// Where neither does: the revolve upgraded `edge` between a face on
/// `surface` and another a moment ago.
fn face_wearing<T: Decide>(body: &Body<T>, edge: EdgeKey, surface: topo::SurfaceKey) -> FaceKey {
    topo::edge_faces(body, edge)
        .into_iter()
        .find(|&f| body.get_face(f).is_some_and(|face| face.surface == surface))
        .unwrap_or_else(|| unreachable!("axis edge {edge:?} bounds a face on {surface:?}"))
}

/// One loop's sweep products, per collapsed segment (`None` = on-axis
/// class).
pub(super) struct LoopSwept {
    pub(super) faces: Vec<Option<FaceKey>>,
    pub(super) rims: Vec<Option<EdgeKey>>,
    pub(super) tops: Vec<Option<EdgeKey>>,
}

/// Sweeps one collapsed loop of the seed face: struts at off-axis
/// vertices, walls for off-axis segments (site addressing per the
/// pinned-run derivation — see M2-LOG PR 5), latitude-join
/// classification.
#[allow(clippy::too_many_arguments)] // one internal call site; the
// arguments are the sweep's fixed context.
pub(super) fn sweep_loop<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    loop_index: usize,
    col: &Collapsed<T>,
    hes: &[topo::HalfEdgeKey],
    rq: &[Point3<T>],
    frame: &AxisFrame<T>,
    theta: T,
    axis_c: Sign,
    far: Placing<T>,
    band: Band,
    tol: Tol,
) -> Result<LoopSwept, RevolveError> {
    let (segs, cls) = (&col.segs[..], &col.cls);
    let n = segs.len();

    // Struts: one latitude arc per off-axis vertex, in traversal order.
    let mut struts: Vec<Option<topo::construction::MevCreated>> = Vec::with_capacity(n);
    for j in 0..n {
        let Some(radius) = cls.verts[j].latitude() else {
            struts.push(None);
            continue;
        };
        let m = body.mev(
            MevSite::Fan {
                he1: hes[j],
                he2: hes[j],
            },
            rq[j],
            revolved_strut_spec(segs[j].a, radius, frame, theta, axis_c),
            tol,
        )?;
        struts.push(Some(m));
    }

    // Walls, one per walled segment (`swept::build_walls`): the
    // far-side edge is the end (rotated) meridian. A segment's ends are
    // its struts' minus halves, or the seed half-edge where the vertex
    // is pinned (on the axis, no strut).
    let at = |j: usize| match &struts[j] {
        Some(s) => s.he_minus,
        None => hes[j],
    };
    let walls = crate::swept::build_walls(
        body,
        n,
        at,
        |body, j, faces| {
            let WallClass::Wall { kind, sense } = cls.walls[j] else {
                return Ok(None);
            };
            // Cocircular arcs of a circle cut into arcs share one key
            // across their walls (`swept::shared_wall`). A wall whose
            // material lies against its revolution surface's chart
            // normal (bore cylinder, inward cone, under-side plane
            // annulus, concave sphere/torus band) states `sense: false`,
            // classified from the profile's stored winding structure
            // (`WallClass::Wall::sense`).
            let surface = match crate::swept::shared_wall(&col.joins, faces, j) {
                Some(f) => FaceSurface::Shared {
                    key: face_surface_key(body, f),
                    sense,
                },
                None => FaceSurface::New {
                    surface: wall_surface(&kind, &segs[j], frame),
                    sense,
                },
            };
            let far = placed_segment_spec(&segs[j], far, rq[j], tol);
            Ok::<_, RevolveError>(Some((far, surface)))
        },
        tol,
    )?;
    let (faces, tops) = (walls.faces, walls.tops);

    // Latitude joins: strut j joins the walls of segments j−1 and j
    // (both exist whenever the strut does — a vertex flanked by an
    // on-axis segment is pinned). Identical keys are conventional
    // structurally; distinct keys classify at the carrier midpoint.
    let mut rims: Vec<Option<EdgeKey>> = Vec::with_capacity(n);
    for j in 0..n {
        let Some(strut) = &struts[j] else {
            rims.push(None);
            continue;
        };
        rims.push(Some(strut.edge));
        let f_prev = faces[(j + n - 1) % n];
        let f_next = faces[j];
        let (Some(fp), Some(fnx)) = (f_prev, f_next) else {
            continue; // unreachable by the pinned-adjacency argument
        };
        let k_prev = face_surface_key(body, fp);
        let k_next = face_surface_key(body, fnx);
        if k_prev == k_next {
            body.describe_at_rest(strut.edge, tol)?;
            continue;
        }
        let vertex_index = segs[j].canonical_vertex;
        upgrade_intersection(
            body,
            strut.edge,
            k_prev,
            k_next,
            band,
            |escalation| RevolveError::SliverJoin {
                loop_index,
                vertex_index,
                escalation,
            },
            tol,
        )?;
    }

    Ok(LoopSwept { faces, rims, tops })
}

/// The sketch centre a partial revolve reports for its outer section
/// ([`super::revolved_caps`]): a one-segment circle's own centre, else
/// the **unweighted mean of the collapsed runs' start vertices and arc
/// apexes**, the value the cap's fitted origin used to read.
///
/// That mean is not intrinsic to the section: it depends on where the
/// loop is cut. A circle authored as two unequal arcs reports the mean
/// of its two cut points and two apexes, not its centre, and a polygon
/// with one edge split in two moves it. Only a one-segment circle is
/// read for what it is
/// (`work/lathe/a-partial-revolves-joint-centre-is-contingent-on-the-loops-cuts.md`).
pub(super) fn section_centre<T: Real>(segs: &[SweptSeg<T>]) -> Point2<T> {
    if let [seg] = segs
        && let SegmentKind::Arc { arc, .. } = seg.kind.get()
    {
        return arc.centre;
    }
    let mut points = Vec::with_capacity(segs.len() * 2);
    for s in segs {
        points.push(s.a);
        if let SegmentKind::Arc { arc, .. } = s.kind.get() {
            points.push(arc.apex(s.a, s.b));
        }
    }
    // The count is summed in `T` beside the coordinates, one per point,
    // so no computed value enters through `from_f64`.
    let (x, y, n) = points
        .iter()
        .fold((T::zero(), T::zero(), T::zero()), |(x, y, n), p| {
            (x + p.x, y + p.y, n + T::one())
        });
    Point2::new(x / n, y / n)
}
