---
id: main-red-the-torus-square-lever-meets-an-uncrossable-spline-ring-at-1e-12
kind: issue
title: main red at 1e-12: section_end_poses' torus-square lever row's clearly tilted face refuses its ring homing, Uncrossable on a spline edge
status: closed
opened: 2026-12-17
closed: 2026-12-25
branch: sectarms/guard-two-implicit-faces
priority: P2
cost: C
refs: [the-torus-square-lever-row-reads-one-tilt-one-order]
---



Found by the U2 lane (`sectcone/plane-torus-on-the-value`, PR 9507),
probing its base `7a535d6ba` (main's merge base) at
`CAD_TOLERANCE_EPS=1e-12`, slow set, run 50007372223.

`sweep::all section_end_poses::a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
is red at 1e-12 on the base, on its lever half alone. The face is
turned `CLEARLY_TILTED` (`1e-2`) at `h = 0.2`, and both ∪ and ∩
refuse:

`Join(BooleanJoin(RingHoming(Uncrossable(Uncrossable { loop: LoopKey(9v1), edge: EdgeKey(15v1), carrier: Spline }))))`

The square reads, in every op and order, pass on the base at 1e-12.
The row runs only on the nightly's 1e-12 loop, and no open row names
this stop. `the-torus-square-lever-row-reads-one-tilt-one-order` names
the row for its tilt and order, not for this refusal.

**Held:** PR 9507 splits the lever off its centre into its own row,
`sweep::all section_end_poses::the_torus_square_lever_off_its_centre_builds_at_its_volumes`,
pinned red at 1e-12 on these two lines alone. The row reads only the
lever's ∪ and ∩ at `h = 0.2`, so the pin goes red when either changes.

Not looked into. The tilted face's section is the spiric quartic,
marched (`Spline` carrier). The ring the edge `15v1` sits on is
uncrossable to the homing ray at 1e-12.

**2026-12-24 (tracker clean-up):** `work/secttorus/a-tilted-plane-against-a-donut-refuses-ring-homing-uncrossable-at-1e-12.md` holds the same refusal on the same pose, noted there on 2026-12-17. The fix is that row's, and this one is what the pin cites.

## 2026-12-25: closed

The cause is `a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query`'s: the
edge has more knot spans than one walk's piece budget, and the walk counted
them. The row passes at 1.37e-12, 1e-9 and 1e-6 with that fixed.
