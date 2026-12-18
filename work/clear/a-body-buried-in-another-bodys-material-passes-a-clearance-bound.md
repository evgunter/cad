---
id: a-body-buried-in-another-bodys-material-passes-a-clearance-bound
kind: issue
title: A body buried in another body's material, its faces more than c from the other's, passes clearance(a, b) ≥ c (and reads Exceeded for ≤ c): a clearance reads faces, not material
status: closed
opened: 2026-11-14
priority: P1
cost: M
closed: 2026-12-17
branch: clear/buried-body-violates
pr: 9569
---



## Finding

From the design fork on `signed-penetration-depth` (fork row 267).
Both designers found this by reading the code; it has not been run.

A clearance assertion's sides are read as faces. Nothing on the
clearance path (`topo::clearance`, editor-core's `wire_clearance`)
reads material. Take a ball strictly inside a block's material, with
every face pair more than `c` apart:
- `clearance(ball, block) ≥ c` answers `Holds`;
- `≤ c` answers `Exceeded`.

Over a parameter box the drive certifies that for the whole box. Two
blocks that share material by a crossing read distance 0 and are
`Violated`. So shared material violates or holds depending on whether
a surface happens to cross.

## What E3 says (as changed by this fork's `[ev]` PR)

A body reference selects its material and a face reference its face.
The clearance is the distance between the two point sets.

## What a fix needs

1. **Pin first.** A small block inside a large one, with
   `clearance(a, b) ≥ 1 mm` over two body references, at `Interval` and
   at `f64`. Today it holds, and the pin must flip.
2. **After the sweep certifies the faces at least `c > 0` apart**, the
   boundaries cannot cross. So each shell of one side lies wholly
   inside or wholly outside the other body's material, and one
   inside/outside reading decides it (`point_in_solid`, generic over
   the lane scalar).
   - The reading runs only where the shell's box lies inside the other
     body's box.
   - Within a certified leaf, containment cannot change across the box
     without the boundaries meeting, so one reading at the `f64`
     rebuild decides it for the whole leaf. Argue this in the code.
   - A face selection inside a body's material reads the same way.
3. **Results.**
   - A buried shell violates `≥ c` and proves `≤ c`.
   - Its witness is "this point of `a` lies in `b`'s material".
   - A core inside a cavity still holds, because the containment door
     counts every shell.
   - A free-form wall the containment door refuses refuses typed. Only
     nested parts reach that refusal.

Also, as stale text: editor-core `clearance.rs`'s module header and
the doc comment on `an_interpenetration_is_reported_violated_not_refused`
(`m10_5_r2_probes_interval.rs`) cite `work/curved/signed-penetration-depth.md`.
Reword both to say that the coincidence is the intended witness (a
violating pair).

## Closed

A clearance assertion's body seat now selects its material (E3).

- **The read.** Past a verdict that certified every face pair apart,
  where a separation of 0 would change it, `wire_clearance` asks
  `topo::clearance::with_material`. That reads each piece of one seat
  against the other seat's material (`topo::clearance::buried`). A
  piece is a shell of a body seat, or the face of a face seat. A piece
  a vertex of which lies past the other side's face reaches
  (`solid_contain::FaceReach`, read on the lane's own bodies) is
  outside with no rebuild asked for. Only a piece nested in that reach
  has one vertex read by `point_in_solid_faces` on the `f64` rebuild.
  `buried`'s doc argues why the pieces decide the question, why one
  point decides a piece, and why one reading decides a certified leaf.
  Two seats of one body are the self-clearance and are not read.
- **The verdicts.** A buried piece violates a lower bound above 0
  (`> 0` included) and proves an upper bound, with
  `Evidence::Buried` ("this point of a lies in b's material") as the
  witness. A nested piece left unread refuses typed, naming its own
  seat: `EngineRefusal::MaterialUnread`. A piece outside the reach never
  refuses, so a clearance evaluated per family member, which has no
  rebuild beside it, still holds a far body.
- **The witness type.** `Witness::geometry` became
  `Witness::evidence: Evidence` (`Pair` or `Buried`). pncad's
  `ClearanceOutcome::{Within, Violated}` carry `ClearanceEvidence`;
  Python's `Verdict` gains `buried`; the viewer says "the two share
  material, 0 apart".
- **Stale text.** editor-core `clearance.rs`'s module header and the
  doc of `an_interpenetration_is_reported_violated_not_refused` now say
  the coincidence is the intended witness, a violating pair.

**Pinned by** `crates/editor-core/tests/a_buried_body_violates_a_clearance_interval.rs`.
A block buried in a block violates `≥ 1 mm` at `Interval` and over a
drive leaf, and proves `≤ 1 mm` from either seat. A band is broken.
A face seat reads the same way, while two face seats hold. A core in a
cavity holds. Blocks side by side hold. A block in a twisted spline loft
is buried in it. `member_read_key`'s
`a_clearance_per_member_holds_against_a_far_body_with_no_rebuild` holds
and exceeds a far body per member, with no rebuild. topo's
`material_rows` pin `with_material`'s table with the read injected:
each bound at 0 (a band from 0 met), no read where 0 changes nothing,
and a refused read refused. topo's `buried_rows` call `buried` itself:
a piece past a holder the door refuses is outside with no rebuild; a
nested one reaches the door, whose refusal names the nested piece's
seat, as does a missing rebuild; and a vertex on the boundary refuses.
pncad's `the_nominal_clearance_door_answers_a_buried_block_with_its_point`
and the viewer's detail row read `ClearanceEvidence::Buried`.

**Not as the row wrote it.**
- At `f64` the assertion refuses `NeedsCertifyingLane`, before and
  after. So the `f64` half of the pin is the `f64` rebuild's reading
  under the `Interval` lane.
- The containment door now reads spline walls (`FaceGeo::Spline`), so
  a loft's free-form wall no longer refuses. The typed refusal stays,
  for a wall the door still refuses (a spindle sheet). `buried_rows`
  pins it on a topo body rather than by a document.
- "The shell's box inside the other's box" is read as a vertex past the
  other's face reaches, along directions that turn with the body
  (`FaceReach`, the containment door's own gate), not world boxes: a
  padded box is not a point of the shell, and a vertex is.

**Sweep** (callers of the clearance sweep and of `verdict_of`):
- `wire_clearance`: fixed.
- `clearance_at_dials` and `clearance_over_at_dials` (`Replayed::at`):
  not fixed. The selection there is a face scope (`FaceScope::All`),
  and whether that scope is a body reference is filed as
  `the-clearance-query-doors-whole-body-scope-reads-faces-not-material`
  (P2).
- `self_intersection`, `topo::clearance::embedded`, and the shell's
  cavity gate: one body on both sides, which is the self-clearance.
- pncad `clearances_at_nominal`, the Python `Verdict`, and the viewer's
  `Cleared`: they read the assertion, and are updated.
- Blind spot: a door that measures between bodies without the sweep.
  A second pass over the measures found that `distance` reads entities
  and poses, and `gap` reads a mating pair. Neither reads a body
  reference.

