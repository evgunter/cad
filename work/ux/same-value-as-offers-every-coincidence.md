---
id: same-value-as-offers-every-coincidence
kind: issue
title: the same-value-as offer lists every slot that happens to hold the typed number, zero included
status: closed
opened: 2026-12-11
priority: P2
cost: E
closed: 2026-12-14
pr: 9033
branch: ux/editing
---

## Finding

Driven: extrude distance `0` offers "loop 0 step 0 · centre x of
Profile 1" and "centre y of Profile 1"; revolve origin x `0` offers five
rows. Zero and round numbers are coincidences, and the list pushes the
inspector down ~100 px (another reflow under the pointer). Site:
`crates/viewer/src/pane/properties.rs:1340–1390` (`offer_ui`). Wanted:
no offer for 0 (and probably for values that are not distinctive), and a
collapsed offer that does not move the rows.
