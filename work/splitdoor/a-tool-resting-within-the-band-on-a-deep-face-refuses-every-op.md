---
id: a-tool-resting-within-the-band-on-a-deep-face-refuses-every-op
kind: issue
title: A tool resting within a quarter ε on a face a hundred deep, cornered on a mid-side vertex, refuses every op on the corner's coincidence reading, where the face-pair door rightly reads the two faces apart
status: open
opened: 2026-12-01
priority: P2
cost: M
---


Found by the second review of PR 7931 (ONEROUND's `a-whole-face-verdict-is-minted-only-from-the-face`), its NOTE-4, on that unit's boolean worked case; base and head read alike. Pinned by `crates/topo/tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs`, whose five refusal assertions a repair turns red.

A slab's top face (`z = 1`) is 2 wide and 100 deep, with a vertex in the middle of its side (the side bent in 1/100 there, so the top's corner is cut at a divider). A tool, half a unit square in footprint, stands cornered on that vertex, its bottom face tilted `±0.5ε` per unit of depth off the slab's top. The tool's bottom lies within `0.25ε` of the slab's top over its whole footprint: the tool rests on the slab, and the pose has an answer.

The face-pair door reads the two faces apart, rightly at its lever: the slab's far side stands `50ε` off the tool's plane. So the glue door glues nothing, every op meets the pair at the corner, where it reads flat, and each of `slab ∪ tool`, `tool ∪ slab`, `slab ∩ tool`, `slab ∖ tool`, `tool ∖ slab` refuses `Escalated { Coincidence(CornerBound | CornerCrossing, Moot) }`.

The two readings are each right over what it read; nothing reads the pair over the region where both faces run (the tool's footprint), which is where the coincidence is used. The same gap, seen from the definite sign's side, is `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`; the verdict's region is item 1 of `work/oneround/a-one-carrier-verdict-holds-what-it-read-and-actors-take-a-use-checked-by-keys.md`.

**Builds under the one-record rule (2026-12-05, `oneround/one-record-rule`, stage 1 of `one-record-per-set-of-faces-is-built`).** The glue door now reads each face against the other's record over that face alone (`[topo.one-record.kept]`). The tool's bottom reads Zero against the slab's record; the slab's top reads apart from the tool's. So the slab's record holds the pair in every order, and all five ops of `a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat` build on it, tier 3 green; that row is re-baselined to assert it. The rule reaches the base when PR 7926's branch lands in main. Whether this row closes then, or keeps a residue, is for its owner to say.
