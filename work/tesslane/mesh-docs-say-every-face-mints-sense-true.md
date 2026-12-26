---
id: mesh-docs-say-every-face-mints-sense-true
kind: issue
title: mesh's pole-band sense read is documented as the identity because 'every face this build mints has sense: true', which no longer holds
status: closed
opened: 2026-09-29
priority: P3
cost: E
closed: 2026-12-10
---

## Finding

`crates/mesh/src/lib.rs` (module docs, ~:131) and
`crates/mesh/src/walk.rs` (module docs, ~:128) say the crate's one
sense read, the pole-to-pole band's azimuth disambiguation, is the
identity today because "every face this build mints has `sense:
true`". That has not held since M5 S11: extrude states `false` on a
concave arc wall, and revolve on its inward walls, including a
concave sphere band (`crates/sweep/tests/m5_s11_concave_sense.rs`).
Since PR 3467 every construction states or derives the bit through
`FaceSurface` (D1), and `false` is common.

**What would close it.** Say what the read does on a `false` face and
which row reaches it, or show no `false` face reaches the pole-band
arm; then drop the "bitwise inert today" claim either way.

Found by PR 3467's fix pass (TOPO), sweeping for present-tense prose
that states a default `sense`.

## Moved to TESSWORD (tessellation refusal words, mesh docs and contract hygiene) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

Moved from TESSWORD to TESSLIE on 2026-11-20, by `git mv`, when TESSWORD merged into TESSLIE: TESSWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TESSLIE carries.

## Closed (2026-12-10)

Both halves of the finding are gone from the tree. PR 6944 (`tesslane/winding-rule`, commit `34ca0f1b39`) took the claim out of `crates/mesh/src/lib.rs`' module docs. The band's azimuth read in `walk.rs` then folded the bit through `OutwardNormal::from_chart` instead of assuming it `true`. PR 8613 then retired that read with the rest of the curved lane: `band_columns` and `walk::loop_polygon`. What was left of `walk.rs` became `mesh::boundary`, which reads no sense.

What I checked to conclude that nothing inherited the claim:
- No "this build mints", "bitwise inert" or "every face … `sense: true`" sentence remains in `crates/` or `docs/`.
- Every sense read left in `crates/mesh/src` takes `Face::sense` as stored and assumes no default. They are `trimmed::trim_orientation` (`PolygonOrientation::of_face(sense)`), `AnalyticRow::folded` (through `validate::folded`), `join.rs`' split read and the memo key's `sense` field.
- `lib.rs`' "Orientation, seams, poles" section names each of those reads and what a `false` face does there.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
