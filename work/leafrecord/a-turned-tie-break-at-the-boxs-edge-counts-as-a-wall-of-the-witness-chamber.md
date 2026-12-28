---
id: a-turned-tie-break-at-the-boxs-edge-counts-as-a-wall-of-the-witness-chamber
kind: issue
title: The drive's containment counts a boundary leaf whose only turned decision is a tie-break, so it calls the tail off the branch where the part is the witness's
status: open
opened: 2026-12-26
priority: P2
cost: M
---


**The site.** `crates/editor-core/src/drive.rs`, `contained` (about line
2732): containment holds when every leaf at the box's edge is refused
`FlipCrossing` with a turn that both runs answered. `difference` (about line
2443) names any decision whose sign differs from the witness's as such a turn,
whatever the sign chooses. So a decision that picks between two routes to one
shape makes a wall, where the shape on the other side is the witness's.

**By reading, not driven** (CURVE's azimuth lane, on the review of PR 11465,
2026-12-26). The case that raised it is
`geom::AzimuthCut::Chart`, which of two formulas equal modulo a turn reads a
chart's angle, and which `docs/predicate-dimension-audit.md` calls
verdict-neutral. It is logged as `Role::Choice`. A witness in band of the cut
says `Zero`, and a leaf wholly past the band says a side: a turn. Since PR 11465
a witness exactly on the axis says `Zero` too, where it said nothing and such a
leaf was `Parted`, so one more witness reaches this.

**What is false, and what is not.** The columns of the accounting are
unmoved: the leaf is refused either way, and its mass and the tail are both
unresolved. The witness's chamber taken as "the same record throughout" does
lie in the box, so a larger box would indeed only move mass from the tail to
the refused. What does not follow is what E2 (`docs/ERROR-DESIGN.md`) and the
driver's doc draw from it, that all the tail is *off the branch*: part of it may
build the witness's own part. Nothing is certified on it, so it is P2; a
reader that priced the tail as a different part would make it P0.

**Where it meets a row on file.**
`a-lane-choice-is-logged-as-a-choice-so-a-turned-one-refuses-a-leaf-the-general-lane-serves`
(ATTEMPTS) counted 318 named flips that move only coordinates, and owes each
site a reading: re-posed, off the log, or a role that the comparison does not
read. That cures this too, site by site. `AzimuthCut::Chart` belongs on its list.
`containment-reads-a-flip-crossing-that-names-nothing-as-proof` (closed) left
this question open.

**First step**: a drive whose nominal lies on a chart's cut, with one leaf at
the box's edge off it, asserting what `containment` says; then either the
sites' cure or a containment that counts only a turn that changes the part.
