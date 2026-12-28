---
id: a-ray-within-the-band-of-an-edge-logs-an-escalation-where-it-has-read-the-edge
kind: issue
title: a ray within the band of an edge logs an escalation where it has read the edge
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P1
cost: H
pr: 10504
branch: attempts/band-reading
---


## The finding

DESIGN `[verdicts]` says a ray within the band of an edge meets the
edge, half a crossing for each face the edge bounds. The walk asks
that through the three-valued classifier, so Zero and sliver, which
are one answer to it ("within"), are logged as a verdict and an
escalation. Weighed by two designers on PR 9097 (four rounds, agreed):
the question has two decided answers, *within* where the distance lies
below Kε at every member and *past* where it lies above Kε at every
member, and only a straddle of Kε is undecided, which sets the ray
aside.

## The unit (first of four; waits on PR 9097's `[verdicts]` sentence)

- A band reading in `geom_core::k_stats` that records a verdict for
  within and for past and escalates only on a straddle of its cut. The
  cut is the door's parameter (Kε for the ray and edge; ε for
  `edge_gap::shown`, a root's reach).
- Through it: `edge_gap::Reach`; `curved_edges::fold`'s spread of one
  edge's passages (its rider row); the gap asked only after
  `edge_meets`' two filters (today it is logged and then discarded for
  an edge behind the start or met past its end).
- `edge_gap::shown` (one caller, `solid_contain`'s `rows.reaches()`):
  settle its kind by reading the consumer of the set-aside root. If
  "not shown" holds whatever the truth it is a one-sided test (the
  second unit's door); if not, it is a band reading cut at ε.
- Closes with it: `Reach::escalated` reads an enclosure straddling ε as
  unplaced though every member is within; `shown` reads one straddling
  Kε as unplaced though no member shows.
- Acceptance: the `nested` lines for `edge_meets` (gap) and `fold` are
  gone from `scripts/gates/reader-door-catches.counts`; a needle
  fixture whose answering ray meets an edge in band at every member
  certifies (on PR 8457's head it is predicted refused
  `SliverTerminal`; the measurement is with that unit's lane).

## The needle prediction is untested (2026-12-13)

The reader door's lane tried two fixtures and neither reaches the side
reader over a box. A profile rectangle whose length is toleranced,
1.5e-8 wide: every one of 127 replays bisects on the profile's
`chord_side` before any side read, and the drive refuses
`Budget(Leaves{64})`. A square extruded by the toleranced length: the
witness does not build (the winding margin is in band). A fixture that
reaches the reading needs the length toleranced with no profile node
reading it, for example a Boolean cut at a toleranced station. This
unit builds that fixture first and reports what PR 8457's head returns
on it before changing anything.

## Decided (Ev, 2026-12-14, PR 9097)

`[verdicts]` now opens with the band as a principle: a length is zero up to ε, indeterminate between ε and K·ε, and definite above. Asking which part of the band a length lies in is decided wherever it holds, at whatever scalar it is read. So "this edge is not past K·ε" is a decided reading, and only a straddle of K·ε sets the ray aside. This row is built after the reader door (PR 8457), alongside kinds 2 and 3.

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).

- 2026-12-24 — **Dispatched (ATTEMPTS), letter H, dual**: it changes what
  counts as a decided reading for every ray, and a wrong cut is a wrong
  certificate. `scripts/gates/reader-door-catches.counts` is gone (the
  gate now compares with its base), so the acceptance reads: the
  `// reader_door:` markers at the edge's gap and at `fold` are gone, and
  the gate is green with `GATE_BASE` set. The passages row rides along.

## Closed (2026-12-24, PR 10504)

The band reading is `k_stats::decide_past`, and the needle prediction
held: on main the fixture is refused `SliverTerminal` naming
`SideAtInfinityRead::Edge`, and it now certifies in one leaf. It is
`editor-core`'s `a_side_read_past_an_edge_in_band_certifies_interval`.

Two parts of the unit are not in it, with the measurements in their rows:
the gap asked after the two filters, and `shown` settled as a one-sided
test (`a-ray-asks-the-gap-of-an-edge-its-start-or-its-span-then-drops`);
and the gap of a curved edge
(`a-curved-edge-met-in-band-keeps-its-carriers-escalation-beside-the-answer`).
