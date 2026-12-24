---
id: the-teapot-vessel-refuses-a-departure-at-two-of-its-shared-edges
kind: issue
title: The tour's teapot vessel is refused for a departure that does not certify, at one shared edge on main and at another once its rests are asked and clear
status: open
opened: 2026-12-23
priority: P2
refs: [a-departure-refusal-names-the-shared-edge-when-the-undecided-pair-lies-elsewhere]
---

Found by `embed/rest-beside-a-spline`, tracing the rest ask over the tour's
`teapotvessel` (`demos/tour/src/teapot.rs`, `stops`; the evaluated
document's joined pot). Asked with `topo::clearance::embedded` over all its
faces, at the default ε, depth and 65,536 pairs, opt level 1.

| tree | verdict | time |
|---|---|---|
| `origin/main` 896619002d, no rest ask | `Uncertified { 10v5, 23v1, shared 28v1, Departure }` | 32.2 s |
| a scratch tree with the rests asked, and every rest clear | `Uncertified { 17v5, 18v5, shared 60v7, Departure }` | 396 s |

The scratch tree is `embed/spline-rest-scratch` with
`embed/trim-error-without-locus` merged in and a trim error of 1e-10
supposed on spline faces, without which a rest refuses first. The second
time was taken beside other jobs. `17v5` and `18v5` are tori.

**One refusal is reported for each ask**, so neither run says the other
place would hold: both may be there on both trees. The faces are named by
key, from two evaluations of one document, and the keys were not checked
to name the same faces.

`work/embedgate/the-at-rest-gate-certifies-embedding.md` lists the same
body as refused for a departure at a torus/plane edge. Whether that is
`28v1` was not checked.

**What it means for the rest ask.** Main does not hold this body, so it is
none that the ask loses.

**Not known.** Why either departure does not certify.
