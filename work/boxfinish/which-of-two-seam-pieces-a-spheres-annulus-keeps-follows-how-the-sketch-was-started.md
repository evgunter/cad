---
id: which-of-two-seam-pieces-a-spheres-annulus-keeps-follows-how-the-sketch-was-started
kind: issue
title: Which of two seam pieces a sphere's annulus keeps follows how the sketch was started
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**Found** in the review of PR 11156, driving main at 838908d89d against the branch at 825136752d.

**The pose.** The unit ball at the origin, its poles on `z`, and a square tube along `x` from 0 to 3, 0.4 wide with a bore of 0.2, centred on the plane of the ball's seam. `tube ∩ ball` and `tube ∖ ball` each keep
a square annulus of the sphere. The seam crosses it twice, above the bore and under it. The result holds one of the two pieces, as the bridge between the annulus's two outlines.

**Which one is no fact of the solid.** Of 384 such operations (4 heights, 4 × 4 first corners of the two squares) 39 keep another piece on the branch than on main. Main itself keeps either, by the corner
that a square starts at. A name or a selection on that edge moves with it.

**What picks it.** The output stage's merge, not the join. The sphere's face comes out of the join as the pieces that the seam divides it into, and the merge absorbs one into the other across *the first edge in arena order* between them
(`Body::absorption`, `crates/topo/src/merge_faces.rs`). That edge is killed and the other stays as the bridge. Arena order is mint order, so it follows the order the join's segments were joined in, and the
order the profile's edges were made in. (Read off the code, and not traced on the pose.)

**A rule that would hold still.** The two pieces are pieces of one input edge, the ball's seam, and they are disjoint. So their order along that edge is a fact of the document: kill the
first along it, by the parameter where each starts. That is one decided comparison, never in band between disjoint pieces longer than the band. Two edges that are pieces of different input edges still need another order (the input edge's own rank).

**A second thing follows the same order: which coplanar faces of the result share a surface record.** The review compared main at 838908d89d with the branch at 825136752d. Over `chain 0 900` main shares more in 9 documents, the branch in 10, and 2 are
grouped otherwise; over its `grid` documents main shares more in 1 (`probe/review-11156/directions.py` on `review/join-order`). Faces on one record are one plane by structure, and on two they are measured to be.

**Done when** the pose keeps one edge, whichever corner each square starts at and whichever order the segments are joined in.
