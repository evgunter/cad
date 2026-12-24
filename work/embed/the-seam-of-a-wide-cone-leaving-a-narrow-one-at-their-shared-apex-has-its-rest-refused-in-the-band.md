---
id: the-seam-of-a-wide-cone-leaving-a-narrow-one-at-their-shared-apex-has-its-rest-refused-in-the-band
kind: issue
title: The seam of a wide cone that leaves a narrow one from their shared apex has its rest read across the band's edge, so two valid unions refuse
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [10220]
---

## Finding

Two cones of height 1 tipped at one apex, half-angles 20° and 50°, the second
turned about the apex by 35° (half their sum), united (`cone` and
`one_wrap_edge` in `crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`). Asked
for its embedding at `f64`, each of two turns refuses, and the body is valid:

| Turned about | Refusal | Splits | The rest, off the other face |
|---|---|---|---|
| `z` | `BandGap` | 436 | 9.91 to 10.94 ε |
| `(1, 0.3, 1)` | `BracketBudget`, 4,096 pairs | 563 | 9.33 to 11.00 ε |

At ε 1e-9; at 1e-6 and 1.37e-12 each refuses for the same reason. Measured on
main at `2057ed3ffa` with PRs 10264, 10452 and 10463 and the section ellipse's
closed form merged in. Main alone gives the same two refusals.

**The part.** `NearPart` names the apex as the shared cell and the rest of one
edge of the 50° cone's face: its wrap seam, both of whose sides are that face.
The other face is the 20° cone's.

**The faces do not stand that near.** The seam is a ruling from the apex. It
makes 85.0° with the 20° cone's axis in the first body and 78.0° in the second,
so it leaves that cone at 65.0° and 58.0°, and at `s` from the apex it stands
`0.906·s` and `0.848·s` off the cone, growing all the way. The rest begins
where the edge is 11 ε off (the band and ε), so nothing of it is within 10 ε,
and it is the bracket's low end that falls short: 9.91 ε and 9.33 ε. In the
first body the high end is short of 11 ε too, so the head may stop early
there; that was not traced.

`an-edge-leaving-a-cone-from-its-apex-has-its-head-stop-at-the-apexs-reach` had
the same shape, a head from a cone's apex, and is closed.

## Close when

Both unions are embedded, held by a row beside
`two_cones_united_at_one_apex_are_embedded_across_their_section_ellipse`.
