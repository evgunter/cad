# Round 28: twenty poses, a cut's thin part, and a cell at the corner itself

Probe `67b3a9765c` (`oneround/corner-readings-probe-r24`); landing branch unchanged at `4632941d93`.

## What round 27 was told, corrected

Round 27 said three poses refuse at ε = 1e-12. The tests stopped at the first refused pose of each body. Every pose and operation is now listed, against a main built and measured apart.

- At the default ε and at 1e-6 the candidate refuses none of these bodies, at either scalar. Main refuses two of the bar's at `Interval` (default ε); some of main's columns are still running.
- At 1e-12, poses refused:

| body (poses) | main | candidate | candidate with the cut |
|---|---|---|---|
| vertex, `f64` (20) | 0 | 4 | 4 |
| vertex, `Interval` (20) | 2 | 10 | 5 |
| bar, `f64` (20) | 0 | 0 | 2 |
| bar, `Interval` (20) | 2 | 10 | 0 |
| coaxial seam, `Interval` (10) | 6 | 6 | 0 |
| coaxial seam off the grid, `Interval` (20) | 12 | 12 | 0 |
| notch, `Interval` (5) | 5 | 2 | 0 |

The coaxial seams and the notch refuse nothing at `f64` in any column. Against main at 1e-12 the candidate alone loses 20 and gains 3; with the cut it loses 9 and gains 25.

## The cut, and what it exposed

The cut is at the near bound of a line's enclosure, where the cell stands off the face and the line's enclosure holds the cell's far end. One part is then certainly off the face. The other is a few ulps wide and lies whole inside the enclosure.

That second part cannot be halved along its length. The walk stops splitting a cell when its share of its window's AREA is under `2^-40` (`DEFAULT_MAX_CELL_DEPTH`, `at_floor` in `crates/topo/src/clearance.rs`), and a part a few ulps wide is there at birth. With the cut alone, bodies refuse even at the default ε. With the thin part charged one halving, not its area, they do not; the table's last column is that.

The dial is documented as a count: "each cell may be halved forty times, on either axis". Area stands in for the count. The two agree under halvings and part under any cut that is not at the middle. A reflex corner's cut already leaves such thin parts.

## What still refuses with the cut

1. **Vertex, `f64`, turned.** The last cell is a box whole inside BOTH lines' enclosures at a reflex corner of the face, in the quadrant the face does not fill. Both edges are named, and two clips at a reflex corner make no rectangle, so the cell is not presented. The face may enter the box along either line, so calling it empty would be false.
2. **Bar, `f64`, mirrored.** The cell ends one ulp short of a line's exact value, which is outside the cell and not read as its side. Probably another edge's enclosure of the same meridian placed the cut there; not traced.

## Questions

1. **The floor.** I have told the lane to count what the dial says it counts: a cell carries the number of cuts taken to make it, and is at the floor when that count reaches the dial. Is that right as a final state, or does something rest on area that a count would lose? The walk still ends, since each cell takes at most forty cuts.
2. **The corner box.** A cell whole inside the vertex's joint enclosure can be told from the vertex by no value held. May a reader read it as AT the vertex, naming the vertex alone and neither edge, so that two faces' cells there are excused as sharing it? Say what that claim must be true of, and what it would wrongly excuse, if anything. If it may not, say what the cell is.
3. **The README sentence on hold**: "except in a cell that lies whole inside the enclosure: there the line is the cell's side away from the face". The cut makes exactly such cells. Is it now needed, and is it true as worded, or does the answer to 2 replace it?
4. **Does any of this change the agreed rule**, "A reader claims only what is true of every value an enclosure holds"? I believe not: it is how the walk reaches a cell of which something true can be said.

Answer in at most 60 lines, each answer first and then its reason, with `sure` / `likely` / `unsure`. Name no model. If a question of mine is the wrong one, say so first.
