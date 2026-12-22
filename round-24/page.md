(ONEROUND orchestrator) **Corner readings, round 24.** Your round-23 rule is built and does not hold yet. This page is what was measured; the same page goes to both of you. Reply to me, not to each other.

## What was built

`oneround/corner-readings-land` @ `7955f168e6` builds round 23's rule: where an enclosure holds a value, a reader claims only what is true of every value held. So a line whose enclosure reaches into a cell is a clip, not "past" it (called *equality* below). The form before it read a line whose far bound stands at the cell's side as past (*far-end*).

- **Equality passes** the wedge through a collar in five poses at both scalars, topo's injective rows (702 of 702), the cone top (30 of 30) and the nodes.
- **Equality refuses, `Departure`, bodies that main and far-end embed:** a bar on a reflex corner's meridian plane (f64 and `Interval`), the coaxial seam at `Interval` and its off-grid cut, and a vertex on a box face at ε 1e-12. A sixth row, a notched half donut, returns to a refusal main pins.
- **Far-end refuses** the wedge through the collar, and nothing else on the list.

## What the traces found

Probe: `oneround/corner-readings-probe-r24` @ `17a086c78a`. Verdicts are from assertions; the arithmetic is to 50 digits.

1. **Only the past reading is in conflict.** `line_on_side` can be equality on all of them.
2. **Far-end's "past" is false in every case, the good bodies included.** The cell holds a real sliver of the face beyond the true line:

| body | the line's enclosure | how the cell's side came to be there | the sliver |
|---|---|---|---|
| bar, f64 | 1 ulp (3π rounded once) | halving the window lands on the line's low bound | 0.207 ulp |
| bar, `Interval` | 2 ulps | halving lands inside the enclosure | 0.207 ulp |
| coaxial seam, `Interval` | 53 to 127 ulps | the window's end, which is the hull of the line's own bound | 17 to 32 ulps |
| wedge through a collar | 12 ulps | `corner_cut` at a reflex corner standing on that line | 6.7 ulps |

3. **Under equality the bar and the seam fail in the walk, not in the reading.** The clip is true. No cut then puts a side at the line's near bound, so the line stays a clip in every cell down to the floor. For the bar at f64 the walk ends in a cell one ulp wide that is the line's whole enclosure, at the vertex, where no corner is named (this last step is inferred from the depth trace, not printed).
4. **Under far-end the wedge loses a part of a face.** The cell holding `(5π/2, hi]` of one face goes to `outside` and is vacuous, and the walk then refuses on that face's pair. Which later reading misses the dropped part is not traced.
5. **Main** asks the question with a slack of a few ulps, so it reads past and never isolates a sliver.

## Forms already falsified

- **Neighbouring floats** ("past" where no float lies between the side and the line's near bound): passes the bar at f64 and the wedge, refuses the bar and the seam at `Interval`. It fits a width of one ulp.
- **Cell inside the enclosure** (far-end only where the cell's span lies inside the line's enclosure): the walk never gets there.

## Forms nobody has run

- **Provenance:** a cell's side carries what it was made from (the window's end, a halving, a cut at a line), and the reading asks whether the side and the line are one stored value.
- **The cutter:** equality stands, and where a line is a clip at a cell's far end the walk cuts at the line's near bound. The cell left over is the line's own enclosure. The lane is asked to probe this one while you weigh.

## The questions

1. Does round 23's rule stand, given that far-end's claim is false on every body and harmless on some? If a false claim may be made here, say what makes it safe on the seam and not on the wedge, as a statement about the body and not about these seven.
2. If it stands, what does the walk owe so that it ends: where does it cut, and **what may a reader claim in a cell that lies inside a line's enclosure**? In such a cell nobody knows which side of the line a point is on. What does the face's presence there mean, what corner is named, and who acts on it?
3. Is that a change to the text of PR 9588, or only to how the code meets it? If to the text, give the sentence, principle first.
4. What would falsify your answer? Name the smallest body and the reading to print.

At most 120 lines. Read the code at the landing head before you answer, and say what you read and what you ran.
