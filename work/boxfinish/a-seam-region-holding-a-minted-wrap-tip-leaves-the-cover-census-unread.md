---
id: a-seam-region-holding-a-minted-wrap-tip-leaves-the-cover-census-unread
kind: issue
title: check 6's cover census leaves a sphere's seam region unread where a face holds a wrap tip import minted: an over-cover there is never named
status: closed
opened: 2026-11-25
closed: 2026-12-26
pr: 11279
priority: P2
cost: M
branch: boxfinish/a-seam-region-reads-its-members-as-chart-images
---


Found by the dual review of `lathe/import-wrap-tip` (PR 7774, R1's M2).
Read there.

## What

Import reaches a sphere's pole that lies inside a face by one wrap
edge, walked out and back (DESIGN `[topology]`'s seam clause). A sphere
covered by several faces, each holding a pole, is then a seam region
whose faces each carry a wrap tip. `crates/topo/src/validate.rs`,
`seam_region`, leaves such a region unread. Its boundary cycles pass a
vertex twice (`pinched`), or its loops do not flatten. So check 6's
cover census (`SeamRegionOvercovered`, `SeamRegionCoverUnresolved`)
cannot fire there, under any sense bits.

Witnesses: `crates/step-import/tests/fixtures/seam-region/side_cut_equator_split.step`
and `side_cut_meridian_split.step`. With every sphere face flipped,
main's two-half form read the region `SeamRegionOvercovered { times: 4 }`.
On the one-band stack's import the census names nothing.

No wrong body ships. Each flipped face is still named
`CurvedSenseInverted`, and by the pole its complement holds
(`ChartSingularityNotAVertex`). Each flipped wrap-tip face also reports
`Pcurve { LoopNotClosed }`. So the census is the reader that goes blind,
not the gate.

The row that goes red the day this closes is
`crates/step-import/tests/poles_inside_a_seam_region.rs`,
`the_cover_census_reads_a_seam_region_holding_a_wrap_tip`, which is
pinned red (`test_utils::pinned_red`) at every ε.

Kin: `a-pinched-seam-region-has-no-witness.md`, whose premise ("no body
reaches that branch") these files now break if the region reads as
pinched.

## What would close it

`seam_region` reads a region whose boundary walks a wrap edge out and
back. Read as tier 3's surface boundary does: the wrap edges dropped,
each tip kept as the datum of the face's side. Then the cover census
counts it, and the pinned row passes and has its pin removed.

## Seam note: the witness moves to the meridian file (STRUT U2, PR 7941, 2026-12-02)

Import now ends with `merge_coplanar_faces` (Ev's PR 7891 ruling 1). It glues `side_cut_equator_split.step`'s two sphere halves into one face, recorded as `MergedFaces`. That region is claimed once when flipped and has no over-cover to read. The pinned-red row `poles_inside_a_seam_region::the_cover_census_reads_a_seam_region_holding_a_wrap_tip` now stops on `side_cut_meridian_split.step`, whose three faces the merge leaves standing. Its census reads no over-cover either (measured on the PR branch), so the defect keeps a witness.

## Merged from `a-seam-region-holding-a-wrap-tip-is-never-read` (2026-12-24)

Where the read stops: `topo::props::read_seam_regions` parses each member's whole loop with `geom_brep::props::seam_loops`; `sphere_loop` reads the turn at the tip as a cusp (`props_sphere_loop_cusp`), and the region keeps `loops: None`. So the region's side (`sphere_region_material_sign`) goes unread as well as its cover (`sphere_region_cover`).

What a fix owes besides: read a member's loop as its chart image, and keep the tips it drops as points the region holds, the datum the face reader already takes, so that the "pole on an interior edge" arm sees a held pole through the datum and not through the spur's arc.

2026-12-24 (tracker clean-up): P1 to P2. No wrong body ships: each flipped face is still refused under its own name, by the body's own account above, so this is one reader blind behind others and not architecture that entrenches. Priced M.

## It costs time too (BOXFINISH, 2026-12-25)

A die with pips has such regions. Before the read refuses, the symbolic tier tries to prove that the wrap edge lies on
itself (`SphereFaceRead::LoopCusp`, four asks, none proven). By one measurement that is about 3.2 s of the 3.9 s that one
leaf of the die takes over a box. BOXFINISH takes the row from MEASUREDOOR, which has no orchestrator.

## Closed

`topo::props::seam_region` reads each member's loop as its chart image.
The pinned row passes at every ε, and its pin is gone.

**The tips are not kept**, which "what a fix owes besides" above asked for.
Nobody would read them: check 6 asks the region's side only for a member
whose own loops encode none, and the face that holds a tip puts that pole
off every other member's loop, so each of those encodes a side alone.
`geom_brep::props::sphere_region_material_sign` says so.

It cost time too, which is how it was found again. Over a box the spur's
turn is a zero that no attempt of the symbolic tier proves, so the whole
retry ladder ran on it: 3.2 s of the 3.9 s that a leaf of `die_pips` takes
(release).
