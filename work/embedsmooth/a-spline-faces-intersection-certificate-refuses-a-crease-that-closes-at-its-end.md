---
id: a-spline-faces-intersection-certificate-refuses-a-crease-that-closes-at-its-end
kind: issue
title: An Intersection certificate beside a spline face reads its samples and its row without the end rule, so a crease that closes at an end is refused
status: open
opened: 2026-12-24
priority: P3
cost: M
---


**What happens.** C7 (`crates/geom-brep/README.md`) reads an edge's end at
the next order where its faces close toward it, so a sample there refutes
nothing. An `Intersection` certificate between two analytic faces keeps to
that (`sample_wedge`, `crates/geom-brep/src/certify.rs`). Two others do
not:

- **A plane against a spline wall** (`per_sample`,
  `crates/geom-brep/src/edge_nurbs.rs`) refuses at any interior sample
  whose sine is not decided past the band.
- **A row that a spline wall shares with another wall**
  (`crate::ssi::row_crossing`, `crates/geom-brep/src/ssi/four.rs`) bounds
  the crossing over the whole row and reads no end.

So a crease that closes at an end beside a spline face is refused at its
certificate (`NotTransverse`, `TransversalityEscalated`), where check 4's
reader (`contact::plane_cover`, `contact::net_cover`) would read it a
crease.

**What it is not.** No answer is wrong; more is refused than C7 asks. It
was so before the rule of PR 9884 was built. Read from the code, not run.

**What closes it.** These two ask the one reader of the edge's contact, as
the analytic certificate does. It meets
`a-rows-certificate-and-the-check-at-rest-read-its-contact-over-different-lengths`,
which gives the row's certificate check 4's lengths: do it after that.
