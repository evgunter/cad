---
id: a-folds-arm-near-its-points-is-weighed-on-the-record-by-a-member-and-not-by-its-box
kind: issue
title: A wedge's fold arm is weighed against its points on the record, so a box that cannot tell them apart parts from its member with nothing open
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [a-touch-decided-by-its-identity-leaves-another-record-than-one-decided-by-its-bound, an-eight-fillet-blocks-validate-costs-a-quarter-more-for-cover-reads-its-wedges-never-ask]
---

**By reading, no document seen.** `ReachBounds::above`
(`crates/geom-brep/src/reach.rs`) decides `ReachRead::FoldBinds`, whether a fold's
curvature arm is short of the points' reach, to know if it can do without a cover.
Its verdict goes on the record and its escalation does not. So where the arm and
the points' reach are within a box's width of each other, a member records
`FoldBinds` and the box records nothing, with nothing left open. The drive
(`resolve::vdiff`) then calls the leaf `Parted`, and does not split it.

A touch of a contact is one question and leaves the weighing off its record
(`contact.rs` `touch`). The other readings levered at a folded reach do not: a
wedge's `sin θ` and a tangent joint's second order (`dihedral.rs`). A fillet
whose radius is near the reach of its walls' points, over a box on that radius,
is where to look.

**What does not cure it as it stands.** Without the weighing, every Zero reads a
cover. Of an eight-fillet block's 392 wedge Zeros, 196 have an arm that binds and
read none today. Reading at the arm first and at the cover only past it is cheap,
but then a box reads a cover where its member does not, and a cover's own verdict
(`CoverRead::HoldsPoint`) is on the record (`topo/src/cover.rs` `holds_points`
says why). A wedge's reading asked as one question, as the touch's is, leaves
both off.

**Done when** a row drives a box across the arm's crossing its points and the leaf
certifies, or a row shows that no wedge gets there.
