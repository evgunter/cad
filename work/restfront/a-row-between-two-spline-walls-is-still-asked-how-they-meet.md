---
id: a-row-between-two-spline-walls-is-still-asked-how-they-meet
kind: issue
title: A row that two spline walls share is refused where they are not decided to cross or to touch
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [a-joint-a-hair-off-tangent-refuses-the-body]
---

A curve known in advance is certified by incidence alone (DESIGN `[edges]`,
`crates/geom-brep/README.md` C2). Two analytic walls' shared row is.
Between two spline walls the certificate still reads the walls' contact
over the whole row (`run_checks` in `crates/geom-brep/src/certify.rs`, the
`Resolved::SharedRow` arm: `row_contact`, then `row_transversality` and
`ssi::row_crossing`), and refuses a row that is not decided to cross or to
touch.

It was kept because it is the only reading of such an edge between the
certification stations. Check 4's fold beside a spline face reads the
stations, and where no bound carries them across the spans it passes the
edge with no class (`WedgeRung::Span`, `topo::validate::wedge_reading`). So
two spline walls that fold over between two stations are refused by the
certificate and by nothing else.

What would let it go: check 4 asks such an edge whether its faces run on
(`geom_brep::WedgeWalk::runs_on`, which already carries its answer over the
spans on the walls' normal bound), and refuses an edge whose normals are
neither carried as agreeing nor carried as a crease. Then the row's
certificate can drop the reading, and `ssi::row_crossing`'s use here goes
with it.
