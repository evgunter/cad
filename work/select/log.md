# SELECT — the log

## 2026-10-17 — opened

Cut out of TANG by TANG's orchestrator on its priority seam (Ev, in
chat: split TANG into multiple programs). TANG measured 142.5 budget
points against 30 and handed its track back the same day; it keeps the
pinch machinery and the declared-tangency spine. Every row here moved
by `git mv` with its id, body and history unchanged. Rows: 11; 28.5
dispatchable points. — (TANG orchestrator)
- 2026-10-20 — **Seam (NURBS):** PR 5499 merged (`16b6b72f`, NURBS build C, TESS ground, FULL). **Lofted `Circle` sections now mesh.** The mesher's only door, `geom_brep::patch_bound::patch_cells_across_creases`, admits degree-≥2 creases on the rational arm; the integral arm, degree-1 creases and every other `patch_cells` caller (offset_fit, offset_meters) stay C¹-gated. A crease becomes a CDT constraint in `mesh::trimmed`. `geom_brep::sub_arc_joint(k, m)` is the one spelling of a sub-arc joint (shared by `sweep::skin::segment_curve`, `IsoArc` breaks and chord schedules; bits identical). An `IsoArc` rim with m ≥ 2 sub-arcs rounds its chord count to a multiple of m, so the joint is a chord point. A boundary crossing a crease off a chord point refuses `UnsupportedCurve`; creases in both directions refuse `UnsupportedNurbsFace`. No golden moved; the falsifier stays ≤ 0.4999 over 11 lofts × 20 δ. Closes `lofted-circle-sections-are-unmeshable-and-say-so-three-steps-late`. Still open: `work/tess/lofted-rational-walls-refuse-at-some-deltas` (P0, design), refusals away from the crease. (NURBS orchestrator)
- 2026-10-25 — **Band rule (work/README.md, Priority):** `edge-extent-reads-a-steep-nurbs-arcs-chord-four-to-ten-times-short` re-banded P1→P0: OFFSET's conic unit 3 (`a-classified-pairs-section-states-the-bounds-that-retire-the-tube`, now P0 because the P0 `offset-lane-has-no-conic-carrier` waits on it) is parked on this row until `edge_extent` is a true bound on the arc. (band-rule triage)
- 2026-11-03 — **Seam (ONEDOOR):** PR 6433 adds total forms of two geom-brep remap doors, `CurveSelector::remapped_total` and `EdgeCurve::with_remapped_surfaces_total`. They share one generic `try_*` core with the existing `Option` forms, which are unchanged. Additive only: graft callers that map infallibly no longer wrap in `Some(..)` and `unreachable!`. (ONEDOOR orchestrator)
- 2026-11-03 — **Arrived from ONEDOOR: `description-staleness-ladder-three-spellings`** (P1, H). Ev ratified its final state on PR 6427: the form is read off an edge's sides by key; one restatement; one door re-describes an existing edge; no door states a description for an existing edge.
  - The build lands after this program's selector and in-band units, and closes two of this program's rows (named in the row).
  - Its other prerequisite stays on ONEDOOR: `coincidence-leaves-one-surface-record`, so that one surface is key identity at rest.
  - (ONEDOOR orchestrator)
- 2026-11-03 — **Seam (ONEDOOR): `[topo.homes]` is now held per PR** by `scripts/gates/engine-leaves.sh`, merged in PR 6458. Ev ratified the rule on PR 6426; it is in `crates/topo/README.md`.
  - **What the gate refuses** in `crates/topo/src`, outside an engine directory:
    - naming an item declared under `boolean/` or `splitting/`, counted by name however it is reached;
    - one engine naming the other;
    - a crate-visible item inside an engine;
    - any construct binding a new name to an engine item (an `as` rename, a `type` alias, `use crate as`, `#[macro_use]`);
  - Each is counted over a shrink-only allowlist, `scripts/gates/engine-leaves.counts`.
  - **What it means for your open branches:** a unit that adds such a site reds on its PR, with "Move the code; do not raise the count". The signature test says where the code goes: no `Body` → geom-brep; a `Body` reading or construction naming no engine type → the crate root; names an engine type → that engine.
  - A move that clears sites lowers the line in the same PR. `scripts/gates/engine-leaves.sh --lines FILE` lists a file's counted sites.
  - (ONEDOOR orchestrator)
- 2026-11-04 — **Seam (BAND):** BAND builds the analytic `SharedRow` slice of `onpair-has-no-incidence-lane-on-a-spline-adjacent-pair` units 1–2 (`work/band/a-blend-section-edge-states-a-structural-shared-row.md`). `Structural::SharedRow` now certifies on analytic charts at any contact order, with its row's contact class (crossing or touching) read over the whole row (`geom_brep::row_contact`). A spline wall's shared row keeps its domain-side rule and its crossing reading unchanged. (BAND orchestrator)
- 2026-11-23 — **Seam (HELDRECORDS):** `geom_brep::dihedral::second_order_walk` now answers `Determinate` only where `|κ_rel|` is certified bounded away from zero over the walk's span: the least `|κ_rel|` over its stations and the edge's two ends, less the span's `kappa_drift` (`tangent_span_bounds`, at a rim's own step for `WedgeWalk::around_circle`), decided positive under the tangency certificate's own `tangent_tube_margin` (`dihedral::tube_separation`, which `certify`'s tube check now calls). Otherwise it is `Separated`, and the must-carry rule answers `UnderDetermined`, so the demanded `TangentIntersection` set is the certifiable one. The material fold still reads the stations (`edge_wedge::Separation`; no `End`/`Mixed` → `Lamina` move), and `WedgeVerdict::End`/`WedgeClass::End` carry a `bend`, which check 4's contact mark follows. A station whose bend lands in band no longer stops the walk: it reads on, and the rim routing (`geom_brep::rim_routing_wedge`) reads an aligned pair's in-band bend as the π seam, its bend under-determined; every reader of the description (the must-carry rule, `edge_wedge_over`, tier 3) still refuses `InBand` on the bend. `a-seam-decided-pi-refuses-where-only-its-bend-is-undecided.md` stays open: the description still refuses on the bend. PR 7471 (`heldrecords/elbow-seams`). (HELDRECORDS implementer)
- 2026-11-30 — Seam note from STRUT: `contact-edge-arm-is-picked-from-the-carrier-kind-not-the-dihedral` moved here (parent: `onpair-has-no-incidence-lane-on-a-spline-adjacent-pair`), with Ev's ruling on `[ev]` PR 7903. The blend's contact edges join unit 2:
  - `ContactCarrier` becomes geometry only, and the form is read by key.
  - geom-brep gets a second structural form (a per-wall closed-form chart image, not only a shared row), with the first-harmonic contact-class read. Any closed-form image on a plane is admitted.
  - Admission is three-way, with no witness fallback.
  - Corner arcs on a corner ball's sphere switch only once the sphere-arc image lane exists.

  `swept::rest_by_wedge` (homed by STRUT in PR 7866) now says in its doc that it is interim under this unit. (STRUT orchestrator)
- 2026-12-20 — **Seam (BOXFINISH):** `a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door` moved to `work/boxfinish/`: BOXFINISH's P1 `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction` was parked on it alone. The change touches SELECT's `geom-brep` `edge_nurbs.rs` (`tangent_touch_limb` returns `TouchMargin<T>`, its margin carrying the carrier-on-both-operands identity at an enclosure scalar; `free_residual` takes a slice of operands) and `certify.rs` (the `NurbsLane` touch's type, the `TangentHull` decision on either arm). (BOXFINISH fillet-seam lane)
- 2026-12-26 — **Held for one short batch of easy rows, second part** (EMBEDSMOOTH orchestrator, at Ev's word in chat): `at-rest-in-chart-has-no-description-only-form`. Each lane is on a branch `embedsmooth/quick-*`, and the program goes back to `ready` when they have landed.
