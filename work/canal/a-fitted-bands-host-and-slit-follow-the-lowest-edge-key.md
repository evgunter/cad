---
id: a-fitted-bands-host-and-slit-follow-the-lowest-edge-key
kind: issue
title: A fitted band's slit is named for another seam when the ball's radius changes, and its host and slit follow the arena's order
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A fitted band's slit is named for the seam at the crossing it starts from,
the first of the run's crossings that serves
(`crates/sweep/src/blend/fitted.rs`, `plan`). Two things that are no
property of the band pick it.

**The radius.** Whether a crossing serves depends on where the seams cross
the band, which the ball's radius moves. The shaft of
`crates/sweep/tests/a_fillet_along_two_crossing_cylinders_is_carved.rs`
with its two seams at π−1.05 and π−1.11 rad names the slit for one edge at
0.05 and 0.2 mm, and for another from 0.5 to 1.5 mm. So an edit of the
radius alone, the commonest edit of a fillet, can lose a selection of the
slit.

**The order of the keys.** The run's order picks which crossing is tried
first, and keys are the arena's order. So an edit that does not touch the
fillet, but changes the order in which a boolean mints the rim's edges, can
hand the slit to the other wall's seam. It can also swap the names of the
two trims: a trim is named for its support as `Host` or `Mate` (`RimSide`),
the host is the plane where there is one, and between two curved walls it is
the first face of the run's lowest-keyed edge
(`crates/sweep/src/blend/grown.rs`, `standing`), as it is for a rim with an
arm. A tee of the same two rods, a branch of radius 3 mm on a pipe of 10 mm,
filleted at 1 mm: with the branch's seam at 0.3 rad and the pipe's at 0.4
the host is the branch, and with both seams at 0 it is the pipe. A selection
then resolves to the wrong edge or to none.

A band has one slit, so its name may need no edge at all. For the trims, a
covariant rule would say which wall by a name: the two walls' own names, or
the edge's side.

## Done when

The names of a fitted band's trims and slit do not change with the band's
radius, nor when the edges of the source body are minted in another order.
