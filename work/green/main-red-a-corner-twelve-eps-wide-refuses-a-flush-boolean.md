---
id: main-red-a-corner-twelve-eps-wide-refuses-a-flush-boolean
kind: issue
title: "Main red (slow set): a section corner 12 eps wide refuses a flush Boolean its row expects to hold"
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the READREACH lane's slow-set run on PR 9980, which gives the
same text as main at `9abba03518`. Run again on main alone at
`e88b622677`, default eps, 2026-12-26: `sweep::all`
`a_section_a_few_eps_wide_is_cut::the_pieces_of_a_corner_12_eps_wide_hold`
fails at `crates/sweep/tests/a_section_a_few_eps_wide_is_cut.rs:276`:

```
Corner, 12 eps wide: a flush Boolean refuses
```

Not looked into further: which merge turned it red, or whether it
ever passed.

Signed: (READREACH orchestrator)
