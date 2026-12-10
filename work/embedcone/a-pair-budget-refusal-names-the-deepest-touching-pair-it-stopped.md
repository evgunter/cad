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
