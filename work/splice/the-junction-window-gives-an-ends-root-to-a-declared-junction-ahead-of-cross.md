---
id: the-junction-window-gives-an-ends-root-to-a-declared-junction-ahead-of-cross
kind: issue
title: the curved lane's junction window gives an end's root to a declared junction and reads cross only past it
status: open
opened: 2026-12-20
priority: P3
cost: M
design: true
---


Found by the `one-owner-of-an-end` lane's sweep (2026-12-20) for readers that decide what a span's end owns by an instrument of their own.

## What

`topo::boolean::reduce::curved_face_arm`, on an edge with one end decided on a curved face's carrier and the other off, asks `junction_window`: where a parent face of the edge and the face were glued a junction on a rim and the end is decided on that rim inside the glued stretch, "the end's root on the face's carrier is the junction's". `junction_end_window` then reads a window past the end by its own certificate, and `wall_crossing` reads `cross` only on the span past that window (`past_the_window`); a whole window answers `NoInterior` without `cross`.

So a stretch beside the end is given to the end by the junction's declaration and the end vertex's standing, ahead of `cross` and the end rule's run. Whether the junction's certificate is the run's certificate in closed form for this pose (as the factored line arm's straddle is for a line), or a second statement of what an end owns, is not settled.

## Where

- `crates/topo/src/boolean/reduce.rs`: `curved_face_arm`'s one-end-on-carrier arm, `junction_window`, `junction_end_window`, `past_the_window`.

## What to decide

Whether the junction window reads `cross`'s answer on the whole span and checks it against the junction (as `curve_face::ends_agree` checks a vertex), or stays as a certificate of its own, with that stated at its site and in C5's list of readers.
