---
id: a-spheroids-residual-at-sym-is-a-max-no-form-sees-through
kind: issue
title: At Sym a spheroid's residual is a max of three terms, which no form sees through, so an exactly zero residual is read by its value
status: open
priority: P3
opened: 2026-12-24
---

Found in the review of PR 10328 (`Surface::Spheroid`).

`implicit_residual` of a spheroid (`crates/geom-brep/src/implicit.rs`,
its `Surface::Spheroid` arm) is `max(F, ρ − a, |h| − c)`. At `Sym` a
`max` is a leaf of the form language (`SymOp::Max`,
`crates/geom-core/src/sym.rs`), so where the `F` of a point on the
surface is zero as a form, the residual is not, and the decision falls to
its value's enclosure, undecided where that is wide. Every other kind's residual is a form of its own.

Nothing reads the residual of a spheroid at `Sym` today: every lane
refuses the kind first (`geom_brep::unbuilt_kind`). It is owed when the
first one that decides an incidence at `Sym` is built, which is
`the-revolve-mints-a-spheroid-from-an-ellipse-arc-centred-on-its-axis`.

What would close it: on the surface the other two terms are never past
`F`'s zero, so a reader that asks only whether a point is on the surface
can ask `F`, or `G`, and take the `max` for the distance alone; or `Sym`
drops a term of a `max` whose sign against another it has decided.
