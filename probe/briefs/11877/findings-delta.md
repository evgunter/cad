# PR 11877: the delta review's findings, with the orchestrator's decisions

Reviewed at 5c43756ba3b by the finder of the MAJOR (review A). Its verdict:
APPROVE-WITH-FIXES, no MAJOR. This was the unit's last look; the orchestrator
reads the fixes.

| Finding | Decision |
|---|---|
| 1, MINOR: `runs_inside` picks a side on a horn's own ray, where `crossing` says `Unplaced` | TAKEN. The place of a ray on an arc of a corner is ONE function that both ask (Q1), and its answer on the ray of a horn whose edges bend apart is `Unplaced`; `runs_inside` refuses there as `crossing` does (`SelfTouchUnread`, the reviewer's mutant 16). The function's doc says what `Ends` answers (Q5). Counts on the reviewer's families and on yours: 0 of main's right answers lost, and the list of answers right at 5c43756ba3b that refuse now. |
| 1, the unnamed unions of `horn` 51 and `along` 1394 | Trace where the crossing that is `Unplaced { tied }` at the point is dropped, for 30 minutes at most. A cure of a few lines goes in. Otherwise the P2 row `some-operations-at-a-self-touching-face-refuse-for-causes-not-traced` gains `along` 1394 and what you found. |
| 1 and Q3, the row that keeps silent | TAKEN. `a_crossing_along_a_horns_ray_refuses_where_it_survives` asserts all six operations of `horn` 51, the unnamed union too as what it is today with the row's link, and `along` 1394 beside it. The body's sentence is put right. |
| 2, MINOR: nothing exercises a face whose arcs did not read | TAKEN: a unit row in `pinch_rows` that is red under mutant 14 (passed over, the corners left to stand). |
| 3, MINOR: two lines swapped in the tracker row | TAKEN, with the reviewer's table. |
| 4, NOTE: the second half of `Pinches::run` has no row | TAKEN as a unit row in `pinch_rows` if one is made in half an hour (two odd pairs at an arc's ends, no crossing left along its edge: `None`). Otherwise one sentence in the doc of `run` on what would go wrong without it. |
| Whole records at a horn over a box: unread by anyone | The body says so in one sentence. |

Afterwards: the new and changed rows at 1e-9, 1e-6 and 1.37e-12, and every
script of `scripts/gates` with `GATE_BASE=$(git merge-base origin/main HEAD)`.

---

# Review A of PR 11877, the delta at 5c43756ba3b

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The horn is read right, no wrong volume, and no right answer of main is lost. The fixes are small: finding 1's cause, a row for finding 2, and two swapped lines in a tracker row (finding 3).

Probes: `review/true-arcs-a` at b077e818012 (`probe/review/11877-a/README.md`, last section). "Main" below is 65f6af31f0d, the base of my first review, and not today's main.

## Findings

**1. MINOR. A kept edge along a horn's own ray is taken to run into the face.** DEMONSTRATED, sure (claim 2).
- `crossing` calls that ray `Unplaced`. `runs_inside` answers `On::Ends => true` for the same ray on the same arc, so there a side is picked that first order does not give.
- What it costs: `b ∩ a` of `horn` 51 and `along` 1394 ends in `ClassificationInvariant` ("a fate cut's end is no contact of the dropped face"), a kernel fault on a valid input. With `runs_inside` refusing there as `crossing` does (my mutant 16), both answer `SelfTouchUnread`. With `false` instead (mutant 15) both build, unnamed.
- The same two documents build `a ∪ b` *unnamed*. That has another cause: neither mutant moves it, and I did not trace it. The crossing on the horn's ray is read `Unplaced` at the point and then dropped, so nothing refuses. So the answer to "is one dropped that should not have been" is: probably, at the unions.
- `horn` 51 is filed (the P2 row), `along` 1394 is new. `horn` 51 is also the document of `a_crossing_along_a_horns_ray_refuses_where_it_survives`, which asserts `a ∩ b` and `b − a` and says nothing of the unnamed union or the invariant. The body says of the rows "each in all six operations by volume and by names", which is not so of that one.

**2. MINOR. Nothing exercises a face whose arcs did not read.** DEMONSTRATED, sure (claims 3 and 6).
- Mutant 14 puts back what decision 2 took out: `ArcsUnread::Unread` passed over and the corners left to stand. All ten quick `sweep` rows stay green.
- No drawn document of mine reached that reading either, and `pinch_rows` has no row for it, by reading. `SelfTouchUnread` is seen in rows and draws only through the horn's ray.
- The code is right by reading: `corner` returns the refusal before anything else is asked.

**3. MINOR. The new tracker row has its first two lines the wrong way round.** DEMONSTRATED, sure (claim 5). In `a-box-of-a-corner-moved-within-the-band-closes-where-a-member-refuses`, at ±3e-10, over nine members and six operations:

| The corner moves along | Members that refuse `LineMaterialUnread` | Verdicts that part |
|---|---|---|
| y | 30 | 9 (`Wedge`) |
| z | 6 | 21 (15 `Wedge`, 6 `Plane`) |
| both | 6 | 21 (the same) |

So y is the one that refuses, and "in all six" and "five and `LineWedges` once" belong to it. "The same bodies" is not quite so of z and of both: one member of each refuses all six. The ±2.5e-9 case I did not take again on this head.

**4. NOTE. The second half of `Pinches::run` is held by no row.** DEMONSTRATED, sure (claim 4). Mutant 13 drops "a crossing left of a corner that the arc's edge bounds", and all ten quick rows stay green. I found no false run: no drawn odd count was left without an arc, and lifting the refusal is caught by three rows.

## The claims

1. **Holds as far as drawn.** Families `horn`, `along` (an edge of `b` along the first piece's) and `horns` (two horns at the point). The loops' oracle agrees at every reading: 572 readings with a horn, 108 of them with two, all with both edges at two vertices. By reading: a bend that ties, and a spline's, which has none, refuse; no side is picked. *Not reached*: three passes of one face, a spline's edge, two arcs of one radius.
2. **False** in finding 1's sense: no wrong volume, but an invariant and two unnamed unions.
3. **Holds.** 2,553 documents, plane and curved, six operations: `ok` 2,262 on main and 4,330 here. None of main's lost, none turned to `SelfTouchUnread`. Unnamed: 45 on main, 2 here.
4. Holds as far as drawn; finding 4.
5. Finding 3. **My horn boxes gave nothing**: with a horn's edge moved by 1e-7 the operand itself does not build over the box, after about 9 minutes each. The box that moves only `b`'s corner did not finish. So whole records at a horn are unread.
6. The mutants, against the ten quick `sweep` rows (the slow box row left out):

| Mutant | Rows red |
|---|---|
| 4, a ray along an edge kept at either corner (survived before) | 5 |
| 7, the kept corner's direction not the shared one (survived before) | 1 |
| 8, an opposed arc not turned round (survived before) | 2 |
| 10, the horn's bends swapped (mine) | 2 |
| 11, every tie a full turn | 2 |
| 12, a horn's ray never told apart | 1 |
| 2, `overlap` always as read | 6 |
| 9, both refusals lifted | 3 |
| 5, `runs_inside` true off the face | **0** (the `pinch_rows` unit row should catch it; not run) |
| 13, 14 | **0** (findings 4 and 2) |

Three of mine had survived the first time, and not four. All three are caught now.

## My old findings

- MAJOR 1, the horn: **cured**. Seeds 94 and 112 of my red row are named now; 51 is not (finding 1).
- MINOR 2, rows that miss mutants: **cured**.
- MINOR 3, the odd count: **cured**. The second condition has no row (finding 4).
- MINOR 4, in band at f64: **cured** by reading, with no row (finding 2).
- NOTE 5, the boxes: filed, with finding 3's swap.
- NOTE 6, refusals that change name: filed.
- Style: the comment in `Pinched::of`, the header's *Not yet*, `SharedVertexCrossings`, `NonManifoldResult`, the closure written twice, the odd count as a guess: cured. The sweep of readers of a corner's span is a table in step 3's row. Two readers of a ray's place on a corner still stand, which step 3 owns.

## Style

- **Q1, sure.** `crossing` and `runs_inside` each match on `On` with their own idea of `Ends`. That is finding 1: the rule for a horn's ray is in one of the two.
- **Q5, likely.** `runs_inside`'s doc says "inside an arc that the corner starts or ends, or along the corner's own edge". At `On::Ends` it is `true` along the *other* corner's edge as well.
- **Q3, sure.** The horn-ray row, as in finding 1: an answer known to be wrong is left out without a word.

## Run, and only read

*Run*: the above, at the default ε. *Only read*: `pinch_rows.rs`, `link::tied`, the README, the tracker rows. *Not run*: `topo`'s unit rows on this head, the slow box row, the other two ε, today's main. The box and mutant builds took this past the hour and a half.
