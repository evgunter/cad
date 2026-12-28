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

## Three more, of cones of one half-angle (2026-12-28)

Two 45° cones of heights 1 and 2 at one apex, the taller turned about it by
0.6 or 1.1 rad round `z` (`one_wrap_edge` of each, in the same file). Asked on
main at `2cf65631c6` with PR 10264's `5941d6fd04` merged in. Three of their
eight ops refuse, each on the rest of an edge from the shared apex
(`SelfGap`), at all three ε:

| Body | 1e-9 | 1e-6 | 1.37e-12 | The rest, off the other face |
|---|---|---|---|---|
| union, 0.6 | `BandGap`, 633 splits | `BandGap`, 477 | `BracketBudget`, 757 | 6.58 to 11.65 ε |
| union, 1.1 | `BracketBudget`, 2,419 | `BracketBudget`, 2,513 | `BracketBudget`, 2,705 | 9.93 to 11.15 ε |
| taller less shorter, 1.1 | `BracketBudget`, 2,078 | `BracketBudget`, 2,197 | `BracketBudget`, 2,573 | 9.93 to 11.15 ε |

In units of ε the brackets are the same at all three. `BracketBudget` is the one
of 4,096 pairs. The other five ops are embedded at every ε, the taller
less the shorter at 0.6 among them, after 613, 457 and 737 splits. Which edge
the rest is of was not traced.

## Close when

None of the five is refused for its edge's rest, held by a row.
