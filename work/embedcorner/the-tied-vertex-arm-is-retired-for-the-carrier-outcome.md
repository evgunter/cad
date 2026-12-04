---
id: the-tied-vertex-arm-is-retired-for-the-carrier-outcome
kind: issue
title: tied_parted, tied_side and tied_apart are retired for the carrier arm's second-order outcome (Ev, PR 8191)
status: open
opened: 2026-12-04
priority: P1
cost: M
---


## Ruling

Ev, PR 8191 (2026-12-04): a tied vertex is read at second order through
one face's carrier (`tied_corner`, the carrier arm's outcome), and
`tied_parted` is retired: "nice to be able to unify and remove
tied_parted as another implementation of a similar thing".

## What it needs

Stacked on PR 8191 (`briefs/carrier-outcome.md`, phase 2):
1. With `tied_parted` disabled by a TMP mutant, run the census door.
   Every pair `tied_parted` certifies on main must still be certified by
   the carrier outcome: the 42 measured before 8190, and 8190's Through
   moves (the boss over a hole, 56 asks).
2. Where the carrier outcome fails a pair, keep `tied_parted` for
   exactly those and file why.
3. Otherwise delete `tied_parted`, `tied_side` and `tied_apart`, narrow
   `Tie` to what the outcome reads (`edges`, `arm`), and retire or
   re-point their rows (`mod tied_rows`).

Whether the carrier outcome must read a side through the vertex
(`Zero::Through`) as two arms is answered in 8191's body from the
census with `tied_parted` disabled.
