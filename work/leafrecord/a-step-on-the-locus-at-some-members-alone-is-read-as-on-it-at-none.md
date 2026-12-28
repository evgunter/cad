---
id: a-step-on-the-locus-at-some-members-alone-is-read-as-on-it-at-none
kind: issue
title: A step on the tangent line at some members of a box alone is read as on it at none, off the record
status: open
opened: 2026-12-28
priority: P2
cost: M
---

`FaceRun::of_chart` (`crates/geom-brep/src/shared_run.rs`) says whether a step of a face's boundary lies on the locus by
`structure_positive` on its box, which is off the record. Over a box, a step that lies on the locus at some members and
off it at others is on it for none: it covers nothing, the side reads the quarter turn, and that is decided. So nothing
is left open where the members differ.

Shown at the unit (the review of PR 11958, `rv_zz_on_or_off`): an edge 3 ± 0.5 ε off the locus. Its members read `Run`
`Zero` or `InBand`, and the box reads `SharedRun::Straddles` on both sides with no escalation. The same at 3.5 ± 0.5,
4 ± 2 and 5 ± 2 ε. A leaf there parts from its members, and does not certify falsely.

**No boolean was found that gets there.** Rods slid past a line, 34 boxes drawn for it: all 34 were left open by other
readers (`EdgePairPose::Offset`, `TangentLineRun`).

**What it needs:** the pick on the record, or a step that may be on the locus read as both.

**Closes when** such a box holds every member's reading or leaves an opening, with a row at the unit.
