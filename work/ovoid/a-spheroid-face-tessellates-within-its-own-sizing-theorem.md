---
id: a-spheroid-face-tessellates-within-its-own-sizing-theorem
kind: unit
title: A spheroid face tessellates on the sphere's chart and pole fans, sized by its own pinned worst-triangle theorem
status: closed
branch: ovoid/spheroid-mesh
opened: 2026-11-22
priority: P0
cost: M
closed: 2026-12-26
pr: 11524
parent: an-ovoid-cannot-be-authored
---



Unit 6 of `an-ovoid-cannot-be-authored` (Ev, PR 7289). The designers'
bar: "tessellates within its theorem"; their door list: "the sphere's
chart and pole fans, with the lane's own sizing theorem under
`[mesh.sizing]`". The rule is `crates/mesh/README.md` `[mesh.sizing]`
(ratified #5708): each lane meshes as coarse as its own pinned
worst-triangle theorem allows, with no safety factor.

## What is true when it is done

- `mesh`'s chart table (`crates/mesh/src/chart_table.rs`, `Analytic`)
  has a spheroid arm on the sphere's chart and pole fans; `walk.rs`,
  `trimmed.rs`, `memo.rs` and `chords.rs` (the spindle's other mesh
  sites) handle it.
- A spheroid lane's worst-triangle theorem is stated in
  `crates/mesh/README.md` beside the sphere's and pinned by a test that
  breaks if the bound is loosened or tightened past its proof: the
  deviation of a chord-sized triangle from the surface, in terms of
  the principal curvatures, whose extremes on a spheroid are at the
  poles and the equator (`c/a²` and `a/c²` for the meridian,
  `1/a` and `c/a²` across it, prolate and oblate swapped).
- Every body unit 5 builds tessellates watertight (`mesh::validate::check_mesh`),
  with signed volume inside its certified bound of `4/3·π·a²·c` for the
  full spheroids, and inside the theorem's deviation everywhere.

## Check first

That the sphere's pole fan is sized by a reading that stays true when
the meridian's curvature at the pole is not the equator's. On a prolate
spheroid the pole is the most curved point; if the sphere lane's fan
assumes one curvature everywhere, the spheroid's fan needs its own
sizing, which is this unit's to write. If the theorem cannot be pinned
without a constant the README does not class, **stop and report**.

## Rows and ground

- Changes no other row.
- Crosses TESSLANE (`chart_table.rs`) and CHORD. Announce on TESSLANE's
  log.
- Runs beside units 7, 8 and 9.
- Review: **single (FULL)**: the theorem's proof is the review.
  Difficulty **M**.

- 2026-12-23 — Banded P0: lily wall 4 (`the-lily-bud-is-an-ovoid-and-wall-4-is-deleted`) went P0 on request in chat and waits on this, and a blocker takes the band of what waits on it.

- 2026-12-24 — Two facts from the spheroid kind (PR 10328), true off the surface, that this unit meets:
  - **The residual's size is no distance.** At the band it is the distance `δ` to first order. Farther outside it is between `δ/(a/c + c/a)` and `δ`. Farther inside it is at least `δ`, so as a clearance it is on the unsafe side.
  - **The inverse is no foot.** A point `δ` off the surface reads the place on its ray from the centre, up to `(a/c + c/a)/2 · δ` from it: 5δ at 10:1. So a point within ε can read a place outside ε. The azimuth is exact. A door that needs a foot brings its own.

- 2026-12-26 — **The check-first.** The sphere has no sizing of its own for the fan: its steps read the latitude nearest the equator and one radius, which would not hold at a prolate pole. The spheroid's steps read both ends of the face's latitudes, and a pole is an end, so the fan is held by the same theorem. It needs no constant.
- 2026-12-26 — **The last bullet is not met here.** This unit lands before the revolve, so its bodies are a sphere's stretched by test support. The revolve's own go to `a-spheroid-face-is-read-by-every-reader-at-rest`, which lands last. What the lattice leaves on the table is `a-spheroids-lattice-is-finer-than-its-own-bound-asks` (TESSLANE).

## Closed

2026-12-26, PR 11524. Left: the revolve's own bodies, on
`a-spheroid-face-is-read-by-every-reader-at-rest`; the lattice's losses, on
TESSLANE's `a-spheroids-lattice-is-finer-than-its-own-bound-asks`.
