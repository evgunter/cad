---
id: two-crossings-of-a-near-tangent-beside-a-smooth-seam-refuse
kind: issue
title: Two crossings at 1e-4 beside a smooth seam refuse, where the same loop opened elsewhere answers
status: closed
opened: 2026-12-27
closed: 2026-12-28
pr: 11931
priority: P2
cost: E
refs: [an-endless-splines-seam-that-is-a-corner-is-no-legs-end, a-crossing-at-a-splines-crease-refuses-on-its-spread]
---

Left by the unit that made an endless clamped spline's seam a leg's end.

## What is so

A smooth closed cubic, opened to a clamped spline and read with no ends, against a line that leans on it by 1e-4 rad and
crosses it 1e3 zeros past the seam and once more far on. The pair refuses, on `MeetRead::Stretch` or `MeetRead::PairGap`,
with both crossings found. Opened elsewhere the same loop answers with the two, and so did main before the seam was a
crease.

**8 of 6,000 readings** (1,500 drawn loops, both orders, opened at the crossing and elsewhere, leans of 1, 1e-2 and 1e-4),
and all at 1e-4, where 738 of the 762 readings within 1e3 zeros of the crossing refuse with the loop opened elsewhere too. The loops
are eight points at `r·(cos kπ/4, sin kπ/4)`, `r` drawn from 0.85 to 1.15, through `PeriodicNurbs3::interpolate` and
`base_opening`.

**Why.** At so slight a lean the window about the polished pair is not proved, and it is `walk::strayed`'s other proof that
answers: how far each carrier stands from its chord over the arc to its piece. That reads `|C″|` over the arc, which has
no bound across a full knot, and no way over the seam at all.

## The cure

The jump in that bound as well. Over an arc of `w` of the parameter that passes the knot, a carrier stands from its chord
by at most `A·w²/8`, `A` the greater bound of the two sides, and `|ΔC′|·w/4`, `ΔC′` the jump of the derivative itself and
not of the unit tangent. The arc over the seam is read as `Read::turns_near` reads it. About 25 lines.

**Closes when** the 6,000 lose none, with one of the eight as a row.

## Closed (2026-12-27)

`walk::Read::off_chord` holds that bound, and the choice of a stop's pair asks it too (`walk::runs_over`). All 8 answer,
and the 6,000 readings match main's. Held by `joint_rows::two_slight_crossings_beside_a_smooth_seam_are_two`.
