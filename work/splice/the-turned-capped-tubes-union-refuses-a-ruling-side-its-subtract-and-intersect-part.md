---
id: the-turned-capped-tubes-union-refuses-a-ruling-side-its-subtract-and-intersect-part
kind: issue
title: The union of a capped tube turned sqrt(R escalate) refuses the seam ruling's side at the rim by departure, in band, where subtract and intersect part the same pair
status: closed
opened: 2026-12-07
priority: P3
cost: M
closed: 2026-12-26
---

Found by HELDRECORDS `pi-seam-main-red` (branch `heldrecords/pi-seam-main-red`), re-pinning
`sweep`'s `pi_seam_and_kiss_through_the_boolean::the_sphere_capped_tube_turned_within_a_hair_of_aligned`.

## What

The tube `rod_z(1, 0, 2)` and the hemisphere on its top cap, the
hemisphere turned about the axis so the rim vertices sit
`apart = ±√(R·escalate)` apart (1e-4 at ε 1e-9). The sphere face's reach
stands `apart²/2R = escalate/2` off the tube's seam ruling, inside the
band `(zero, escalate)`.

- `tube ∪ cap` and `cap ∪ tube` refuse `Escalated { Coincidence(SectorSide, Moot) }`
  on `topo::SectorPairRead::FaceDeparture`, margin `∓4.99999974756804e-9` (ε 1e-9),
  `∓4.99999e-6` (1e-6), `∓4.99978e-12` (1e-12): the band-relative pose
  is in band at every ε.
- `tube ∖ cap`, `cap ∖ tube`, `tube ∩ cap` and `cap ∩ tube` build at
  every ε, and they build the right bodies: the operand whole and empty,
  to 1e-12 relative volume (`tube_and_cap_part`).

This answer arrived with PR 8579 (`splice/germ-plane-since-7920`, bisected on
`--first-parent` from dd11fe763 to 35edaedac). Before 8579 every op built
at this pose. The refusal is the same reading
`a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure`
closed as the honest answer (the C5 end rule leaves the band's gray zone
undecided), and the row now pins it.

## The question

Under one geometry, ∪ asks a sector-side question that ∖ and ∩ either
never ask or answer another way, and those two answers are right. The
row is to find out which:

- The union's fan reads the ruling's side at the rim and needs it; then
  ∖ and ∩ should face the same side and are reaching their answer
  without it. If so, say why that holds, or make them refuse alike.
- Or the side is moot to the result (`Moot` is in the decision). Then the
  union could settle it the way ∖ and ∩ do, and build.

The pin goes red when either lands
(`the_sphere_capped_tube_turned_within_a_hair_of_aligned`, `Expect::Departure`).

## Closed (2026-12-26): the union builds, since PR 10971

BOXFINISH's PR 10971 (`9b3929cc23f`, bisected by GREEN's lane A) reads an
edge that leaves the shared rim to the side the glue holds for its face
(`leaves_the_rim`), so the union no longer asks the ruling's departure. At
`apart = ±√(R·escalate)` both orders build the tube and the half ball, with
the closed form's volume and census 4, 8, 6, 1, as ∖ and ∩ part the two: the
second answer above. GREEN's round 10 PR re-pins the row to the build.
