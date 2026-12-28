---
id: main-red-a-ball-less-than-a-tolerance-along-y-off-its-copy-refuses-its-union
kind: issue
title: Main red: a ball and its copy moved half a tolerance along y no longer unite, ShellWitnessExhausted
status: open
opened: 2026-12-28
priority: P1
cost: M
---

**Red**: `curved_copy_against_itself::a_copy_moved_within_or_past_the_band_builds_right_or_refuses` (sweep, slow set), at
ε 1e-9 and 1e-6, on main at 19e6194f885. It passes in the nightly of 2026-12-27 (run 52062352842, main 654cfd53f).

**The pose.** The unit ball about the origin, its pole on z, united with its copy moved by (0, 0.5 ε, 0):
`ShellWitnessExhausted { on_boundary: 3, in_band: 0, open: Witnesses(None) }`. Moved by (0.5 ε, 0, 0) it builds. Two balls
within the tolerance of each other are one ball.

**Not bisected.** By reading, two merges between the two commits change what a shell with no witness off the other
is: PR 11872 (it is asked beside its edges) and PR 11935 (a pair that only touches covers nothing).

**Done when** the row is green with the cause named.
