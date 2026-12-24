---
id: unmerged-subdivided-wall-rim-fillet-names-no-merge-recourse
kind: issue
title: blend: a rim split across two same-key wall faces refuses as junction carry-through and does not name the merge that makes it build
status: closed
opened: 2026-10-01
closed: 2026-12-24
priority: P3
cost: E
---


Found by `subdivided-rim-fillet-refuses-at-the-collinear-joint`'s fix.
Measured by `crates/sweep/tests/band_subdivided_side_walls.rs`,
`subdivided_rim_blends_as_one_band_once_merged` (its first half).

The fillet now carves a rim split by a valence-2 vertex as one band
when both links lie between the same two FACES (`Joint::admit` in
`crates/sweep/src/blend/admit.rs`). The extrude of a declared straight
continuation, unmerged, puts the two halves of each rim on two wall
faces of ONE surface key, separated by the continuation's flat strut;
the joint vertex is then valence 3 and the request refuses
`UnsupportedChain` "an open chain's links meet on different support
faces; that junction is not implemented", carrying `FILLET3_ASSEMBLY_RECOURSE`, which
names no merge. `Body::merge_coplanar_faces` first makes the same
request build at the closed form.

Two ways out: name the merge in this refusal where the two faces share
a surface key (the door would need the body, which `OpenBand::admit`
does not read today), or carve the band across the flat strut as a
run-out (split the strut at its two feet, as the ruled band splits a
cap rim). `swept-continuation-walls-reach-the-boolean-unmerged` (P0)
retires most of the reach if the sweep stops minting the split walls
(the pending one-wall-per-run ruling), so this is P3.

## Re-read (2026-10-26, tracker sweep)

The witness is gone. Extrude and revolve build one wall per run
(`crates/sweep/tests/band_subdivided_side_walls.rs`, module doc and
`extruded_continuation_builds_one_wall_and_unions_as_built`), so a
declared straight continuation no longer puts a rim's halves on two
faces of one key, and `subdivided_rim_blends_as_one_band_once_merged`
no longer exists. The refusal stands (`crates/sweep/src/blend/admit.rs:160`,
"an open chain's links meet on different support faces") and still
names no merge. `merge_coplanar_faces` is opt-in, and nothing at rest
checks maximal faces, so a body holding two same-key faces across a
strut may still reach it (an import, a hand build). The first step is
a witness that reaches the blend door this way, or a proof that none
does, after which the row closes.

- 2026-11-02 — moved from BANDRULE to BAND by `git mv` when BANDRULE merged into BAND, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and BANDRULE had fallen far under it).

## Closed (2026-12-24, tracker clean-up): moot

The blend doors take a `topo::FinishedBody` (`crates/sweep/src/blend/build.rs`), and tier 3 check 12 refuses a body at rest that holds a mergeable face pair (`crates/topo/src/validate.rs`), so no request reaches the door with a rim split across two unmerged walls of one key. A curved record cut into two faces is carved as one band (`Passage::Crossing`, `crates/sweep/src/blend/junction.rs`).
