---
id: witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane
kind: issue
title: Span::witness_params names a foot at the span middle's antipode a turn apart by lane, so a two-span meet can read other witnesses at f64 and at Interval
status: closed
opened: 2026-12-16
priority: P3
cost: E
closed: 2026-12-24
pr: 10372
---


Filed by `heldrecords/mirrored-cross` (PR 9336, fix pass 1), from its review.

## What

`Span::witness_params` (`crates/geom-brep/src/curve_pair/span.rs`) names
each foot of the other span's ends about this span's middle
(`Span::branch`), and reads the witnesses `mid(t0, t)` and `mid(t, t1)`.
That naming's one tie is a foot at the middle's antipode. At `f64`
`Period::near` decides the mark at the rounding. At `Interval` an
enclosure straddling it takes the upper copy. So the two lanes name such
a foot a turn apart, read other witnesses, and a two-span meet's verdict
logs can part.

On a span short of a turn, the foot is past the span on either copy,
where no overlap ends. On a span of a **whole turn**, the middle's
antipode is the seam, so it is a foot at an end, where a shared vertex's
feet land, that is named a turn apart: the end feet part by lane, on main
as here. Whether an answer rests on it is not traced. It is the reading
`Period::near`'s span argument (F31) does not cover.

The demonstrating pose is `geom-brep`
`curve_pair::span_rows::a_whole_turns_end_feet_give_the_same_witnesses_in_both_lanes`
(ignored, red until this row closes). On the circle over `(0, τ)` and
`(0.3, 0.3 + τ)`, a foot at each end and an ulp either side of it
witnesses differently at `f64`, at an `Interval` point and at an
`8e-15` box (the delta review's `probe_delta_witness_params_on_a_whole_turn`).

PR 9336 first moved this naming to the end rule's windows, cut at the
ends. The review measured 113 two-arc meets parting there, because a
shared vertex's feet land at the ends. It went back to main's naming.

## Owed

A naming of the witnesses that no lane can part at any foot. For example,
read both copies' witnesses where the cut is undecided. Or argue at the
site why no reader rests on a gap foot's witnesses. Probe it with the review's
`probe_meet_of_two_arcs_of_one_circle_lane_logs` (branch
`heldrecords/review-mirrored-cross-build-a3f91c`), with a foot placed at
the antipode. On main and on PR 9336 that probe parts 302 of its 1200
meets, the same set; their cause is not traced here.

## 2026-12-23: a span short of a turn meets it too (BOXFINISH)

Read, not measured, while the same tie was taken out of `Span::place_param`.
It needs no whole turn: a foot at the middle's antipode is held to the start
on one copy and to the stop on the other, so the lanes read their witnesses at
different ends and log what they read there. A half turn beside a quarter turn
of one rim is enough, where the quarter ends opposite the half's middle.

`Span::on_turn`, which cures `place_param`, does not cure this one: it is the
naming that PR 9336 tried and took back, since a shared vertex's feet land at
its cut.

**What to try.** A foot past the span ends no overlap, so it needs no witness,
and whether it is past is already asked: `pose::end_candidates` reads every end
of either span against the other. One case to settle first is a foot past an
end and within the zero of it, which that reading calls the end's: it does need
a witness, and the witness is the end's own.
