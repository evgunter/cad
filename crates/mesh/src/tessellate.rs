//! The [`tessellate`] entry point: δ validation, deterministic mesh
//! vertex minting, the chord pass, and per-face dispatch.

use std::collections::{HashMap, HashSet};

use geom::Surface;
use geom_core::k_stats::{self, Detached};
use geom_core::{Band, Point3, Tol};
use topo::{AtRestBody, Body, EdgeKey, FaceKey};

use crate::budget;
use crate::chords::{compute_chords, edge_ends};
use crate::memo::{FaceInputs, FaceMemo, PatchKeys, PatchMemo, Placement};
use crate::nurbs_cert::FaceBounds;
use crate::planar::tessellate_planar;
use crate::sizing::{Eps, SizingTols};
use crate::types::{BoundaryPolyline, FacePatch, Mesh, TessellateError};
use crate::validate::EdgeUses;

/// One corner of a face patch's triangle, named the way the lane that
/// emitted it can name it.
///
/// A lane reads the mesh arena but does not write it, so it cannot know
/// where its own interior points will land in [`Mesh::positions`]: it
/// names a point it shares with another face — a topology vertex or a
/// chord point, both minted before any face runs — by that point's mesh
/// id, and one of its own interior points by that point's index in
/// [`Patch::interior`]. [`Patch::place`] turns the second into the
/// first once [`tessellate`] has assigned the face its base.
///
/// **Two constructors rather than one integer with a threshold.** The
/// two are different id spaces (`DESIGN.md` D9, engineering convention
/// 1: tagged, never in-band), so a local index cannot be read as a mesh
/// id: that half of the class is foreclosed by the type.
/// The join census's ([`joined`]) is the OTHER half — two faces
/// emitting one chord point under different `Shared` ids — and nothing
/// here forecloses it, which is why that census stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PatchVertex {
    /// A mesh id minted before any face ran: a topology vertex, or a
    /// point on some edge's chord polyline.
    Shared(u32),
    /// An index into this patch's own [`Patch::interior`].
    Local(u32),
}

impl PatchVertex {
    /// This corner's position: from the shared prefix, or from the
    /// patch's own interior. The lane certifies against these.
    pub(crate) fn position(self, shared: &[Point3<f64>], interior: &[Point3<f64>]) -> Point3<f64> {
        match self {
            Self::Shared(id) => shared[id as usize],
            Self::Local(i) => interior[i as usize],
        }
    }

    /// This corner's shared id, `None` for a point of the patch's own.
    pub(crate) const fn shared(self) -> Option<u32> {
        match self {
            Self::Shared(id) => Some(id),
            Self::Local(_) => None,
        }
    }

    /// This corner's mesh id once the patch's interior begins at
    /// `base`.
    fn rebase(self, base: u32) -> u32 {
        match self {
            Self::Shared(id) => id,
            Self::Local(i) => base + i,
        }
    }
}

/// A triangle's corners as the patch holds them: reversed where the
/// lane flips its chart's counter-clockwise order. The chart lane emits
/// through it.
#[derive(Clone, Copy)]
pub(crate) struct Wound(pub(crate) bool);

impl Wound {
    pub(crate) fn of<T: Copy>(self, c: [T; 3]) -> [T; 3] {
        if self.0 { [c[0], c[2], c[1]] } else { c }
    }
}

/// One face's tessellation AS A VALUE: the interior points the face
/// mints for itself, and its triangles in [`PatchVertex`]s.
///
/// Nothing in this value depends on another face, which is what the
/// per-face memo and the parallel map over faces both need
/// (`work/perf/plan.md` §5). The lanes are pure functions of their
/// face and the shared prefix: the chart lane's `bounds:
/// &FaceBounds` is a `FaceKey`-keyed certificate memo the chord pass
/// has finished writing before any lane runs, and each lane reads only
/// its own face's entry (`nurbs_cert::FaceBounds`).
pub(crate) struct Patch {
    /// The face's own grid points, in the order the lane minted them —
    /// which is the order they enter [`Mesh::positions`].
    pub(crate) interior: Vec<Point3<f64>>,
    /// The face's triangles, outward-wound (the [`FacePatch`]
    /// contract), naming shared points by mesh id and interior points
    /// by their index in `interior`.
    pub(crate) triangles: Vec<[PatchVertex; 3]>,
    /// How the patch splits a side the join finds it has inside
    /// (`crate::join`).
    pub(crate) splits: crate::join::Splits,
}

impl Patch {
    /// Places the patch in the mesh: its interior appended to
    /// `positions`, its triangles returned as mesh ids.
    ///
    /// Consumes the patch, so the [`PatchVertex`] buffer is released as
    /// the mesh-id one fills rather than living beside it.
    pub(crate) fn place(self, positions: &mut Vec<Point3<f64>>) -> Vec<[u32; 3]> {
        #[allow(clippy::cast_possible_truncation)]
        let base = positions.len() as u32;
        positions.extend(self.interior);
        self.triangles
            .into_iter()
            .map(|t| t.map(|v| v.rebase(base)))
            .collect()
    }

    /// The patch renumbered as if it were the FIRST face placed, for
    /// the per-patch censuses the lanes run on their own emission.
    ///
    /// Those censuses count uses of the edges incident to a named set
    /// of SHARED ids, and both quantities are invariant under any
    /// injective renumbering THAT FIXES THE SHARED IDS — which this is,
    /// for any base at or above `shared.len()`. So the base is
    /// arbitrary within that range and this is the smallest of them.
    ///
    /// It materialises a whole copy of the patch, so a caller that has
    /// nothing to census must not call it (`trimmed`).
    #[cfg(debug_assertions)]
    pub(crate) fn census_ids(&self, shared: &[Point3<f64>]) -> Vec<[u32; 3]> {
        #[allow(clippy::cast_possible_truncation)]
        let base = shared.len() as u32;
        self.triangles
            .iter()
            .map(|&t| t.map(|v| v.rebase(base)))
            .collect()
    }
}

/// Tessellates a finished body into a watertight [`Mesh`] within the
/// chordal tolerance `chordal` (δ, meters) of its exact surfaces —
/// watertight as [`crate::validate::check_mesh`] reads it.
///
/// δ is a per-call display/export parameter, deliberately not the
/// kernel ε — see the crate docs for the distinction, the
/// certified-conservative bound, the pure-function invariant, and the
/// determinism contract (byte-identical mesh for identical
/// `(body, chordal)`).
///
/// The body is one the at-rest gate passed ([`AtRestBody`]): a closed
/// solid at rest, every face described and every row stored, so
/// tessellation does not re-validate it.
/// [`crate::validate::check_mesh`] is not called on this path: it is
/// available to a caller, and the acceptance suites run it.
/// What this path does census is the sides two faces' patches can share:
/// one that two patches both have inside is split in each
/// (`crate::join`).
///
/// # Errors
///
/// [`TessellateError`] (closed enum): invalid δ, NURBS faces outside the
/// chart lane's spline inventory (illegal-rational / C⁰-creased —
/// `nurbs_cert`), unsupported carriers, a curved face whose loops have no
/// reading in one sheet of its chart, dangling keys, resolution overflow,
/// certificate failure (a split's halves included), CDT insertion failure.
pub fn tessellate(body: &AtRestBody<f64>, chordal: f64, tol: Tol) -> Result<Mesh, TessellateError> {
    tessellate_impl(body, chordal, tol, None).map(|(mesh, _)| mesh)
}

/// A mesh built through the memo, with each face's key row: the
/// digest of its inputs, so the caller can keep those faces alive
/// across a picture it does not re-tessellate ([`PatchMemo::keep`]),
/// and the memo entry the face was placed from
/// ([`mesh::StoredPatchId`](crate::StoredPatchId)), so a caller
/// caching anything derived from the face's placed corners can key it
/// by that. A face the join split (`crate::join`) has placed corners no
/// entry holds, and names none.
#[derive(Clone, Debug)]
pub struct Tessellation {
    /// The mesh — byte-identical to [`tessellate`]'s for the same
    /// `(body, chordal, tol)`.
    pub mesh: Mesh,
    /// One row per face, in face-arena order.
    pub keys: PatchKeys,
}

/// [`tessellate`], answering each face from `memo` where the memo
/// holds a patch under the face's content key and running its lane
/// otherwise — the incremental re-tessellation door the crate's
/// memo-key contract exists for.
///
/// Every face's route and the chord pass run as in [`tessellate`] (the
/// key folds the face's lane, and the chord pass is per edge and cheap);
/// per face the lane is skipped on a memo hit and the stored patch is
/// placed by the same fold. The mesh is byte-identical to
/// [`tessellate`]'s: a hit is by the full key bytes, and the key is
/// every input the lane reads (`crate::memo`'s module docs state it
/// per lane). What a hit does NOT run is the lane itself, its per-patch
/// census and, with the `budget` feature, its recording; the cross-face
/// census at the end runs either way. A chart-lane face's domain read,
/// made by the route (`route_of`), is recorded on a hit as on a miss,
/// since the read keys the patch as the lane's own read did. So a hit's stream is the chord pass's and each chart-lane face's
/// domain read.
///
/// The memo's lifetime is the caller's: [`PatchMemo::end_picture`]
/// after every picture is what keeps it one picture's size.
///
/// # Errors
///
/// As [`tessellate`].
pub fn tessellate_with(
    body: &AtRestBody<f64>,
    chordal: f64,
    tol: Tol,
    memo: &mut PatchMemo,
) -> Result<Tessellation, TessellateError> {
    tessellate_impl(body, chordal, tol, Some(memo)).map(|(mesh, keys)| Tessellation { mesh, keys })
}

/// Which lane a face takes — the dispatch, named so the memo key can
/// fold the same decision it is made by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    /// `planar::tessellate_planar`: CDT of the boundary in a chart
    /// frame derived from the boundary itself.
    Planar,
    /// `trimmed::tessellate_trimmed`: the chart lane, on every face that
    /// is not a plane. It reads the face's domain from its stored lift,
    /// and walks a cylinder or cone face whose lift is two rows
    /// (`trimmed::walkable`, `crate::ruled_walk`); every other face takes
    /// the lattice.
    Trimmed,
}

/// **The dispatch**: a plane is the planar lane's, and every other face
/// the chart lane's, on its domain (`trimmed::face_domain`), read here so that a
/// face whose loops have no reading in one sheet of its chart refuses at
/// the lift's door and sizes nothing.
///
/// A described NURBS face and an approximating surface's fit are the
/// chart lane's like any other non-planar face (M7); illegal-rational/C⁰ classes
/// refuse [`TessellateError::UnsupportedNurbsFace`] there. The fit is the
/// geometry, so the triangles it produces are the face's own, and δ is held
/// to the fit alone: how far the fit is from its description is not charged.
/// A wall laid on the chart that it is straight along is the exception. Its
/// cells bound the screw and not the fit, so its certificate is charged that
/// distance twice, and δ is held to both (`nurbs_cert::Lean::charged`).
///
/// Read once per face per run, by [`Routes::of`], and handed to the
/// chord pass, the sizing and the lanes, so no two of them can answer
/// it differently. Answers the route and, where it read the domain, the
/// K-funnel recording of that read, which the fold splices at the face's
/// turn on every run (a memo hit too: the read keys the patch as the
/// lane's own read would).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a curved face's domain, read for its route and handed to the lane that splices it"
)]
pub(crate) fn route_of(
    body: &Body<f64>,
    fk: FaceKey,
    surface: &Surface<f64>,
    band: Band,
) -> (Result<Route, TessellateError>, Option<Detached>) {
    match *surface {
        Surface::Plane { .. } => (Ok(Route::Planar), None),
        _ => {
            let (lift, read) = k_stats::detached(|| crate::trimmed::face_domain(body, fk, band));
            (lift.map(Route::Chart), Some(read))
        }
    }
}

/// **A face's route**: its lane, and the chart lane's domain.
pub(crate) enum Route {
    Planar,
    Chart(topo::pcurves::FaceLift<f64>),
}

impl Route {
    /// The lane this runs.
    const fn lane(&self) -> Lane {
        match self {
            Self::Planar => Lane::Planar,
            Self::Chart(_) => Lane::Trimmed,
        }
    }

    /// The chart lane's domain; `None` on the planar lane, which reads
    /// none.
    const fn domain(&self) -> Option<&topo::pcurves::FaceLift<f64>> {
        match self {
            Self::Chart(lift) => Some(lift),
            Self::Planar => None,
        }
    }
}

/// One face as [`Routes::of`] routed it: the face, its route or the
/// route's refusal, and the K-funnel recording of its domain read.
pub(crate) struct FaceRoute {
    pub(crate) face: FaceKey,
    pub(crate) route: Result<Route, TessellateError>,
    pub(crate) read: Option<Detached>,
}

/// **Each face's lane as [`route_of`] decided it, read once per run**:
/// `Some(lane)` for a face routed to a lane, `None` for one whose route
/// refused, which is reported at its own turn in arena order and sizes
/// nothing. The chord pass reads a face's lane here rather than deciding
/// it again from the surface ([`Routes::lane`]).
pub(crate) struct Routes {
    lanes: HashMap<FaceKey, Option<Lane>>,
    /// The band every face was routed at, which the passes after the
    /// routing decide at too.
    band: Band,
}

impl Routes {
    /// Routes every face of `body` at `band`: the table, and each face's
    /// route with its recording, in arena order.
    pub(crate) fn of(body: &Body<f64>, band: Band) -> (Self, Vec<FaceRoute>) {
        let routed: Vec<_> = body
            .faces()
            .map(|(face, _)| match face_surface(body, face) {
                Ok(surface) => {
                    let (route, read) = route_of(body, face, surface, band);
                    FaceRoute { face, route, read }
                }
                Err(error) => FaceRoute {
                    face,
                    route: Err(error),
                    read: None,
                },
            })
            .collect();
        let lanes = routed
            .iter()
            .map(|r| (r.face, r.route.as_ref().ok().map(Route::lane)))
            .collect();
        (Self { lanes, band }, routed)
    }

    /// The band the faces were routed at.
    pub(crate) fn band(&self) -> Band {
        self.band
    }

    /// Face `fk`'s lane this run: `Some` where its route chose one, so
    /// that lane sizes its boundary, and `None` where its route refused.
    ///
    /// # Errors
    ///
    /// [`TessellateError::MissingEntity`] (`"face"`) for a key this table
    /// never routed: every face of the body is routed, so such a key is no
    /// face of it, which the read this replaced refused the same way.
    pub(crate) fn lane(&self, fk: FaceKey) -> Result<Option<Lane>, TessellateError> {
        self.lanes
            .get(&fk)
            .copied()
            .ok_or(TessellateError::MissingEntity { what: "face" })
    }

    /// The table alone, at the witness tolerance's band: what a unit
    /// test of one pass reads in place of a run's.
    #[cfg(test)]
    #[allow(clippy::expect_used)]
    pub(crate) fn witness(body: &Body<f64>) -> Self {
        Self::of(
            body,
            Band::linear(Tol::witness()).expect("the witness band"),
        )
        .0
    }
}

/// A face's surface ([`Body::face_surface`]), its misses named as the
/// tessellator names them: the one door the tessellator reads a face's
/// surface through. A finished body has no pending face (tier 2 refuses
/// one at rest).
pub(crate) fn face_surface(
    body: &Body<f64>,
    fk: FaceKey,
) -> Result<&Surface<f64>, TessellateError> {
    body.face_surface(fk).map_err(|miss| match miss {
        topo::SurfaceMiss::Stale => TessellateError::MissingEntity { what: "face" },
        topo::SurfaceMiss::Pending => {
            unreachable!("a finished body's face {fk:?} has a pending surface")
        }
    })
}

/// One face's slot in [`tessellate_impl`]'s indexed parallel map: the
/// lane's answer, and everything the arena-order fold still owes for
/// that face.
///
/// Every field is a VALUE the map computed and the fold applies. That
/// is what makes the fold the only order-dependent thing in the pass:
/// the patch enters the mesh arena at this face's turn, the memo work
/// is counted and inserted at this face's turn, and the meter's rows
/// are handed over at this face's turn — however the map scheduled the
/// faces.
struct FaceWork<'m> {
    face: FaceKey,
    /// What the budget meter recorded while this face's lane ran, on
    /// whatever thread that was (`budget::record`).
    meter: budget::FaceRecording,
    /// What the K-funnel recorded while it ran — the verdicts, the
    /// escalations and (under `probe`) the margin samples, taken under
    /// a frame of the lane's own (`geom_core::k_stats::detached`) and
    /// spliced into the caller's in the fold.
    decided: Detached,
    /// The memo's work for this face, absent on the memo-free path.
    memo: Option<FaceMemo>,
    /// What the fold puts in the mesh arena for this face — the lane's
    /// own patch, or the memo entry it borrows — or the error its lane
    /// refused with, carried rather than propagated so the fold reports
    /// the first refusal in ARENA order rather than the map's first.
    answer: Answer<'m>,
}

/// What a face's lane gave the fold: its placement or refusal, or the
/// division points its first attempt declines
/// (`crate::trimmed::Laid::Declines`), which no fold reads: the face is
/// meshed again with them declined before the fold runs.
enum Answer<'m> {
    Placed(Result<Placement<'m>, TessellateError>),
    Declines(Vec<crate::division::DivisionPoint>),
}

impl<'m> FaceWork<'m> {
    /// The face's work with its shared corners renamed by `renamed`
    /// (old id to new): a face no decline moved keeps its first meshing
    /// in the chord pass laid again ([`renaming`]).
    fn renamed(self, renamed: &[u32]) -> Self {
        Self {
            answer: match self.answer {
                Answer::Placed(Ok(placement)) => Answer::Placed(Ok(placement.renamed(renamed))),
                other => other,
            },
            ..self
        }
    }
}

/// What every face's lane reads alike, whichever chord pass it meshes
/// against.
struct SharedRun<'r, 'm> {
    body: &'r Body<f64>,
    chordal: f64,
    ambient: Tol,
    tol: &'r SizingTols,
    arming: budget::Arming,
    reader: Option<&'m PatchMemo>,
}

/// One chord pass's finished values, which a face reads from outside
/// itself.
struct Shared<'r> {
    chords: &'r crate::chords::ChordPass,
    division: &'r crate::division::Division,
    positions: &'r [Point3<f64>],
    bounds: &'r FaceBounds,
}

/// **Each face of `faces` that `mesh` names, through its lane** (the
/// map of [`tessellate_impl`], D9 idiom 1), against `shared`; `None` for
/// a face it does not name.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: each face's lane run under its own frame, spliced in face order by the map's caller"
)]
fn mesh_faces<'m>(
    run: &SharedRun<'_, 'm>,
    shared: &Shared<'_>,
    faces: &[(FaceKey, Result<Route, TessellateError>)],
    mesh: impl Fn(FaceKey) -> bool + Sync,
    means: crate::trimmed::Means,
) -> Vec<Option<FaceWork<'m>>> {
    let SharedRun {
        body,
        chordal,
        ambient,
        tol,
        arming,
        reader,
    } = *run;
    let Shared {
        chords,
        division,
        positions: shared,
        bounds,
    } = *shared;
    k_stats::par_map(faces, |(fk, route)| {
        let fk = *fk;
        if !mesh(fk) {
            return None;
        }
        // ONE wrapper for both of the tessellation's
        // thread-local channels, because they are one problem:
        // a channel the CALLER owns and the worker does not.
        // The budget meter's per-face rows
        // (`budget::record`) and the K-funnel's verdicts,
        // escalations and `probe` samples
        // (`k_stats::detached`) are both recorded into
        // thread-locals by the lane, both travel back in this
        // face's slot, and the fold hands both on in arena
        // order — so an armed meter and a `Bracket` around
        // `tessellate` see what a serial walk would have
        // written, element for element, at any thread count.
        //
        // NO PORTABILITY GATE (`geom_core::sym::
        // decisions_are_thread_portable`, which the evaluator's
        // node map and `topo::props`' face walks read), and the
        // reason is this crate's scalar policy: `mesh` takes
        // `&Body<f64>` and instantiates nothing else, so a
        // lane's decisions never reach `Sym::sign_within`. Both
        // halves of that test are writes from there — the
        // session (the decision itself and its receipt) and the
        // shape report (a row per decision, session or not) —
        // so neither can arise here.
        let (((memo_work, answer), meter), decided) = k_stats::detached(|| {
            budget::record(arming, || {
                let surface = match bounds.surface(body, fk) {
                    Ok(surface) => surface,
                    Err(error) => return (None, Answer::Placed(Err(error))),
                };
                let route = match route {
                    Ok(route) => route,
                    Err(error) => return (None, Answer::Placed(Err(error.clone()))),
                };
                let lane = route.lane();
                let face_division = division.face(fk).map(|d| (d, means));
                // The lanes, each over `shared`, the mesh positions
                // it shares (what else each reads is `memo`'s list).
                //
                // The planar lane derives its chart frame from the
                // face's own boundary (planar.rs module docs, #284)
                // — the stored plane axes are deliberately not
                // passed: imported axes carry translator noise that
                // projects valid boundaries below spade's
                // coordinate domain.
                let run = || match route {
                    Route::Chart(lift) => crate::trimmed::tessellate_trimmed(
                        body,
                        fk,
                        surface,
                        chords,
                        shared,
                        tol,
                        bounds,
                        lift,
                        crate::trimmed::BOUNDARY_CLEARANCE,
                        face_division,
                    ),
                    Route::Planar => tessellate_planar(body, fk, &chords.ids, shared, tol.band)
                        .map(crate::trimmed::Laid::Patch),
                };
                let Some(memo) = reader else {
                    return (
                        None,
                        match run() {
                            Ok(crate::trimmed::Laid::Patch(patch)) => {
                                Answer::Placed(Ok(Placement::Lane(patch)))
                            }
                            Ok(crate::trimmed::Laid::Declines(points)) => Answer::Declines(points),
                            Err(error) => Answer::Placed(Err(error)),
                        },
                    );
                };
                let inputs = match FaceInputs::gather(
                    body,
                    fk,
                    lane,
                    surface,
                    chords,
                    shared,
                    chordal,
                    ambient,
                    route.domain(),
                    face_division,
                ) {
                    Ok(inputs) => inputs,
                    Err(error) => return (None, Answer::Placed(Err(error))),
                };
                let lookup = match memo.lookup(&inputs).answered() {
                    Ok((placement, work)) => return (Some(work), Answer::Placed(Ok(placement))),
                    Err(lookup) => lookup,
                };
                match run() {
                    Ok(crate::trimmed::Laid::Patch(patch)) => {
                        let (placement, work) = lookup.ran(patch);
                        (Some(work), Answer::Placed(Ok(placement)))
                    }
                    // Meshed again with them declined; the memo is
                    // owed nothing for this meshing.
                    Ok(crate::trimmed::Laid::Declines(points)) => (None, Answer::Declines(points)),
                    Err(error) => (Some(lookup.refused()), Answer::Placed(Err(error))),
                }
            })
        });
        Some(FaceWork {
            face: fk,
            meter,
            decided,
            memo: memo_work,
            answer,
        })
    })
}

/// **The faces a decline moves**: each face holding an edge whose chord
/// parameters the second chord pass changed, and each face whose reading
/// of its run's division changed, its chords or not: a declined point is
/// laid on no rim and no face of its run (`crates/mesh/README.md`
/// `[mesh.sizing]`), so a face whose rims do not span it still loses its
/// column (`patch_tests::a_face_whose_division_moved_is_touched_though_no_chord_did`).
/// Meshing every face again would give the same bytes as renaming the
/// faces it leaves ([`renaming`]); they are renamed for the time it saves.
fn touched(
    body: &Body<f64>,
    first: &crate::chords::ChordPass,
    again: &crate::chords::ChordPass,
    divided: &crate::division::Division,
    redivided: &crate::division::Division,
    declining: &std::collections::BTreeSet<FaceKey>,
) -> Result<std::collections::BTreeSet<FaceKey>, TessellateError> {
    let mut out = declining.clone();
    for (ek, _) in body.edges() {
        if first.params.get(&ek) != again.params.get(&ek) {
            let holders = again.holders(ek).ok_or(TessellateError::MissingEntity {
                what: "edge chords",
            })?;
            out.extend(holders);
        }
    }
    for (fk, _) in body.faces() {
        if divided.face(fk) != redivided.face(fk) {
            out.insert(fk);
        }
    }
    Ok(out)
}

/// **Each shared id of the first chord pass, in the second's** (by index;
/// `u32::MAX` for a chord point of an edge the second pass chorded
/// otherwise): topology vertices keep theirs, and a chord point of an
/// edge whose chords are unchanged takes the second pass's id at the same
/// place on that edge. No face [`touched`] leaves out holds any other.
fn renaming(
    body: &Body<f64>,
    first: &crate::chords::ChordPass,
    again: &crate::chords::ChordPass,
    shared_below: usize,
) -> Result<Vec<u32>, TessellateError> {
    let mut out = vec![u32::MAX; shared_below];
    for (ek, _) in body.edges() {
        let (Some(old), Some(new)) = (first.ids.get(&ek), again.ids.get(&ek)) else {
            return Err(TessellateError::MissingEntity {
                what: "edge chords",
            });
        };
        out[old[0] as usize] = new[0];
        out[old[old.len() - 1] as usize] = new[new.len() - 1];
        if first.params.get(&ek) == again.params.get(&ek) {
            for (&o, &n) in old.iter().zip(new) {
                out[o as usize] = n;
            }
        }
    }
    Ok(out)
}

/// The one implementation behind both doors: `memo` is `None` for
/// [`tessellate`] and the path is then exactly the memo-free one.
///
/// **A face the certificate reads over δ is read again with one chord
/// more on each of its curved edges**, once; a rim of a run takes its
/// run's division one step finer, every face and rim of the run together
/// (`crate::division`). The edges' chord counts are
/// the sizing's inverse of the sagitta at δ, and the certificate reads
/// that sagitta forward: where the two land on δ to the last bit the
/// certificate may read the worst triangle past it, and a count of
/// `n + 1` chords where `n` landed on δ sags by `(n/(n + 1))²` of it,
/// far past any rounding while `n` is below the count cap, so one more
/// chord is the most the tie takes. Every face of the first reading
/// that reads over δ is raised together, so a body is read at most
/// twice; a face over δ on the second reading refuses. A refusal of any
/// other kind, or a bound that is not a number, refuses at once.
pub(crate) fn tessellate_impl(
    body: &AtRestBody<f64>,
    chordal: f64,
    tol: Tol,
    mut memo: Option<&mut PatchMemo>,
) -> Result<(Mesh, PatchKeys), TessellateError> {
    let mut over = HashSet::new();
    match read_once(
        body,
        chordal,
        tol,
        memo.as_deref_mut(),
        &HashSet::new(),
        &mut over,
    ) {
        Err(TessellateError::CertificateExceeded { face, bound, .. }) if !bound.is_nan() => {
            // The fold reports the first refusal in arena order, which a
            // split where the patches join can make after every lane has
            // run: that face is raised with the lanes' own.
            over.insert(face);
            read_once(body, chordal, tol, memo, &over, &mut HashSet::new())
        }
        answer => answer,
    }
}

/// One reading of `body` at `chordal`, the faces in `raised` with one
/// chord more on each curved edge that is no rim of a run, and the runs
/// holding them divided one step finer, which leaves in `over` every face
/// whose lane refused with a certificate over δ and a bound that is a
/// number ([`tessellate_impl`]).
fn read_once(
    finished: &AtRestBody<f64>,
    chordal: f64,
    tol: Tol,
    memo: Option<&mut PatchMemo>,
    raised: &HashSet<FaceKey>,
    over: &mut HashSet<FaceKey>,
) -> Result<(Mesh, PatchKeys), TessellateError> {
    let body: &Body<f64> = finished;
    #[cfg(test)]
    patch_tests::READINGS.with(|n| n.set(n.get() + 1));
    if !(chordal.is_finite() && chordal > 0.0) {
        return Err(TessellateError::InvalidChordalTolerance { value: chordal });
    }
    let ambient = tol;
    let eps = Eps::at(tol);
    // Props' decision band, built once at operation entry as
    // `Band::linear` prescribes, and read by the route's domain read,
    // the walk's apex, the chart lane's singular vertices and the
    // planar lane's frame (`SizingTols::band`). Eager on purpose: a run
    // whose ε cannot form a band refuses every body alike, the empty
    // one included, rather than meshing until the first face that
    // decides (`TessellateError::Band` says why).
    let band = Band::linear(tol).map_err(|error| TessellateError::Band { error })?;

    // Mesh vertex ids: topology vertices first, arena order (D9).
    let mut positions = Vec::new();
    let mut vids = HashMap::new();
    for (vk, p) in body.vertex_points() {
        #[allow(clippy::cast_possible_truncation)]
        vids.insert(vk, positions.len() as u32);
        positions.push(p);
    }

    // Certified whole-patch NURBS bounds, assembled once per face and
    // shared by both passes that need them (`chords::FaceBounds`).
    let mut bounds = FaceBounds::new();

    // Every face's route, read once, before anything sizes a face.
    let (routes, routed) = Routes::of(body, band);
    let (faces, reads): (Vec<_>, Vec<_>) = routed
        .into_iter()
        .map(|r| ((r.face, r.route), r.read))
        .unzip();
    // Each chart face's domain, which the division of the turn reads
    // its runs from (`crate::division`).
    let lifts: crate::division::Lifts<'_> = faces
        .iter()
        .filter_map(|(fk, route)| match route {
            Ok(Route::Chart(lift)) => Some((*fk, lift)),
            _ => None,
        })
        .collect();
    for (fk, lift) in &lifts {
        bounds.lay(body, *fk, lift, band)?;
    }
    let vertices = positions.len();
    // Chord pass: per-edge polylines, computed once (crate docs), with
    // each run's one division of the turn laid into its rims
    // (`crate::division`); `chord_ts` is the matching parameter schedule
    // (the chart lane evaluates pcurves on it — one derivation, both
    // consumers).
    // Each edge's schedule and floor, read once: both chord passes lay
    // the division on them.
    let mut scheduled = crate::chords::chains(
        body,
        chordal,
        raised,
        &routes,
        &vids,
        &positions,
        &mut bounds,
    )?;
    // A corner that a record rests on a straight edge is a point of its
    // chords, before anything reads them (`crate::rests`).
    crate::rests::lay(finished, &mut scheduled.0)?;
    let none = crate::division::Declined::new();
    let (mut chords, division) = compute_chords(
        body,
        chordal,
        raised,
        &routes,
        &lifts,
        &vids,
        &mut positions,
        &scheduled,
        &none,
    )?;
    // Every id a face can SHARE with another face is now minted:
    // topology vertices, then chord points, then (per face, below) that
    // face's own interior grid. So a shared id is exactly an id below
    // this mark — which is what the census at the end of this function
    // tests with an integer compare rather than a lookup, and what
    // makes `positions[..shared_below]` the whole of the mesh positions
    // a face reads from outside itself.
    let mut shared_below = positions.len();

    // Per-face dispatch: **D9 idiom 1**, an indexed parallel map over
    // the face arena into a pre-sized buffer, combined by the
    // sequential arena-order fold below, which is **idiom 2**
    // (`DESIGN.md`'s D9 addendum; `work/perf/plan.md` §2.2). Nothing
    // here re-derives determinism: the map's combination is positional,
    // so the mesh is the same bytes at any thread count, and the fold
    // is where every order-dependent thing happens — the mesh arena,
    // the memo's counters and entries, and the budget meter's rows.
    //
    // Of what other faces' work writes, a face reads only finished
    // values: the mesh positions `positions[..shared_below]` (above),
    // the chord pass's ids, parameters and holders, the division, and
    // `bounds` (`nurbs_cert::FaceBounds`), which the chord pass has
    // finished writing; the memo is read through its pure half
    // (`PatchMemo::lookup`). What each lane reads is `memo`'s list.
    //
    // ERRORS. The refusal a caller sees is the first in ARENA order,
    // never the first the map finished. The price is that every face is
    // computed before the fold picks it — work a refusing body does and
    // throws away, at every width, on a path that never produces an
    // answer.
    //
    // PEAK MEMORY. Every face's patch is live at once here, where the
    // serial loop held one at a time: the bound is the whole mesh's
    // interior points and triangles, plus (with a memo) one
    // `StoredPatch` per missed face — about one extra copy of the mesh
    // rather than one copy of its largest face. Measured, on the tour's
    // hollow ring (four faces, the thing that makes a patch big here):
    // at 164 940 triangles peak RSS is 18.6 MB serial against 19.8 MB
    // at four threads, and at 546 864 triangles 46.0 MB against
    // 54.1 MB — +18 % where it shows, on a figure the mesh value itself
    // dominates. A body with MANY faces pays less, not more: the
    // patches are smaller.
    let tol = SizingTols {
        delta: chordal,
        eps,
        band,
    };
    // The meter's arming as a value: a lane runs on a worker thread,
    // which nobody armed (`budget`'s module docs).
    let arming = budget::arming();
    let reader = memo.as_deref();
    let shared_run = SharedRun {
        body,
        chordal,
        ambient,
        tol: &tol,
        arming,
        reader,
    };
    let mut work = mesh_faces(
        &shared_run,
        &Shared {
            chords: &chords,
            division: &division,
            positions: &positions[..shared_below],
            bounds: &bounds,
        },
        &faces,
        |_| true,
        crate::trimmed::Means::Read,
    )
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    // THE CLEARANCE'S MEANS (`crate::trimmed::Laid::Declines`): the
    // division points a face's first attempt declines are laid on no rim
    // and no face of their run, and the faces whose inputs that moves are
    // meshed again; every other face keeps its first meshing, its shared
    // ids renamed to the new chord pass's.
    let declined: crate::division::Declined = work
        .iter()
        .flat_map(|w| match &w.answer {
            Answer::Declines(points) => points.clone(),
            Answer::Placed(_) => Vec::new(),
        })
        .collect();
    if !declined.is_empty() {
        let declining: std::collections::BTreeSet<FaceKey> = work
            .iter()
            .filter(|w| matches!(w.answer, Answer::Declines(_)))
            .map(|w| w.face)
            .collect();
        positions.truncate(vertices);
        let (again, divided) = compute_chords(
            body,
            chordal,
            raised,
            &routes,
            &lifts,
            &vids,
            &mut positions,
            &scheduled,
            &declined,
        )?;
        let touched = touched(body, &chords, &again, &division, &divided, &declining)?;
        let renamed = renaming(body, &chords, &again, shared_below)?;
        shared_below = positions.len();
        let redone = mesh_faces(
            &shared_run,
            &Shared {
                chords: &again,
                division: &divided,
                positions: &positions[..shared_below],
                bounds: &bounds,
            },
            &faces,
            |fk| touched.contains(&fk),
            crate::trimmed::Means::Unread,
        );
        work = work
            .into_iter()
            .zip(redone)
            .map(|(first, again)| match again {
                Some(again) => again,
                None => first.renamed(&renamed),
            })
            .collect();
        chords = again;
    }
    let mut boundaries = Vec::new();
    for (ek, _) in body.edges() {
        let (start_vertex, end_vertex) = edge_ends(body, ek)?;
        let points = chords
            .ids
            .get(&ek)
            .ok_or(TessellateError::MissingEntity {
                what: "edge chords",
            })?
            .clone();
        boundaries.push(BoundaryPolyline {
            edge: ek,
            points,
            start_vertex,
            end_vertex,
        });
    }
    // The faces this reading reads over δ, on the meshing that stands
    // (after the clearance's means): the re-read raises them.
    over.extend(work.iter().filter_map(|w| match &w.answer {
        Answer::Placed(Err(TessellateError::CertificateExceeded { face, bound, .. }))
            if !bound.is_nan() =>
        {
            Some(*face)
        }
        _ => None,
    }));

    // The fold (idiom 2), in face-arena order, and in TWO passes over
    // the same slots.
    //
    // Placement first, for every face, while the memo is only read:
    // a hit is renamed straight out of the entry the map found
    // (`memo::Placement::Memo`), and an insert made during the fold
    // could otherwise replace an entry a later hit still points at.
    // Recording second, once no placement borrows the memo. The two
    // passes are independent — one writes the mesh arena, the other the
    // memo's counters and entries — so splitting them changes nothing
    // either produces, and both walk the faces in arena order.
    // THE CENSUS of the sides the patches split where they join
    // (`crate::join::census`), on shared ids, over every patch the lanes or
    // the memo answered: what each face splits where it joins the mesh,
    // below.
    let splitting = {
        let faces: Vec<(FaceKey, Vec<[Option<u32>; 3]>)> = work
            .iter()
            .filter_map(|w| {
                let Answer::Placed(Ok(placement)) = &w.answer else {
                    return None;
                };
                Some((w.face, placement.corners()))
            })
            .collect();
        let mut carried = Vec::new();
        for b in &boundaries {
            let Some(holders) = chords.holders(b.edge) else {
                unreachable!(
                    "edge {:?}: the chord pass chords every edge and records the faces \
                     holding it",
                    b.edge
                );
            };
            for w in b.points.windows(2) {
                carried.push((crate::boundary::edge_key(w[0], w[1]), holders));
            }
        }
        crate::join::census(&faces, &carried)
    };
    // A face the census refuses refuses at its own turn in arena order,
    // as a lane's refusal does, so what is recorded before it is the same.
    let (splitting, mut unjoinable) = match splitting {
        Ok(splitting) => (splitting, None),
        Err(error) => (HashMap::new(), Some(error)),
    };
    let mut patches = Vec::with_capacity(work.len());
    let mut pending: Vec<Option<FaceMemo>> = Vec::with_capacity(work.len());
    let mut split_at: Vec<usize> = Vec::new();
    let mut refusal = None;
    for (face, read) in work.into_iter().zip(reads) {
        // Both channels, in arena order, up to AND INCLUDING the face
        // that refuses: the serial walk recorded whatever the refusing
        // face decided before it refused, and nothing after it. A face's
        // domain is read by the route before its lane runs, so it is
        // spliced first, on every run (`tessellate_with`).
        if let Some(read) = read {
            k_stats::splice(read);
        }
        k_stats::splice(face.decided);
        budget::absorb(face.meter);
        pending.push(face.memo);
        let Answer::Placed(place) = face.answer else {
            unreachable!(
                "face {:?}: a face that declines division points is meshed again before the fold",
                face.face
            )
        };
        match place {
            // Each face's interior takes the arena as it stands at that
            // face's turn, in face-arena order (D9).
            //
            // THE JOIN, where `[mesh.winding]` is read: every triangle of
            // every face, whichever lane made it and whether the patch is
            // the lane's or the memo's, against the positions it has in
            // the mesh. A face with a triangle f64 cannot wind refuses.
            Ok(_)
                if unjoinable.as_ref().is_some_and(
                    |e| matches!(e, TessellateError::Triangulation { face: f } if *f == face.face),
                ) =>
            {
                refusal = unjoinable.take();
                break;
            }
            Ok(placement) => {
                let sides = splitting.get(&face.face);
                let (mut triangles, splits) = placement.place(&mut positions, sides.is_some());
                // THE SPLIT: each side the census found this patch splits,
                // at the foot on the face's own surface of the side's
                // straight midpoint, every piece held as a triangle of its
                // face is (`crate::join::split`).
                if let (Some(sides), Some(splits)) = (sides, &splits) {
                    if let Err(error) = crate::join::split(
                        face.face,
                        sides,
                        splits,
                        &crate::join::Run {
                            body,
                            bounds: &bounds,
                            delta: chordal,
                        },
                        &mut positions,
                        &mut triangles,
                    ) {
                        refusal = Some(error);
                        break;
                    }
                    split_at.push(patches.len());
                }
                if let Some((_, unresolved)) =
                    crate::validate::first_unresolved(&positions, &triangles)
                {
                    refusal = Some(TessellateError::UnresolvedWinding {
                        face: face.face,
                        unresolved: Box::new(unresolved),
                    });
                    break;
                }
                let Some(solid) = body.solid_of_face(face.face) else {
                    refusal = Some(TessellateError::MissingEntity {
                        what: "a face's solid",
                    });
                    break;
                };
                patches.push(FacePatch {
                    face: face.face,
                    solid,
                    triangles,
                });
            }
            // The first refusal in arena order. Its own memo work and
            // meter rows are already in hand — the serial loop counted
            // and recorded them before it ran the lane — and no later
            // face's are.
            Err(error) => {
                refusal = Some(error);
                break;
            }
        }
    }

    let mut keys = PatchKeys::default();
    if let Some(memo) = memo {
        for work in pending.into_iter().flatten() {
            memo.record(work, &mut keys);
        }
        // A split patch's placed corners are not its entry's: it names
        // none, so nothing cached against the entry is served for it.
        for &i in &split_at {
            keys.unstore(i);
        }
    }
    if let Some(error) = refusal {
        return Err(error);
    }

    // The one place patches become the mesh, its census after the split.
    #[allow(clippy::cast_possible_truncation)]
    let mesh = joined(
        body,
        Mesh {
            positions,
            patches,
            boundaries,
            chordal,
        },
        shared_below as u32,
        eps,
    )?;
    Ok((mesh, keys))
}

/// **The faces' patches as the body's mesh**, once the census of the
/// sides where they meet has read them. Two patches can share a triangle
/// side only between two shared ids (topology vertices and chord points,
/// below `shared_below`), so the census reads those sides and nothing
/// else: its footprint is the cross-face question, where `check_mesh`
/// reads every edge of every patch, overwhelmingly patch-interior ones,
/// and re-checks degeneracy, which is another row's class.
///
/// Each such side must be what `check_mesh` asks of every edge
/// (`[mesh.ties]`): a side of exactly two triangles, which traverse it in
/// opposite directions. The chord pass gives each edge of the body its
/// own chord segments (`crate::chords`, the coincident-end floor); each
/// face along an edge uses each of its segments once, and a seam's one
/// face twice, once each way; the census split every side two patches
/// had inside (`crate::join::census`); and a face that uses a side past
/// twice refused there (`TessellateError::Triangulation`).
///
/// - **A side used past twice, or twice the same way**, is a lane's or
///   the join's own bug, and panics in every profile
///   (`[failure.taxonomy]`, row 4): no input shape makes it but the one
///   below.
/// - **A side used fewer times** is the same bug, or a face that emitted
///   the segment under other ids or not at all (issue 897). The body is
///   finished, so closed, and no input shape leaves a chord no second face
///   uses: it panics in every profile too.
/// - **Either, at a chain of a tie one face holds, its chains apart**
///   ([`tie_chains_apart`]), refuses typed,
///   [`TessellateError::TieChainsApart`], in every profile:
///   the face holds two edges between one vertex pair whose chords lie
///   on each other without being one chain bitwise, and reads a side of
///   either from where the chains fall, which can give a triangle the
///   other edge's ids. A triangle with a chain's segment as a side then
///   puts the other chain's segment past twice; one that meets a chain
///   only at its chord point leaves sides used once and nothing past
///   twice. Chording a tie's edges alike
///   is `[mesh.ties]`'s and not yet built.
fn joined(
    body: &Body<f64>,
    mesh: Mesh,
    shared_below: u32,
    eps: Eps,
) -> Result<Mesh, TessellateError> {
    let polylines: Vec<&[u32]> = mesh
        .boundaries
        .iter()
        .map(|b| b.points.as_slice())
        .collect();
    let uses = side_uses(
        &polylines,
        mesh.patches.iter().map(|p| p.triangles.as_slice()),
        shared_below,
    );
    if let Some((side, (n, balance))) = first_side(&uses, past_two_or_one_way) {
        if let Some((face, edges)) = tie_chains_apart(body, &mesh, side, eps) {
            return Err(TessellateError::TieChainsApart { face, edges });
        }
        unreachable!(
            "side {side:?} is an edge of {n} triangles of faces {:?} with direction balance \
             {balance}, not two triangles traversing it in opposite directions, after the join \
             split every side two patches had inside",
            faces_using(&mesh, side)
        );
    }
    if let Some((side, (n, _))) = first_side(&uses, short_of_two) {
        if let Some((face, edges)) = tie_chains_apart(body, &mesh, side, eps) {
            return Err(TessellateError::TieChainsApart { face, edges });
        }
        unreachable!(
            "side {side:?} is an edge of {n} triangles of faces {:?}, not two, on a finished \
             body. The census counts and cannot say why. Known causes: the faces meeting on \
             that edge emitted the segment under different ids, or a face there emitted no \
             triangle along it (issue 897)",
            faces_using(&mesh, side)
        );
    }
    Ok(mesh)
}

/// A side used past twice, or twice the same way
/// ([`EdgeUses::Past`], [`EdgeUses::OneWay`]).
const fn past_two_or_one_way(n: usize, balance: i64) -> bool {
    matches!(EdgeUses::of(n, balance), EdgeUses::Past | EdgeUses::OneWay)
}

/// A side used fewer than twice ([`EdgeUses::Short`]): a chord segment no
/// triangle uses, or one triangle's alone.
const fn short_of_two(n: usize, balance: i64) -> bool {
    matches!(EdgeUses::of(n, balance), EdgeUses::Short)
}

/// The least side of [`side_uses`]' whose `(uses, balance)` is `bad`.
fn first_side(uses: &[SideUses], bad: fn(usize, i64) -> bool) -> Option<SideUses> {
    uses.iter()
        .copied()
        .find(|&(_, (n, balance))| bad(n, balance))
}

/// **A tie one face holds whose chains are apart**, at a side the census
/// refuses: `side` is a segment of one of two edges between one vertex
/// pair that one face holds both of, or has an end at a chord point of
/// one of them (an id of that edge alone), and their chains lie on each other to
/// the run's ε band ([`Eps::dominates`] each gap), point for point,
/// without being one chain bitwise. The tie is read from the chains,
/// since a `Body` carries no contact records; two arcs of one circle
/// between one vertex pair lie apart and are none. A refused side that
/// meets the tie only at its end vertices, which other edges share, is
/// no tie's. Read only where
/// the census has already refused, so its cost is no meshing run's.
fn tie_chains_apart(
    body: &Body<f64>,
    mesh: &Mesh,
    side: (u32, u32),
    eps: Eps,
) -> Option<(FaceKey, [EdgeKey; 2])> {
    let at = |ids: &[u32]| -> Vec<Point3<f64>> {
        ids.iter().map(|&i| mesh.positions[i as usize]).collect()
    };
    let faces = |ek: EdgeKey| topo::readback::edge_sides(body, ek).ok().map(|s| s.faces());
    let ends =
        |b: &BoundaryPolyline| crate::boundary::edge_key(b.points[0], b.points[b.points.len() - 1]);
    let on = |b: &BoundaryPolyline| {
        let inner = &b.points[1..b.points.len() - 1];
        inner.contains(&side.0)
            || inner.contains(&side.1)
            || b.points
                .windows(2)
                .any(|w| crate::boundary::edge_key(w[0], w[1]) == side)
    };
    for p in mesh.boundaries.iter().filter(|p| on(p)) {
        let Some((f0, f1)) = faces(p.edge) else {
            continue;
        };
        for q in mesh
            .boundaries
            .iter()
            .filter(|q| q.edge != p.edge && q.points.len() == p.points.len() && ends(q) == ends(p))
        {
            let pp = at(&p.points);
            let mut qp = at(&q.points);
            if q.points[0] != p.points[0] {
                qp.reverse();
            }
            // eps-read: classify — a tie's two chains on each other or apart; it
            // chooses between `TieChainsApart` and a panic, after the join has
            // refused, and never what a returned mesh holds
            let near = pp
                .iter()
                .zip(&qp)
                .all(|(x, y)| eps.dominates((*x - *y).norm()));
            let bitwise = pp.iter().zip(&qp).all(|(x, y)| {
                [x.x, x.y, x.z].map(f64::to_bits) == [y.x, y.y, y.z].map(f64::to_bits)
            });
            if !near || bitwise {
                continue;
            }
            if let Some((g0, g1)) = faces(q.edge)
                && let Some(face) = [f0, f1].into_iter().find(|f| *f == g0 || *f == g1)
            {
                return Some((face, [p.edge, q.edge]));
            }
        }
    }
    None
}

/// A side with its `(uses, balance)` ([`side_uses`]).
type SideUses = ((u32, u32), (usize, i64));

/// **The triangle uses of every side between two shared ids**, across
/// the patches, every chord segment among them used or not: per side,
/// ascending, `(uses, balance)`, as [`EdgeUses::of`] reads them.
///
/// `shared_below` is the first id minted after the chord pass. Ids are
/// minted topology-vertices-then-chords-then-per-face-grid (D9's
/// determinism order, at the top of [`tessellate`]), so an id at or
/// above the mark is one face's private grid point: a side with such an
/// end is one patch's alone and is never counted. Testing that first is
/// what keeps this scan an integer compare on the overwhelming majority
/// of triangle sides, and the sort one of the shared sides alone.
fn side_uses<'a>(
    polylines: &[&[u32]],
    patches: impl IntoIterator<Item = &'a [[u32; 3]]>,
    shared_below: u32,
) -> Vec<SideUses> {
    // One entry a use, `±1` by its direction, and one a chord segment, 0.
    let mut entries: Vec<((u32, u32), i64)> = Vec::new();
    for ids in polylines {
        entries.extend(
            ids.windows(2)
                .map(|w| (crate::boundary::edge_key(w[0], w[1]), 0)),
        );
    }
    for &t in patches.into_iter().flatten() {
        for (a, b) in crate::boundary::directed_sides(t) {
            // Both ends are shared when the greater is.
            if a.max(b) < shared_below {
                let way = if a < b { 1 } else { -1 };
                entries.push((crate::boundary::edge_key(a, b), way));
            }
        }
    }
    crate::boundary::by_side(entries)
        .chunk_by(|x, y| x.0 == y.0)
        .map(|of_side| {
            let uses = of_side.iter().filter(|&&(_, way)| way != 0).count();
            let balance = of_side.iter().map(|&(_, way)| way).sum();
            (of_side[0].0, (uses, balance))
        })
        .collect()
}

/// The faces whose patches hold a triangle with side `side`, in arena
/// order (the patches').
fn faces_using(mesh: &Mesh, (a, b): (u32, u32)) -> Vec<FaceKey> {
    mesh.patches
        .iter()
        .filter(|p| {
            p.triangles
                .iter()
                .any(|&t| crate::boundary::sides(t).contains(&(a, b)))
        })
        .map(|p| p.face)
        .collect()
}

// NOT GATED ON `debug_assertions`: the subject is the fold itself,
// which runs in every profile.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod patch_tests {
    //! Placing a patch: shared corners keep their mesh ids, local ones
    //! take the base, and the interior lands at the base.
    //!
    //! The 20-body digests in `tests/d9_mesh_goldens.rs` are the
    //! contract; this row is the arithmetic under them, so a wrong base
    //! names itself here instead of moving 14 digest slots.

    use super::{Patch, PatchVertex};
    use geom_core::Point3;

    fn p(x: f64) -> Point3<f64> {
        Point3::new(x, 0.0, 0.0)
    }

    #[test]
    fn a_placed_patch_keeps_shared_ids_and_offsets_local_ones() {
        // Two faces into one arena that already holds 5 shared points.
        let mut positions: Vec<Point3<f64>> = (0..5).map(|i| p(f64::from(i))).collect();

        let first = Patch {
            interior: vec![p(100.0), p(101.0)],
            splits: crate::join::Splits::default(),
            triangles: vec![
                [
                    PatchVertex::Shared(3),
                    PatchVertex::Local(0),
                    PatchVertex::Local(1),
                ],
                [
                    PatchVertex::Shared(0),
                    PatchVertex::Shared(4),
                    PatchVertex::Local(1),
                ],
            ],
        };
        assert_eq!(
            first.place(&mut positions),
            vec![[3, 5, 6], [0, 4, 6]],
            "the first face's interior starts at the arena's length, 5"
        );
        assert_eq!(positions.len(), 7, "its two interior points were appended");
        assert_eq!(positions[5].x, 100.0, "local 0 is the point at base + 0");

        let second = Patch {
            interior: vec![p(200.0)],
            splits: crate::join::Splits::default(),
            triangles: vec![[
                PatchVertex::Local(0),
                PatchVertex::Shared(1),
                PatchVertex::Shared(2),
            ]],
        };
        assert_eq!(
            second.place(&mut positions),
            vec![[7, 1, 2]],
            "the second face's base is the arena AFTER the first face's interior"
        );
        assert_eq!(positions[7].x, 200.0);
    }

    #[test]
    fn a_patch_with_no_interior_is_placed_unchanged() {
        // The planar lane's shape: every corner shared, nothing
        // appended, so the base is unobservable.
        let mut positions: Vec<Point3<f64>> = (0..4).map(|i| p(f64::from(i))).collect();
        let patch = Patch {
            interior: Vec::new(),
            splits: crate::join::Splits::default(),
            triangles: vec![[
                PatchVertex::Shared(0),
                PatchVertex::Shared(2),
                PatchVertex::Shared(3),
            ]],
        };
        assert_eq!(patch.place(&mut positions), vec![[0, 2, 3]]);
        assert_eq!(positions.len(), 4);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn census_ids_fixes_the_shared_ids_and_separates_the_local_ones() {
        // The census's premise: the renumbering is injective AND
        // leaves every shared id where it was, so a set of shared ids
        // still names the same corners in the renumbered patch.
        let shared: Vec<Point3<f64>> = (0..3).map(|i| p(f64::from(i))).collect();
        let patch = Patch {
            interior: vec![p(9.0), p(10.0)],
            splits: crate::join::Splits::default(),
            triangles: vec![[
                PatchVertex::Shared(2),
                PatchVertex::Local(0),
                PatchVertex::Local(1),
            ]],
        };
        assert_eq!(patch.census_ids(&shared), vec![[2, 3, 4]]);
    }

    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    mod side_census {
        //! The side census where the patches join: every side between two
        //! shared ids is two triangles traversing it in opposite directions,
        //! or the join panics, on every profile.
        //!
        //! Its cross-face half (issue 897) is the class the per-patch
        //! re-derivation in `trimmed` cannot see by construction: each patch
        //! is internally consistent — every one of its own edges used at most
        //! twice — and the failure is only visible when the two patches are
        //! read together. The rows below build exactly that mesh.

        use super::super::*;

        fn unmatched(
            poly: &[&[u32]],
            patches: &[&[[u32; 3]]],
            mark: u32,
        ) -> Option<((u32, u32), (usize, i64))> {
            first_side(
                &side_uses(poly, patches.iter().copied(), mark),
                |n, balance| !matches!(EdgeUses::of(n, balance), EdgeUses::Paired),
            )
        }

        /// Every edge use within one patch, so a row can show the patch is
        /// internally clean while the pair of patches is not.
        fn per_patch_max_use(tris: &[[u32; 3]]) -> usize {
            let mut uses: HashMap<(u32, u32), usize> = HashMap::new();
            for &t in tris {
                for side in crate::boundary::sides(t) {
                    *uses.entry(side).or_insert(0) += 1;
                }
            }
            uses.values().copied().max().unwrap_or(0)
        }

        #[test]
        fn a_shared_chord_segment_used_once_per_side_pairs_up() {
            // Chord polyline 0-1-2 on the edge between two faces; each
            // face emits both segments once. Ids 9+ are grid points.
            let poly: [&[u32]; 1] = [&[0, 1, 2]];
            let tris = [[0, 1, 9], [1, 2, 9], [1, 0, 10], [2, 1, 10]];
            assert_eq!(
                unmatched(&poly, &[&tris], 3),
                None,
                "two faces that identified the boundary leave every segment at two uses"
            );
        }

        #[test]
        fn two_coincident_edges_on_their_own_chord_points_pair_up() {
            // Two edges between vertices 0 and 1, each chorded through a
            // point of its own (2 and 3), each the edge of two faces: every
            // segment is two triangles', one each way.
            let poly: [&[u32]; 2] = [&[0, 2, 1], &[0, 3, 1]];
            let tris = [
                [0, 2, 9],
                [2, 1, 9],
                [2, 0, 10],
                [1, 2, 10],
                [0, 3, 11],
                [3, 1, 11],
                [3, 0, 12],
                [1, 3, 12],
            ];
            assert_eq!(unmatched(&poly, &[&tris], 4), None);
        }

        #[test]
        fn one_id_pair_carried_by_two_chords_is_an_edge_of_four_triangles() {
            // Two edges between vertices 0 and 1 chorded to the one segment
            // 0-1: its four faces use it four times, balanced, which
            // `check_mesh` refuses as an edge that is not manifold.
            let poly: [&[u32]; 2] = [&[0, 1], &[0, 1]];
            let tris = [[0, 1, 9], [1, 0, 10], [0, 1, 11], [1, 0, 12]];
            assert_eq!(unmatched(&poly, &[&tris], 2), Some(((0, 1), (4, 0))));
        }

        #[test]
        fn two_uses_the_same_way_are_a_mismatched_winding() {
            let poly: [&[u32]; 1] = [&[0, 1]];
            let tris = [[0, 1, 9], [0, 1, 10]];
            assert_eq!(unmatched(&poly, &[&tris], 2), Some(((0, 1), (2, 2))));
        }

        #[test]
        fn a_seam_edge_traversed_twice_by_one_face_pairs_up() {
            // The full-2π case: ONE patch supplies both uses, one each way.
            let poly: [&[u32]; 1] = [&[0, 1]];
            let tris = [[0, 1, 9], [1, 0, 10]];
            assert_eq!(unmatched(&poly, &[&tris], 2), None);
        }

        #[test]
        fn a_boundary_the_second_face_renumbered_is_caught() {
            // The second face emits the same chord points under its own ids
            // (3, 4, 5) instead of the shared 0, 1, 2 — the cross-face
            // identification failure. Both patches stay internally
            // consistent, so nothing per-patch can see it.
            let a = [[0, 1, 9], [1, 2, 9]];
            let b = [[4, 3, 10], [5, 4, 10]];
            assert!(per_patch_max_use(&a) <= 2, "patch A is internally clean");
            assert!(per_patch_max_use(&b) <= 2, "patch B is internally clean");
            let poly: [&[u32]; 1] = [&[0, 1, 2]];
            let bad = unmatched(&poly, &[&a, &b], 9);
            assert!(
                matches!(bad, Some((_, (1, _)))),
                "an unidentified shared boundary leaves each side's copy at ONE use, got {bad:?}"
            );
        }

        #[test]
        fn a_segment_no_face_emitted_at_all_is_caught() {
            let poly: [&[u32]; 1] = [&[0, 1]];
            assert_eq!(unmatched(&poly, &[&[]], 2), Some(((0, 1), (0, 0))));
        }

        #[test]
        fn two_faces_using_one_chord_of_a_chain_as_an_interior_edge_overuse_it() {
            // Chain 0-1-2-3 between two faces, each with no interior point:
            // both triangulate the four points with the diagonal 0-2, which
            // each patch uses twice, as any interior edge. Every chord
            // segment is used once a side.
            let a = [[0, 1, 2], [0, 2, 3]];
            let b = [[2, 1, 0], [3, 2, 0]];
            let poly: [&[u32]; 1] = [&[0, 1, 2, 3]];
            assert_eq!(unmatched(&poly, &[&a, &b], 4), Some(((0, 2), (4, 0))));
            // With the second face on the other diagonal, every side is two
            // triangles', one each way.
            let c = [[3, 1, 0], [3, 2, 1]];
            assert_eq!(unmatched(&poly, &[&a, &c], 4), None);
        }

        #[test]
        fn a_side_with_a_private_end_is_never_counted() {
            // Three triangles on 0-9 are one patch's own business at mark 9,
            // and an overuse at mark 10. Below the mark the same pair IS
            // counted, so the two halves differ only in the mark.
            let tris = [[0, 9, 10], [9, 0, 11], [0, 9, 12]];
            assert_eq!(unmatched(&[], &[&tris], 9), None);
            assert_eq!(unmatched(&[], &[&tris], 10), Some(((0, 9), (3, 1))));
        }

        /// The walls' side of the box `[0, 4]² × [−1, 1]` less a V-trench along
        /// x over `x ∈ [1.5, 2.5]`, split at `z = 0`, all placed by `pose`:
        /// its section face holds the keel as a ring of two straight edges
        /// between one vertex pair. Meshed at δ 0.1, with the ring's two
        /// chains, the face holding both, and the mark below which ids are
        /// shared.
        fn keel_ring(
            pose: &topo::test_support::meeting::Pose,
        ) -> (AtRestBody<f64>, Mesh, [Vec<u32>; 2], FaceKey, u32) {
            use topo::test_support::{
                FaceGeometry, describe_as_intersections, finished, prism_ops, split_plane,
            };
            let tol = Tol::witness();
            let prism = |profile: &[(f64, f64)], span, map: &dyn Fn(f64, f64, f64) -> [f64; 3]| {
                let mut b = Body::<f64>::new();
                prism_ops(
                    &mut b,
                    profile,
                    span,
                    |a, c, h| pose.at(map(a, c, h)),
                    FaceGeometry::Certified,
                    tol,
                );
                describe_as_intersections(&mut b, tol);
                finished("a prism", b, tol)
            };
            let block = prism(
                &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
                (-1.0, 1.0),
                &|x, y, z| [x, y, z],
            );
            let trench = prism(
                &[(2.0, 0.0), (2.6, 2.0), (1.4, 2.0)],
                (1.5, 2.5),
                &|y, z, x| [x, y, z],
            );
            let Ok(topo::BooleanResult::Body(cut)) = topo::subtract(&block, &trench, tol) else {
                panic!("the block less the trench");
            };
            let o = pose.at([0.0, 0.0, 0.0]);
            let n = pose.at([0.0, 0.0, 1.0]) - o;
            let r = topo::split(&cut.body, &split_plane(o, n, tol), tol).expect("the split");
            let topo::SplitPart::Body(walls) = r.above else {
                panic!("the walls' side is empty");
            };
            let body = walls;
            let mesh = crate::tessellate(&body, 0.1, tol).expect("the ring meshes");
            let ring: Vec<_> = mesh
                .boundaries
                .iter()
                .filter(|p| {
                    p.start_vertex != p.end_vertex
                        && mesh.boundaries.iter().any(|q| {
                            q.edge != p.edge
                                && [q.start_vertex, q.end_vertex] == [p.end_vertex, p.start_vertex]
                        })
                })
                .collect();
            assert_eq!(ring.len(), 2, "the ring is two edges");
            let faces = |ek| topo::readback::edge_sides(&body, ek).unwrap().faces();
            let (f0, f1) = faces(ring[0].edge);
            let (g0, g1) = faces(ring[1].edge);
            let face = [f0, f1]
                .into_iter()
                .find(|f| *f == g0 || *f == g1)
                .expect("one face holds both");
            let shared_below = 1 + mesh
                .boundaries
                .iter()
                .flat_map(|b| b.points.iter().copied())
                .max()
                .unwrap();
            let chains = [ring[0].points.clone(), ring[1].points.clone()];
            (body, mesh, chains, face, shared_below)
        }

        /// `mesh` with one triangle of the face holding both edges given
        /// the second chain's middle point for the first's: a triangle that
        /// takes the other edge's id. `on_segment` picks one with a segment
        /// of the first chain as a side; otherwise one meeting the chain only
        /// at that point.
        fn crossed(
            mut mesh: Mesh,
            chains: &[Vec<u32>; 2],
            face: FaceKey,
            on_segment: bool,
        ) -> Mesh {
            let (from, to) = (chains[0][1], chains[1][1]);
            let segment = |t: &[u32; 3]| {
                crate::boundary::sides(*t).into_iter().any(|e| {
                    chains[0]
                        .windows(2)
                        .any(|w| crate::boundary::edge_key(w[0], w[1]) == e)
                })
            };
            let patch = mesh.patches.iter_mut().find(|p| p.face == face).unwrap();
            let t = patch
                .triangles
                .iter_mut()
                .find(|t| t.contains(&from) && segment(t) == on_segment)
                .expect("the face has such a triangle on the chain's middle point");
            *t = t.map(|i| if i == from { to } else { i });
            mesh
        }

        /// The pose whose keel ring's two chains are apart: 6e-17, not one
        /// chain bitwise.
        fn apart() -> topo::test_support::meeting::Pose {
            use topo::test_support::meeting::Pose;
            let flip = Pose::turn("flipped", [1.0, 0.0, 0.0], core::f64::consts::PI, [0.0; 3]);
            Pose::turn(
                "flipped and turned",
                [-2.0, 1.0, 1.0],
                1.1,
                [-0.4, 0.1, 0.3],
            )
            .after(&flip)
        }

        /// **A tie one face holds, its chains apart, refuses typed.** A
        /// triangle of its face with one chain's segment as a side, given
        /// the other chain's point, puts that chain's segment past twice:
        /// refused `TieChainsApart` in every profile, not a panic, since
        /// until a tie's edges are chorded alike the face reads the ring's
        /// sides from where the chains fall.
        #[test]
        fn a_tie_whose_chains_are_apart_refuses_typed() {
            let (body, mesh, chains, face, shared_below) = keel_ring(&apart());
            let at = |i: u32| mesh.positions[i as usize];
            assert!(
                (at(chains[0][1]) - at(chains[1][1])).norm() > 0.0,
                "the chains' middle points are apart"
            );
            let eps = Eps::at(Tol::witness());
            let crossed = crossed(mesh.clone(), &chains, face, true);
            assert!(
                joined(&body, mesh, shared_below, eps).is_ok(),
                "the ring joins"
            );
            assert!(
                matches!(
                    joined(&body, crossed, shared_below, eps),
                    Err(TessellateError::TieChainsApart { face: f, .. }) if f == face
                ),
                "a crossed tie refuses typed"
            );
        }

        /// **A crossing that meets the chain only at its point leaves sides
        /// used once and none past twice**, which the short arm reads: it
        /// refuses typed there too.
        #[test]
        fn a_tie_crossed_off_its_segments_refuses_typed() {
            let (body, mesh, chains, face, shared_below) = keel_ring(&apart());
            let crossed = crossed(mesh, &chains, face, false);
            let polylines: Vec<&[u32]> = crossed
                .boundaries
                .iter()
                .map(|b| b.points.as_slice())
                .collect();
            let uses = side_uses(
                &polylines,
                crossed.patches.iter().map(|p| p.triangles.as_slice()),
                shared_below,
            );
            assert_eq!(
                first_side(&uses, past_two_or_one_way),
                None,
                "no side past twice or one way: only the short arm reads it"
            );
            assert!(
                matches!(
                    joined(&body, crossed, shared_below, Eps::at(Tol::witness())),
                    Err(TessellateError::TieChainsApart { face: f, .. }) if f == face
                ),
                "a tie crossed off its segments refuses typed"
            );
        }

        /// **A refused side at a tie's vertex but on neither of its chains
        /// is the mesher's bug**, even where the chains are apart: a
        /// triangle at the ring's end, none of its sides a segment of the
        /// ring and none of its corners a chord point of it, taken twice.
        #[test]
        #[should_panic(expected = "after the join split every side two patches had inside")]
        fn a_side_off_a_ties_chains_panics_though_the_chains_are_apart() {
            let (body, mut mesh, chains, _, shared_below) = keel_ring(&apart());
            let on_a_chain = |(a, b): (u32, u32)| {
                chains.iter().any(|c| {
                    c.windows(2)
                        .any(|w| crate::boundary::edge_key(w[0], w[1]) == (a, b))
                })
            };
            let end = chains[0][0];
            let (patch, t) = mesh
                .patches
                .iter()
                .enumerate()
                .find_map(|(i, p)| {
                    p.triangles
                        .iter()
                        .find(|t| {
                            t.contains(&end)
                                && t.iter().filter(|&&v| v < shared_below).count() >= 2
                                && !t
                                    .iter()
                                    .any(|v| chains.iter().any(|c| c[1..c.len() - 1].contains(v)))
                                && !crate::boundary::sides(**t).into_iter().any(on_a_chain)
                        })
                        .map(|&t| (i, t))
                })
                .expect("a triangle at the ring's end off its chains");
            mesh.patches[patch].triangles.push(t);
            let _ = joined(&body, mesh, shared_below, Eps::at(Tol::witness()));
        }

        /// **At rest the same tie's chains are one chain bitwise, and a
        /// triangle on the other edge's point is the mesher's bug.**
        #[test]
        #[should_panic(expected = "after the join split every side two patches had inside")]
        fn a_tie_whose_chains_are_bitwise_one_panics() {
            let (body, mesh, chains, face, shared_below) =
                keel_ring(&topo::test_support::meeting::Pose::rest());
            let at = |i: u32| mesh.positions[i as usize];
            assert_eq!(
                (at(chains[0][1]) - at(chains[1][1])).norm(),
                0.0,
                "the chains' middle points coincide"
            );
            let _ = joined(
                &body,
                crossed(mesh, &chains, face, true),
                shared_below,
                Eps::at(Tol::witness()),
            );
        }

        /// **A body's own patches join; with one face's triangles copied
        /// into another patch, the join panics.** The cube's mesh as
        /// `tessellate` makes it, its patches handed to the join with a second
        /// copy of the first face's triangles in the second face's patch: each
        /// side of those triangles is then a side of more than two triangles,
        /// which no split left and no lane makes.
        #[test]
        #[should_panic(expected = "after the join split every side two patches had inside")]
        fn a_mesh_whose_patches_overuse_a_side_does_not_join() {
            let tol = geom_core::Tol::witness();
            let body = sweep::test_support::finished(
                "the cube",
                sweep::test_support::cube::<f64>(1.0, tol),
                tol,
            );
            let mesh = crate::tessellate(&body, 0.1, tol).expect("the cube meshes");
            let shared_below = 1 + mesh
                .boundaries
                .iter()
                .flat_map(|b| b.points.iter().copied())
                .max()
                .expect("the cube has edges");
            let mut overused = mesh.clone();
            let copy = overused.patches[0].triangles.clone();
            overused.patches[1].triangles.extend(copy);
            let joined_own =
                joined(&body, mesh, shared_below, Eps::at(tol)).expect("the cube's patches join");
            assert!(
                !joined_own.patches.is_empty(),
                "the cube's own patches join"
            );
            let _ = joined(&body, overused, shared_below, Eps::at(tol));
        }
    }

    /// **A face whose reading of the division moved is touched, though no
    /// chord of it did** (`touched`'s second loop): the one-rim cell's
    /// division with the points beside its rims' ends declined, against the
    /// same chord pass, touches every face of the run; and a face that
    /// declined is touched where nothing it reads moved.
    ///
    /// *Breaks if* `touched` reads the chords alone, or leaves out a face
    /// whose first answer placed no patch (the fold then meets a decline).
    #[test]
    fn a_face_whose_division_moved_is_touched_though_no_chord_did() {
        use std::f64::consts::FRAC_PI_4;
        let body =
            crate::division::tests::torus_less(0.1, (FRAC_PI_4 - 0.0127 * FRAC_PI_4).cos(), -2.0);
        let plain =
            crate::division::tests::declining(&body, 1e9, &crate::division::Declined::new());
        let run: Vec<topo::FaceKey> = body
            .faces()
            .map(|(fk, _)| fk)
            .filter(|&fk| plain.face(fk).is_some())
            .collect();
        let root = *run.iter().min().expect("a run");
        let declined: crate::division::Declined = [1, 7]
            .into_iter()
            .map(|k| crate::division::DivisionPoint { run: root, n: 8, k })
            .collect();
        let moved = crate::division::tests::declining(&body, 1e9, &declined);
        let mut positions = Vec::new();
        let mut vids = std::collections::HashMap::new();
        for (vk, p) in body.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = crate::nurbs_cert::FaceBounds::new();
        let routes = super::Routes::witness(&body);
        let (chords, _) = crate::chords::tests::witness_chords(
            &body,
            1e9,
            &routes,
            &vids,
            &mut positions,
            &mut bounds,
        )
        .unwrap();
        let none = std::collections::BTreeSet::new();
        let touched = super::touched(&body, &chords, &chords, &plain, &moved, &none).unwrap();
        for fk in &run {
            assert!(touched.contains(fk), "{fk:?}: its division moved");
        }
        // And a face that declined is touched though its points all stood
        // again and nothing it reads moved.
        let declining = std::collections::BTreeSet::from([root]);
        let still = super::touched(&body, &chords, &chords, &plain, &plain, &declining).unwrap();
        assert_eq!(still, declining, "the declining face, and no other");
    }

    std::thread_local! {
        /// How many readings `tessellate` has made of a body on this
        /// thread (`read_once`), for the rows that count them.
        pub(crate) static READINGS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
    }

    use core::f64::consts::PI;
    use geom_core::{Point2, Tol};
    use profile::RawLoop as _;

    /// A shaft of `bands` unit-radius bands, each a unit high, between
    /// bands of radius 1.5, revolved about `y`.
    fn grooved(bands: usize) -> topo::AtRestBody<f64> {
        let mut pts = vec![Point2::new(0.0, 0.0)];
        let mut y = 0.0;
        for i in 0..bands {
            pts.push(Point2::new(1.0, y));
            pts.push(Point2::new(1.0, y + 1.0));
            y += 1.0;
            if i + 1 < bands {
                pts.push(Point2::new(1.5, y));
                pts.push(Point2::new(1.5, y + 1.0));
                y += 1.0;
            }
        }
        pts.push(Point2::new(0.0, y));
        let tol = Tol::witness();
        let profile = profile::Profile::new(
            profile::SketchPlane::xy(),
            vec![profile::ProfileLoop::polygon(pts)],
        )
        .validate(tol)
        .unwrap();
        let axis = sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: geom_core::Vec2::new(0.0, 1.0),
        };
        sweep::revolve(&profile, axis, sweep::Revolution::Full, tol)
            .unwrap()
            .body
    }

    /// **Every face the certificate reads over δ is raised in one second
    /// reading**: a shaft of four unit-radius bands at δ = 1 − cos(π/11),
    /// each band's eleven-chord rims landing its worst triangle on δ in
    /// the last bit, is read twice, and each band is walked on twelve
    /// chords (two triangles each); at δ = 1 − cos(π/31), whose rims the
    /// certificate reads within δ, once. Nothing is timed: the readings
    /// are counted.
    ///
    /// *Breaks if* a reading raises one face, not every face over δ
    /// (the bands then take a reading each), or if the re-read goes (the
    /// shaft refuses).
    #[test]
    fn a_body_with_several_tied_faces_is_read_twice() {
        let read = |n: f64| {
            let d = 1.0 - (PI / n).cos();
            let body = grooved(4);
            READINGS.with(|r| r.set(0));
            let mesh = crate::tessellate(&body, d, Tol::witness())
                .unwrap_or_else(|e| panic!("n {n}: four bands mesh: {e:?}"));
            let walls: Vec<usize> = mesh
                .patches
                .iter()
                .filter(|p| {
                    matches!(body.face_surface(p.face),
                        Ok(geom::Surface::Cylinder { radius, .. }) if radius.get() == 1.0)
                })
                .map(|p| p.triangles.len())
                .collect();
            (READINGS.with(core::cell::Cell::get), walls)
        };
        assert_eq!(
            read(11.0),
            (2, vec![24; 4]),
            "tied: two readings, twelve chords a band"
        );
        assert_eq!(read(31.0).0, 1, "untied: one reading");
    }
}
