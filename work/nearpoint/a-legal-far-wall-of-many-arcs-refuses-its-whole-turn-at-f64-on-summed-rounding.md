---
id: a-legal-far-wall-of-many-arcs-refuses-its-whole-turn-at-f64-on-summed-rounding
kind: issue
title: A legal far cylinder or torus wall of 40 to 200 arcs a rim refuses props_chart_loop_whole at f64 and eps 1e-12, definitely (LoopsWindChart) on some: each arc's rounding times the lever, summed over the loop
status: closed
opened: 2026-11-14
priority: P2
cost: M
closed: 2027-01-02
pr: 12462
branch: nearpoint/closure-turns-49xq9h
---


Found by BOXFINISH's edge-turns review (branch `boxfinish/edge-turns`,
PR 6946). It is pre-existing: the reading on the PR's merge base
refuses these walls identically.

## Measured

Hand-built legal walls through `curved_face_loops`, frame at
(30, −110, 200), axis (1, 1, 1)/√3, at `f64` and ε = 1e-12. The pins
citing this row are in `crates/geom-brep/tests/far_walls_of_many_arcs.rs`.

- **Definite (`LoopsWindChart`), a legal body refused as no boundary:**
  - cylinder r 990, 200 arcs a rim;
  - torus major 600, 200 arcs a parallel;
  - torus major 990, 200 arcs a parallel.
- **Escalated on `props_chart_loop_whole`:**
  - cylinder r 213, 200 arcs: margin 3.66e-12;
  - cylinder r 410, 200 arcs: 8.80e-12;
  - cylinder r 990, 40 arcs: 2.35e-12;
  - torus major 100, 200 arcs: 1.25e-12;
  - torus major 300, 200 arcs: 5.79e-12;
  - torus major 990, 40 arcs: 2.10e-12.

These are the margins with the fixture's frame squared once at `f64`
(`geom::Frame::new`) and its points placed by that frame's motion (PR
7131). Before that the frame was the stated, unsquared columns and the
points `o + x·c + y·s + n·h`: 2.62e-12, 6.91e-12, 1.24e-12, 1.58e-12,
5.33e-12 and 1.50e-12, the same refusals.

At ε = 1e-9 and 1e-6 every one of them measures.

**What it is made of** (inferred, not measured per arc): each arc's
`f64` rounding, estimated at about 1e-16 rad, times the lever, summed
over the loop's arcs against a slack of `3ε` once for the loop. The
margins grow with the arc count and the radius, as that sum would. The sum grows with the count of arcs and with the
radius; the slack does not. A definite refusal of a legal body is the
worse half: tier 3 calls such a body no boundary, rather than reporting
that it cannot decide.

Unmeasured: whether a slack per edge (each arc's own rounding bound)
would decide these, and what it would admit.

## Closed (NEARPOINT, 2027-01-02, PR 12462)

No slack is charged per arc: `[simple.conditioned]` bars it at `f64`.
The miss is posed again instead. A rim's ends are its carrier at its
stored parameters, so what the read checks is that the parsed turn is
its own edge's, and it is now that turn less the edge's span
(`closure::span_turn`), a difference of two stored numbers.

- At `f64` it is exactly zero on a legal arc, at any radius and any
  count, so every wall above measures its closed form at the least ε
  (1.37e-12). The six `f64` pins of
  `crates/geom-brep/tests/far_walls_of_many_arcs.rs` are gone.
- What it admits is unchanged: a parsed turn off its edge's span by more
  than the band is still refused, at both scalars and every ε, on the
  cylinder and the torus (`props::curved::edge_turn_rows`).
- At `Interval` it is the span's own width, which also clears all 17
  pins of `a-carried-arcs-miss-is-charged-its-ends-enclosure-width-at-the-interval-scalar`.
