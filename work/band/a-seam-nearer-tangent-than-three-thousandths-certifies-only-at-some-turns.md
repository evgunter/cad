---
id: a-seam-nearer-tangent-than-three-thousandths-certifies-only-at-some-turns
kind: issue
title: "geom-brep: a seam of two bands nearer tangent than 0.003 rad, or as near tangent at both ends as at 0.01, certifies only at some turns"
status: open
opened: 2026-12-29
priority: P2
cost: M
---


What is left of `a-turned-seam-of-two-bands-near-tangent-is-refused-by-validate`,
on a bench of three pairs of arc rims rounded at one radius, `[big, small, r]`
of `[1, 0.6, 0.07]`, `[1, 0.3, 0.07]` and `[3, 0.8, 0.2]`, at ε 1e-9
(`crates/geom-brep/tests/a_seam_of_two_bands_ends_at_its_node.rs` has the
fixtures). The angle is the one that the two rims cross at.

**Refused, of 39 seams a cell** (three pairs, 13 poses):

| rad | 0.05 and more | 0.02 | 0.01 | 0.005 |
|---|---|---|---|---|
| near tangent at one end, along the world's axes alone | 0 | 4 | 22 | 32 |
| the same, with the pair's own frame | 0 | 0 | 0 | 0 |
| near tangent at both ends alike, along the world's axes alone | 0 | 5 | 27 | 33 |
| the same, with the pair's own frame | 0 | 0 | 6 | 25 |

**Nearer still**, one end, the pair's own frame alone, 78 seams (26 poses): at
0.0031 rad all certify, at 0.001 one does, at 0.0003 none.

**At ε 2e-12** it stops sooner: a seam near tangent at one end at 0.01 rad still
refuses at a turn, its enclosure 6e-5 wide on either side of nought, and the
plate of 0.0031 rad refuses its fillet in place. At 1e-6 the margin lands in the
band. Neither was counted.

A user meets it as a fillet round a corner within a fifth of a degree of
straight, or of a plate rounded all the way through its thickness at a corner
within half a degree: it builds in place and a turn of the part can lose it, or
it refuses `SeamUnread`. The chamfer builds.

**What would close it.** The frame is one for the whole carrier. A seam near
tangent at both ends turns away from it in the middle, so a frame for each
stretch would reach further. Below 0.003 rad the frame is as good as it gets and
the boxes are too coarse: `a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle`
says what is owed there.
