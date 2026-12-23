---
id: a-held-face-and-its-wedge-are-read-from-two-vertices-with-nothing-charged
kind: issue
title: HeldFace::holds and resolve_edge_edge's to_one_side read a line and a wedge from one vertex against a face held about another, on the band alone
status: open
opened: 2026-12-22
---


Found by `a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`' sweep for decisions between two vertices.

At an edge-edge site a face of one solid can hold the common line while the other solid's vertex touches it (`recl::HeldFace`). Two readings there compare things that leave two vertices, on `Reading::plain`:

- `HeldFace::holds` (`crates/topo/src/boolean/recl.rs`): the common line, out of whichever solid's vertex its edge has, against the face's plane at the touching vertex;
- `to_one_side` in `resolve_edge_edge`: the face's own solid's wedge, out of that solid's vertex, against the same plane.

The two vertices were decided one point, so they stand at most the band's `zero` apart, and the plane is off by at most that. A definite sign is decided past `K·zero` with `K > 1`, so the offset cannot turn one over: no wrong side is reachable at first order. A Zero can stand up to `2·zero` off, which is the Zero rule's question (`two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units`). A side read one order down, by its parting, is the exposure `a-touched-faces-side-is-read-about-a-vertex-up-to-zero-off-the-face` holds.

**What charging the distance `g` would refuse.** A body whose two vertices stand `g` apart (at most 1e-9 m at the default tolerance) and whose

- edge on the common line has its far end between `K·zero` and `K·zero + g` off the held face (1.0e-8 to 1.1e-8 m): read today as a line the face does not hold;
- wedge has a flank whose far end stands that far off the face its solid holds the line in: read today as to one side.

Both answers are right today. Under a rule that holds a Zero to `m ± g` too, it would also refuse a line lying in the face whose far end stands within `g` of the band's edge.
