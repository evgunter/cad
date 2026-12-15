d9 re-pin, step 1 — STOPPED before re-pinning, on your own condition: two kinds of difference are neither a single same-quad flip nor a position move. Nothing branched, nothing pushed. All measured, e696001d9 (before) against 93632ed84 (after), same container, debug; positions matched across the two sides by nearest neighbour (a bijection on every body), triangles compared as sets under that matching.

body / δ                  pts  tris  moved  worst move (÷ scale)     triangle differences
tilted_above 0.1           16   28     6    3.3e-16 (1.3e-16)        1 quad diagonal flip
tilted_above 0.01          48   92    22    5.0e-16 (2.0e-16)        1 quad diagonal flip
tilted_below 0.1           16   28     6    3.3e-16 (2.1e-16)        1 quad diagonal flip
tilted_below 0.01          48   92    21    6.1e-16 (3.9e-16)        1 quad flip + one 4-triangle and one 6-triangle region re-cut
wide_tilted_above 0.0393  123  242     8    1.42e-14 (1.4e-16, R=100) none as sets; 6 vertex ids renumbered

Counts (positions, triangles, patches) are identical on every body. No position moves by more than about 3 ulps of its coordinate scale.

The two things outside your criterion:
1. `tilted_below` δ 0.01: besides one quad flip, two regions of 4 and 6 triangles are cut differently. Each has the SAME boundary edges and the SAME vertex set on both sides (checked: boundary edge sets equal, vertex sets equal), so each is one polygon on the same points triangulated another way: more than one diagonal changed, no point added, dropped or swapped for another. All 18 vertices involved are chord points of the cut ellipse (r = 1.000000, within 2e-16 of the cut plane), i.e. the planar cap's triangulation among rim points that come in mirror pairs (same z at ±y: 36/37, 35/38, 34/39, …).
2. `wide_tilted_above`: as position sets and triangle sets the two meshes are identical up to the ≤ 1.42e-14 moves, but three pairs of vertex ids are swapped: 117↔118 at (6.5662, ∓99.7842, 0.9375), 119↔120 at (9.5836, ∓99.5397, 1.7188), 121↔122 at (3.5342, ∓99.9375, 1.8750). Each pair is a mirror pair in y; they are the last six ids minted, which fits the wall's correction points being inserted in the other order of each mirror twin (the order: measured; that they are correction points: guessed from the ids and from the constant's doc, "takes three correction…").

My read (yours to rule): every difference is a tie between mirror-symmetric points broken the other way once the rim's stored bytes moved by a rounding — a flip, a multi-diagonal re-cut of one polygon on the same points, or the mint order of twin points. No triangle uses a different point, no triangle lies on other positions, nothing is added or lost. That is a re-pin by the spirit of your test and not by its letter, so I stopped.

Say "re-pin" and I will do step 2 as written (branch `tesslane/d9-goldens-repin` off origin/main, the five digests in `crates/mesh/tests/d9_mesh_goldens.rs` only, both rows green here, one commit, push, no PR). The five new digests my builds print at origin/main 92d609540: tilted_above 0.1 469c91a01a6fea5a (was e75f4c2087575320), 0.01 f2d175e8d4659804 (was 728750f8fda689b9); tilted_below 0.1 8c4ab323baac74d0 (was 9f02f8b1d709be52), 0.01 d92123bcff4dc0f7 (was 066c509598ac554d); wide_tilted_above 0.0393 28f31f7e6232c645 (was 46044f30b3071cc2). One caution if you do: a mesh whose bytes turn on a mirror tie at rounding will move again the next time the section's bytes move; that is the digest row doing its job, but it may be worth a line in the issue.
