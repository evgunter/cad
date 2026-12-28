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
less the shorter at 0.6 among them, after 613, 457 and 737 splits. The
edge is traced below.

## The cause (2026-12-28)

Traced on that same merge, with prints and one switch in a scratch tree. No
code is proposed here.

**The edge** is the same in all five: the wrap seam of the turned cone, leaving
the other cone's face from the apex. **Its head is not short by its own reading:**
each ends at its leave (`HeadStop::Leave`), 10.92 to 10.94 ε off the face's
boundary, just past the band's 10.

**The two ends of the bracket are two different places.** In ε, where the rest
starts:

| Body | From the apex: the high end | Off the cone's near nappe: the low end | That foot's slant from the apex |
|---|---|---|---|
| union, 0.6 | 11.65 | 6.58 | 9.62 |
| union, 1.1 | 11.15 | 9.94 | 5.06 |
| taller less shorter, 1.1 | 11.15 | 9.94 | 5.06 |
| 20° and 50°, about `z` | 10.94 | 9.91 | 4.62 |
| 20° and 50°, about `(1, 0.3, 1)` | 11.00 | 9.33 | 5.83 |
| *taller less shorter, 0.6, embedded* | *13.73* | *8.31* | *10.94* |

So the low end is the distance to the whole cone, at a foot the rest cannot be
told is off the face. The embedded body has such a foot too, and clears.

**What concedes by ε is the apex, held off at the band.**
`cell_region::clear_of_singular` decides a cell clear of a cone's apex at the
verdict's band (`SingularGap`), so no cell within `K·ε`, 10 ε, of the apex is
ever placed `Outside`, whatever its size. The rulings are not what stops it: they
are cleared at their edges' certified errors. The least cells at the stall were
all undecided and began within 10 ε of the apex. A rest starts only
`head_level`'s ε past the band, so near an apex it meets such cells wherever its
foot's slant is under 10 ε and its distance to the cone is too. That is a ratio
of angles, and so the bracket scales with ε.

`by_feet` does not step in: a cone's piece has to stand past the band from the
plane through the apex (`cuts_in_one_piece`, `ApexPlaneGap`). By the code, and not
traced: these rests start 1 to 4 ε from that plane.

**With the apex cleared by the cell's ball alone** (the switch: the ball does not
hold the apex, by its certified distance), at all three ε:

| Body | Then |
|---|---|
| union, 1.1, and both of 20° and 50° | the rest clears. Refused at `Uncertified { Departure }` along a section edge |
| union, 0.6 | the low end rises from 6.58 to 9.96 ε, and the 4,096 cuts run out there |
| taller less shorter, 1.1 | `Sliver`: **a point of the face stands 9.94 ε off**. Its rest does start inside the band |

**So the last one is another cause.** The seam stands over the interior of the
shorter cone's face, and has not left it. Its head ended early because the one
foot it read was on the cone's other nappe, 5.06 ε off and no part of the face.
That is `a-heads-end-may-miss-a-nearer-foot-at-a-crease-or-beside-a-boundary`.

**Whose it is.** EMBED's, both parts: the rest's reading and the cell's. No cell
pair, tie or run of the walk is in it. The switch is a trace and not a fix. The
apex is held at the band beside a point door that reads which nappe a station is
on, and a finer clearance has to say what that door may read there. Of
the three that clear, the two of 20° and 50° then wait for a section ellipse read
in closed form (EMBEDGATE's, on `embedgate/section-ellipse-in-closed-form`). The
third's section edge was not traced: a plane that far off the axis cuts a 45° cone
in a hyperbola.

## Close when

None of the five is refused for its edge's rest, held by a row.
