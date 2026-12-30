# Where a wall stops that is not beside the opened face

## Recommendation

**Every kept wall ends at an opening as if its own face reached it, and each wall is ended by itself.** (*likely*)

- A wall ends on a strip that stands in from the line where its face meets the opened one. That line is the edge the two share. Where a chamfer or a round lies between them, it is the edge they would share without it: the face is carried on to the opened one.
- What lies past one wall's end stays wherever it is part of another kept wall.

**Reason.** An opened shell is by definition "the walls of the faces that are kept", each `t` thick. The end of one wall says where *that* wall stops and nothing about its neighbour's. A small chamfer or round then changes the opening by about its own size: shelling a chamfered box gives nearly what chamfering a shelled box gives.

**On the case** (upright side, 45° chamfer of leg 0.4t): the side's wall is `t` thick up to the opened height. The rim is flat from 0.4t to t. The chamfer's own wall sticks out below it, as a lip on the inner side, to (1.107t, H − 0.707t).

**Part of this needs no question.** The page already rules out what PR 10930 does (next section). What it leaves open, and Ev should be asked, is how far the side's wall runs on: to the opening (my answer), or only to its own edge (the runner-up, "own edge" below).

## The premise, and what the page settles

1. **The strip of one wall may not cut another.** Three passages of O4 say so (*sure*): "An opened shell is the walls of the faces that are kept"; "A wall lies between a kept face and the same face moved in by `t`"; "At a convex edge each runs on into the other, and **both are kept**". A side 0.8t thick at the top of its own face breaks all three. The unit's row says it for corners of the mouth: "keep both walls whole" (`a-wall-does-not-end-square-at-an-opening`). PR 10930 follows that between two walls that are both beside the opening, and not between the chamfer and the side.
2. **The page does not say how far "runs on into the other" goes** when the other is narrower than `t` (*sure*). "Beside an opened face it ends on a strip, from the edge that the two share" gives no end to a wall that shares no edge.
3. **The gap is one level up from the chamfer.** The end is written as a property of an *edge*. In the two other modes it is already a property of a *pair of faces*. Mitred is "the closed shell less the opened faces' share of it", which puts the side's end halfway between the side and the opened face, whether they touch or not. Flat is "where the moved face meets the opened one", which needs no shared edge either. Square alone is worded from the edge. That is the flaw to mend.
4. **Provenance.** The words come from commit `637c46dcb1f` (PR 10989), written by an agent and approved with the modes ("sounds good!"). Neither the PR's body nor its comments raise a wall that is not beside the opening. So this fills a gap and reverses nothing Ev weighed. It does decide something, so it waits for Ev.

## What a person sees (square; `t` the wall)

The first four rows are for an upright side; a leaning one moves the limits a little. "In/out" is how the side leans over the mouth. The figures were computed on exact sections and corners, not in the kernel: `sec.py`, `corner.py`, `between.py` and `facets.py`, beside this file.

| case | result |
|---|---|
| **45° chamfer, leg from 0 to 0.29t** | flat rim from the leg to `t`; the inner side goes straight down, as in the plain box |
| **leg 0.29t to t** | the flat rim shrinks to nothing; below it the chamfer's wall shows inside as a lip that grows from nothing |
| **leg `t` and more** | the chamfer's square end alone; the side's wall is hidden behind it |
| **round of radius r < t** | flat rim from r to `t`, nothing else: the plain box with its edge rounded. The page's refusal here is no longer a matter of definition |
| **round, r ≥ t** | as today: straight down from the round's edge |
| **side leans in by a** | the side's end dips from the carried-on line by up to `t·sin a`, as without the chamfer (0.17t at 10°) |
| **side leans out** | flat rim, as without the chamfer |
| **chamfer along part of an edge, or a cut-off corner** | the rim runs on level past it |
| **a kept strip of the top, narrower than `t`, between the side and the opened face** | the side stays `t` thick. If one end cut all, it would be as thin as the strip |
| **a wall two or more faces away** | the same: it shows only where everything between is too narrow to hide it |
| **the floor** | parallel to the opened face, so no end: it is kept whole, and an end that comes down to it stops there. This also defines the shallow tray that refuses `OpeningShallow` today |

**Re-entrant edge.** A wall is carried on until it meets its neighbour, as the page says, and never past it. So nothing reaches the opening through a re-entrant edge. A ledge below a riser stops at the riser's wall.

**A corner of several walls.** Every wall is a slab with its own end, and the corner is all of them together, in no order. The steps are those O4 has already: a step is part of a wall's inner side. Checked on three pairs of leans (upright, 5° in with upright, 15° in with 10° out), with a chamfer on one edge, on both, and with the corner cut off. At a leg of 0.02t the material differs from the unchamfered corner's by at most 0.002 t³. Where one strip cuts all, it differs by 3.2 to 5.3 t³.

**Two opened faces beside each other.** A wall ends at each opened face it comes to and does not run past one. The edge between the two bounds nothing. A side below an opened bevel ends at the bevel's edge.

**Flat and mitred.** The same sentence, with the mode giving the place: where the carried-on wall meets the opened face, or halfway between them. No result of theirs changes. The text now says why they are so.

## Does anything jump?

As the leg or the radius goes to nothing, no: the result goes to the plain box's at every lean tried (20° out, upright, 10° and 20° in). Three jumps remain, and the PR should name them.

- **A vanishing flat *between* the side and a chamfer** (a second, tiny chamfer on their shared edge) leaves a small sliver of its carried-on wall inside the mouth. With an upright side its section was at most 0.02 t² in the cases tried. For the same reason a round of radius under 2t cut into many flats does not come out quite as the true round: at r = t with 16 flats the sections differ by 0.20 t². The runner-up has neither.
- **At a re-entrant edge** a tiny cove or step keeps a wall `t` thick behind it, as "a kept face has a wall" asks. It is so on the page today, and no answer here changes it.
- **Flat mode has a jump of its own:** a tiny 45° chamfer's wall reaches the opened face at 1.41t and not at `t`. That follows from what flat means. Mitred does not jump at a chamfer.

## The sentence for the page: one rule, no added case

Replace O4's "A wall lies between … on the moved face" with:

> **A wall lies between a kept face and the same face moved in by `t`.** Between two kept faces it is found as in the closed shell. At an opened face it ends on a strip, from the line where the two faces meet to that line's place on the moved face. The line is their shared edge or, where narrower faces such as a chamfer or a round lie between them, the one that they would share if the kept face were carried on. A *mode* says where that place is. **Each wall is ended by itself: what lies past the end of one is kept where it is part of another.**

And the sentence on convex edges with:

> At an edge that is not re-entrant each runs on into the other, and past it to the opened face where the other is too narrow to hold it, and both are kept.

"Straight in from the edge" and "Beside an opened face" become "from that line" and "At an opened face".

**Where there is no such line** (a dome carried on that turns over below the opened face, or a spline wall, which has no one continuation), "a mode that has no such place … refuses" already covers it. It is asked only where the wall would show. A chamfer or a round made *on* an edge always has its line, because that edge was the line.

**Principles.** `[simple.uniform]`: one sentence for walls that touch the opening and walls that do not, and for all three modes. `[intent.stored]`: the author said "square, `t`", and gets `t` at every wall. `[intrinsic.no-guess]`: it asks for no threshold, such as "ignore chamfers under 0.3t".

## The alternatives

1. **Own edge: the side's wall ends straight in from its own edge with the chamfer.** The serious rival. *For:* a wall is simply what its face's normals sweep. It reads nothing beyond the face, never lacks a line, and never jumps at a convex edge, so a round cut into flats does tend to the true round. *Against:*
   - It leaves a ledge inside the mouth. A round of 0.4t leaves a lip 0.4t thick and 0.4t high, with a ledge 0.6t wide behind it. Every round under `t` and every 45° chamfer under 0.5t does this.
   - Where a chamfer runs along part of an edge, the rim steps down where it starts, on a face that is no wall's inner side. O4 says that steps need no such face.
   - Square would be the one mode whose end depends on touching the opening.

   *It is better on one range:* for a 45° chamfer of 0.5t to `t` it gives one clean slanted end, where mine gives a flat rim with a lip below. If Ev weighs steadiness and locality above the everyday small round, this is the answer.
2. **One strip cuts everything beyond it** (PR 10930 today). Walls thinner than asked, a refusal below 0.29t, and a jump of about 0.5 t² of section against the plain box as the leg goes to nothing. It contradicts the page.
3. **The side runs on to the opened face and always ends flat there.** The same as mine for upright and outward-leaning sides. For a side that leans in it jumps: a vanishing round would turn the square end flat (0.09 t² of section at 10°, 0.18 t² at 20°).
4. **Refuse a chamfer or a round narrower than the wall.** Honest, but it refuses an everyday part whose answer is plain, and the limit would move with `t`.

**Reversibility.** 1 and mine differ only in how far a wall runs on, so either can replace the other later. Saved parts would change shape at small chamfers and rounds.

## Confidence

- One strip may not cut another wall, by the page as it stands: *sure*.
- Mine over "own edge": *likely*. It rests on what people expect at a small round, on the other two modes, and on the step rule.
- Continuity at a vanishing chamfer or round: *sure* for flat faces and for a round between flat faces (computed); *likely* for curved sides, by the same argument.
- That a kernel can build it with no new kind of face: *likely*. The ends are the strips O4 has.

## For the orchestrator

- **PR 10930 should not merge with the thin side.** That is a wrong body with no refusal. Until the rule is built it can refuse, typed, wherever a strip would cut into another kept wall, with a *Not yet* and a row. I took the 0.8t and the 0.29t from the statement: I read the code but built and ran nothing.
- **Three refusals become *Not yet* and stop being part of the definition:** `SquareEndBar::Round` (radius no more than `t`), `SquareEndBar::Corner` (three walls or more at different heights) and `OpeningShallow`. Each has a defined body under this rule. The corner matters more now, since a chamfer that stops at a corner makes three walls there.
- **Names.** `WallEnd([edge])` names an end by an edge of the body. A carried-on end has none where the wall leans in, so it needs a name by its two faces, the kept one and the opened one.
- **A picture will do most of the work for Ev:** the section at a round of 0.4t and at chamfers of 0.2t, 0.4t and 0.7t, mine beside "own edge".
- **Possible question:** "When a small chamfer or round lies between a side and the face that is opened, should the side's wall run on up to the opening, as if the chamfer were not there?" On a no, the text takes "own edge".
