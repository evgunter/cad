# Design: a reflex corner's chart line enclosed wider than the touch at Interval (P1, row B)

Row: `work/embedchart/a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner.md`.
Lane: `embedchart/reflex-corner-few-ulps`. Its measure branch is `origin/embedchart/reflex-corner-few-ulps-measure` @ 874ff0d8a (TMP_GATE, TMP_TR, TMP_PC).
Designer discipline: `docs/prompts/designer.md` on main binds. Read DESIGN.md's decisions on scalars/lanes and on concessions before proposing; the injective.rs module doc lists its concessions.

## The trace (the lane's, 2026-12-06 16:11)

**Shared root.** The refusing cell is `corner_cut`'s NON-FACE half. corner_cut cuts at the reflex line's face-side bound, so that half holds the line's whole enclosure; its doc says it "reaches past the true line onto the face's side by up to the enclosure's width". The one-sided touch can neither read the line as its side (rect_corners/on_cell_side need the enclosure at or outside the side) nor clip by it cleanly.

**B at Interval.** The coaxial seam A∪B as built:
- torus 4v3 cell u∈(0.7850146682004804, 0.7853981633974518);
- meridian enclosed [0.7853981633974446, 0.7853981633974518], w ≈ 7.2e-15 (~65 ulps), against few_ulps = 1.78e-15;
- the cell's XHi is line.hi.

What happens at that cell:
- It is not a touch, so the meridian clips XLo and the rect is the sliver of the enclosure.
- The meridian edge runs up from the vertex and does not cover the sliver's XLo, so sides_are_the_faces → Local at every depth.

The bar's T∪P/T−P has the same shape. In the vertex-on-face mirrored body, the FACE-side half fails too: w ≈ 21 ulps > few_ulps, so on_cell_side's beyond-bound refuses.

## Options as the lane laid them out

1. **Touch against the enclosure's far bound.** The non-face half reads the line as its side when its side lies inside the enclosure.
   - Rests on: a NEW concession at the lane's width (~65–100 ulps here; few_ulps does not bound it in principle). It would need its own stated bound, e.g. in metres against the band, like the joint concession's 4ε.
2. **Read the face-side half's open side with no beyond-bound** when the line lies wholly at or outside the cell.
   - Rests on: nothing new (rect_corners' own argument).
   - Reach: fixes the face-side half only, not the non-face half where most cells are.
   - **Being built now, separately, as uncontested.**
3. **Cut at both bounds**, leaving a sliver of width w holding the line.
   - Reach: the sliver has face on both sides and refuses unless option 1 applies within it.
   - Rests on: option 1's concession, narrowed to a cell of width w.
4. **Make the line exact at a stored coordinate** (the pcurve's iso is a point, so the cut lands on it).
   - Moves the question to what is authoritative for an Interval body's chart boundary: a lane design question.
5. **Refuse with a named reason**: honest, no certificate.

## What to decide

Which of 1, 3, 4 or 5 (or another option) should EMBEDCHART adopt for the non-face half at Interval, and what is its soundness argument?
- Standing rulings this program has followed today: "no tolerance" for the corner-extreme stop, and the strip-side few-ulp misses stay refused because bridging them needs the joint concession. A new concession is Ev's call, not ours: if you recommend one, say exactly what text in DESIGN.md or the injective module doc it would change.
- For option 4, say what the stored coordinate is, who owns making it exact (which crate or lane), and whether DESIGN.md already decides it (cite the clause).
- Measure if you can: which of the 22 + 20 refusing rows each option would turn, using the lane's TMP_GATE on the measure branch.

Push any probe to `embedchart/design-interval-reflex-<A|B>`. Do not open a PR. Report via send_message to "@parent": a recommendation, its argument, the measured reach, and what (if anything) Ev must ratify.
