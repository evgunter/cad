---
id: a-slab-turned-at-the-bands-edge-finds-no-refusal-at-its-finish-since-pr-11827
kind: issue
title: A thin slab extruded turned at the band's edge finds no refusal on its walls at its finish at 1e-6, since PR 11827
status: open
opened: 2026-12-28
priority: P2
cost: E
---


## What

`a_thin_slabs_end_face_is_read_whole::a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish` (`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`, slow set), at ε 1e-6: the slab extruded turned at the band's edge now extrudes and its finish finds nothing (`[]`), where the row wants a refusal on its walls, or the extrude door's own refusal at a rounding under the band.

Since BOXFINISH's PR 11827 (`c33d1b0b3c2`, "A bound is read at its number"; green at `fa41d1ce43d` just before it; bisected from the 12-27 nightly's `654cfd53fa`). Bisected locally by GREEN lane B. The PR does not mention the row, so it is not re-blessed; the row is pinned at main's reading at 1e-6 (GREEN lane B, round 13).

## What would close it

A slab whose end stands at the band's edge has a face that may or may not be there at a member; a finish that finds nothing on its walls may be reading it as certainly there. Either the finish refuses again, or the row is shown to ask too much and states the new reading with PR 11827's reason.
