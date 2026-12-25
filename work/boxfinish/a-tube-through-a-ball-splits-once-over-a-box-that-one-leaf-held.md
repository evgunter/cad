---
id: a-tube-through-a-ball-splits-once-over-a-box-that-one-leaf-held
kind: issue
title: A bored tube through a ball, its wall moving a micron, takes two leaves where one certified, a reading of a span's end left open
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**The document.** A ball of radius 0.4 at the origin, revolved about `y`,
less a tube along `z`, 1 long and centred on the ball: outside `x` in [-0.09,
0.15 + s], `y` in [-0.05, 0.17], and its bore `x` in [-0.03, 0.09], `y` in
[0, 0.12]. `s = 0 ± 1e-6`, default ε.

- With PR 11156 and what follows it on main at fd87bd8bc9 (fd698a7933) the
  box certifies in one leaf.
- With main at b523ed19dc (9571a4323a) the whole box leaves one reading open,
  `geom_brep::SpanRead::EndChord` over [0, 1.08e-9], and it certifies in two.

The reader of a ring's side is not asked in this document, on either, so it
is not that change. Which of main's changes between the two it is, and who
asks, are not traced.

