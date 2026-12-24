---
id: a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface
kind: issue
title: a short span within the zero band of the surface from end to end, both ends decided on, is answered as one end's or an inside meeting, not as lying on the surface
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
---


Filed by SPLICE's gap-end lane, 2026-12-23, from the review of PR 9793 (`splice/gap-end-escalates`).

## The finding

Take a unit circle crossing a sphere of radius 2 at slope 1e-2, ε 1e-12, its parameters measured from the crossing. `cross` answers:

- span `(0, 3e-11)`: `[End(Start)]`. The stop stands 0.30ε off, 3Kε along from the crossing.
- span `(−3e-11, 3e-11)`: `[Inside]`. Both ends stand 0.30ε off.

Each span lies within the zero band of the sphere from end to end. C5's end rule reads it so: a root joined to both ends by runs on the surface belongs to neither end, and stands where its chords put it. So the kernel's answers are the ratified rule's (PR 9733; PR 9793 makes `cross::owed_ends` and `conic_oracle::settled_outside` state that one rule). On main they are the same answers.

What the rule does not settle is whether such a span is a meeting at all. A span on the surface from end to end is what `Pose::Lies` says of a whole carrier. A short span within the band throughout is answered instead as one crossing, placed at an end or inside. A reader that walks the span sees one point where the surface holds a whole stretch.

## The question

When a span stands within the zero band from end to end, both ends decided on, should `cross` answer it as lying on the surface (a coincident stretch, the band's to call), as a meeting the rule places, or as a refusal? This is the end rule's ground (C5), so it is a design question for Ev, not a lane's choice. It is not the gap-end unit's: that unit owes an end in the gap, and both ends here are decided on.

## What would close it

A ruling on the shape of the answer, then `pose` or `cross` building it, with the two spans above as its rows.

## Two more spans of the same shape (2026-12-24)

The near-tangent-line lane's rows are this question on a line hugging a wall (`curve_face::line_run_rows::a_crossing_that_hugs_the_wall_to_both_ends_is_placed_by_its_chord`; the evidence is in `an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out`, "Evidence from the near-tangent-line lane"). Both ends are decided on and both runs from the crossing are on the wall:

- a line 11 ε inside a unit wall at a slope of 1e-4 to its axis, the span from just before the crossing to 0.9 ε off: `[Inside]`;
- a line 1 mm inside it at a slope of 0.2, the span from 3 ε before the crossing to 0.9 ε off: refused on `curve_pair_span_end_side`, the root's place by its chord lying in the band's gap.

Each is an answer or a typed refusal under C5 as ratified, so neither is silent. Whichever shape the ruling gives a span within the band from end to end, it gives these two as well.

## The Boolean now makes such spans (2026-12-24, branch `splice/joined-run-boundary`)

A span is split where its end's stretch meets the face's boundary (C5's crossing-side clause, PR 10433). Where the boundary lies past the crossing, away from the end, the piece back to the end stands within the zero band of the surface throughout, with the crossing on it, joined to both ends. On a plane its pose is `Lies`, and it is read as an edge in the plane. On a curved wall `cross` answers the crossing `Inside`, neither end's, and the curved lane's arm for an edge with both ends on the carrier refuses it (`CurvedPierceUnsupported { trim: None }`), or the crossing's own placement reads in band.

Measured at ε 1e-9 by the seam battery in `analysis/splice/joined-run-battery/`: a block's edge ending on a cylinder's or a cone's wall, the wall's own seam past its crossing. Of 1,536 operations, 59 that built at the right volume refuse now, all `B ∖ A`. In 40 of the 59 the pose's other three operations refused already; in 19 all four built. On the two of them traced, main did not see the edge pass over the seam, and the branch splits there and refuses the piece back to the end.
