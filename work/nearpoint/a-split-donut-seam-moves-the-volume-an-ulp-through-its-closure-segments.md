---
id: a-split-donut-seam-moves-the-volume-an-ulp-through-its-closure-segments
kind: issue
title: A donut whose seam meridian is split twice reads its volume an ulp off the unsplit donut's, through the closure segments at the seam's ends
status: open
opened: 2026-12-18
priority: P3
cost: M
---


Found by PR 9529 (`nearpoint/closed-loops`), which reads every face's
loops closed through their carriers and their vertices' stored points
(`[geom-brep.face-anchored.closed]`).

`crates/mesh/tests/mesh10r1_probes.rs:89`,
`r1_every_donut_split_is_the_donut_bitwise`, splits each of the tour
donut's 4 edges at 0.5 and at (0.3129, then 0.15645) and compares the
result with the unsplit donut. 7 of the 8 read the unsplit volume bit for
bit. Edge 3 split twice reads 9.86960440108936 against
9.869604401089358, one ulp; every face's flux, area and side receipt
still match bit for bit, and so does the area. On main all 8 matched,
because main read no closure segments.

The cause, confirmed by switching the closure segments off locally (all 8
then match): edge 3 is a torus seam meridian whose carrier ends lie about
4.9e-16 off their vertices, so the segments that join them are not zero.
`loop_vector_area` (`crates/geom-brep/src/props/loop_area.rs:68`) adds
each edge's segments into its running sum right after that edge
(`loop_area.rs:106`), and a split puts the seam's two ends behind
different pieces, so the same terms are grouped differently and round
apart. `torus_face` (`crates/geom-brep/src/props/curved.rs:6612`) reads
that vector area against `center − origin` (`curved.rs:6628`), which is
not zero once the face is carried to its shell's reference, so the ulp
reaches the volume.

Two readings were tried on PR 9529 and neither makes all 8 match:
leaving split vertices out of the face anchor (it changed nothing here),
and adding the two segments that meet at a vertex together, so a split's
vertex adds an exact zero (edge 3 split twice still reads one ulp off).
The row now holds the volume to a one-ulp-scale bound and keeps the
faces' receipts bit for bit. A reading that groups a split edge's
segments exactly as the unsplit edge's (for instance, summing the
closure segments of a carrier's pieces as one term) would make the
row bitwise again.
