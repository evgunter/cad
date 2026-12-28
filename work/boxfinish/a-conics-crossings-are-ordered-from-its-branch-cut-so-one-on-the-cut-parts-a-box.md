---
id: a-conics-crossings-are-ordered-from-its-branch-cut-so-one-on-the-cut-parts-a-box
kind: issue
title: A split orders a conic's crossings from the conic's branch cut, so a crossing that stands on the cut parts a box from its members with nothing open
status: open
opened: 2026-12-27
priority: P1
cost: E
---

Found by drawn splits through a body's vertices (2026-12-27), ε 1e-9: 900 draws of prisms and turned
bodies, each at `f64` and over boxes that move the plane by ±1e-13 along x.

**What parts.** `conic_pairs` (`crates/topo/src/splitting/join.rs`) orders the crossings of a face by
their angle on the section's conic, read in (−π, π], and moves the cut only where crossings at one
point straddle it. A crossing that stands on the cut comes first at one member and last at another, so the
comparisons that the sort puts on the record (`topo::SplitOrderRead::LineOrder`) differ in sign and in
number. The pairs are read round the cycle and are the same. Nothing is open, so the leaf is refused and
never split.

**The poses**, each a revolve about `y` cut by a plane through a vertex:

| Profile | Turn | Vertex | Plane's normal |
|---|---|---|---|
| (0, 0) (3, 0) (1, 2) (1, 3) (0, 3) | whole | (1, 2, 0) | (1, 1, 1) |
| (0, 0) (2, 0) (2, 2) (0, 2) | 4 rad | (2, 0, 0) | (−1, −2, −2) |
| (0, 0) (2, 0) (2, 2) (0, 2) | 5.5 rad | (0, 2, 0) | (−0.5, 0.5, 0) |
| (0, 0) (2, 0) (2, 3) (1, 3) (0, 1) | 4 rad | (0, 1, 0) | (−0.5, 1, −1) |

The first three part so on main's split too. The fourth stood open there at every width driven, zero among
them, at a direction that the kernel drew in a corner, and closes at zero since.

**A cure to try**: find the cyclic order off the record, as a search, and put on it only the gaps between
neighbours round the cycle, from a crossing that the insertion order names.

**Closes when** the four close at ±1e-13 with their members' records.
