---
id: a-probe-that-hits-its-timeout-reports-nothing
kind: issue
title: A probe that hits its timeout reports nothing
status: open
opened: 2026-12-22
priority: P2
cost: E
---

`probe.yml`'s job stops at 180 minutes. The runner kills nextest, the step
that prints the failing tests is skipped (its `if: failure()` is false on a
timeout), and three hours of a runner leave a cut-off log with no list of
what passed, failed or never ran.

From 2026-12-20 to 12-22, 24 of 781 probe jobs ended that way: 4,326 of
22,788 probe runner-minutes, 19%. Every one ran the slow set of `sweep`, or
of `sweep` with crates beside it (the two logs read, runs 5093 and 5137, had
388 and 2,175 tests selected).

Under the five slow-set slots (`probe-dispatches-from-two-programs-hold-the-runners-and-pr-gates-queue-forty-minutes`)
each of these also holds one slot for three hours, in front of every
slow-set probe behind it.

What to decide: have the test step stop nextest itself some minutes before
the job's limit (an interrupt makes nextest finish its report and count what
did not run), so the partial answer is kept; and whether a slow-set probe of
a whole crate should be refused, or split over shards, when it is known not
to fit.
