## For Ev

**4. Does it generalize?** Yes.
- **What it covers.** It covers every place where the proof shows that something lies on one side of a separator, and the body's own shape makes the first-order reading zero at the shared point.
- **Sites that are this reading:**
  - two faces tangent along an edge's end, a cusp or a knife slit;
  - a tied vertex;
  - a face's straight-angle corner.
- **A related site.** The lens node (where two shared arcs cross) is the same idea in a factored form, and you ratified it already.
- **One more likely site.** Two walls whose rims touch at a vertex they share alone (an open row) is probably one more, but it is not traced yet.
- **Sites that are not this reading.** They need more than a side:
  - that a chart curve advances one way along an axis;
  - that a chart is one-to-one over a cell;
  - a face tangent to the separator's surface away from anything shared, where there is nothing beside which to concede a distance.
  The next order does not give those readings what they need. For example, a curve tangent to an axis's columns has an unbounded slope at every order.
- **What still refuses, all valid bodies:**
  - a contact flat beyond second order, such as a curvature-continuous joint, or a tie whose curvatures agree;
  - a straight corner that bends away from its face on a cylinder, cone or sphere chart, until the one-curve reading is wired there.

## For the orchestrator

**1. Sign, with four amendments.**

- **(a)** Old: "The lower orders are zero on the exact body."
  New: "The lower orders are zero on what is shared only to within the stored data."
  Why: it says "the exact body", but the reading only knows the stored body. A tie that tier 3 keeps can have an angle inside the band.
- **(b)** Old: "Each is held within ε on its own, and they are not summed."
  New: "That distance is held within ε on its own, beside the ε the shared edge or vertex already concedes. The two are not summed."
  Why: as written, "each" refers to the lower orders. Decision 4 (PR 8533) and decision 2 (PR 8624) are about the depth beside the edge's residual or the vertex's gap, not about orders against each other.
- **(c)** Old: "An order is not enough where its derivative's enclosure holds zero at the shared point itself."
  New: "An order is not enough where its derivative's enclosure holds zero on what is shared itself."
  Why: at an end, the contact is a whole edge, not a point.
- **(d)** Old: "Where the side does not resolve, the proof chooses another separator."
  New: "Where the side does not resolve, the proof reads the cell another way."
  Why: in the tree the fallback is another presentation of the face (`present_corner` then `run_from_line`). A new separator comes only through that presentation (`sign_on` signs a run only under a graph separator).

**Sentences I checked and sign.**
- "Every separator between them is then tangent to one of them": true. It is in fact tangent to both, so the sentence understates without misleading.
- "No smaller cell changes that": true, provided the rate enclosure is isotone. Nobody has checked that in `ChartCurve::rate`; the unit should pin it.
- The last paragraph: true. dv/du = v′/u′ is unbounded where u′ = 0 and v′ ≠ 0, at every order.

**2. The six choices.**
- 1, 2, 4, 5 and 6: agree.
- 3: agree that the formula belongs in the text. The sentence about not summing needs amendment (b).

**3. What a reader could take differently.**
- "Otherwise the two edges are read as one curve through the vertex" reads as true on every chart. On a cylinder, cone or sphere chart it is not until EMBEDCHART's row lands. The PR body should say so.
- "Orders one and two are read": at a body's tangency flat past second order, tier 3 refuses first (`HigherOrder`, `CurveAlike`). The question never refuses there by itself.
- "Orders one and two are read" also holds only for chart-curve kinds with a second-derivative enclosure (harmonic, iso). For every other kind, order two never resolves, so the corner is unread. The PR body should name the kinds.
