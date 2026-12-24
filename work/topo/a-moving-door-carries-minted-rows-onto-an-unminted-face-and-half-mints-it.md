---
id: a-moving-door-carries-minted-rows-onto-an-unminted-face-and-half-mints-it
kind: issue
title: kef, kfmrh and ring_move can leave the destination face half-minted: carried rows on an unminted face, or dropped rows on a complete spline face
status: open
opened: 2026-09-30
priority: P3
cost: M
design: true
---

Found by `loop-reparenting-doors-drop-rows-they-could-now-re-mint-under-decide`
(branch `topo/reparent-remint`, PR 3531), whose measurement it is.

That unit made the doors that move a loop or run onto a face owe the
destination a re-mint when the moved rows do not stand there and the
destination was complete (`Body::plan_moved_rows`,
`crates/topo/src/euler_ring.rs`): the `_minting` twins run it through
the site mint, and the keys-only doors refuse `KeysOnly`. The site mint reads the destination
as found (`StoredRows::remints`), so a destination that stored NO row
is left as found: the minting pass owns it. But where the moved rows
DO stand — one chart, every moved half carrying a row — the door
carries them, and a destination that stored none of its own is then
half-minted: rows on the moved loop, none on its own. A rowless loop
carried onto a half-minted face does the same.

**Measured** (probes on every moving door, not committed): topo's
suite, four calls —
`euler_site_pcurve_rows::kef_merging_a_complete_face_into_an_unminted_one_leaves_it_half_minted`
(`kef`, which pins the state as documented), and three in
`loop_reparenting_pcurve_rows::ring_move_and_mfkrh_carry_every_row_across_one_payload`
(`kfmrh` twice and `ring_move`, on spline charts). Sweep's `ci` profile:
none at that PR's head.

`PcurveMintError::MissingCache`'s docs list the state among the doors
that can still produce it.

**The fork.** Either the door drops the carried rows when the
destination stored none (the face leaves unminted, as a chart change
leaves it, at the price of rows that were right), or it mints the
whole destination through the site mint, reading "minted" off the face
as the door leaves it rather than as found — a face storing a row after
the door is a minted face — which mints loops no mint ran over. The
site mint's own rule ("a face storing no row was never minted, is the
minting pass's, and stays rowless") reads the face as found.

- 2026-11-02 — moved from RESTATE to TOPO by `git mv` when RESTATE merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and RESTATE had fallen far under it).

## Merged from `a-moving-door-leaves-a-complete-spline-destination-half-minted` (2026-12-24)

Found by `loop-reparenting-doors-drop-rows-they-could-now-re-mint-under-decide`
(branch `topo/reparent-remint`, PR 3531), which built it this way on
its brief.

Ev's ruling on PR 2527 (recorded in
`half-edge-minting-euler-ops-leave-a-minted-curved-face-incomplete`,
`## Ruled`) makes a half-minted face a state no door can produce, with
"a typed refusal at the fitted frontier". `mev`, `mef` and `mekr` hold
that: on a complete SPLINE face they refuse `PcurveMint { SplineChart }`
before mutating (`pcurves::site_rows`). The doors that move a loop or
run onto an existing face (`kfmrh`, `ring_move`, `kef` and their
`_minting` twins) do not: on a complete spline destination whose moved
rows do not stand, they drop the moved rows and leave the destination
half-minted (`SiteFace::moved`, `site_rows`' spline arm), because the
item's shape said "a spline destination keeps the drop". The doors
that MAKE the face a loop or run lands on are not in this class: that
face stores no row of its own, so dropping the moved rows leaves it
unminted, not half-minted. `mfkrh`'s new face is bounded by the
promoted ring alone (`mfkrh_plug_drops_the_promoted_rings_rows` reads
`(0, 4)` on the placeholder chart); `mef` carving
the sheet's minted lower panel with its new face on a NURBS patch
leaves that face `(0, 4)` and the panel `(4, 0)` (measured by
execution at this item's fix pass, not committed).
The reason given at the site: the doors that move a loop are the ones
that fuse and merge bodies arriving minted, which have no "move before
minting" to take as a refusal's recourse.

**Measured** (probes on every moving door, not committed): no moving
door reaches a complete spline destination in sweep's `ci` profile;
in topo's suite only the rows that pin it
(`loop_reparenting_pcurve_rows::a_spline_destination_keeps_the_drop`,
the deep-copied `…_across_one_payload` rows).

**The fork.** Refuse typed, as `mev` does (one answer at the fitted
frontier; the move fails on a cached spline face); clear the
destination (unminted, a legal state, and silent to tier 3); or keep
the drop (today: half-minted and loud, contrary to the ruling's
reading). `SCALAR`'s note on the ruling's item — a derivation door
taking `Option<FittedLane<T>>` under `Decide` — is a fourth: the doors
that hold the fitted lane could derive the rows.

- 2026-11-02 — moved from RESTATE to TOPO by `git mv` when RESTATE merged into TOPO, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and RESTATE had fallen far under it).
