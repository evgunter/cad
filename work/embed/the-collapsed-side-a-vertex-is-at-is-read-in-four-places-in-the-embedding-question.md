---
id: the-collapsed-side-a-vertex-is-at-is-read-in-four-places-in-the-embedding-question
kind: issue
title: The collapsed side a vertex is at is read in four places in the embedding question
status: open
opened: 2026-12-20
priority: P3
cost: M
refs: [8731, 9654]
---

## Finding

Logged by EMBEDCHART on PR 8731 as three spellings, with no row (`work/embed/log.md`, 2026-12-07).
PR 9654 adds a fourth (R1's S8). In `crates/topo/src/injective.rs`, the question "is this vertex at
a collapsed side of this face's chart, and which" is read in four places:
- `certify_self`: `near.vertices` against `Boundary::collapsed`;
- `present_chart_in`'s whole-patch guard: `Boundary::collapsed` against `piece.holds`;
- `Along::collapsed`, built from `singular_ends` for the departure's presentation;
- `collapse_end`, the blow-up's gate: `singular_ends` for one vertex, on a spline net's chart only.

The first two read the verdict's set. The last two read the question's own incidence at its band
(`singular_ends`), which `singular_ends`' doc says may disagree with the verdict where the bands
differ, a case no fixture builds.

## What would settle it

One reader: the vertex's collapsed side read once per face and question, from the verdict's
placement with `singular_ends`' end, which the four sites take.

PR 9654 left it because it sits on the presentation's ground, and changing the presentation's
reading moves the departure, which the PR does not touch.
