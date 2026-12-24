---
id: revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value
kind: issue
title: revalue_declared_tangency is red on main: a contact's Touch and Crossing margins do not re-value
status: open
opened: 2026-12-24
priority: P2
cost: M
---

**What happens.** The slow-set row
`editor-core::all revalue_corpus::revalue_declared_tangency` fails on main at
`0e1abbc94e`, run alone at the default ε. Main's own text, cut where the
list of decisions seen begins:

```text
thread 'revalue_corpus::revalue_declared_tangency' panicked at crates/editor-core/tests/revalue_corpus.rs:457:5:
assertion `left == right` failed: declared_tangency: the predicates whose margin re-values away from the p1 build (laundered: a computed value re-entered as a constant) — Found { compared: 4014, moved: 2811, drifted: 0, opaque: 76, escalated: 0, laundered: {"geom_brep::ContactRead::Crossing", "geom_brep::ContactRead::Touch"}, after_flip: {}, flips: [], mode: Some(Apart), seen: {…
  left: {"geom_brep::ContactRead::Crossing", "geom_brep::ContactRead::Touch"}
 right: {}
```

So under two decisions of the contact reader, a margin evaluated from the
first build's expression at the second build's parameters is not the margin
the second build took.

**What is known.**

- It is red at `b1b9779bc2` too. On that main merged into the at-rest gate's
  branch the list held `Touch` alone; between the two mains PR 10178 changed
  the contact reader.
- It passed on the gate's branch with main at `f6c8ec80dd` merged in.

**Where to look, a guess.** Both decisions are taken in
`crates/geom-brep/src/contact.rs`, which PR 9707 rewrote between those mains.
No run separates that PR from the others of its range.

**Why no check showed it.** The row is in the slow set, which a pull request's
checks do not run.

**`cut_cylinder` launders `Crossing` too** (CONIC's cross-program
sitting, PR 10386, 2026-12-24). `revalue_corpus::revalue_cut_cylinder`
reads `geom_brep::ContactRead::Crossing` as laundered at the default ε,
1e-6 and 1e-12, on main `b28cc627a4` merged into PR 10386's branch, with
that branch's `run_from` and with the one before it alike: `compared: 3095`,
`flips: []`, `mode: Some(Apart)`, `ContactRead::Crossing` decided 296 times.
On the branch at main `a4f1530b0b` it compared 3091 and laundered nothing. Between the two mains,
PR 10275 logs an undecided contact piece's crossing; that it is the cause
is inferred from the four added decisions, not bisected. The row now owes
`ContactRead::Crossing` and names this row, so a fix reds it there.

`revalue_declared_tangency` at `a4f1530b0b` read `Touch` alone, as here,
at the default ε, run alone from main's test binary (PR 10386).
