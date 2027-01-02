---
id: no-walk-asks-the-face-extent-gate
kind: issue
title: the one-cell lanes' walks ask no quadrature face's extent gate since a resolution is read over the whole surface
status: open
opened: 2026-11-29
priority: P3
cost: M
---



## What

`geom_brep::props::quad::face_extent` (`props_quad_face_extent`: the
area enclosure must be definitely positive, metered as `area/perimeter`)
is asked only of a round a lane's caller ACCEPTS (`quad::Run::ask`, its
`gate`). Since `the-measurement-spends-a-question-budget-widest-first`,
`topo::props`' walks read every face through single-round windows or
per-cell reads and accept none, so no walk asks it: not a sign walk (it
never did), and now not a resolution either. Before, `resolution_runs`
ran each face over its schedule with an accepting `resolution`, so every
measured quadrature face asked it at its met round.

What stands instead: the whole-surface meter
(`topo::props::whole_width_len`) refuses a summed area that is not
positive, and an exhausted resolution refuses the first face whose own
width does not meter (`resolution_stop`, `FaceRun::width_len`, which
reaches `DegenerateFace` on a non-positive lever). A one-cell lane's
face with no certified extent, inside a body whose other faces carry
the area, is therefore not refused by a measurement that meets its
resolution.

A resolution walk that meets its target asks it of every rectangle
face (`topo::props::resolution_walk`, `FaceRun::extent`, through
`quad::cell_face_extent`): the area the face's reading read, metered
over its boundary, as a whole-face caller asked it of the round it
accepted. A sign walk asks none, as before. What remains open is the
one-cell lanes (rotational, trimmed, the Taylor and spiric lanes),
which a walk reads through single-round windows and whose `Run::ask`
gate fires only on an accepted round.

Measured: asking it at the cell door's reading instead (so in sign
walks too) refused `sweep`'s
`bool6r1_probes::the_two_section_slab_margin_is_the_step_itself` slabs
at the validity gate on an in-band extent margin, which main admits.

Before a met resolution asked it, `sweep`'s
`mass_props_are_thread_count_invariant::the_roster_records_the_props_lanes_own_verdicts`
found no `props_quad_*` verdict in the loft prism's walk (its walls take
the exact per-span arm, whose one pass the walk never accepts).

Owed: decide whether a measurement should ask each quadrature face's
extent where it stops (at its kept round, through the lane), or whether
tier 3 owns the question and the gate should leave the measurement path.

Signed: (QUAD lane, `quad/widest-first`)

**2026-12-23, the trimmed lane's area is refined for the meter alone
(`sectarms/trim-piece-degree-pad`).** That lane now holds a face's area
across reads and refines it only against the decision it serves
(`props::quad::trimmed` `climb_area`), which is the meter's lever,
`hi ≤ 3·lo`, since no production read accepts a round and so none
reaches the gate. A production question that asks the extent gate of a
trimmed face needs a climb of its own for it: the held area can miss the
gate where a finer polygon would pass it, and `AreaRounds::Held` answers
that straddle with `Escalated { check: Extent }` as it stands. Such a
climb is bounded by what a level can take off the low end: the whole
width it removes, not half of it.


A face for that climb's row, from the review of PR 9889, in
`props::quad::trimmed`'s test helpers, read with a caller that accepts:

- chart `curved_rational((2, 2), (&[], &[0.4]), &|i, _| [1.0, 1e-2, 1.0][i])`;
- chords `general(&[(0.0, 0.70), (0.5, 0.74), (1.0, 0.70)], 0.0)`,
  `iso((1.0, 0.70), (1.0, 0.8))`, `iso((1.0, 0.8), (0.0, 0.8))`,
  `iso((0.0, 0.8), (0.0, 0.70))`;
- one round at a time, over `KERNEL_QUESTION_WORK`.

Main at `f710af819`, ε 1e-9 and 1e-12: round 0 refuses `Escalated`
(`props_quad_face_extent`); round 1 accepts with area
`[2.4371e-3, 1.4417e-1]`, and round 2 with `[3.4230e-3, 1.4312e-1]`. At
ε 1e-6 it refuses at all three rounds. PR 9889 refuses at all three
rounds at every ε: its level 0 reads `[-1.739e-3, 1.4856e-1]`, meets no
lever, and stops where the next level, `[2.076e-3, 1.4451e-1]`, would
pass the gate and still miss the lever.

## Since `quad/area-refines` (2026-12-26)

The trimmed lane's climb is gone, and `AreaRounds` with it. A resolution walk
that has met its target asks the gate of a rectangle face as before, and
refines that face's area where it straddles (`topo::props`,
`resolution_walk`); `Run::ask` does the same for a caller that accepts a round,
on every spline lane. The one-cell lanes are still asked nothing by a walk.
