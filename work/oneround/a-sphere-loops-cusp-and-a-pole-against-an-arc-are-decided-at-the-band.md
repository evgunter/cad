---
id: a-sphere-loops-cusp-and-a-pole-against-an-arc-are-decided-at-the-band
kind: unit
title: a sphere loop's cusp and a pole against an arc are decided at the band on re-posed quantities, and import's closed-form side reading stops reading past them
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/sphere-cusp
refs: [8299]
closed: 2026-12-19
pr: 9032
---


Cut from the re-posing census's question on a sphere loop's junction
that turns by nearly half a turn (its unit "poses read at rounding";
sites `geom_brep::props::curved::{sphere_pole_left, plane_side}` and the
cusp premise). Two designers agreed after two rounds
(`analysis/design-fork/a-sphere-loops-junction-that-turns-by-nearly-half-a-turn`).
Not put to Ev: the answer applies DESIGN `[topology.tiers]` (whether a
point lies in a face has one reading, the point-in-face doors') and
`[topology.census]` (two edges sharing both end vertices are read by
the largest distance between them, and one in band refuses), and the
text it changes is agent text.

## The finding

Two questions were answered by one instrument.

1. **Is this pole in this face?** Import and tier 3 ask it. Tier 3
   reads `chart_singularity::place_on_boundary` and then the face's
   door. STEP import's normalization still reads
   `sphere_pole_left` (through `chart_singularity::locate`), the
   closed-form turning sum, with looser premises than props' own
   (`Cusp::Rounding`, a plane test held against rounding) so that it
   agrees with the doors on more inputs. The two rounding charges are
   the cost of that borrowing. The move of import onto the doors is
   IMPORTGATE's open row
   `import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave`;
   `sphere_pole_left` leaves with it.
2. **Which side of its loops does a sphere face lie on?** Props asks
   it (`pole_side`, `sphere_loop`), to measure the face and check its
   sense bit, and `[topology.tiers]` names a chart-free reader for it.
   This reading stays, decided at the band on re-posed quantities.

A lens narrower than the band is within ε of its own mirror image,
which runs the other way round, so it has no side: loudly unread is the
only sound reading, and `[topology.census]` already refuses its edge
pair. Measured by a designer on the crate: where the closed form
declines, `Sides::left_holds` falls to the chart walk, and the walk
decides lenses a thousandth of the radius wide whatever the band is.

## What is built

- **One cusp premise, at the band.** `props_sphere_loop_cusp` is levered
  by the shorter of the two arcs' reach from the junction (the arm
  `[topology.census]` reads for two cells sharing a vertex), not the
  sphere's radius. `Cusp` and `require_turn_read` go.
- **A pole against an arc** is posed on the pole's signed distance to
  the arc's carrier circle, along the sphere, at the band, where it is
  the pole's height over the arc's plane today
  (`props_sphere_pole_plane`): definite gives the circulation; Zero
  (within ε of the circle, clear of the arc) leaves the circulation
  unread, which the turning sum needs only for an arc whose image sweeps
  half a turn or more; in band refuses. Both designers derive that the
  image sweeps less than half a turn whenever the distance to the
  circle is under 1/√2 of the distance to the arc; the unit proves or
  measures it before leaning on it.
- **`sphere_pole_left` reads nothing past those premises until import
  leaves it.** An in-band or Zero cusp, or an in-band pole, maps to a
  refusal there, never to the walk; its plane test is the same posed
  distance; no rounding charge is left in it.
- The rider
  `a-pole-read-in-an-arcs-plane-but-off-its-span-takes-circulation-plus-one-by-fall-through`
  (`circulation(arc, Sign::Zero)` returning +1 for a pole off the arc)
  is run first and closed by the Zero arm if it reproduces.

## What moves

The narrow rows of `thin_lens_far_from_poles` and the closed-form
counts of the `small_arc_stars…` fuzz tests
(`crates/geom-brep/tests/chart_singularity_sweep.rs`) ask for readings
the census rules out and move to refusals. A legal tangent junction
(two edges leaving a vertex along one ray and parting at second order)
is refused by props today and stays so. Any other body that newly
refuses goes to the orchestrator before the PR branch is pushed.

## The height against the distance, on stored circles

From PR 9018's review (its NOTE 1). A pole's height over an arc's plane
and its distance to the arc's circle share a sign on a circle exactly on
the sphere. On stored data they do not: the plane's zero set stands
`δh / sin β` from the circle, `δh` the stored centre's rounding. Read at
60 digits on the stored numbers, the two signs differ up to 3.9e-10 m
from the circle on a unit sphere at the origin (`β = 1e-7`), 1e-8 m on
a unit sphere centred about 900 m out, and 9.9e-7 m at `R = 1 km`.

The door that still decides on the height after PR 9018 is
`sphere_pole_left` (reached through `chart_singularity::locate`): it
reads each arc's circulation from `plane_side`'s height
(`chart_singularity_pole_plane`). `pole_side` reads the distance
(`pole_against_arc`). This unit moves `sphere_pole_left` onto
`pole_against_arc` and deletes `plane_side`. No body was built for that
door.

## Not this unit

Import's move onto the doors (IMPORTGATE's row, with a key-free entry
to the door or the pass run after a body exists; the cone's `nappe`
goes with it); the walk, `holds` and `nappe`, which stay while tier 3
reads a spindle sheet's apex through `chart_singularity::holds`
(`topo::validate`'s `sheet_unshown`), with the walk's own rounding
entry; reading a tangent junction's turn from the arcs' second-order
separation.

**Tier:** single FULL review on Fable 5.2 (M: two decision rules move
to the band and one arm stops defaulting; the claims are whether any
side can still be read where the band holds it).

## Closed

Landed as PR 9032 (merged 2026-12-19 01:13Z as `e8deadd3d38`), after a single Fable review, a delta read and three fix passes. The last was merged on the orchestrator's read, over main's `enclosure_mints` red, which is held by `work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`.
- A sphere loop's cusp and a pole against an arc are decided at the band.
- An in-band premise of the loop or of a junction ends on its own lever (`SideUnread::InBand`).
- A premise decided Zero is walked.
