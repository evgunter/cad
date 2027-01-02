---
id: a-torus-lens-refuses-its-ring-winding-after-a-direction-became-unit
kind: issue
title: The torus lens refuses its own self-check on a ring's winding, margin Invalid, since a stored direction became unit (PR 11713)
status: closed
opened: 2026-12-27
closed: 2026-12-31
pr: 12387
priority: P2
---

`sweep::all a_torus_wall_corner_against_its_cutting_plane::the_lens_holds_in_every_pose`
asks the lens embedded in every pose at both scalars. Since **PR 11713**
(`57c015e2e1b`, "a stored direction is a unit vector, and a rigid motion
changes no parameter") the op is refused at every ε:

    the op builds: Err(Escalated(AskedReading { decision: SelfCheck(RingWinding),
    diag: Indeterminate { margin: MarginDiag(Invalid), .. },
    predicate: "topo::RingPathRead::Se..

It passes on the merge before (`44d334ab7a0`, #11753) and fails on the merge,
each run alone at 1e-6 (GREEN, lane A, round 13); main `8f146354bcb` reads the
same at 1e-9, 1e-6 and 1.37e-12. An `Invalid` margin is a poisoned charge, not
a decided one, and PR 11713's body names no move of this kind. Which reader
of the ring's winding met the unit direction is not traced.

GREEN pins the row at that stop at every ε
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** the lens is embedded in every pose again, or the refusal is
shown right and the row re-pinned to it, and the pin comes out.

**Band.** P2: a row of the clearance engine that refused a body it held;
nobody has reported a real part that meets it.

## Settled (2026-12-31, GREEN lane A)

The lens is embedded in every pose again since SECTARMS's PR 12387 (`3ed86a6707e`), whose body
says a round hole square to a ball's poles now builds where it refused `RingWinding`. The pin stopped matching in the 12-31
nightly at every ε. Bisected over main's first-parent merges between the 12-30 and 12-31
nightlies: the pin holds at PR 12367 (`2d9c17b8157`), the merge before, and the row passes past PR 12387 (`5a55901dc9d`), with nothing but a status render between. On main
`1d75033cb6d` the row passes, unpinned, at 1e-9, 1e-6 and 1.37e-12. The pin is off.

