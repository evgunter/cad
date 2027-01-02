//! The full (θ = 2π) revolve: Mäntylä §12.5's closed-figure rotational
//! sweep transcribed to certified operators under our CCW convention,
//! with the two axis-contact classes as first-class case analysis
//! (Problem 12.2 done properly — module docs).
//!
//! **Lamina case** (no axis contact): the profile lamina is swept in
//! one full-period band (extrude's sweep shape — struts are
//! full-period latitude rims, walls the complete revolution surfaces,
//! each copied vertex minted on its original's stored point: full
//! period is definitionally the identity). The two lamina faces survive
//! as the two coincident seam discs; same-shell `kfmrh` demotes one
//! into the other (the genus supplier — the washer is genus 1), and the
//! loopglue zip (a fusion, `topo::Construct::fuse`, across two loops
//! for the first vertex pair and across one plus a `kef` for each
//! subsequent pair, final `kef`) erases the seam,
//! leaving each meridian edge with both halves in its own wall — the
//! `Seam` state. The book's pseudo-wire opening (12.11's null-edge
//! `lmev` + `lkef`) is subsumed: our sweep operates on the closed
//! lamina directly, so the opening's entities would be minted only for
//! the zip to kill them (deviation recorded in the PR).
//!
//! **Wire case** (axis contact = one or more contiguous runs of
//! on-axis segments): the on-axis runs are omitted — the profile opens
//! into wires whose tips land on the axis as poles/apexes, one for the
//! outer shell and one per gap between two runs for that gap's cavity
//! (`build_full`). The wire sweeps in the same one full-period band;
//! it struts only interior vertices, its tip walls close directly onto
//! the fixed tip vertices, and the zip runs with no `kfmrh` (an
//! axis-anchored wire adds no handle — genus 0) and no fusion across
//! two loops (the tips were never duplicated). A curved wall's meridian is
//! its wrap edge, and where it ends on the axis the pole or apex is
//! that edge's tip (DESIGN `[topology]`'s seam clause). A plane wall's
//! meridian is a slit, killed with the pole it ends at (a disc) or into
//! the ring that separates its inner circle (an annulus).
//!
//! **Runs** (crate README, "Walls: one per run"): both cases build from
//! the loop with each run of segments on one carrier collapsed to one
//! (`runs::Collapsed`), so a station inside a run has no entity here; the
//! handles map each run's wall and meridians back onto every canonical
//! segment it holds.

use super::RevolveRead;
use geom_core::{ArcSweep, Band, Decide, Margin, Point2, Point3, Real, Sign};
use profile::RegionLoops;
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, FaceKey, ShellKey, SolidKey, VertexKey};

use super::axis::{AxisFrame, AxisRun, LoopClasses, VertexClass, WallClass, WallKind};
use super::partial::{he_edge, sweep_loop};
use super::runs::{Collapsed, collapse_runs};
use super::surfaces::{revolved_strut_spec, wall_surface};
use super::turn::{TurnEnds, sweep_turn};
use super::upgrade::upgrade_meridian_wrap;
use super::{
    BandWall, Cavity, CavityOrigin, RevolveError, Revolved, RevolvedKind, RevolvedRegion, SweptSeg,
};
use crate::swept::{decide, face_surface_key, placed_segment_spec};
use geom_core::Tol;

/// Builds the full solids of revolution, one per region (file docs). `theta` is +2π
/// (the module-doc convention; the sweep traverses reversed chains —
/// a hole loop's stored clockwise chain traversed FORWARD, see
/// `revolve`).
///
/// **Pockets** (crate topo's README, structural conventions): a
/// region's solid is DEFINED as `revolve(filled) − Σ revolve(pocket)` and
/// executed as the degenerate no-crossing arm. `filled` builds as a
/// lamina (no axis contact) or as the wire of the stretch joining the
/// axially extreme run ends. Each pocket then builds as its own closed
/// solid of revolution in hole-as-outer orientation — a hole loop
/// through the lamina path, a gap's pocket as the wire of the stretch
/// joining the gap's two run ends — and its reversed boundary is
/// inserted as a cavity shell through the shared void-insertion door
/// ([`topo::insert_void`]). Containment evidence is CARRIED from the
/// profile's own validation, and revolution about the shared axis
/// cannot bring two points closer than their meridian distance, so
/// strict 2-D separation is strict 3-D containment verbatim:
/// - a region's holes are each decided strictly inside its outer loop
///   (the containment forest's parity decision plus the
///   simplicity pass's definite clearance margins);
/// - a gap's stretch and the outer stretch are non-adjacent segments of
///   one loop (an axis run separates them on each side), which the
///   simplicity pass decided definitely apart, and the gap itself lies
///   strictly between the outer stretch's two poles;
/// - two gaps' stretches are non-adjacent segments of the same loop too,
///   decided apart by the same pass, and their gaps are disjoint
///   intervals of the axis, so two pocket cavities are disjoint;
/// - a hole lies inside the outer loop and a pocket outside it, and
///   the validation decided the hole apart from every segment of the
///   outer loop, the pocket's stretch included, so a hole's cavity and
///   a pocket's are disjoint.
///
/// So the carried sign is `Positive` by the validation's own decisions,
/// and no 3-D containment test (box or probe) runs here at all. No SSI,
/// no crossing pipeline: the door is a structural insertion.
///
/// **A validated profile is not the only source of that evidence.**
/// `tube_along_arc_hollow` reaches this path with hand-built
/// concentric circle loops and no profile at all; what stands in for
/// the validation is the tube door's own wall funnel, which decides
/// the thickness, the bore, AND the realized gap between the two
/// radii the walls will store definitely positive before anything is
/// minted. Any caller of this path owes an equivalent: a decided
/// strict-containment fact about the SKETCH loops, not about the
/// numbers a caller wrote.
///
/// **Regions**: each region builds so, as a solid of its own, and joins
/// the body beside the others. Regions lie in one half-plane and are
/// decided apart there, so the solids they revolve to are apart, by the
/// distance argument above; an island in a hole, or a region standing in
/// another's axis gap, is a solid inside that solid's cavity.
#[allow(clippy::too_many_arguments)] // the loops, regions and classes, and the fixed context
pub(super) fn build_full<T: Decide + topo::AtRestPolicy>(
    frame: &AxisFrame<T>,
    regions: Vec<RegionLoops>,
    loops: &[Vec<SweptSeg<T>>],
    classes: &[LoopClasses<T>],
    theta: T,
    band: Band,
    tol: Tol,
) -> Result<Revolved<T, Body<T>>, RevolveError> {
    let mut body: Option<Body<T>> = None;
    let mut handles: Vec<Option<Handles>> = loops.iter().map(|_| None).collect();
    let mut cavities = Vec::new();
    let mut solids = Vec::with_capacity(regions.len());
    let contacts = axis_contact(frame, &regions, loops, classes, band)?;
    for (region, contact) in regions.iter().zip(contacts) {
        let li = region.outer;
        let AxisContact {
            outer,
            runs,
            gaps,
            holes,
        } = contact;
        let (filled, pockets) = match runs[..] {
            [] => (
                build_closed(frame, li, &outer, theta, band, tol)?,
                Vec::new(),
            ),
            [run] => (
                build_wire(frame, &Wire::off_run(&outer, li, run), theta, band, tol)?,
                Vec::new(),
            ),
            _ => {
                let Some((filled, pockets)) = gaps else {
                    unreachable!("several axis runs leave stretches between them")
                };
                let wire = Wire::of(&outer, li, filled.start, filled.len);
                (build_wire(frame, &wire, theta, band, tol)?, pockets)
            }
        };
        let (solid, shell, mut own) = match &mut body {
            None => {
                body = Some(filled.body);
                (filled.solid, filled.shell, filled.handles)
            }
            Some(body) => graft_region(body, &filled)?,
        };
        let Some(body) = &mut body else {
            unreachable!("the first region's solid is the body the rest join")
        };

        for (&hole_index, col) in region.holes.iter().zip(holes) {
            let hole = build_closed(frame, hole_index, &col, theta, band, tol)?;
            let origin = CavityOrigin::Hole {
                loop_index: hole_index,
            };
            let (cavity, grafted) = insert_pocket(body, solid, hole, origin)?;
            cavities.push(cavity);
            handles[hole_index] = Some(grafted);
        }

        for (gap, stretch) in pockets.into_iter().enumerate() {
            let wire = pocket_wire(frame, &outer, li, stretch, band)?;
            let pocket = build_wire(frame, &wire, theta, band, tol)?;
            let origin = CavityOrigin::Pocket {
                loop_index: li,
                gap,
            };
            let (cavity, grafted) = insert_pocket(body, solid, pocket, origin)?;
            cavities.push(cavity);
            // The pocket's walls are swept by the outer loop's own
            // segments, so its handles land in that loop's maps, where
            // the filled shell left those segments' entries `None`.
            own.bands.extend(grafted.bands);
            fill(&mut own.rims, &grafted.rims);
            fill(&mut own.poles, &grafted.poles);
            fill(&mut own.meridians, &grafted.meridians);
        }
        // The outer loop's walls in swept order of their first segment:
        // a wire starts at the end of an axis run, and the filled
        // shell's and the pockets' walls interleave as the loop holds
        // them.
        let mut position = vec![0; outer.n_canon];
        for (j, run) in outer.members.iter().enumerate() {
            for &m in run {
                position[m] = j;
            }
        }
        own.bands.sort_by_key(|band| position[band.segments[0]]);
        handles[li] = Some(own);
        solids.push((solid, shell, !runs.is_empty()));
    }
    let Some(body) = body else {
        unreachable!("`revolve` refuses a profile of no regions, and a tube has one")
    };

    // **Unconditional, and it is the door's whole postcondition.** The
    // phase builders above run under a surgery scope, so tier 1 is not
    // re-derived inside them; this is where the body a caller sees is
    // checked, and at tier 2, which subsumes it.
    #[cfg(debug_assertions)]
    debug_assert_eq!(
        topo::validate_closed(&body),
        Ok(()),
        "revolve (full) postcondition: result is not tier-2 valid (kernel bug)",
    );
    let (mut bands, mut rims, mut poles, mut meridians) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (li, own) in handles.into_iter().enumerate() {
        let own = own.unwrap_or_else(|| unreachable!("loop {li} bounds one of the regions"));
        bands.push(own.bands);
        rims.push(own.rims);
        poles.push(own.poles);
        meridians.push(own.meridians);
    }
    let wire = solids.iter().map(|&(_, _, wire)| wire).collect();
    Ok(Revolved {
        body,
        regions: regions
            .into_iter()
            .zip(solids)
            .map(|(loops, (solid, shell, _))| RevolvedRegion {
                loops,
                solid,
                shell,
            })
            .collect(),
        cavities,
        bands,
        rims,
        poles,
        kind: RevolvedKind::Full { wire, meridians },
        scalar: core::marker::PhantomData,
    })
}

/// One loop's solid of revolution, in a body of its own, with its
/// handles over the loop's canonical segments and vertices.
struct Piece<T: Real> {
    body: Body<T>,
    solid: SolidKey,
    shell: ShellKey,
    handles: Handles,
}

/// One canonical loop's entries of a full revolve's maps
/// ([`Revolved::bands`], [`Revolved::rims`], [`Revolved::poles`] and
/// [`RevolvedKind::Full`]'s meridians).
struct Handles {
    bands: Vec<BandWall>,
    rims: Vec<Option<EdgeKey>>,
    poles: Vec<Option<VertexKey>>,
    meridians: Vec<Option<EdgeKey>>,
}

impl Handles {
    /// These handles in another body, by the bridge a graft gave.
    ///
    /// # Panics
    ///
    /// Where the bridge lacks one: it is total over the source's live
    /// entities, and the handles are ones the piece's build minted.
    fn carried(
        &self,
        face: impl Fn(FaceKey) -> Option<FaceKey>,
        edge: impl Fn(EdgeKey) -> Option<EdgeKey>,
        vertex: impl Fn(VertexKey) -> Option<VertexKey>,
    ) -> Self {
        fn over<K: Copy + core::fmt::Debug>(
            keys: &[Option<K>],
            to: impl Fn(K) -> Option<K>,
        ) -> Vec<Option<K>> {
            keys.iter()
                .map(|k| k.map(|k| to(k).unwrap_or_else(|| missing(&k))))
                .collect()
        }
        fn missing(k: &dyn core::fmt::Debug) -> ! {
            unreachable!("the graft bridge is total over the live source, and lacks {k:?}")
        }
        Self {
            bands: self
                .bands
                .iter()
                .map(|band| BandWall {
                    face: face(band.face).unwrap_or_else(|| missing(&band.face)),
                    segments: band.segments.clone(),
                })
                .collect(),
            rims: over(&self.rims, &edge),
            poles: over(&self.poles, &vertex),
            meridians: over(&self.meridians, &edge),
        }
    }
}

/// Puts a region's filled solid into `body` beside the solids there,
/// and re-keys what it named.
fn graft_region<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    filled: &Piece<T>,
) -> Result<(SolidKey, ShellKey, Handles), RevolveError> {
    let keys = topo::graft_disjoint_all_keyed(body, &filled.body)
        .unwrap_or_else(|refusal| unreachable!("a built piece holds one solid: {refusal}"));
    let &[solid] = keys.solids() else {
        unreachable!("a built piece holds one solid, so its graft mints one")
    };
    let shell = match body.get_solid(solid).map(|s| &s.shells[..]) {
        Some(&[shell]) => shell,
        shells => unreachable!("a filled region is one shell, not {shells:?}"),
    };
    let handles = filled
        .handles
        .carried(|f| keys.face(f), |e| keys.edge(e), |v| keys.vertex(v));
    Ok((solid, shell, handles))
}

/// A closed loop's solid of revolution, off the axis: the lamina case,
/// or a one-segment loop's.
fn build_closed<T: Decide + topo::AtRestPolicy>(
    frame: &AxisFrame<T>,
    loop_index: usize,
    col: &Collapsed<T>,
    theta: T,
    band: Band,
    tol: Tol,
) -> Result<Piece<T>, RevolveError> {
    if profile::validate::is_full_turn(&col.segs) {
        build_turn_lamina(frame, col, theta, tol)
    } else {
        build_lamina(frame, loop_index, col, theta, band, tol)
    }
}

/// Writes `from`'s entries over `into`'s where `from` holds one.
fn fill<K: Copy>(into: &mut [Option<K>], from: &[Option<K>]) {
    for (slot, &e) in into.iter_mut().zip(from) {
        if e.is_some() {
            *slot = e;
        }
    }
}

/// An off-axis stretch of a collapsed loop: `len` segments from vertex
/// `start`, both tips on the axis.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    start: usize,
    len: usize,
}

/// **How one region's loops meet the axis of a full turn**, their walls'
/// runs collapsed.
pub(super) struct AxisContact<T: Decide> {
    /// The outer loop, collapsed.
    outer: Collapsed<T>,
    /// Its maximal runs along the axis.
    runs: Vec<AxisRun>,
    /// The stretches between them, where there are several
    /// ([`gap_stretches`]).
    gaps: Option<(Stretch, Vec<Stretch>)>,
    /// The holes, collapsed, in the order of the region's.
    holes: Vec<Collapsed<T>>,
}

/// Each region's [`AxisContact`], or the refusal of loops that a full
/// turn would pinch: decided, and nothing built. [`build_full`] builds
/// what this answers, and [`super::revolve_admits`] asks it alone.
pub(super) fn axis_contact<T: Decide>(
    frame: &AxisFrame<T>,
    regions: &[RegionLoops],
    loops: &[Vec<SweptSeg<T>>],
    classes: &[LoopClasses<T>],
    band: Band,
) -> Result<Vec<AxisContact<T>>, RevolveError> {
    let of = |region: &RegionLoops| {
        let li = region.outer;
        let outer = collapse_runs(&loops[li], &classes[li], li, band)?;
        let runs = super::axis::analyze_contact(&outer.segs, &outer.cls, li)?;
        let gaps = (runs.len() > 1)
            .then(|| gap_stretches(frame, &outer, li, &runs, band))
            .transpose()?;
        let holes = (region.holes.iter())
            .map(|&li| {
                // A hole touching the axis contradicts its validated strict
                // containment (interior points of an `r ≥ 0` region are
                // strictly off-axis) — reachable only through a tolerance
                // disagreement between validation and this run; refused typed.
                if classes[li].verts.iter().any(|v| v.pinned) {
                    return Err(RevolveError::HoleTouchesAxis { loop_index: li });
                }
                collapse_runs(&loops[li], &classes[li], li, band)
            })
            .collect::<Result<_, _>>()?;
        Ok(AxisContact {
            outer,
            runs,
            gaps,
            holes,
        })
    };
    regions.iter().map(of).collect()
}

/// The stretches between a loop's axis runs (k ≥ 2), sorted by what
/// they close: the one joining the axially extreme run ends (the filled
/// profile's wire), and each gap's, lowest along the authored axis
/// first.
///
/// The swept traversal runs every axis run along `+d̂` (it is the
/// clockwise traversal of a region at `r ≥ 0`, so its material lies to
/// the right, at `+r`). A gap's stretch therefore climbs from one run's
/// upper end to the next run's lower end, and the filled stretch is the
/// one that descends, from the top run back to the bottom one. Each
/// jump is decided through the funnel; a simple loop has exactly one
/// descent.
fn gap_stretches<T: Decide>(
    frame: &AxisFrame<T>,
    col: &Collapsed<T>,
    loop_index: usize,
    runs: &[AxisRun],
    band: Band,
) -> Result<(Stretch, Vec<Stretch>), RevolveError> {
    let n = col.segs.len();
    let k = runs.len();
    let mut stretches = Vec::with_capacity(k);
    let mut filled = None;
    for (j, run) in runs.iter().enumerate() {
        let start = (run.start + run.len) % n;
        let next = runs[(j + 1) % k].start;
        stretches.push(Stretch {
            start,
            len: (next + n - start) % n,
        });
        let vertex_index = col.segs[start].canonical_vertex;
        let jump = frame.axial(col.segs[next].a) - frame.axial(col.segs[start].a);
        match decide(RevolveRead::AxisGap, Margin::of(jump), band).map_err(|e| {
            RevolveError::AxisGapEscalated {
                loop_index,
                vertex_index,
                source: e.erased(),
            }
        })? {
            Sign::Positive => {}
            Sign::Negative => {
                if filled.replace(j).is_some() {
                    unreachable!(
                        "two stretches of one simple loop descend between its axis runs, \
                         though the runs ascend and a simple loop returns to its lowest run \
                         once"
                    )
                }
            }
            // Two run ends at one axial station on the axis are one
            // point the loop meets twice: a pinch.
            Sign::Zero => {
                return Err(RevolveError::NonManifoldAxisContact {
                    loop_index,
                    vertex_index,
                });
            }
        }
    }
    let Some(f) = filled else {
        unreachable!("no stretch of a closed loop descends, though its axis runs ascend")
    };
    // Ranked along the AUTHORED axis: a reflected frame's `+d̂` runs
    // against it ([`AxisFrame::reflected`]).
    let mut pockets: Vec<Stretch> = (1..k).map(|g| stretches[(f + g) % k]).collect();
    if frame.reflected {
        pockets.reverse();
    }
    Ok((stretches[f], pockets))
}

/// A gap's pocket as a wire in hole-as-outer orientation: the gap's
/// stretch of the outer loop's one collapse, traversed backward. The
/// swept traversal has the profile on its right; backward, the pocket
/// is on its right, which is how a swept traversal holds its material,
/// so each wall is classified with `reverse` set as the outer loop's
/// are. The vertex classes are the outer loop's own (a point's radial
/// class has no direction), and so are the runs and their members, in
/// the loop's swept order.
fn pocket_wire<T: Decide>(
    frame: &AxisFrame<T>,
    outer: &Collapsed<T>,
    loop_index: usize,
    stretch: Stretch,
    band: Band,
) -> Result<Wire<T>, RevolveError> {
    let n = outer.segs.len();
    let m = stretch.len;
    // Wire vertex `i` is the stretch's vertex `m − i`; wire segment `i`
    // is the stretch's segment `m − 1 − i`, reversed.
    let at = |i: usize| (stretch.start + i) % n;
    let verts: Vec<VertexClass<T>> = (0..=m).map(|i| outer.cls.verts[at(m - i)]).collect();
    let canon_verts: Vec<usize> = (0..=m)
        .map(|i| outer.segs[at(m - i)].canonical_vertex)
        .collect();
    let segs: Vec<SweptSeg<T>> = (0..m)
        .map(|i| outer.segs[at(m - 1 - i)].reversed(canon_verts[i]))
        .collect();
    let walls = (0..m)
        .map(|i| {
            super::axis::classify_segment(
                &segs[i],
                &verts[i],
                &verts[i + 1],
                frame,
                loop_index,
                true,
                band,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Wire {
        loop_index,
        points: (0..=m).map(|i| outer.segs[at(m - i)].a).collect(),
        members: (0..m)
            .map(|i| outer.members[at(m - 1 - i)].clone())
            .collect(),
        segs,
        walls,
        verts,
        canon_verts,
        n_canon: outer.n_canon,
    })
}

/// Inserts a pocket's solid of revolution (built in hole-as-outer
/// orientation) into `solid` of `body` as a cavity through the void
/// door, with the profile's carried containment (`build_full`'s docs),
/// and re-keys the pocket's handles into `body`.
fn insert_pocket<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    solid: SolidKey,
    pocket: Piece<T>,
    origin: CavityOrigin,
) -> Result<(Cavity, Handles), RevolveError> {
    let evidence = topo::VoidEvidence {
        shells: vec![(
            pocket.shell,
            // The profile validation's strict-separation decision,
            // carried verbatim (`build_full`'s docs).
            topo::VoidContainment::Carried {
                sign: Sign::Positive,
            },
        )],
    };
    let inserted = topo::insert_void(body, solid, pocket.body, &evidence).map_err(|source| {
        RevolveError::VoidInsertion {
            cavity: origin,
            source,
        }
    })?;
    let shell = inserted.shell(pocket.shell).unwrap_or_else(|| {
        unreachable!("the void graft's bridge is total over the pocket, and lacks its one shell")
    });
    let handles = pocket.handles.carried(
        |f| inserted.face(f),
        |e| inserted.edge(e),
        |v| inserted.vertex(v),
    );
    Ok((Cavity { origin, shell }, handles))
}

/// The lamina case (file docs): closed loop, no axis contact — the
/// outer loop of an off-axis region, or one hole loop building as its
/// own hole-as-outer solid of revolution before the door reverses it.
/// `loop_index` is the loop's, for error attribution.
fn build_lamina<T: Decide + topo::AtRestPolicy>(
    frame: &AxisFrame<T>,
    loop_index: usize,
    col: &Collapsed<T>,
    theta: T,
    band: Band,
    tol: Tol,
) -> Result<Piece<T>, RevolveError> {
    let (segs, cls) = (&col.segs[..], &col.cls);
    let place = frame.motion;
    let n = segs.len();
    let qs: Vec<Point3<T>> = segs.iter().map(|s| frame.world(s.a)).collect();

    // ---- Phase 1: the profile lamina (extrude's shape). Both faces
    // are transient seam discs (killed by the zip), so the closing mef
    // face keeps an honest Nurbs no-description, like the mvfs seed.
    // One surgery scope for the whole build (`topo::surgery`): tier 1
    // is the door's postcondition, and `build_full` pays it over the
    // finished body — at tier 2, which subsumes it — so the close
    // here adds no second whole-body walk. The guard owns the borrow,
    // so a refusal on the way closes the scope by dropping it.
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    let seed = body.mvfs(qs[0], geom_brep::FaceSense::ALONG)?;
    let lamina = crate::swept::build_chain(
        &mut body,
        frame.motion,
        seed.r#loop,
        seed.vertex,
        segs,
        &qs,
        &crate::swept::no_gaps,
        // A pending face has no chart normal to state a side against;
        // the bit is provisional, and the disc is killed by the zip.
        FaceSurface::Pending {
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )?;
    let hes = lamina.hes;
    let start_disc = lamina.face;

    // ---- Phase 2: the one-band sweep (the generic pinned-aware sweep
    // with nothing pinned; rotated copies at the original coordinates
    // and the original placement — full period is the identity). ----
    let axis_c = ArcSweep::Ccw;
    let swept = sweep_loop(
        &mut body,
        loop_index,
        col,
        &hes,
        (&qs, crate::swept::Far::Copies),
        frame,
        theta,
        axis_c,
        place.into(),
        band,
        tol,
    )?;

    // ---- Phase 3: seam closure — kfmrh + the loopglue zip (see the
    // file docs). ----
    body.kfmrh(start_disc, seed.face)?;
    // Copied-chain edges (the walls' mef edges), all present in the
    // lamina case (nothing is pinned). The defensive fallback to the
    // chain edge is unreachable; were it ever taken, the zip's own
    // operator preconditions would refuse loudly (typed `Op`).
    let mut tops: Vec<EdgeKey> = Vec::with_capacity(n);
    for (j, t) in swept.tops.iter().enumerate() {
        tops.push(match t {
            Some(e) => *e,
            None => he_edge(&body, hes[j]),
        });
    }
    // The site's two keys are read out before the call: a `Surgery`
    // guard derefs, and a deref is not a two-phase borrow.
    let (target, ring) = (chain_minus(&body, hes[n - 1]), copied_plus(&body, tops[0]));
    // Each fusion merges a copied vertex into its original, on whose
    // stored point the copy sits: it decides nothing and moves nothing.
    let keep = start_of(&body, target);
    // A joint across two loops divides no face.
    let _ = body
        .fuse(topo::Joint::Loops { target, ring }, keep, tol)?
        .consuming();
    zip_seam(&mut body, &hes, &tops, tol)?;

    // ---- Phase 4: each surviving chain edge now has both halves in
    // its wall. A periodic wall's takes `Seam`; a plane wall's is a
    // slit through an annulus, killed into the ring that separates its
    // inner circle (`kemr`), as the wire case's annulus is. ----
    let mut meridians: Vec<Option<EdgeKey>> = vec![None; n];
    for (j, he) in hes.iter().enumerate() {
        let Some(f) = swept.faces[j] else { continue };
        if let WallClass::Wall {
            kind: WallKind::Plane { outward, .. },
            ..
        } = cls.walls[j]
        {
            unslit_plane_wall(&mut body, *he, SlitEnd::Annulus { outward })?;
            continue;
        }
        let wall = face_surface_key(&body, f);
        let edge = he_edge(&body, *he);
        upgrade_meridian_wrap(&mut body, edge, wall, tol)?;
        meridians[j] = Some(edge);
    }

    #[cfg(debug_assertions)]
    debug_assert_eq!(
        topo::validate_closed(&body),
        Ok(()),
        "revolve (full, lamina) postcondition: result is not tier-2 valid (kernel bug)",
    );

    // ---- Assembly (canonical indexing; a run's segments read its
    // one wall and meridian, its stations no rim). ----
    let nc = col.n_canon;
    let mut walls_c = vec![None; nc];
    let mut rims_c = vec![None; nc];
    let mut mer_c = vec![None; nc];
    body.close_already_checked();
    for (j, s) in segs.iter().enumerate() {
        rims_c[s.canonical_vertex] = swept.rims[j];
        for &m in &col.members[j] {
            walls_c[m] = swept.faces[j];
            mer_c[m] = meridians[j];
        }
    }
    Ok(Piece {
        body: built,
        solid: seed.solid,
        shell: seed.shell,
        handles: Handles {
            bands: super::bands_of(&walls_c, &col.members),
            rims: rims_c,
            // The lamina case is the no-axis-contact case: no profile
            // vertex is on-axis, so there are no poles.
            poles: vec![None; nc],
            meridians: mer_c,
        },
    })
}

/// The `+` half of a copied-chain edge, read before the `kef` that kills
/// it.
fn copied_plus<T: Decide>(body: &Body<T>, edge: EdgeKey) -> topo::HalfEdgeKey {
    body.get_edge(edge)
        .unwrap_or_else(|| {
            unreachable!(
                "copied-chain edge {edge:?} was minted by this sweep and is not yet killed"
            )
        })
        .he_plus
}

/// The vertex `he` starts at.
fn start_of<T: Decide>(body: &Body<T>, he: topo::HalfEdgeKey) -> topo::VertexKey {
    body.get_half_edge(he)
        .unwrap_or_else(|| unreachable!("half-edge {he:?} was read off the live body"))
        .start
}

/// The `−` half of the chain edge `he` walks.
fn chain_minus<T: Decide>(body: &Body<T>, he: topo::HalfEdgeKey) -> topo::HalfEdgeKey {
    let edge = he_edge(body, he);
    body.get_edge(edge)
        .unwrap_or_else(|| unreachable!("edge {edge:?} was read off live half-edge {he:?}"))
        .he_minus
}

/// **The seam zip past its first vertex** (the lamina's and the wire's):
/// at each chain vertex `j ≥ 1` the fusion ([`topo::Joint::Chord`])
/// of the copied vertex into its original, across the chain edge before
/// it and the copied meridian at it, and the `kef` of the copied
/// meridian before it; then the last copied meridian's `kef`. Each copy
/// sits on its original's stored point, so no fusion moves anything.
fn zip_seam<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    hes: &[topo::HalfEdgeKey],
    tops: &[EdgeKey],
    tol: Tol,
) -> Result<(), topo::EulerOpError> {
    let n = tops.len();
    for j in 1..n {
        let (he1, he2) = (chain_minus(body, hes[j - 1]), copied_plus(body, tops[j]));
        let keep = start_of(body, he1);
        // The strip that each chord divides off is killed by the `kef` after
        // it, and no loop but the chain's lies in either piece.
        let _ = body
            .fuse(topo::Joint::Chord { he1, he2 }, keep, tol)?
            .consuming();
        let victim = copied_plus(body, tops[j - 1]);
        body.kef(victim)?;
    }
    let victim = copied_plus(body, tops[n - 1]);
    body.kef(victim)?;
    Ok(())
}

/// The lamina case of a one-segment loop (D1's full turn): ONE torus
/// face closed on itself both ways, its loop the fundamental polygon —
/// the meridian (the loop's one segment, a wrap edge in `u`) and the
/// latitude circle through its one vertex (a wrap edge in `v`), each
/// used once each way at that vertex.
///
/// Built as the lamina case is, with one segment: the turn is swept
/// whole (`turn::sweep_turn`), its near vertex a copy of the far one on
/// its stored point and its placement the original (a full period is
/// the identity), and the same seam closure — `kfmrh` of the seed into
/// the near face, the fusion across two loops, and the `kef` of the far
/// copy — leaves the near meridian with both halves in the wall.
fn build_turn_lamina<T: Decide + topo::AtRestPolicy>(
    frame: &AxisFrame<T>,
    col: &Collapsed<T>,
    theta: T,
    tol: Tol,
) -> Result<Piece<T>, RevolveError> {
    let seg = &col.segs[0];
    let q = frame.world(seg.a);
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    let seed = body.mvfs(q, geom_brep::FaceSense::ALONG)?;
    let (turn, swept) = sweep_turn(
        &mut body,
        frame,
        &col.cls,
        seg,
        seed.r#loop,
        &TurnEnds {
            near: q,
            far: q,
            place_far: frame.motion.into(),
            copy: crate::swept::Far::Copies,
        },
        theta,
        ArcSweep::Ccw,
        // A transient disc, killed by the closure, like the lamina's.
        FaceSurface::Pending {
            sense: geom_brep::FaceSense::ALONG,
        },
        tol,
    )?;
    body.kfmrh(turn.near_face, seed.face)?;
    let near = he_edge(&body, turn.near_in_wall);
    let target = body
        .get_edge(near)
        .unwrap_or_else(|| unreachable!("the near rim {near:?} was just minted"))
        .he_minus;
    let keep = start_of(&body, target);
    // A joint across two loops divides no face.
    let _ = body
        .fuse(
            topo::Joint::Loops {
                target,
                ring: turn.far_kept,
            },
            keep,
            tol,
        )?
        .consuming();
    body.kef(turn.far_kept)?;
    let wall = face_surface_key(&body, turn.wall);
    upgrade_meridian_wrap(&mut body, near, wall, tol)?;

    #[cfg(debug_assertions)]
    debug_assert_eq!(
        topo::validate_closed(&body),
        Ok(()),
        "revolve (full, one-segment lamina) postcondition: result is not tier-2 valid (kernel bug)",
    );

    let nc = col.n_canon;
    let mut walls_c = vec![None; nc];
    let mut rims_c = vec![None; nc];
    let mut mer_c = vec![None; nc];
    body.close_already_checked();
    rims_c[seg.canonical_vertex] = swept.rims[0];
    for &m in &col.members[0] {
        walls_c[m] = Some(turn.wall);
        mer_c[m] = Some(near);
    }
    Ok(Piece {
        body: built,
        solid: seed.solid,
        shell: seed.shell,
        handles: Handles {
            bands: super::bands_of(&walls_c, &col.members),
            rims: rims_c,
            poles: vec![None; nc],
            meridians: mer_c,
        },
    })
}

/// A wire: an open chain of off-axis (collapsed) segments whose two
/// tips lie on the axis — the off-axis stretch a full revolve sweeps
/// between two axis-run ends. Wire segment `i` runs from wire vertex
/// `i` to `i + 1`; vertices `0` and `k` are the pinned tips.
struct Wire<T: Real> {
    /// The canonical loop it is a stretch of.
    loop_index: usize,
    /// The `k` segments, in swept order.
    segs: Vec<SweptSeg<T>>,
    /// Their wall classes.
    walls: Vec<WallClass<T>>,
    /// The `k + 1` vertex classes.
    verts: Vec<VertexClass<T>>,
    /// The `k + 1` vertex points, sketch coordinates.
    points: Vec<Point2<T>>,
    /// The `k + 1` canonical vertex indices.
    canon_verts: Vec<usize>,
    /// Per segment, the canonical segments its run holds.
    members: Vec<Vec<usize>>,
    /// The canonical loop's segment count.
    n_canon: usize,
}

impl<T: Real> Wire<T> {
    /// The stretch of `col` from vertex `start` along `len` segments.
    fn of(col: &Collapsed<T>, loop_index: usize, start: usize, len: usize) -> Self {
        let n = col.segs.len();
        let at = |i: usize| (start + i) % n;
        Self {
            loop_index,
            segs: (0..len).map(|i| col.segs[at(i)]).collect(),
            walls: (0..len).map(|i| col.cls.walls[at(i)]).collect(),
            verts: (0..=len).map(|i| col.cls.verts[at(i)]).collect(),
            points: (0..=len).map(|i| col.segs[at(i)].a).collect(),
            canon_verts: (0..=len)
                .map(|i| col.segs[at(i)].canonical_vertex)
                .collect(),
            members: (0..len).map(|i| col.members[at(i)].clone()).collect(),
            n_canon: col.n_canon,
        }
    }

    /// The stretch of `col` that remains once its one axis run is
    /// omitted.
    fn off_run(col: &Collapsed<T>, loop_index: usize, run: AxisRun) -> Self {
        Self::of(
            col,
            loop_index,
            run.start + run.len,
            col.segs.len() - run.len,
        )
    }
}

/// The wire case (file docs): the wire sweeps as an open chain
/// anchored on the axis at both tips, in ONE full-period band, as the
/// lamina does: struts are full-period rims at interior vertices, the
/// copied chain is minted at the original coordinates (a full period is
/// the identity) and zipped into the original. A curved wall's meridian
/// then has both halves in its wall: its seam, a wrap edge, and where it
/// ends on the axis its pole or apex is that edge's tip, with valence 1
/// (DESIGN `[topology]`'s seam clause). The handles are indexed over the
/// wire's canonical loop, `None` off the wire.
fn build_wire<T: Decide + topo::AtRestPolicy>(
    frame: &AxisFrame<T>,
    wire: &Wire<T>,
    theta: T,
    band: Band,
    tol: Tol,
) -> Result<Piece<T>, RevolveError> {
    let (segs, walls, verts) = (&wire.segs[..], &wire.walls[..], &wire.verts[..]);
    let place = frame.motion;
    let k = segs.len();
    let pinned = |i: usize| verts[i].pinned;
    let qw: Vec<Point3<T>> = wire.points.iter().map(|&p| frame.world(p)).collect();

    // ---- Phase 1: the open chain (a wire: one face, loop up one side
    // and back the other; no closing mef). ----
    // One surgery scope for the whole build — see `build_lamina`.
    let mut built = Body::<T>::new();
    let mut body = built.begin_surgery();
    let seed = body.mvfs(qw[0], geom_brep::FaceSense::ALONG)?;
    let mut hes = Vec::with_capacity(k);
    let first = body.mev(
        MevSite::Lone {
            r#loop: seed.r#loop,
        },
        qw[1],
        placed_segment_spec(&segs[0], place, qw[0], tol),
        tol,
    )?;
    hes.push(first.he_plus);
    let mut prev = first;
    for i in 1..k {
        let m = body.mev(
            MevSite::Fan {
                he1: prev.he_minus,
                he2: prev.he_minus,
            },
            qw[i + 1],
            placed_segment_spec(&segs[i], place, qw[i], tol),
            tol,
        )?;
        hes.push(m.he_plus);
        prev = m;
    }
    // The two poles, by construction: the wire's tips are the axis
    // run's end vertices, pinned by the rotation, so each is ONE body
    // vertex — the mvfs seed at wire vertex 0 and the last chain
    // `mev`'s vertex at wire vertex k (`prev` is `first` when k = 1).
    let (pole_near, pole_far) = (seed.vertex, prev.vertex);

    // ---- Phase 2: the one-band sweep — full-period struts at the
    // interior vertices, and one wall per segment whose `mef` edge is
    // the copied chain at the original coordinates. The runs are
    // collapsed (`collapse_runs`), so no two adjacent wire walls
    // continue one carrier: each takes its own surface. ----
    let axis_c = ArcSweep::Ccw;
    let mut struts: Vec<Option<topo::construction::MevCreated>> = vec![None];
    for i in 1..k {
        // A wire's interior vertex lies off the axis: only its tips are
        // pinned.
        let radius = verts[i].latitude().ok_or(RevolveError::WallInvariant {
            loop_index: wire.loop_index,
            segment_index: i,
            detail: super::axis::LATITUDE_OFF_THE_AXIS,
        })?;
        // The full turn's far vertex is a copy of the near one.
        let m = body.mev_copy(
            MevSite::Fan {
                he1: hes[i],
                he2: hes[i],
            },
            revolved_strut_spec(wire.points[i], radius, frame, theta, axis_c),
            tol,
        )?;
        struts.push(Some(m));
    }
    let mut faces: Vec<FaceKey> = Vec::with_capacity(k);
    let mut tops: Vec<EdgeKey> = Vec::with_capacity(k);
    for i in 0..k {
        let he1 = match &struts[i] {
            Some(s) => s.he_minus,
            None => hes[0],
        };
        let he2 = if i + 1 < k {
            match &struts[i + 1] {
                Some(s) => s.he_minus,
                // Unreachable: interior wire vertices are off-axis.
                None => hes[i + 1],
            }
        } else {
            // The far tip: the return-side half arriving there.
            let edge = he_edge(&body, hes[k - 1]);
            body.get_edge(edge)
                .unwrap_or_else(|| {
                    unreachable!(
                        "edge {edge:?} was read off live chain half-edge {:?}",
                        hes[k - 1]
                    )
                })
                .he_minus
        };
        // The wall states its classified sense — see
        // `partial::sweep_loop`.
        let surface = match walls[i] {
            WallClass::Wall { kind, sense } => FaceSurface::New {
                surface: wall_surface(&kind, &segs[i], frame),
                sense,
            },
            // Unreachable: wire segments are off-axis by construction.
            WallClass::OnAxis => FaceSurface::Inherit,
        };
        let mef = body.mef(
            MefSite::Chords { he1, he2 },
            placed_segment_spec(&segs[i], place, qw[i], tol),
            surface,
            tol,
        )?;
        faces.push(mef.face);
        tops.push(mef.edge);
    }

    // Latitude joins at interior struts (same-key runs conventional).
    for i in 1..k {
        let Some(strut) = &struts[i] else { continue };
        crate::swept::rest_join(
            &mut body,
            strut.edge,
            [faces[i - 1], faces[i]],
            band,
            tol,
            |refusal| {
                super::partial::join_refused(
                    strut.edge,
                    wire.loop_index,
                    wire.canon_verts[i],
                    refusal,
                )
            },
        )?;
    }

    // ---- Phase 3: the seam zip — the lamina's, with the near pole as
    // its fixed start, so no `kfmrh` (an axis-anchored wire adds no
    // handle) and no `mekr` (the tips were never duplicated): per
    // interior vertex the fusion of the copied vertex into its original,
    // then the `kef` of the copied meridian before it, and the last
    // copied meridian's `kef`. The wire face goes with the first of
    // them. ----
    zip_seam(&mut body, &hes, &tops, tol)?;

    // ---- Phase 4: each chain edge now has both halves in its wall. A
    // plane wall's is a slit: it goes with the pole it ends at (`kev`:
    // a disc, whose centre is no vertex) or into the ring that makes
    // the wall an annulus (`kemr`). A curved wall's is its wrap edge. ----
    let mut plane = vec![false; k];
    let mut pole_killed = [false, false];
    for i in 0..k {
        let WallClass::Wall {
            kind: WallKind::Plane { outward, .. },
            ..
        } = walls[i]
        else {
            continue;
        };
        plane[i] = true;
        let end = match (pinned(i), pinned(i + 1)) {
            (true, _) => {
                pole_killed[0] = true;
                SlitEnd::PoleAtStart
            }
            (_, true) => {
                pole_killed[1] = true;
                SlitEnd::PoleAtEnd
            }
            _ => SlitEnd::Annulus { outward },
        };
        unslit_plane_wall(&mut body, hes[i], end)?;
    }
    for i in 0..k {
        if plane[i] {
            continue;
        }
        let wall = face_surface_key(&body, faces[i]);
        let edge = he_edge(&body, hes[i]);
        upgrade_meridian_wrap(&mut body, edge, wall, tol)?;
    }

    #[cfg(debug_assertions)]
    debug_assert_eq!(
        topo::validate_closed(&body),
        Ok(()),
        "revolve (full, wire) postcondition: result is not tier-2 valid (kernel bug)",
    );

    // ---- Assembly (canonical indexing; omitted run entries None; a
    // wall run's segments read its one wall and meridian, its stations
    // no rim; a plane wall has no meridian). ----
    let nc = wire.n_canon;
    let mut walls_c = vec![None; nc];
    let mut rims_c = vec![None; nc];
    let mut mer_c = vec![None; nc];
    for i in 0..k {
        let mer = (!plane[i]).then(|| he_edge(&body, hes[i]));
        for &m in &wire.members[i] {
            walls_c[m] = Some(faces[i]);
            mer_c[m] = mer;
        }
        if let Some(strut) = &struts[i] {
            rims_c[wire.canon_verts[i]] = Some(strut.edge);
        }
    }
    // Poles: the wire's two tips, where a curved wall ends on them; a
    // plane disc's centre took its pole with its slit. The run's
    // INTERIOR vertices stay `None` — the omitted run took them with
    // it, so no body vertex answers to them.
    let mut poles_c = vec![None; nc];
    if !pole_killed[0] {
        poles_c[wire.canon_verts[0]] = Some(pole_near);
    }
    if !pole_killed[1] {
        poles_c[wire.canon_verts[k]] = Some(pole_far);
    }
    body.close_already_checked();
    Ok(Piece {
        body: built,
        solid: seed.solid,
        shell: seed.shell,
        handles: Handles {
            bands: super::bands_of(&walls_c, &wire.members),
            rims: rims_c,
            poles: poles_c,
            meridians: mer_c,
        },
    })
}

/// Where a full revolve's plane wall ends its meridian slit.
#[derive(Clone, Copy, Debug)]
enum SlitEnd {
    /// Both ends on circles: the wall is an annulus, inner circle at the
    /// swept segment's start when `outward`.
    Annulus {
        /// The swept chord runs away from the axis.
        outward: bool,
    },
    /// The swept segment starts on the axis: a disc, centre at the start.
    PoleAtStart,
    /// The swept segment ends on the axis: a disc, centre at the end.
    PoleAtEnd,
}

/// Kills a full revolve's plane-wall meridian — the angle-0 chain edge
/// whose two halves both lie in the wall, `chain` the half running the
/// swept segment's start to its end. A disc's slit goes with its pole
/// (`kev` of the half pointing at it); an annulus's becomes the ring
/// that separates its inner circle (`kemr`, whose first argument's side
/// becomes the ring: the half arriving at the inner circle is followed
/// by that circle).
fn unslit_plane_wall<T: Decide>(
    body: &mut Body<T>,
    chain: topo::HalfEdgeKey,
    end: SlitEnd,
) -> Result<(), RevolveError> {
    let edge = he_edge(body, chain);
    let e = body.get_edge(edge).unwrap_or_else(|| {
        unreachable!("edge {edge:?} was read off live chain half-edge {chain:?}")
    });
    let mate = if e.he_plus == chain {
        e.he_minus
    } else {
        e.he_plus
    };
    match end {
        SlitEnd::PoleAtStart => {
            body.kev(mate)?;
        }
        SlitEnd::PoleAtEnd => {
            body.kev(chain)?;
        }
        SlitEnd::Annulus { outward: true } => {
            body.kemr(mate, chain)?;
        }
        SlitEnd::Annulus { outward: false } => {
            body.kemr(chain, mate)?;
        }
    }
    Ok(())
}
