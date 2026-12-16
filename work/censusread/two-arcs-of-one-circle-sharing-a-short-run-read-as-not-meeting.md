---
id: two-arcs-of-one-circle-sharing-a-short-run-read-as-not-meeting
kind: issue
title: Two arcs of one circle sharing a run 12–20ε long read as not meeting, and a 30ε internal kiss reads as two meetings
status: open
opened: 2026-12-15
priority: P3
cost: M
---


Found by the delta review of PR 9386 (HELDRECORDS), on its review probe branch `heldrecords/review-bridge-touch-end-a55d5f` (`38fd2a5858`, "short shared-run rows").

## What

The census's one reading of an edge pair (`census::edges_meet`, `crates/topo/src/census.rs`) reads a curved pair through the curved lane (`curved::interior_meetings`, `crates/topo/src/census/curved.rs`). On two arcs of one unit circle sharing a run `w` long:

| `w` | reading |
|---|---|
| 25ε and up | `Along` |
| 12–20ε | `Nowhere`: the run is not found and no meeting is placed |
| 2–8ε | escalates |

Two lines overlapping 10ε read `Along`. So the curved lane has a band of short shared runs where it reads two edges that overlap as apart. A record of them would read stale, and the carry would land nothing.

Also: a 30ε internal kiss (a circle inside another, the radii 30ε apart, touching at one point) reads `NotOne`. The meeting places two points either side of the kiss rather than one.

## Owed

- Read a short shared run as `Along` or escalate. Never `Nowhere`.
- Read an internal kiss past the band as one point.
- Pin both on the reading (`census::edges_meet_rows`).
