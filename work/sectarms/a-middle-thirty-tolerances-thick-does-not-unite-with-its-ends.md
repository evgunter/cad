---
id: a-middle-thirty-tolerances-thick-does-not-unite-with-its-ends
kind: issue
title: A slice 30 ε thick does not unite with the two ends it was cut from, taken last
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## What

The square barrel (half widths 1, 1.2, 1 at z 0, 1, 2) and the square turned
0.2 rad a station, each cut at z = 0.7 and 0.7 + 30 ε. One n-ary union of the
two ends and then the thin middle refuses:

- at ε 1e-6 and 1e-9, at the step that joins the middle, `SectionLoopUndecided`:
  the join does not say which of a cut face's two loops is inside;
- at 1.37e-12, judging the two ends, `Escalated` (containment). That is
  `work/sectarms/two-parts-of-a-spline-wall-a-few-tolerances-apart-refuse.md`.

**How thick is too thin depends on the wall.** A square loft that leans (its
sections moved 0, 0.125 and 0.5 along x) refuses the same way at 60 ε, with
the ends first, at 1e-6 and 1e-9; the barrel, the turned square and a straight one unite there.
At 100, 200 and 1000 ε the leaning one unites too.

The barrel taken bottom, middle, top unites at 1e-6 and 1e-9, so there the
answer depends on the order. A middle of 100 and of 1000 ε unites, ends first,
at all three ε, with the loft's volume, area and mesh.

`a_thin_middle_unites_with_its_ends_where_it_is_read`
(`crates/sweep/tests/a_loft_cut_twice_unites_again.rs`) pins it.

## Done when

The thin middle unites in every order, or in none.
