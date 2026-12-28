---
id: main-red-a-ball-less-than-a-tolerance-along-y-off-its-copy-refuses-its-union
kind: issue
title: Main red: a ball and its copy moved half a tolerance along y no longer unite, ShellWitnessExhausted
status: closed
opened: 2026-12-28
priority: P1
cost: M
closed: 2026-12-28
---

**Red**: `curved_copy_against_itself::a_copy_moved_within_or_past_the_band_builds_right_or_refuses` (sweep, slow set), at
ε 1e-9 and 1e-6, on main at 19e6194f885. It passes in the nightly of 2026-12-27 (run 52062352842, main 654cfd53f).

**The pose.** The unit ball about the origin, its pole on z, united with its copy moved by (0, 0.5 ε, 0):
`ShellWitnessExhausted { on_boundary: 3, in_band: 0, open: Witnesses(None) }`. Moved by (0.5 ε, 0, 0) it builds. Two balls
within the tolerance of each other are one ball.

**Not bisected.** By reading, two merges between the two commits change what a shell with no witness off the other
is: PR 11872 (it is asked beside its edges) and PR 11935 (a pair that only touches covers nothing).

**Done when** the row is green with the cause named.

## Closed (2026-12-28)

Two causes, one kind: a turn between two curved things that lie within ε of each other, read farther out than they bend.

- **PR 11872** (the first red commit, `54ac6a5f55e`; its parent is green). The side beside an edge was read over the
  edge's length. The ball's meridian is `π` long, so its copy 0.5 ε off turned by 1.571 ε, in band, and the open line
  ended the question before the shells were asked whether they coincide. It is read no farther out than the faces bend
  now, 0.5 ε (`boolean::join`, `within_the_bends`).
- **PR 11935**. Whether two caps share area was left open by their rims' corners (1.0 ε at a rod's cap). A point well
  inside both says so now (`boolean::overlap`, `within_both`).

Of nine curved bodies, each met with its copy moved by up to 3 ε in four ways and four operations, 166 answers of 864
were lost, all under ε. The row is `a_curved_body_moved_by_less_than_the_band_is_one_with_its_copy`
(`crates/sweep/tests/curved_copy_against_itself.rs`).
