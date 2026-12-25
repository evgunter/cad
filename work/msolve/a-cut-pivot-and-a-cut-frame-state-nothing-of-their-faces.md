---
id: a-cut-pivot-and-a-cut-frame-state-nothing-of-their-faces
kind: issue
title: a cut pivot and a cut frame state nothing of the faces and axes they are cut from, so a bolt mated by one is a finding at its seat and its fit
status: open
priority: P2
opened: 2026-12-25
---

`pose_at` (`crates/editor-core/src/coincide/stated.rs`) reads a pose's role
as what the definition read it off: a flag's plane is its face's, and a
pivot's axis and point are its rim's. Of a cut it does so for the plane of a
flag alone. A cut pivot and a cut frame are themselves through every role, so
a mate of two states that the two poses are one, and nothing of a face.

**What a person sees.** A bolt mated by its underside cut by its axis, onto a
plate's top cut by the hole's, stands where the pivot of the two rims stands
it. By the rims its seat and its fit are proven; by the cut both are findings
(`flag_and_pivot_structural::a_bolt_mated_by_a_cut_pivot_is_a_finding_at_its_seat_and_its_fit`).
Loud, and nothing is wrongly proven.

**It looks like a few lines.** What a cut holds whole is a role of what it
makes: the axis of an axis cut by a plane is that axis; the `xy` plane and the
`x` line of a frame cut from a flag are the flag's. `pose_at`'s arm for a cut
already carries a flag's plane down so, with its flip. The other half, that
the pivot's plane across its axis is the face cut, or that its point lies in
the cutting plane, is a statement of incidence and not of one pose, and needs
the shape that `Written` gives a flag's and a pivot's cells.

**Done when** the bolt's row reads as the rims' does, where the two read one
radius and one height, and a typed number still leaves a finding.
