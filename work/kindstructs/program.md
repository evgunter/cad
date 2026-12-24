---
id: kindstructs
kind: program
title: KINDSTRUCTS — each analytic surface kind is a named struct, and every holder of a carrier's placement holds that struct
status: ready
opened: 2026-12-24
group: kernel/geom/surfaces
prefix: kindstructs/
tag: (KINDSTRUCTS orchestrator)
paths: [crates/geom/src/surfaces.rs, crates/geom/src/surfaces/*, crates/geom-brep/src/carrier_eq.rs]
keep_out: [opened 2026-12-24 by ONECOPY's cut per work/README.md Track size - ONECOPY measured 66 budget points against 30 with no orchestrator on it - the rows moved here by git mv with ids and bodies unchanged - the lead row destructures every analytic surface so its sweep meets every live lane that adds a match on Surface - OVOID adds a surface kind (Spheroid) and claims crates/geom/src/surfaces.rs so agree the order with it on its log before dispatching the sweep]
---

**One cause, one sweep.** `geom::Surface`'s kinds are struct-like
variants, and an anonymous payload is not a type: nothing can hold,
return or give methods to "a cylinder". So every reader that needs one
past a match arm copies the fields into a struct of its own. The lead
row names the kinds, and the others are the copies that it retires.

The final state was weighed by three designers on 2026-11-03 and is on
`analytic-surfaces-spell-their-frame-field-by-field`, "Decided". PR 7131
has since built part of it another way, so that row's last section asks
for a re-scope against main first.

Slate and order: `work/kindstructs/plan.md`; narrative in
`work/kindstructs/log.md`.
