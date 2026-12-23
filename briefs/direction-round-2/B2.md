# What a moved direction holds — round 2 (designer B)

Read: A's report, DESIGN's at-rest row. Probe added: `probes/probe5.py`. Units are A's: 1.1e-13 m.

**1. A line's point at `t` is `o + t·v/|v|`. A is right; I withdraw my item 3.** What moved me: my items 1
and 3 disagreed. I said the direction means `v/|v|` and `Interval` encloses it, then said the line is
`o + t·v`. Those are two curves, and at `Interval` the second need not lie in the first's enclosure, so the
two lanes would state different lines: the state PR 9007 rejected for frames.
- *What each reader computes.* At `f64`, `o + t·v` on the stored bits, read as the meant point: the `2u·t`
  between them is rounding, which `[simple.conditioned]` leaves uncharged and the admission floor covers. At
  `Interval`, `o + t·[v/|v|]`, the enclosure of the meant point. Nobody divides at a read.
- *The conic sentence already answers it, A's way.* "A conic is the curve its stored numbers state" rules
  out swapping in a re-minted copy (a re-centred one). It does not make a frame's bits the curve: a conic's
  frame is read as its rotation. Numbers state a curve through what each means. I misread it in round 1.

**2. The repeated turn undoes my "it buys nothing", not the answer.** My probe reproduces A's rows (400
lines of 1 km, one turn 100 times; median / worst):

| | today | proposed | 500 m circle |
|---|---|---|---|
| motion as stored | 4.5 / 21.5 | 38.5 / 579 | 18.1 / 181 |
| motion stepped at its mint | 4.7 / 20.7 | 17.3 / 72.1 | 8.8 / 38.8 |

- My chains drew a new turn each move, so the motion's own stretch averaged out. A's correction 2 is right:
  the factor mostly records the motion's error. What it buys is that a line follows its vertices on a
  repeated turn, where an arc of the same body does not.
- That is a reason to fix the motion. Per metre the proposed line and the circle miss alike, so the
  proposal adds no kind of miss that a body with one arc lacks today. I now agree with "land it with or
  after the motion step" (likely): the step is approved, parked, and cuts the worst miss eightfold.
- *Is anything decided from that distance?* An edge's end on its vertex is read at the run's ε by tier 3
  and by a later operation's incidence readings; a move carries certificates and asks nothing. Worst after
  100 repeats at 1 km: 6.4e-11 m unstepped, 7.9e-12 m stepped. At the default ε of 1e-9 nothing moves.
  Unstepped, a 1 km chain could land in the band for ε between about 1e-11 and 1e-10; stepped, only below
  1e-11. At 10 m each figure is a hundredth of that. Not run on a body (unsure).
**3. The doors.**
- *`half_turned`: delete it; A is right.* The hits I counted in `rigid_motion.rs` are the frame's
  relabelling of the same name. A reflection's image is spelled as itself, `d − 2(d·n)n`, by one door on
  two typed directions, the 3-D sibling of `UnitVec2::reflected_across`. `Reflection` calls it with its
  plane's unit normal, which it then holds (today it holds a bare `Affine3`), so no `Mat3` reaches the door.
- *An enclosure caller of `checked` with no typed construction normalizes.* A's point decides it: `checked`
  keeps a point box around a rounded unit vector, which usually encloses no unit vector; the normalized box
  does. It is the sound spelling whatever its width. By A's table three sites are of this kind (`certify`,
  `singularity`, `injective::pose_frame`). Not worth measuring before Ev is asked: nothing in Ev's text
  turns on it. The unit measures it and reports any `Interval` row that goes from decided to the band.

**4. A's edit to DESIGN is right, and my round-1 claim was wrong.** The row "A body's at-rest validity" says
"a move carries the rows under a motion, but for a stretched line's net rows"; I searched for the rescale
under other words and missed it. A's wording ("a move carries every row under a motion, and re-derives every
row under a reflection") re-words a clause the change moves, so it lands with the unit.

**5. The text for Ev** (130 words). Changed: what a reader reads at each scalar; "whose arithmetic rounds"
for "that moves" (a swing rounds and moves nothing); the line's point stated, so the parameter follows.

> **A stored direction.** A direction means the unit vector along the numbers it stores, as a stored frame
> means the rotation nearest its axes. Nothing measures how far they stand from unit length: at `f64` a
> reader reads them as that vector, and `Interval` encloses it. An operation whose arithmetic rounds stores
> the unit vector nearest what it computed (today, the result over its length); one that rounds nothing
> stores what it computed, and an enclosure scalar keeps a result as computed. A direction is made by
> normalizing a vector, or by a construction whose argument types make it unit: no door takes three numbers
> on a caller's word. A line's point at `t` is its origin plus `t` times that unit vector, so a rigid motion
> keeps its parameter.

**6. The strongest case against, as Ev might put it.** "Today a moved line's ends stay on its vertices to 22
units after a hundred repeats, and you propose 579, or 72 once something else lands. The factor is the one
thing that makes a carrier follow the points a motion actually produced. Why delete what works before the
motion is fixed?"

*Answer.* It works for lines only, by copying the motion's error into spans, knots and rows; an arc in the
same body has always missed by as much per metre, so the body was never consistent. The error is made in the
motion, and the approved step removes most of it for every carrier at once, so this lands with or after it.
