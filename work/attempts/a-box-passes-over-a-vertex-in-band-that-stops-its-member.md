---
id: a-box-passes-over-a-vertex-in-band-that-stops-its-member
kind: issue
title: A box passes over a vertex in band without a word where its member's ray stops at it, since the readings went on demand
status: open
opened: 2026-12-25
priority: P1
cost: M
branch: attempts/on-demand-red
---

Taken by ATTEMPTS' carrier-walk lane, 2026-12-25.

Two slow rows of `crates/sweep/tests/review_band_rays.rs` are red on main:
`review_a_box_that_answers_holds_its_members` and
`review_a_box_that_answers_holds_its_members_curved_and_symbolic`. PR 11018's
lane found them on plain main at 77cf03df235, 52 lines, all on straight prisms
between planes. Both passed at 28d7d49cc8, before that branch took main in.

**Six members refuse beside a box that answers with nothing open**, all on the
lid 25 ε thick:

- The aim about `p = (1, 0, 2.021641473361175e-8)`, `n = (−1, 0, 0)`, over
  `[−18.291, −1.984] ε`. The box reads `Out`. Its members at −1.984, −3.126 and
  −5.735 ε read `SetAside(Corner)` on faces 3v1 and 4v1, their vertex gaps 4.1
  to 4.5 ε.
- At `Sym`, about `EdgeKey(7v1)`, over `[−17.670, −12.060] ε`: the members at
  −12.060, −12.453 and −13.351 ε.

**46 more members leave another record with the same side**, on the needles, the
plates and the lids: mostly an `Edge` reading met by one and passed by the
other, or asked by one alone.

PR 10525 (`f42d0199553`) is the suspect, since it reads a vertex only where the
crossing count reaches it. It is not bisected yet.

**To settle, in this order**

1. Which of PR 10525's two parents and its merge is red.
2. Whether a leaf certifies on the six: whether the box's record is its middle
   member's. If it is, this is a wrong certificate.
3. The cause, the cure, and whether one cure takes the 46.
