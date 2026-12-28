---
id: main-red-a-flare-on-a-cone-reads-alone-at-its-rim
kind: issue
title: "Main red (slow set): a flare glued on a cone reads AloneAtRim where its row expects a Junction"
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the READREACH lane's slow-set run on PR 9980, which gives the
same text as main at `9abba03518`. Run again on main alone at
`e88b622677`, default eps, 2026-12-26: `sweep::all`
`a_body_on_a_rods_cap_glues_as_its_rim_reads::a_junction_whose_carriers_may_meet_again_claims_the_rim_and_no_more`
fails at `crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs:322`:

```
a flare on a cone: [((Cone, Torus), AloneAtRim)]
```

The row expects every such rim to read `RimDoor::Junction`. Not looked into further: which merge turned it red, or whether it
ever passed.

Signed: (READREACH orchestrator)
