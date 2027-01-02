---
id: a-wall-a-kilometre-across-takes-fifteen-times-as-long-to-match-its-exits
kind: issue
title: Matching the exits of a wall a kilometre across at the least ε takes fifteen times as long since PR 11815
status: open
opened: 2026-12-27
priority: P2
cost: E
---


`geom-brep ssi::ends::tests::an_exit_on_a_wall_a_kilometre_across_is_matched_at_the_least_tolerance` ran in 0.11 to
0.12 s in the hosted gate on main df451704e1a (job 161276545608), and in 1.65 to 1.67 s alone on main a0fab9378b6
(job 161279760441). Between the two, PR 11815 is what changed `crates/geom-brep/src/ssi/{ends,march}.rs`. The answers
are the same.

That is over the one second that any test of the fast set may cost, so the gate failed every PR that runs these tests.
PR 11908 met it first and put the test in the slow set of `.config/nextest.toml`.

**Closes when** it is known which settles spend the time and either they cost less, and the test goes back to the fast
set, or this row says why the cost is owed. `work/oneround/a-graze-at-the-least-epsilon-spends-the-settles-count-on-two-in-five.md`
may be the same cause: check that first.
