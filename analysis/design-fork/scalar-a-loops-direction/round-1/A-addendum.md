REPORT A: a-loops-direction (addendum to my report, after your facts file)

## What changes

**The rule holds. Three things are added and one claim is withdrawn.**

1. **Three questions were being answered by one area, and the frame separates them:**
   - **Which way does this loop turn?** Asked of one loop alone: the breadth rule in my report.
   - **Does this loop lie inside that one, clear of it?** Asked of a pair of loops: their distance, and a side.
   - **Is this face too thin?** Not a question about the face. Ev ruled it for a boolean's result on PR 4690 (2026-10-12): a result "is too thin only when a pair of its cells is in band". The same reason holds for a face.
2. **Where nothing depends on the answer, the reading goes** rather than being re-posed. That covers `chart_region`'s orientation and `face_extent`.
3. **Loops that wind a closed chart** (a cylinder band's two rims) have no turn each. They are asked together: is there a point between them, definitely off both, and which way do they go round it?
4. **Withdrawn:** I said the implementer's sites "need no change" because an earlier distance had already refused a sliver. Your measurements show that is false for `chart_region` and `props`. A bare sign is not enough there, and the answers below replace it. The profile stays out, as you say.

## The frame pose

Unit square with a hole leaving a frame of width w (`f64` prototype, flat, which is also a cylinder's unrolled chart):

| w | Outer loop alone | Hole alone | Whole face, 2A/P | Whole face, breadth |
|---|---|---|---|---|
| 0.3ε | counterclockwise | clockwise | 0.3ε | 0.3ε |
| 5ε | counterclockwise | clockwise | 5ε | 5ε |
| 12ε | counterclockwise | clockwise | 12ε | 12ε |

- **Each loop's turn is determined at every w**, so neither loop should be refused for its turn. The outer loop's turn gives the face's side, as check 6 already reads it on a plane.
- **What is wrong at 0.3ε is that the two loops meet**: they are within ε of each other. DESIGN `[topology.tiers]`, "one region per face", already says a face's cycles do not meet.
- **On a plane, tier 3 has the check for that**: check 9's contact arm (`RingMeetsOuter`, and `RingContactEscalated` in band). I read this in the code and did not run it.
- **Off the plane that arm does not exist.** `validate`'s docs list "check 9's CONTACT half off a plane" as deferred, and the curved arm (`one_region`) is silent on a cycle none of whose vertices it can place. So on a cylinder the mean width is the only thing that catches this frame, by accident.

**The fix for the frame is that missing contact arm, not a better winding.** Until it lands, a bare sign in `props` would let the frame through. Land the arm first, or keep today's refusal until it does.

## The added sites

**`chart_region_orientation`: delete the reading (likely).**
- **What it asks:** whether to reverse a polygon so that it runs counterclockwise in the chart.
- **Why it isn't needed:** the kernel knows already. An outer loop runs counterclockwise about its face's outward normal and a hole clockwise. So the order in the shared chart follows from the face's sense bit and from whether the two carriers face the same way, which the carrier reading has decided.
- **Undetermined loop:** there is none, since nothing is measured. The 12ε and 18ε triangles are no longer refused here.
- **What then handles a sliver:** the module's next question, whether the two faces share area.
   - That gate (`chart_region_area`) is itself a mean width, so it is another site of this row.
   - Re-posed, it asks for a point definitely inside both faces. `interior_witness` already does that search, but only when the boundaries touch.
   - A sliver has no such point, so it never certifies a shared area. That is the safe direction.

**The `props` signs: read loops, not the face's total (likely).**
- **A cylinder face's flux needs no sign.** `cylinder_face` says so: the traversal carries the side, and the area is an absolute value. A sign is decided there only for holes.
- **Holes** (`props_ring_winding`): the question is whether each hole turns against its face. Read the hole's own turn and compare it with the outer loop's turn, not with the sign of the whole face's area. For a cone, the rims that wind take the outer loop's place, together.
- **The face's side** (`props_chart_area_side`, `props_cone_area_side`, `props_cone_outer_side`): the outer loop's turn where it closes in the chart, and the winding rims together where they do not.
- **Undetermined loop:** check 6 exempts it, as now. The flux refuses only where it needs that turn, naming the loop. A thin frame is not such a case.
- **Not worked out:** the sphere's readings, which use areas to pick how many whole spheres to add. That is a count, not a turn, and needs its own look. I also did not trace the torus.

**`face_extent`: remove it (likely).**
- **What it asks:** whether a face has any area, as a mean width above the band.
- **Why it goes:** it picks nothing. The caller wants an area with its enclosure, and a sliver's small area is a right answer to that. As a judgement of thinness it is the test that PR 4690 retired for solids. It can also refuse a face whose pairs are all definite: a needle with its far side at 15ε has mean width 7.5ε.
- **What stays:** the arm that treats an area enclosure wholly below zero as a kernel defect.
- **What it leaves open:** no door runs the census at rest, so a sliver face that `face_extent` refuses today would pass until the gate asks the embedding question (`work/embedgate/the-at-rest-gate-certifies-embedding.md`). PR 4690 accepted the same gap for needles, and its follow-up ruled out a stop-gap. If you would rather not widen it, keep `face_extent` until that row lands. I would not re-pose it.

**`certify_section_area`: the opposite answer to the same words, because here something depends on it.** The finish goes on to need the section loop's turn. So "is there an area" is "does this loop have a turn", read once and kept, as in my report. Undetermined refuses as a degenerate section. A frame-shaped section passes here loop by loop, and is then refused by the nesting step, which cannot place a hole that lies on its outline.

## Text

Add to the paragraph I proposed for `[topology.operators]`:

> The turn is a loop's own. Whether two loops of a face lie clear of each other is read between them, and whether a face is too thin is read between its cells; neither is read off a turn or an area. Loops that wind a closed chart have no turn each, and are read together.

**What Ev decides:** still the one question, with that addition. Removing `face_extent` follows the reason Ev gave on PR 4690, but that ruling was about a boolean's result. I would mention it in the PR body as a consequence, so that Ev can object. I did not search for ratified text that requires an extent gate.

## Tracker (nothing filed)

- **Check 9's contact arm off the plane.** The gap is stated in `validate`'s docs. I did not find a row for it, and did not search thoroughly. By your measurements it now blocks the `props` part of this row.
- **`chart_region_area`** belongs on this row's list.

## Confidence

- **Sure:** the frame's two loops are each determined, and the face's thinness is a fact about the pair.
- **Likely:** each site answer above. They come from reading the code; I built none of them and ran none through the kernel.
