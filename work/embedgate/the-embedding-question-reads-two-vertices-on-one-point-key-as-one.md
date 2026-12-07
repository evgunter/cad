---
id: the-embedding-question-reads-two-vertices-on-one-point-key-as-one
kind: unit
title: The embedding question reads two vertices on one point key as one shared vertex
status: review
opened: 2026-12-06
priority: P0
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate, a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate]
branch: embedgate/point-key-ties
pr: 8618
---


## Why

Ev's answer on PR 8574 (`[topology.tiers]`, finished-body paragraph): a
solid's **ties** are its shared edges and vertices, its shared point keys
and its confirmed contact records, and the injectivity question reads
each tie as it reads a shared edge or vertex. Today the question's
`Shared` (`crates/topo/src/injective.rs:956`) is built from edge and
vertex *keys* alone. Two vertices an op knows to be one point share a
point key and owe no record (PR 5967 decision 2), but the question
reads them as two points of M. So a pinch reads `Crosses` at distance 0
whether or not anything is recorded. The census already reads the
same pinch as a self-touch from its point keys (`sweep_self_touch_points`,
`crates/topo/src/census.rs:9570`).

## Spec

Branch `embedgate/point-key-ties`, off `embedgate/gate`.

1. `Shared::of` takes the solid's point-key classes: two vertices of
   the two boundaries on one point key are one shared vertex. That
   holds for one face against itself as well as for two faces. Nothing
   else changes: the shared-vertex reading the question already has is
   the reading at a point-key tie (designers A and B, PR 8574: "no new
   reading").
2. The point keys come from the finished body the gate holds, not from
   geometry. The gate infers no tie.
3. Pins: a pinch built by the Boolean (`split_pinch_keeps`) and a
   pinched assemble, each certified `Embedded` at the gate. And a
   negative: two vertices at one place on *different* point keys still
   read `Crosses` (a meeting no tie states is a crossing).
4. Re-measure the slit row's 84-test census set on the head: report how
   many pinch rows clear, and which still refuse and why.

Out of scope: the sides reading at a point-key tie
(`a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate`,
P2) and records (`the-gate-reads-a-confirmed-contact-record-as-a-tie`).

Review tier: single Opus reviewer (a widening of one input to a reading
that exists).
