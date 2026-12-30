---
id: the-four-dim-one-arc-walk-cannot-count-a-simple-crossing-on-a-box-edge
kind: issue
title: The ℝ⁴ one-arc walk (four.rs face_walk) cannot isolate a simple crossing that falls on an edge or corner of its box, so it refuses it as EndOnSides
status: open
opened: 2026-12-17
priority: P2
cost: M
refs: [a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three]
---


Filed by SECTTORUS (2026-12-17), from the two designers' reports on the 45° plane × torus refusal (`work/secttorus/a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three.md`, its Decision). Unmeasured; by reading.

`ssi/four.rs`'s `face_walk` isolates a root only strictly inside a face piece, as the ℝ³ walk did before that row's fix, so a simple crossing of the box's boundary on a shared edge or corner of two of its faces belongs to no piece. `Shortfall::EndOnSides` names exactly this failure ("its root may sit on their shared edge or corner, which no face's walk isolates"). The agreed rule for ℝ³ (every simple crossing of the boundary counted once wherever it falls; only a touch or an arc along the boundary refused) should hold for ℝ⁴ too, and the same walk serves the NURBS × NURBS boundary pass, whose `Corner` region carries contact-cell meaning that this row should weigh before counting a corner crossing there.

Also owed with the ℝ³ fix if that lane does not land it: `one_arc::EXIT_CUT`'s doc rests on boxes centred on the carrier; hull-plus-pad boxes over monotone spans put the exit near an edge. And `work/ssi/the-pads-rung-costs-a-one-arc-proof-over-boxes-the-arc-leaves-at-their-corners.md` should be re-measured once the ℝ³ edge rule lands, before it is designed on its own.

## Done when

A pose whose ℝ⁴ section crosses a box boundary simply on an edge counts one crossing (a row red with the rule removed), and `EndOnSides` refuses only non-simple ends.

**2026-12-20 (SECTTORUS, from PR 9541's review):** the ℝ³ walk's fix landed (a fold across an edge or corner, a grown piece across a cut, one shared `narrow`). The ℝ⁴ walk still cuts at the shared `EXIT_CUT` with neither a fold nor a grown piece, so a simple root on one of its own cuts, as well as on a box edge, is lost there too; `EXIT_CUT`'s doc now names it as a consumer. `four.rs`'s `narrow` calls the shared routine with its old stop rule.

**2026-12-30:** an end of the carrier on two or more faces of the tube's box, sides of the domain or knots, is counted once now (`four.rs`, `end_on_sides`), and `EndOnSides` refuses only where the section runs along one of them. What stays open is a crossing on an edge between two faces that the tube's own box cuts, away from the carrier's ends.
