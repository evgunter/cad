---
id: a-unions-fold-gates-the-whole-accumulation-at-every-step
kind: issue
title: Every fold step of an n-ary union runs the tier-3 result gate over the whole accumulation, so an n-member union pays n−1 growing gates (about 43% of the teapot union)
status: open
opened: 2026-12-07
priority: P2
cost: M
design: true
refs: [a-unions-fold-re-runs-the-pair-booleans-its-contact-judgement-already-ran]
---


Found by the two designers weighing PR 8684 (fork 4), 2026-12-07.

## What

`topo::boolean` `boolean_pipeline`'s `gate` (tier-3 check plus census) runs
on every boolean's result. In an n-ary union (`topo::boolean::nary`
`run_members`) that includes every intermediate accumulation and every
judgement, whose body is discarded but whose rows are kept.

Measured at 1e-6, release, gallery teapot `Union[vessel, spout, handle]`:
- the gate is 37–39 s on every step that holds the spout faces;
- adding the handle costs 39.6 s, of which 39.1 s is gate and 0.4 s join;
- the gate is about 43% of the union's time over all its booleans.

The cost grows as members × body size, and it also hits chained two-member
unions.

## Question

The gate is the fail-loud boundary, so it can't simply be dropped. Can a
step gate only the faces it changed, with the untouched faces' tier-3
findings carried from the finished operand? And does a judgement, whose
body is never a product, need its body gated or only its rows? It needs
designers.
