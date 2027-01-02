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

use crate::swept::SweptKind;
use geom_brep::WedgeRefusal;
use geom_core::{ArcSweep, Band, Decide, Point2, Point3, Real};
use profile::RegionLoops;
use topo::construction::Construct;
use topo::construction::{FaceSurface, MevSite};
use topo::{Body, EdgeKey, FaceKey};

use super::axis::{AxisFrame, LoopClasses, WallClass};
use super::runs::{Collapsed, collapse_runs};
use super::surfaces::{revolved_strut_spec, wall_surface};
use super::turn::{TurnEnds, sweep_turn};
use super::upgrade::upgrade_intersection;
use super::{RevolveError, Revolved, RevolvedKind, RevolvedRegion, SweptSeg, WedgeCaps};
use crate::swept::{CapEnd, Placing, Sheet, cap_plane, face_surface_key, placed_segment_spec};
use geom_core::Tol;

/// Builds the wedge solids, one per region (file docs). `reverse` is the
/// already-decided sign class of θ (`true` ⇔ θ definitely positive —
/// module docs' winding convention); it selects the θ-signed rim-carrier
/// axis structurally (no re-inspection of θ).
#[allow(clippy::too_many_arguments)] // the loops, regions and classes, and the fixed context
pub(super) fn build_partial<T: Decide + topo::AtRestPolicy>(
    frame: &AxisFrame<T>,
    regions: Vec<RegionLoops>,
    loops: &[Vec<SweptSeg<T>>],
    classes: &[LoopClasses<T>],
    theta: T,
    reverse: bool,
    band: Band,
    tol: Tol,
) -> Result<Revolved<T, Body<T>>, RevolveError> {
    let far = Placing::turned(frame.motion, frame.origin3, frame.axis, theta)
        .map_err(RevolveError::Turn)?;
    // The θ sense of the latitude carriers' axis.
    let axis_c = if reverse { ArcSweep::Ccw } else { ArcSweep::Cw };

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

    // ---- Phases 1–2: the start lamina (`swept::lay_lamina`), region by
    // region: the outer chain on the sketch placement, then each hole as
    // a ring in the seed face (hole vertices are never on-axis for a validated
    // profile, so the generic sweep handles them). A one-segment loop
    // (D1's full turn) is swept whole there, far end first
    // (`turn::sweep_turn`). ----
    // One surgery scope for the whole build (`topo::surgery`): tier 1
    // is this door's postcondition and the tier-2 check below subsumes
    // it. The guard owns the borrow, so a refusal on the way closes
    // the scope by dropping it.
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    let ends = |li: usize| TurnEnds {
        near: points[li][0],
        far: rpoints[li][0],
        place_far: far,
        copy: crate::swept::Far::Placed,
    };
    let lamina = crate::swept::lay_lamina(
        &mut body,
        frame.motion,
        &regions,
        &loops,
        &points,
        &|_, cell| crate::swept::no_gaps(cell),
        |li| rpoints[li][0],
        // A start cap plane is derived from the sketch data alone — it
        // reads no entity and mints none — so the closing surface can be
        // in hand before the chain that will carry it.
        || FaceSurface::New {
            surface: cap_plane(frame.motion, reverse, CapEnd::Start),
            sense: geom_brep::FaceSense::ALONG,
        },
        |b, li, ring, near_cap| {
            sweep_turn(
                b,
                frame,
                &cols[li].cls,
                &loops[li][0],
                ring,
                &ends(li),
                theta,
                axis_c,
                near_cap,
                tol,
            )
        },
        tol,
    )?;
    let crate::swept::Lamina {
        sheets,
        hes: bases,
        verts,
        early: mut swept_early,
    } = lamina;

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
                (&rpoints[li], crate::swept::Far::Placed),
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

    // ---- Phase 4: each region's swept face survives as its end cap.
    // ----
    for sheet in &sheets {
        body.set_face_surface(
            sheet.seed.face,
            FaceSurface::New {
                surface: cap_plane(far.frame(), reverse, CapEnd::End),
                sense: geom_brep::FaceSense::ALONG,
            },
        )?;
    }

    // ---- Phase 5: rim upgrades (both cap planes exist): loops in
    // canonical order, segments in swept order; per walled segment the
    // start rim then the end rim; on-axis segments classify the two
    // caps against each other (module docs). ----
    let coplanar_caps = finish_partial(
        &mut body, &regions, &sheets, &cols, &bases, &walls_all, &tops_all, band, tol,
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

    // The joint centre `revolved_caps` reports: the outer section's
    // centre, in the sketch.
    let caps = regions
        .iter()
        .zip(&sheets)
        .map(|(region, sheet)| {
            let joint = section_centre(loops[region.outer]);
            WedgeCaps {
                start: sheet.start_face,
                end: sheet.seed.face,
                joints: [frame.world(joint), far.point(joint)],
            }
        })
        .collect();
    let revolved = Revolved {
        body,
        regions: regions
            .into_iter()
            .zip(&sheets)
            .map(|(loops, sheet)| RevolvedRegion {
                loops,
                solid: sheet.seed.solid,
                shell: sheet.seed.shell,
            })
            .collect(),
        cavities: Vec::new(),
        bands: walls_c,
        rims: rims_c,
        poles: poles_c,
        kind: RevolvedKind::Partial {
            caps,
            start_meridians: start_mer,
            end_meridians: end_mer,
            closing_merge: None,
        },
        scalar: core::marker::PhantomData,
    };
    closing_merge(revolved, coplanar_caps, tol)
}

/// **A partial turn ends with the merge** (`docs/DESIGN.md`, maximal
/// faces; Ev's PR 7891 ruling: every door that can leave a pair the
/// merge would glue ends with it, reported). Where an axis edge joins
/// a region's caps smoothly (`coplanar`, a half turn) they are one plane facing one
/// way on one record, and the merge makes them one cap; walls the turn
/// built on one record from arcs of one circle are glued too. Where the
/// merge acted it is reported as [`RevolvedKind::Partial`]'s
/// `closing_merge` ([`super::ClosingMerge`]), and every key the revolve names
/// is read through the merge's lineage onto the cell that holds it now:
/// both caps of such a region name the one cap, walls glued into one name it alike, a
/// rim the merge killed between them is no rim, an axis edge the merge
/// killed is no meridian, a meridian the join made one with its twin across a pole
/// names the joined edge, and a pole the join took is no pole.
///
/// # Errors
///
/// [`RevolveError::MergeUndecided`]: the merge reads a pair of the
/// turn's faces, or the join a vertex, inside the band, or no record of
/// a run of faces it would leave on one record holds every cell it moves
/// (`topo::MergeCoplanarError::ClassUnheld`).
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
    coplanar: Vec<topo::OwnRow>,
    tol: Tol,
) -> Result<Revolved<T, Body<T>>, RevolveError> {
    use topo::Cell;
    let Revolved {
        mut body,
        regions,
        cavities,
        bands,
        rims,
        poles,
        kind,
        scalar,
    } = revolved;
    let RevolvedKind::Partial {
        caps,
        start_meridians,
        end_meridians,
        closing_merge: None,
    } = kind
    else {
        unreachable!("the partial build reports a partial revolve, its caps not yet merged")
    };
    let outcome = body
        .merge_coplanar_faces(tol)
        .map_err(|refusal| match refusal {
            topo::MergeCoplanarError::Escalated { .. }
            | topo::MergeCoplanarError::Join { .. }
            | topo::MergeCoplanarError::ClassUnheld { .. } => RevolveError::MergeUndecided {
                refusal: Box::new(refusal),
            },
            refusal => unreachable!(
                "a partial turn's closing merge refuses a tier-2-valid turn whose runs are \
                     simple regions of one record each: {refusal:?}"
            ),
        })?;
    if coplanar.is_empty() && outcome.groups.is_empty() && outcome.joins.is_empty() {
        // Nothing merged and nothing joined: every key stands.
        return Ok(Revolved {
            body,
            regions,
            cavities,
            bands,
            rims,
            poles,
            kind: RevolvedKind::Partial {
                caps,
                start_meridians,
                end_meridians,
                closing_merge: None,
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
    let coplanar = coplanar
        .into_iter()
        .map(|mut coincidence| {
            for cell in &mut coincidence.cells {
                *cell = one(*cell);
            }
            coincidence
        })
        .collect();
    let caps = caps
        .into_iter()
        .map(|cap| WedgeCaps {
            start: face(cap.start),
            end: face(cap.end),
            ..cap
        })
        .collect();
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
        regions,
        cavities,
        bands,
        rims,
        poles,
        kind: RevolvedKind::Partial {
            caps,
            start_meridians: meridians(start_meridians),
            end_meridians: meridians(end_meridians),
            closing_merge: Some(super::ClosingMerge {
                caps: coplanar,
                merge: Box::new(outcome),
            }),
        },
        scalar,
    })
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
/// record an earlier act retired. Every smooth axis edge of a region
/// joins that region's start cap to its end cap (checked per verdict), so
/// the region's first act moves the end cap onto the start cap's record
/// and records the row, and its rest find them on one record already.
/// Answers those rows, in region order.
///
/// # Panics
///
/// Where a smooth axis edge joins other faces than its region's caps, or
/// a region's later act moves a record after its first: a region has one
/// start cap and one end cap, so either is a kernel defect.
#[allow(clippy::too_many_arguments)] // one internal call site.
fn finish_partial<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    regions: &[RegionLoops],
    sheets: &[Sheet],
    cols: &[Collapsed<T>],
    bases: &[Vec<topo::HalfEdgeKey>],
    walls_all: &[Vec<Option<FaceKey>>],
    tops_all: &[Vec<Option<EdgeKey>>],
    band: Band,
    tol: Tol,
) -> Result<Vec<topo::OwnRow>, RevolveError> {
    // Per region, its smooth verdicts; per loop, its region.
    let mut smooth_joins: Vec<Vec<_>> = sheets.iter().map(|_| Vec::new()).collect();
    let mut region_of = vec![0; cols.len()];
    for (r, region) in regions.iter().enumerate() {
        for li in region.loops() {
            region_of[li] = r;
        }
    }
    // The records the caps stand on until the acts below.
    let cap_surfaces: Vec<[topo::SurfaceKey; 2]> = sheets
        .iter()
        .map(|s| [s.start_face, s.seed.face].map(|f| face_surface_key(body, f)))
        .collect();
    let rims: Vec<Vec<Option<crate::swept::CapRims>>> = cols
        .iter()
        .enumerate()
        .map(|(li, col)| {
            (0..col.segs.len())
                .map(|j| {
                    walls_all[li][j].map(|_| crate::swept::CapRims {
                        near: he_edge(body, bases[li][j]),
                        far: tops_all[li][j],
                    })
                })
                .collect()
        })
        .collect();
    crate::swept::rest_cap_rims(
        body,
        &rims,
        band,
        tol,
        |li, j, edge, refusal| match refusal {
            WedgeRefusal::InBand(escalation) => RevolveError::SliverRim {
                loop_index: li,
                segment_index: cols[li].segs[j].canonical_segment,
                escalation,
            },
            WedgeRefusal::Mixed(mixed) => RevolveError::SmoothJoinRefuted { edge, mixed },
        },
        |body, li, j| {
            debug_assert!(matches!(cols[li].cls.walls[j], WallClass::OnAxis));
            let bottom = he_edge(body, bases[li][j]);
            let r = region_of[li];
            let [start_surface, end_surface] = cap_surfaces[r];
            let smooth = upgrade_intersection(
                body,
                bottom,
                start_surface,
                end_surface,
                band,
                |escalation| RevolveError::SliverRim {
                    loop_index: li,
                    segment_index: cols[li].segs[j].canonical_segment,
                    escalation,
                },
                tol,
            )?;
            if let Some(verdict) = smooth {
                let caps = [
                    face_wearing(body, bottom, start_surface),
                    face_wearing(body, bottom, end_surface),
                ];
                let own = [sheets[r].start_face, sheets[r].seed.face];
                assert_eq!(
                    caps, own,
                    "axis edge {bottom:?} joins {caps:?}, and not its region's two caps"
                );
                smooth_joins[r].push(verdict);
            }
            Ok(())
        },
    )?;
    let mut coplanar = Vec::new();
    for (sheet, verdicts) in sheets.iter().zip(smooth_joins) {
        for (k, verdict) in verdicts.into_iter().enumerate() {
            let row = body.one_record_across(verdict, sheet.start_face, tol)?;
            match (k, row) {
                (0, row) => coplanar.extend(row),
                (_, None) => {}
                (_, Some(row)) => unreachable!(
                    "smooth axis verdict {k} moved a record after the first had left the \
                     region's caps on one: {row:?}"
                ),
            }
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

/// What sweeping one loop's struts and walls minted, per collapsed
/// segment in swept order ([`mint_loop`]).
pub(crate) struct Minted {
    /// The latitude strut at each off-axis vertex (`None`: pinned).
    pub(crate) struts: Vec<Option<topo::construction::MevCreated>>,
    /// The walls and their end meridians.
    pub(crate) walls: crate::swept::Walls,
}

/// Sweeps one collapsed loop of the seed face from its ring `hes`:
/// struts at off-axis vertices, then walls for the off-axis segments
/// for which `walled(j)` holds (site addressing per the pinned-run
/// derivation — see M2-LOG PR 5). A segment's ends are its struts'
/// minus halves, or the seed half-edge where the vertex is pinned (on
/// the axis, no strut). A walled segment that `walled` passes over
/// leaves its strut-to-strut stretch in the seed face, for a later
/// sweep from it to close. Where `far` is [`crate::swept::Far::Copies`] (the full
/// turn) each strut's far vertex is a copy of its near one, on its
/// stored point ([`topo::construction::Construct::mev_copy`]).
#[allow(clippy::too_many_arguments)] // the sweep's fixed context
pub(super) fn mint_loop<T: Decide + topo::AtRestPolicy, E: crate::swept::EllipseArm<T>>(
    body: &mut Body<T>,
    col: &Collapsed<T, E>,
    hes: &[topo::HalfEdgeKey],
    (rq, copies): (&[Point3<T>], crate::swept::Far),
    frame: &AxisFrame<T>,
    theta: T,
    axis_c: ArcSweep,
    far: Placing<T>,
    tol: Tol,
    walled: impl Fn(usize) -> bool,
) -> Result<Minted, RevolveError> {
    let (segs, cls) = (&col.segs[..], &col.cls);
    let n = segs.len();

    // Struts: one latitude arc per off-axis vertex, in traversal order.
    let mut struts: Vec<Option<topo::construction::MevCreated>> = Vec::with_capacity(n);
    for j in 0..n {
        let Some(radius) = cls.verts[j].latitude() else {
            struts.push(None);
            continue;
        };
        let site = MevSite::Fan {
            he1: hes[j],
            he2: hes[j],
        };
        let spec = revolved_strut_spec(segs[j].a, radius, frame, theta, axis_c);
        let m = match copies {
            crate::swept::Far::Placed => body.mev(site, rq[j], spec, tol)?,
            crate::swept::Far::Copies => body.mev_copy(site, spec, tol)?,
        };
        struts.push(Some(m));
    }

    // Walls (`swept::build_walls`): the far-side edge is the end
    // (rotated) meridian.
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
            if !walled(j) {
                return Ok(None);
            }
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
    Ok(Minted { struts, walls })
}

/// A latitude join's refusal ([`crate::swept::rest_join`]): in band is
/// the typed [`RevolveError::SliverJoin`], stations that disagree
/// [`RevolveError::SmoothJoinRefuted`].
pub(crate) fn join_refused(
    edge: EdgeKey,
    loop_index: usize,
    vertex_index: usize,
    refusal: WedgeRefusal,
) -> RevolveError {
    match refusal {
        WedgeRefusal::InBand(escalation) => RevolveError::SliverJoin {
            loop_index,
            vertex_index,
            escalation,
        },
        WedgeRefusal::Mixed(mixed) => RevolveError::SmoothJoinRefuted { edge, mixed },
    }
}

/// Sweeps one collapsed loop of the seed face ([`mint_loop`], every
/// wall), then classifies its latitude joins: strut j joins the walls
/// of segments j−1 and j (both exist whenever the strut does — a vertex
/// flanked by an on-axis segment is pinned), resting where its walls'
/// wedge says ([`crate::swept::rest_join`]).
#[allow(clippy::too_many_arguments)] // one internal call site; the
// arguments are the sweep's fixed context.
pub(super) fn sweep_loop<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    loop_index: usize,
    col: &Collapsed<T>,
    hes: &[topo::HalfEdgeKey],
    rq: (&[Point3<T>], crate::swept::Far),
    frame: &AxisFrame<T>,
    theta: T,
    axis_c: ArcSweep,
    far: Placing<T>,
    band: Band,
    tol: Tol,
) -> Result<LoopSwept, RevolveError> {
    let segs = &col.segs[..];
    let n = segs.len();
    let Minted { struts, walls } =
        mint_loop(body, col, hes, rq, frame, theta, axis_c, far, tol, |_| true)?;
    let (faces, tops) = (walls.faces, walls.tops);
    let mut rims: Vec<Option<EdgeKey>> = Vec::with_capacity(n);
    for j in 0..n {
        let Some(strut) = &struts[j] else {
            rims.push(None);
            continue;
        };
        rims.push(Some(strut.edge));
        let (Some(fp), Some(fnx)) = (faces[(j + n - 1) % n], faces[j]) else {
            continue; // unreachable by the pinned-adjacency argument
        };
        let (edge, vertex_index) = (strut.edge, segs[j].canonical_vertex);
        crate::swept::rest_join(body, edge, [fp, fnx], band, tol, |refusal| {
            join_refused(edge, loop_index, vertex_index, refusal)
        })?;
    }
    Ok(LoopSwept { faces, rims, tops })
}

/// The sketch centre a partial revolve reports for its outer section
/// ([`super::revolved_caps`]): a one-segment circle's or ellipse's own
/// centre, else the **unweighted mean of the collapsed runs' start vertices
/// and arc apexes** (an ellipse arc's its point at half its sweep), the
/// value the cap's fitted origin used to read.
///
/// That mean is not intrinsic to the section: it depends on where the
/// loop is cut. A circle authored as two unequal arcs reports the mean
/// of its two cut points and two apexes, not its centre, and a polygon
/// with one edge split in two moves it. Only a one-segment circle is
/// read for what it is
/// (`work/lathe/a-partial-revolves-joint-centre-is-contingent-on-the-loops-cuts.md`).
pub(super) fn section_centre<T: Real>(segs: &[SweptSeg<T>]) -> Point2<T> {
    if let [seg] = segs {
        match seg.kind.get() {
            SweptKind::Arc { arc, .. } => return arc.centre,
            SweptKind::Ellipse(arc) => return arc.ellipse.centre,
            SweptKind::Line { .. } => {}
        }
    }
    let mut points = Vec::with_capacity(segs.len() * 2);
    for s in segs {
        points.push(s.a);
        match s.kind.get() {
            SweptKind::Line { .. } => {}
            SweptKind::Arc { arc, .. } => points.push(arc.apex(s.a, s.b)),
            SweptKind::Ellipse(arc) => {
                points.push(arc.ellipse.point_from(s.a, T::from_f64(0.5)));
            }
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
