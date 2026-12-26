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
| `z` | `BandGap` | 310 | 9.91 to 10.94 ε |
| `(1, 0.3, 1)` | `BracketBudget`, 4,096 pairs | 382 | 9.33 to 11.00 ε |

Asked alone on main at `a3e89020b0`, which holds PRs 8537 and 8634, at ε 1e-9.
With PRs 10264, 10452 and 10463 and a closed form for the section ellipse
merged into an earlier main, `2057ed3ffa`, both refuse so at 1e-6 and 1.37e-12
too, after 368 to 659 splits.

**What is refused is the question, not the boolean.** Main builds both unions.
`union` does not ask `clearance::embedded`; the at-rest gate would.

**Since PR 10220.** The refusal is of an edge's rest, which that PR first asked.
On a scratch merge that lacks it (main at `18fccdcb6b` with PRs 10264, 10269,
10438 and 10463) both refused at another place, `Uncertified { Departure }` along
a section ellipse, and with that ellipse read in closed form both were embedded.
Main alone before PR 10220 was not asked. So neither is known to have been
embedded on main, and the rest is what will still refuse them once the ellipse is
read.

**The part.** `NearPart` names the apex as the shared cell and the rest of one
edge of the 50° cone's face: its wrap seam, both of whose sides are that face.
The other face is the 20° cone's.

**The faces do not stand that near.** The seam is a ruling from the apex. It
makes 85.0° with the 20° cone's axis in the first body and 78.0° in the second,
so it leaves that cone at 65.0° and 58.0°, and at `s` from the apex it stands
`0.906·s` and `0.848·s` off the cone, growing all the way. The rest begins
where the edge is 11 ε off (the band and ε), so nothing of it is within 10 ε,
and it is the bracket's low end that falls short: 9.91 ε and 9.33 ε. Why the low
end stops there was not traced. In the first body the high end is short of 11 ε
too, so its head may stop early.

`an-edge-leaving-a-cone-from-its-apex-has-its-head-stop-at-the-apexs-reach` had
the same shape, a head from a cone's apex, and is closed.

## Close when

Neither union is refused for its seam's rest, held by a row.
