---
id: corner-config-indeterminate-has-no-real-body-witness
kind: issue
title: blend: CornerConfig::Indeterminate has no real-body witness once a plane–plane end reads its end face before its neighbours
status: open
opened: 2026-10-06
priority: P4
cost: E
---

## Finding

`CornerConfig::Indeterminate` (a chain end whose neighbour no arm
resolves) lost its one real-body witness. The partial spool's planar
cap edges (`crates/sweep/tests/m5_pr12_refusals.rs`,
`a_planar_chain_ending_at_a_curved_neighbour_refuses_its_curved_end_face`)
end at the torus wall, and `battery::corner_at` now reads a plane–plane
end's end face before resolving its neighbours, so they refuse
`UnsupportedRunOut` (`END_FACE_CURVED`) instead. The tag is still
reachable — a curved open link ending beside an unresolvable edge, or a
turn whose unrequested third edge is tangential (two coplanar faces) —
but no fixture builds either, so the arm `corner_at` folds every
neighbour refusal into is now pinned by no body.

Close: build one of those witnesses and pin the tag through the front
door, or show the tag unreachable and retire it (a vocabulary change,
Ev's).
- 2026-11-17 — bracket step 3, cut 3 (`band/bracket-end-vocabulary`): the tag is now `UnbuiltEnd::Indeterminate`. A curved open link ending beside an unresolvable edge (the first witness shape named above) now refuses in the open-chain door's own words, `UnsupportedChain` on the link (`admit::open_link`, called from `battery::corner_at`'s neighbour arm), since no reading of that end would build it. The tag's remaining reach is a plane–plane end whose neighbour does not resolve, such as the tangential third edge of a turn.

## From VERDICT (2026-12-09)

`battery.rs::corner_at`'s `Ok(Resolved::Smooth(..)) | Err(_)` arm still
drops the neighbour's own error (its comment concedes "what is lost is
the neighbour's own margin"), so `UnbuiltEnd::Indeterminate { vertex }`
carries no outcome. Carrying one changes the shape of a `Copy + Eq`
prelude tag, which is worth deciding only once this row finds a body
that reaches it. (Was item 2 of VERDICT's `blend-payloads-outside-the-margin-family`.)

**2026-12-24 (tracker clean-up):** A missing test witness for a refusal tag, so P4.

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.

**2026-12-24.** A curved open link that ends alone at a vertex no longer
reads its neighbours at all: its end face decides it. The neighbour arm is
reached by a curved link only where a second requested edge shares the
vertex, and there it refuses in the open-chain door's words as before. The
tag's remaining reach is still a plane–plane end.
