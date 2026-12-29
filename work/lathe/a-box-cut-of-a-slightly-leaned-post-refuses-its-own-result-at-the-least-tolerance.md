---
id: a-box-cut-of-a-slightly-leaned-post-refuses-its-own-result-at-the-least-tolerance
kind: issue
title: At eps 1.37e-12, a box cut of a post leaned by about a thousandth refuses on the kernel's own section, with ResultInvalid or DescriptionUncertified
status: open
opened: 2026-12-27
priority: P1
refs: [a-leaned-arc-of-a-hundred-metres-refuses-at-the-least-tolerance-where-an-upright-one-builds]
---

Found by the review of PR 11884, and reproduced at the PR's head. The reading is
PR 10910's and PR 10976's, and no part of the fold that joined them to main.

A post whose profile holds arcs, slid or leaned by a few thousandths of its
depth and combined with an upright box across its wall, refuses at ε 1.37e-12.
The same poses build at 1e-9, slid and leaned alike. No body comes out wrong,
but the refusal is of the kernel's own work: the author moved nothing near
anything. Three findings, one cause by the look of them, which is not traced:

| what refuses | profile, depth, slide | the reading in band |
|---|---|---|
| `ResultInvalid`, `VolumeUncomputable` | a moon, 4.515, (0, 0.00969); a ring, 1, (0, 0.00275) | `ChartIncidence::EllipticCylinder`, from 0 to 1.4e-12 through 1.9e-12: a boundary edge may not lie on its wall |
| `ResultInvalid`, `Pcurve` | a bored plate, 3.819, (0.0120, 0.0091) | `EnvelopeRead::Envelope`, 1.3e-13 to 1.8e-12 at sample 0 |
| `DescriptionUncertified` | the same plate turned the other way; an obround, 0.789, (0.0032, -0.0015) | `AnalyticRung3(NoOffsetBound)`: the elliptic cylinder's implicit form has no certified bound along the section |

The bounds are 1.0 to 1.4 of ε, so what is short is the width of the bound, and
not the edge's place. At this lean the section's semi-axes differ by a part in
a hundred thousand or less.

To repeat: `review-11884/review_11884_slide.rs` on `lathe/review-10976`, copied
to `crates/sweep/examples/` with its `slide` in a `Some`, with
`CAD_TOLERANCE_EPS=1.37e-12` and `POSE=` one of 11000013, 12000324, 12000357 and
12000171, in the order of the table. With `COUNT=800` in place of
`POSE`, seeds 11 and 12 meet it in 11 of 948 box cuts, all of them among the
171 at a lean between 1e-6 and 1e-2.

**One more ends as a kernel defect**, at a lean of 2.7e-10: an obround of depth
0.2445 slid (-6.2e-11, 2.5e-11), `POSE=12000527`, refuses all three operations
with `JoinDesync`, "a site lies on no component of its section". It builds at
1e-9, where the wall is stored round. Its cause may be another.

## Done when

The five poses build at ε 1.37e-12, in all three operations and in both
spellings, at the volumes they have at 1e-9, and a row holds one of each
finding.
