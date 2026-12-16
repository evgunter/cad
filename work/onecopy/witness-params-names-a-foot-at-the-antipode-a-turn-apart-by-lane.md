---
id: witness-params-names-a-foot-at-the-antipode-a-turn-apart-by-lane
kind: issue
title: Span::witness_params names a foot at the span middle's antipode a turn apart by lane, so a two-span meet can read other witnesses at f64 and at Interval
status: open
opened: 2026-12-16
priority: P3
cost: E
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

The foot is past the span on either copy, where no overlap ends, so no
answer is known to rest on it. It is the reading `Period::near`'s span
argument (F31) does not cover.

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
