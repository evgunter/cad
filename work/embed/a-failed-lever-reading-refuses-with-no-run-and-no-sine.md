---
id: a-failed-lever-reading-refuses-with-no-run-and-no-sine
kind: issue
title: A pair that fails its reading beside a shared cell refuses Uncertified or on its budget, with no run and no sine: a typed refusal needs an upper bound of the angle's sine
status: closed
closed: 2026-12-14
opened: 2026-11-30
priority: P2
---

**Closed: superseded** (2026-12-14): the lever reading it names (`injective::parts`, a run and a sine) is not on the head: beside what two faces share, `docs/DESIGN.md` `[topology.tiers]` asks distances, not a lever, and an ask that does not decide refuses typed (`CellBudget::RunCuts` naming the faces, `CellBudget::WitnessCells`, or `Sliver` naming the part and the distance found), so no refusal waits on a sine.

Found by `embed/near-run` (the unit
`the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs`;
PR 7673's designers: "This face runs only *d* from the shared edge
before its boundary cuts in, which at this wedge is inside the band.
Open the wedge or move that boundary away").

A pair whose reading beside a shared cell does not pass
(`injective::parts`, `crates/topo/src/injective.rs`) leaves `departure`
as `Outcome::Split`; the walk cuts the cell and asks again, and the body
is refused `EngineRefusal::Uncertified { arm: Departure }` at the depth
floor or `Budget`. Neither carries the run or the sine, so the reader is
not told which face is narrow or by how much. The in-band bodies of
`crates/topo/src/near_run_bodies/rows.rs` all refuse this way.

**Why it did not ride that unit.**
- A typed refusal says the product is in the band over the whole cell
  under every separator that could run. Every sine the question reads is
  from below (a chart's lean off the direction across the edge
  under-reads it, `sign_on`), so "in the band" needs an UPPER bound of
  the true angle's sine, which nothing reads today.
- A new `EngineRefusal` arm crosses `crates/topo/src/clearance.rs`
  (EMBEDWALK's) and the document door's recourse text
  (`crates/editor-core/src/clearance.rs`), with its one story per
  decision (`[tolerance.recourse]`).

**What is in place for it.** Tier 3 keeps the near run and the far run
apart (`geom_brep::Run`), so the length to carry exists per face and
edge; `injective::Facts` keeps only the lesser, and would keep both.
