---
id: the-plane-wall-chord-reads-a-held-plane-cone-pair-at-its-own-reach
kind: issue
title: The plane wall lane's chord (chord_join::section_case from bool_planar_chord_spec) reads a held plane × cone pair again at the chord's own reach, not the held value
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`, item `the-plane-cone-value-reads-a-virtual-apex-pair-over-the-region-not-the-face`), as one of the other readings of a held pair inside the Boolean that `[ev]` PR 10628's designers named.

## What

The section table now reads plane × cone over the region the pair's own faces can share, and the join's germs inside both faces ride its carried components. A germ the join hands to the plane wall lane (a germ along an edge of one solid, `SectionPick::Only`) still has its planar chord read by `chord_join::bool_planar_chord_spec` (`crates/topo/src/chord_join.rs:3191`) through `section_case` (`chord_join.rs:1907`), which reads `geom_brep::plane_cone_section` again at the chord's own reach (`section_reach`, `chord_join.rs:1279`: `cover::cone_face_reach` levered from the chord's base vertex). That is a second reading of a pair the table holds: on most poses it agrees in kind, but its lever and pivot are the chord's, so a pose in band at one reach can be decided at the other, and `section_case` mints `Straight([l1, l2])` from its own reading.

## Done when

The plane wall lane's chord of a held plane × cone pair reads the held value (its components, or its refusal by name), and `section_case`'s own plane × cone reading is left only for the split lane, which holds no table.
