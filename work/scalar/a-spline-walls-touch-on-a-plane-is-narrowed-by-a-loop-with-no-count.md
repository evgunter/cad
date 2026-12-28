---
id: a-spline-walls-touch-on-a-plane-is-narrowed-by-a-loop-with-no-count
kind: issue
title: A spline wall's touch on a plane is narrowed by a loop with no count
status: open
opened: 2026-12-28
priority: P3
cost: E
---


(Found by reading, for `which-searches-does-no-question-hold`, main `405b44efc9`, 2026-12-28. Nothing was
run, and no wall is known that makes it long.)

`wall_touch` (`crates/geom-brep/src/wall_touch.rs`) has two loops. The first, which cuts the wall down
to what is near the plane, is bounded by `CELLS`. The second reads the wall's bend again over an ever
shorter arc, and goes on "while that shortens it by more than a millionth". It has no count: its one
stop is `shorter = run < (1.0 - 1e-6) * held.1`. An arc that shrinks by just over a millionth each time
halves in about 700,000 rounds, each a jet of the wall over a part and its enclosure. In practice the
bend settles as the part shrinks, so a few rounds are to be expected.

**Owed:** a bound on the rounds, marked as `scripts/gates/work-bound-says-what-it-is.sh` asks. The arc
held at any round is already a valid answer, so stopping early gives a longer arc and never a wrong
one. Since `WallTouch::arc` then depends on the bound, it is `construction` and not a cap. The count in
one unit (`work-is-counted-in-one-unit-where-it-is-done`) would see its rounds either way.
