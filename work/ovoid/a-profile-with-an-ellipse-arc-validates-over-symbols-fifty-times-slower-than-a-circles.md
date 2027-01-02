---
id: a-profile-with-an-ellipse-arc-validates-over-symbols-fifty-times-slower-than-a-circles
kind: issue
title: A profile with an ellipse arc validates over symbols about fifty times slower than a circle's, once for every leaf of a drive
status: open
opened: 2026-12-24
priority: P2
cost: M
parent: an-ovoid-cannot-be-authored
---

`profile::validate` reads a pair that holds an ellipse arc by the planar
reader (`crates/profile/src/meeting.rs`, `fault`). At `Sym<Interval>` that
costs about fifty times what the same loop costs with a circle's arc.

## Measured, in release, by the two reviewers of PR 10614

| One validation at `Sym<Interval>` | Time |
|---|---|
| the lily's bud with a circle's belly | 2.9 to 3.4 ms |
| the bud with an ellipse belly | 143 to 161 ms |
| two half ellipses, one loop | 356 ms |
| two whole ellipses | 702 ms |

The bud with an ellipse belly takes 0.12 ms at `f64` and 1.5 ms at
`Interval`.

**Nothing is reused in a session.** A circle's bud costs 2.9 ms and then
0.4 ms in one symbolic session, and the ellipse's costs 135 ms and then
158 ms. Ten in one session took 1.87 s.

**Pairs that stand apart are no longer read** (`Regions`, `crates/profile/src/meeting.rs`).
A bar with a scalloped edge, half ellipses with a line between two, one `Profile::validate`
in ms, `opt-level` 1 with debug assertions on, so not to be set beside the table above:

| segments | `f64` before, after | `Interval` | `Sym<Interval>` |
|---|---|---|---|
| 6 | 1.4, 0.18 | 36, 5.4 | 2,134, 335 |
| 40 | 80, 1.4 | 1,488, 37 | killed for memory (15 GB), 6,778 |
| 400 | not run, 21 | not run, 411 | not run, 33,493 |

What is left is the pairs that share a vertex or come near each other, some 60 to 170 ms a
segment over symbols, and that is this row's now.

## Why it matters

A drive validates once for each leaf that runs the profile node: `wire_profile` calls
`lane_profile` (`crates/editor-core/src/eval/wire.rs`), which validates at
the lane's scalar. The limit is 65,536 leaves (`DEFAULT_MAX_LEAVES`,
`crates/editor-core/src/drive.rs`), so a drive that ran to it would spend
about 2.7 hours in validation alone. That is counted from the code, and no
drive was timed: no sweep takes an ellipse arc yet, so no document pays it.

## What to do

Once the revolve takes an ellipse arc
([its row](the-revolve-mints-a-spheroid-from-an-ellipse-arc-centred-on-its-axis.md)),
time a drive over a document that holds the bud: how many leaves run the
node, and what share of the drive is validation. Then find where the
symbols go, and why a second validation in one session reuses nothing.
