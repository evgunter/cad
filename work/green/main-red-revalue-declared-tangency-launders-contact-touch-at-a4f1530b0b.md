---
id: main-red-revalue-declared-tangency-launders-contact-touch-at-a4f1530b0b
kind: issue
title: Main red: revalue_declared_tangency reads geom_brep ContactRead::Touch as laundered at every eps, at a4f1530b0b
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `conic/cut-cylinder-apart-at-anchor` while it ran
`crates/editor-core/tests/revalue_corpus.rs` whole.

## What

`revalue_corpus::revalue_declared_tangency` fails on main at `a4f1530b0b`
(the test binary built from main, run alone at the default ε). With that
branch's change it also fails at 1e-6 and 1e-12, and that change does not
touch this document: no `geom_core::PeriodRow` decision is in its `seen`.
The assertion is the laundered set:

- `left: {"geom_brep::ContactRead::Touch"}`, `right: {}`;
- `compared: 4014`, `flips: []`, `parted: None`, `mode: Some(Apart)`,
  `ContactRead::Touch` decided 180 times.

So a `ContactRead::Touch` margin, re-valued at `p1`, is not the `p1`
build's bits. Either a computed value enters the contact reader's touch
margin as a constant, or the margin's DAG is not what the reader computes.

## Not known

The merge that moved it is not bisected. No open row names this
laundering, matched by searching `work/` for the test name and for
`ContactRead::Touch`. `REVALUE_DETAIL=1` on the row prints each laundered
decision with its index and its three values. The contact reader is
`crates/geom-brep/src/contact.rs`.

## Owed

The bisect, then the laundering fixed at its reader. Or the row pins it,
naming its item, as the file's other owed launderings do.

