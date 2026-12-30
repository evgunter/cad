---
id: main-red-an-open-walls-gap-escalates-on-its-closure-return
kind: issue
title: Main red (slow set, the default ε), the open wall's seam row escalates on the march's closure return where it asks the gap read whole
status: closed
opened: 2026-12-29
priority: P2
cost: E
closed: 2026-12-30
---

`geom-brep` `pair_section::spline_implicit::seam_rows::an_open_wall_has_no_joints`
(`crates/geom-brep/src/pair_section/spline_implicit/seam_rows.rs:457`,
slow set) is red on main `6de3b51b9c1` at the default ε, run alone
(`cargo test -p geom-brep --lib -- --exact … --include-ignored`, test
profile):

```text
a gap reads whole: Escalated(SectionMargin { reading: Indeterminate { margin: MarginDiag(Value(3.000000026176508e-9, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-9, escalate: 1e-8 }, predicate: "geom_brep::MarchRead::ClosureReturn" }, about: Pose })
```

SECTCONE's `sectcone/cone-pairs-own-region` met it in the hosted slow set of
its gate (CI 52540926454) and reads the same message on its head, which
does not touch the file. The row's other exception, at the least ε, is
`work/pcert/a-wall-that-gapes-by-a-few-eps-at-the-least-eps-runs-out-of-image-rounds.md`;
this is at the default ε, where that item says the gaping pose reads. The
margin, `3e-9`, is the gap's own `3 ε`. Not traced: which merge turned it.

## Done when

The gaping wall's section reads whole at the default ε, or the row states
the escalation as its answer there, and it is green.

## 2026-12-30: green on main

Run alone on main `ea41991d16b` at the default ε, slow set in (hosted
probe 52797723535), the row passes. Which merge cured it was not traced;
SECTARMS's log names the joint lane as carrying its cure. Closed.
