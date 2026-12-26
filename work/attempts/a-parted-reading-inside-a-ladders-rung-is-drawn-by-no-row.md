---
id: a-parted-reading-inside-a-ladders-rung-is-drawn-by-no-row
kind: issue
title: What a one-sided test leaves open inside a ladder's rung is drawn by no row
status: open
opened: 2026-12-25
priority: P2
cost: E
---

`OneSided::answers` (`crates/geom-core/src/k_stats.rs`) leaves on the record an
undecided reading that some member of a box could show, so that the leaf splits.
`ladder::climb` (`crates/geom-core/src/ladder.rs:651`) holds each kept rung's run,
and under `Answering::Any` splices it superseded where a later rung answers. A
reading that `answers` left inside such a rung then goes with the rest of the
run, and the box forgets that its members part.

Nothing is seen to go wrong. By reading, it may matter only where a member that
shows the test would stop the ladder at that rung, on another answer than the
later one's, and the ladder's rule already asks that rungs agree. But no row poses
it, and neither door's doc names the other (PRs 11053 and 11234).

Done when a row reads one ladder over a box whose first rung holds such a test,
under `Any` and under `First`, and `answers`' doc says what a climb does with it.
