---
id: two-circles-boxed-from-a-tangent-to-a-crossing-read-one-meeting-with-the-ring-undecided
kind: issue
title: Two circles boxed from a tangent to a crossing read one meeting: a ring the box leaves undecided is taken as the found meeting's, and a second meeting is dropped
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [a-fillets-tangent-joint-is-solved-again-over-a-box-after-the-census-found-it]
---

Found by the class sweep of
`a-fillets-tangent-joint-is-solved-again-over-a-box-after-the-census-found-it`
(`boxfinish/an-arc-pairs-level-angle-over-a-box`), which leaves this path
as it was.

## What is wrong

`geom-brep` `curve_pair.rs` `ringed_by` answers "ringed" wherever the
candidate's distance from a found meeting is *not decided past the band*
(`curve_pair_meet_same`, `!= Ok(Positive)`). At `f64` that is C5's ring:
the distance is at most the escalation. Over a box it is also every
distance whose enclosure straddles the band, so a candidate that is the
found meeting at one member and a second meeting at another is dropped,
and `meet` answers `Ok` with one meeting.

**Measured** (ε 1e-9, `Sym<Interval>`, shipped rules, `meet` in both
orders). A circle of radius 0.5 about the origin on `[0, 3]`, and one of
radius 0.3 through its end `J = (0.5, 0)`, its centre `J + 0.3·(cos t,
sin t)`, held at `J` and on its own arc `[−3, 0]`, `t` boxed:

| `t` | read |
|---|---|
| `[0, 1e-3]`, `[1e-9, 1e-3]`, `[0, 0.1]` | `Ok`, one meeting, `curve_pair_meet_same` left undecided |
| `[1e-7, 1e-3]`, `[1e-4, 1e-3]`, `[0.05, 0.1]` | refused (`curve_carrier_gap`) |
| `[1e-3, 0.1]` | one order `Ok` with one, the other refused |

At `t = 1e-3` the circles meet again at `J`'s reflection across their
line of centres, `3.75e-4` m from `J` and on both arcs. The same two
circles tangent inside read alike.

**Read, not driven:** `topo`'s `census::curved::meet_unlogged` (ledger row
F54) forwards a meeting's escalations only where it refuses, so there the
undecided ring is dropped with an `Ok` and the census reads the pair
clean.

A line and a circle boxed alike refuse
(`found_meeting_rows::a_box_from_a_tangent_to_a_crossing_is_refused`),
since the reflection's window is read before the ring is.

## Owed

An undecided ring is no ring: the candidate is held as undecided and
refuses, or its distance is posed so that a box whose members agree
decides it. `ringed`'s callers that read "ringed" as "nothing to do"
(`Found::offer`, `Found::read_with`, `Found::finish`) and `reflected` are
each to be asked which side is the safe one.

**Closes when** the table's first row refuses in both orders and no
document that certifies loses its certificate for it.
