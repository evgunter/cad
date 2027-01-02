---
id: main-red-a-torus-cut-by-a-rod-refuses-its-description-at-1-37e-12
kind: issue
title: main red at ε = 1.37e-12: a_torus_cut_by_a_rod refuses a section's description a hair past the band
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

`crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs:218`,
`a_torus_cut_by_a_rod`, fails with `CAD_TOLERANCE_EPS=1.37e-12` on main
`0a429e6f53a`. It passes there at 1e-6 and 1e-9, and at 1.37e-12 it passed
on SECTARMS's branch over main `f6317dfb8da` (2026-12-26).

```text
the operation builds: Err(Euler(DescriptionUncertified { edge: Minted, error: Incidence(IncidenceRefusal(Undecided { sample: 4294967295, cause: Indeterminate { margin: MarginDiag(Value(1.3746989657773047e-12, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1.37e-12, escalate: 1.37e-11 }, predicate: "geom_brep::SectionLimbRead::HullValue" }, unsettled: false })) }))
```

**PR 11224 brought it** (`sect/fitted-spans`, merge `2db5e2c2fe7`). The row
passes at that merge's first parent, in 527 s, and fails at the merge with the
message above, in 93 s. The margin is 1.003 ε. Which of the row's operations
refuses is not traced.
