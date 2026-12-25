# Designer A, reconciliation round 1

## 1. My answer now

**Convex edge: I hold. Re-entrant edge: I give up my rule and take B's**, a gap that ends flat, square to the edge.

- **Convex.** The part both walls share ends at the middle one of A's end, B's end and the opened face. In plain words: inside the body it is there as far as either wall reaches, outside the body as far as both do.
- **Re-entrant.** The gap ends in the plane square to the shared edge at the corner.

**What moved me on the re-entrant corner.** Measure heights from the plane square to the edge. Both walls' ends then stand at height 0 along the two sides of the gap, since each end holds its own normal at the corner. B's flat fill therefore meets both ends with no step, whichever way they lean. Mine left a step and a jump when one wall leans in and the other out. (sure)

**What did not move me: the plain union at a convex edge.** In B's own words, on a drafted cup "each wall also stands above its neighbour's rim edge", on a side 1.3° off the neighbour's face. The lane dropped the union for the same reason. B did not answer this; it accepted it as a cost.

**The lane's rule and mine are the same solid** wherever the two leans fall on the same side or one wall is square to the opening. With `x`, `y` the two ends' heights in that frame, the opened face stands at `x + y` for two flat walls at a right angle. The middle of `x, y, x + y` is then the one further from 0. My numbers match its table in every row but one:

| a, b | middle one | lane | union |
|---|---|---|---|
| 0.3, 0.3 | 0.200 | 0.200 | 0.200 |
| 0.3, 0 | 0.150 | 0.150 | 0.150 |
| 0.3, -0.01 | 0.145 | 0.150 | 0.150 |
| 0.1, -0.1 | 0 | 0 | 0.050 |
| 0, -0.3 | -0.150 | -0.150 | 0 |
| -0.3, -0.3 | -0.200 | -0.200 | -0.100 |

**A correction to my first report.** The "bar cut at 30°" is the *large* piece: 20 mm radius, 30 mm long, its round wall's ends leaning in. I had it as the thin piece, and so did B, whose "the hollow vanishes at 2.68" is also wrong. My description of the bar cut at 150° is the one that applies.

**The jump in `t` is confirmed as the build's and not O4's:**

| t | joint as built (lane) | joint of equal depth (mine) | plates whole (mine and the lane's rule) |
|---|---|---|---|
| 2.67 | 12925.9 | 12926.0 | 12951.7 |
| 2.68 | 12993.2 | 12967.1 | 12993.2 |

The build drops the bite once the inner circle no longer reaches the opened plane. The surface of equal depth does not. So "it jumps in `t`" is no argument against O4's joint. The arguments that stand are the surfaces of no kind and the bite out of a square wall's end.

## 2. The cases

**(a) A cup that widens. Middle one, or the lane's: the same solid.**
- 5° and 5°: a clean mitre, no step, neighbours' outsides untouched. The union leaves an upright fin at each corner, 0.17 high.
- 5° and 15°: the ends cross from the corner to a point 2 deep in the 5° wall and 0.67 in the other. One triangle is left on the 5° wall's inner side, 0.34 high at the inner corner. The union adds two triangles outside, 0.17 and 0.52 high.
- A person who drafts a cup for a mould would call those fins a defect.

**(b) One in, one out (convex). Middle one, by a smaller margin.** (likely)
- *Middle one:* a flat patch at the corner and two steps, each on a wall's inner side. Kept faces are untouched. Needs the opened face's surface.
- *Lane:* kept faces are untouched too, with one diagonal step of twice the height. Beside a curved wall it lies on a surface of no kind.
- *Union:* the outward wall's end runs over its neighbour and stands on the neighbour's outer side.

**(c) Re-entrant corner. B's flat fill in all three.**
- *Leaning alike:* a flat four-sided face between two rims. My crease has one face fewer and looks as good, but at a shallow corner it runs far along the wall. The flat fill stays at the corner.
- *One upright:* B's fill and my old rule give the same solid.
- *One in, one out:* only B's has no step.
- The lane's rule, as I read it, ends the gap by the end that leans further. That end does not meet the other wall's at the gap's side, so a step stays even when both lean alike. The lane should check this.

**(d) The block, bulge of 3, `t` = 2.**
- *Bulging out:* all three agree. Plates are whole, and the round wall's end is 2 × 16 between them.
- *Bulging in:* mine and the lane's keep the plates as drawn. The round wall's end is 16 high and stops under them. The union runs it the full 20 and gives each plate a small ear, 0.83 mm², in its own plane. Mine is better, since the plate's outline is what the person drew. The ear is flush, though, so this is a preference and not a defect.

**(e) Shelled again, or offset.** Counted by hand, flat walls, convex corner (likely):

| corner | surfaces at the outer corner | elsewhere on the rim |
|---|---|---|
| equal leans, mine or the lane's | 4 | 4 at the inner corner |
| equal leans, union, widening | up to 6 | more, at the fins |
| one upright, mine or the lane's | 3 | 4 where the step starts on the rim edge |
| one upright, union, leaning out | 3 | 3 |
| one upright, union, leaning in | 3 | 4 (the same solid as mine) |
| in and out, mine | 3 | 4 at two points on the rim edges |
| in and out, lane | 5 | not counted |
| any, O4's joint | 5 (4 with no step) | 3 |

- **The union is better in one row**: one wall upright and the other leaning out.
- **The re-entrant fill has 5 at the corner**, 4 with one wall upright. My old crease had 4.
- **No rule gives three everywhere.** Two outer sides and two square ends already make four surfaces at a clean mitre. This comes with square ends, which Ev chose, and not with the corner rule.
- So it should not decide this question. The gap is that the kernel cannot offset a corner of four or more surfaces, and it needs its own tracker row. The loss belongs in the PR body: *an opened cup with drafted walls cannot be shelled again until that is built.* Cutting the rim flat first should bring back three-surface corners. (likely; untested)

## 3. The sentence

> A wall's end never changes the outside of the wall beside it. So where two walls overlap at a corner of the opening, the overlap is there inside the body as far as either wall reaches, and outside it as far as both do. A wall square to the opening thus runs whole to the corner. A step that is left lies on a wall's inner side. The gap at a re-entrant edge ends flat, square to that edge.

(75 words)

- **Opened face's surface:** needed only at a convex corner with one wall in and one out. There it is a real face of the result. Elsewhere, "inside or outside" can be read off the neighbour's rim edge.
- **A surface of no kind:** none.
- **A curve that may have to be marched:** where two curved walls lean unequally to the same side, their ends cross in one. *Not yet* until built.
- **Refusals:** an overlap that runs past the end of the neighbour's rim edge. It is `t / sin θ` long, so this happens only at shallow creases or on narrow facets. Also a corner of three or more kept walls whose overlaps disagree.

## 4. What agreement needs

**With the lane: nearly there.** Two points are open.
- *One in, one out.* It would give up "which wall leans further" for the opened face. The reasons are no surface of no kind, and 3 surfaces at the corner in place of 5. If Ev will not have the opened face read even here, the lane's step is the fallback for flat walls, with a typed refusal beside curved ones.
- *The re-entrant gap.* It would take B's flat fill.

**With B.** B is right on the re-entrant corner and on "no joint surface". On the convex corner B would have to give up *"each wall is whole"* where a wall stands outside the body.
- B's "every kept face stays whole" is true of the union, but a kept face also *grows* there, or gains a fin.
- I would move to the union if Ev would accept the fins on an evenly drafted cup in exchange for the shortest sentence. I would not advise it, since that cup is the most ordinary leaning part there is.

**Before asking Ev, the lane should count two things on its random parts:**
- how often the overlap runs past the end of the rim edge;
- how often a convex corner has one wall in and one out.

If the second is near zero, one line in the PR body is enough for it.

**What to put to Ev:** one question, the sentence above. Show a sketch of the 5°/5° cup corner under the union and under this rule, and one of the bulging block.

Scripts: `/root/.local/share/cad-work/designer-10930-A/corner.py` and `r1.py`. Nothing was built in the kernel. Tokens: not readable from here. Round start 04:21 UTC, end about 04:25 UTC, 2026-12-25.
