---
id: a-ray-within-the-band-of-an-edge-logs-an-escalation-where-it-has-read-the-edge
kind: issue
title: a ray within the band of an edge logs an escalation where it has read the edge
status: parked
opened: 2026-12-13
priority: P1
cost: H
blocked_on: [9097]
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
