---
id: a-pair-budget-refusal-names-the-deepest-touching-pair-it-stopped
kind: issue
title: A Budget(Pairs) refusal carries the arm and shared cell of the deepest touching pair it stopped, not only the first pair still on the frontier
status: open
opened: 2026-12-10
priority: P2
cost: M
---


## Finding

Filed by EMBEDCONE's cell-floor unit (PR 8930). A `Budget(Pairs)`
refusal (`crates/topo/src/clearance.rs`, `Walk::split` and the
questions' `refuse_below`) names the first pair still on the frontier
when the budget ran out, its two faces only. Since the walk's depth
floor is read per cell (`below_floor`), the asks that the floor stopped
as `Uncertified { arm, shared }` at a touching pair now run on to the
pair budget, and their refusal names whichever pair the frontier held
first: the arm that failed and the cell the two faces share are lost
(the cone face met on its axis: 18 `Budget(Pairs)`; `r1_other_half_angles`
and `r1_apex_down`: 4 each; the millionth sliver's every `10⁻⁶` pose).

**The ask.** A `Budget(Pairs)` refusal also carries the arm and the
shared cell of the deepest touching pair it stopped (the pair whose
lineage the budget cut deepest), so a refusal that used to say where the
certificate failed still does. A payload change to `EngineRefusal::Budget`
(or a sibling variant), its `Display`, and the gate's line.

**Ground.** `clearance.rs` is EMBEDWALK's; the payload's readers in
`editor-core` are CLEAR's surface. Filed here because this program's
asks are the witnesses; move it if the owner prefers.

## 2026-12-10 — a pin that names one face

`revolved_notch_bodies::rows::a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose`
pins its 0.3-band reads as `Pairs("P")`, one face, where its old
`Depth(["P", "T"])` named two: a `Budget(Pairs)` refusal carries only
the pair it was admitting. A refusal that names the deepest touching
pair would let this pin name both faces again.

## Read 2026-12-26 (nothing run)

What the walk holds when the budget stops it (`crates/topo/src/clearance.rs`):
`EngineRefusal::Budget` is still `{ stop, a, b }`. It is made with
`CellBudget::Pairs` in two places: from `Walk::split` (its `Unsplit::Budget`), on
the pair being split, and in the bound question's `overflow`, on the first
frontier task still open for the bound.
A frontier `Task` keeps its `CellPair::depth`, so the deepest pair is a max over
the frontier. It keeps no arm and no shared cell: the parent's failed reading is
not carried to its children. So the depth half of the ask is a local change, and
the arm half needs the reading kept, in the task or once in the question beside
the deepest depth seen.
