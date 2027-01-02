---
id: a-corner-is-read-by-its-carriers-before-its-spans
kind: issue
title: At a shared corner the plane reader asks the carriers first, where the spans' reading mostly answers sooner
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [11943, the-plane-instance-costs-a-profile-many-times-what-seg-does]
---

`InOnePlane::closed_or_parted` (`crates/geom-brep/src/curve_pair/plane.rs`) reads
two spans by their whole carriers, and asks whether the spans themselves stand
apart past the ends they share (`parted_past_ends`, `beside.rs`) only where the
carriers refuse. With the screen of far pairs on, corners are nearly all that a
profile's pair pass costs.

**Measured** on 5016b6549a, release with debug assertions on, `Sym<Interval>`,
sizes known to a millimetre, ε = 1e-9, µs for one corner:

| corner | the carriers | the spans | `meet` today |
|---|---|---|---|
| two lines | 77 | 31 | 77 |
| two lines, turned by 0.4 rad | 99 to 220 | 33 to 37 | 99 to 210 |
| a line and a half circle, both ends shared (a D) | 2,363 | 251 | 2,299 |
| the same, turned (the carriers refuse) | 2,395 | 275 | 2,723 |
| a line and a bump's arc, turned (the carriers refuse) | 210 | 95 to 116 | 291 to 343 |
| a slot's line and arc | 130 | 121 | 123 |
| two arcs of an oval (the carriers refuse) | 340 to 460 | 182 to 193 | 483 to 541 |

The spans' reading said "apart" of all of these. So asked first, it would take
most of a D's corner off, and half or more of two lines'.

**To settle before it is built**:

- **Does the spans' reading ever clear a pair that the carriers read as a
  meeting?** Today it is asked only where they refuse with no meeting found but
  the shared ends, so an answer of theirs never meets it. By its definition it
  cannot: it says that the two stand past the escalation of each other. That
  was not fuzzed.
- **The record.** An answer by the spans leaves the carriers' refusal off it
  (ledger row F84). Asked first, it is the carriers' answer that goes, for a
  point and a box alike or not. What a corner that it does not part costs, asked
  twice, was not measured, and nor was `f64`, where the carriers are cheap.

Follows PR 11943, which changes both files.

**Closes when** a corner over a box is read by its spans first and no answer
moves, or a measurement says that it need not be.
