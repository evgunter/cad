---
id: a-sliver-join-over-a-box-carries-an-invalid-margin
kind: issue
title: A revolve over a boxed axis length refuses SliverJoin with an Invalid margin: an unreadable contact_touch reading is reported as a sliver
status: open
opened: 2026-12-21
priority: P3
cost: M
refs: [a-revolve-axis-direction-carries-a-boxed-lengths-width]
---


Found by the review of BOXFINISH's PR 9690 (`boxfinish/boxed-vector-walls`),
measuring the sibling row `a-revolve-axis-direction-carries-a-boxed-lengths-width`.

A quarter-turn revolve at `Sym<Interval>` with `RevolveAxis::dir =
(0, [0.95, 1.05])` refuses `RevolveError::SliverJoin { rung: Span,
predicate: "contact_touch", margin: Invalid }`. A sliver join says two
walls meet at a dihedral in the band. Here the margin is `Invalid`: the
`contact_touch` reading had no value to decide on
(`crates/geom-brep/src/dihedral_side.rs` `unread`, reached from
`crates/geom-brep/src/contact.rs`'s `CONTACT_TOUCH` reads). It is
reported as if it were a sliver. The caller is told its join is too
thin, when the kernel actually could not read the quantity over the box.

`work.py territory` names no owner for `crates/geom-brep/src/contact.rs`
or `dihedral_side.rs`. It is filed here because the refusal surfaces at
the revolve's join (`crates/sweep/src/revolve/full.rs`'s `SliverJoin`
mapping and its partial-turn sibling).

What closes it: an unreadable margin at a join refuses as what it is (a
reading the box leaves without a value, naming the predicate), not as
`SliverJoin`. Or, if `SliverJoin` is to carry it, its docs and the
error's rendering say that an `Invalid` margin means unread. Either
way, a row pins it.
