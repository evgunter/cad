---
id: the-plane-wall-chord-reads-a-held-plane-cone-pair-at-its-own-reach
kind: issue
title: chord_join's readings of a held plane × cone pair inside the Boolean (the plane wall lane's chord, the vertex fan at a cone's apex, the pierce germ at an apex) read the pair again at a face's own reach, not the held value
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`, item `the-plane-cone-value-reads-a-virtual-apex-pair-over-the-region-not-the-face`), as one of the other readings of a held pair inside the Boolean that `[ev]` PR 10628's designers named. Widened 2026-12-27 in the unit's review fix pass (PR 11236) with two more readings its reviewers found, which go through the same `chord_join` doors.

## What

The section table now reads plane × cone over the region the pair's own faces can share, and the join's germs inside both faces ride its carried components. Three readers inside the Boolean still read the pair again through `chord_join`, each at the cone face's own reach (`section_reach`, `crates/topo/src/chord_join.rs:1337`: `cover::cone_region_reach`, `crates/topo/src/cover.rs:1417`, over the face's cover, read from a vertex of the face):

1. **The plane wall lane's chord.** A germ the join hands to the plane wall lane (a germ along an edge of one solid, `SectionPick::Only`) has its planar chord read by `chord_join::bool_planar_chord_spec` (`chord_join.rs:3714`) through `section_case` (`chord_join.rs:2144`), which reads `geom_brep::plane_cone_section` again, from the chord's base vertex, and mints `Straight([l1, l2])` from its own reading.
2. **The vertex fan at a cone's apex.** `boolean/fan.rs` `plane_fan` (`fan.rs:480`) reads the plane through a cone face's apex against the cone through `chord_join::cone_apex_plane_section` (`chord_join.rs:3296`, called at `fan.rs:499`), from the apex vertex.
3. **The pierce germ at an apex.** `boolean/vtxfac.rs` `pierce_apex_germ` (`vtxfac.rs:4486`) picks its ruling through `chord_join::apex_section_ruling` (`chord_join.rs:3386`, called at `vtxfac.rs:4504`), which reads `wall_section` (`chord_join.rs:3341`) from the apex vertex.

Each is a second reading of a pair the table holds: on most poses it agrees in kind, but its lever and pivot are the face's own, so a pose in band at one reach can be decided at the other. The fan and the pierce germ run only where a face holds the apex (the apex is a vertex of it), so no virtual apex is read there; the defect is the second reading itself.

## Done when

Each of the three reads the held value of a held plane × cone pair (its components, or its refusal by name), and `chord_join`'s own plane × cone reading is left only for the split lane, which holds no table.
