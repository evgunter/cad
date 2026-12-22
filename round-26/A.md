A — corner readings, round 26 (62de7d8a50)

**Read** at probe `b67ec89aa2`, in my own detached worktree:
- `Along::of` (injective.rs 3066–3101), `Along::ending` and `under_graph` (3202–3231);
- `On::holds` (19470);
- `sign_on`, with its docs (19600–19700);
- `read_apart` and `graphs_part` (21141–21183);
- `graphs_of`'s doc and `graph_pieces` (22860–23060);
- `edge_piece` (22780).

I did not read `zero_of`'s rule 1 beyond the brief's account. **Ran:** nothing.

## Answer: yes, on a side whose chart line is its edge's own line or circle (likely)

**Zero set.**
- `graph_pieces` builds ψ from the edge's carrier over `piece`. That is `edge_piece`'s hull, folded wider by each zero side's parameters (`along.ending`), but only for a side that is `whole` or a continued curve.
- So ψ vanishes on the carrier over the side's whole parameter range, not just the edge's span.
- That is the side's own chart line only if the carrier is that line's image. The chart line v = π/2 on a torus is a whole circle, and so is the carrier. Past the edge's true end the side still lies on that circle, wherever in the enclosure the end falls.
- The fact used is about the carrier, not the edge, so it holds for every value of the end.

**Each piece's sign.**
- Computed, not assumed. `sign_on` → `departs` reads ψ∘Φ's rate across the side over the whole rectangle as an interval.
- A rate signed over the whole rectangle makes ψ strictly monotone across it, so ψ vanishes in that rectangle only on the side.
- In the cell, the rectangle is a superset of the face. The 0.79-ulp stretch of the circle past the true end lies in both rectangles but belongs to neither face, since each face ends at u = 3π for every value of the end.
- So the zero the two rectangles share there is not a coincidence of the body. `read_apart` claims "apart except on ψ = 0", which is true of the faces.

**What it takes on trust.**
1. That the stored carrier is the chart line's image (which circle, not just "a circle"). `Along::of` says so in its doc: "This reads the carrier's kind, not which line or circle it is". It leans on tier 3's check 8, the pcurve re-certification.
2. The rounding of the chart line against the stored carrier (row `edge-piece-misses-a-chart-sides-stored-carrier-by-the-charts-rounding`).
3. The side's parameters (`iso_params`): an affine map whose image ends are the joints' enclosures.

**Is the condition checked on this route? In part.**
- `Along::of` sets `whole` only on an analytic carrier (plane, cylinder, cone, sphere, torus, spindle) where every edge's carrier is a `Line` or `Circle`.
- `under_graph` widens over a side's parameters only through `whole` or a read `params`.
- So the kind is checked, and which line or circle is trusted to the body's certificate.

**What refuses (likely):**
- A spline edge, or a stored section curve: `whole` is false and `params` is `None`. `under_graph` then takes the `!whole && on_edges` branch, which is zero only where the side lies on its edge. Past the end the side is not on its edge, so it answers nothing and the pair goes on to the planes or refuses.
- An ellipse on a cylinder: not `whole` either.
- This is the κδ² argument in `sign_on`'s doc: the extension of a non-own curve leaves the side by second order. So no false claim past the end; a spline at such a corner refuses instead.

## The final state: this arm, with its condition stated. No new arm (likely)
- **The one-chart reading I proposed in round 25 is this arm, read in space.** "Two faces of one carrier lie either side of their shared chart line" is exactly what ψ (the graph of the carrier circle) signed across the side says.
  - A chart-line separator would decide the same pair by the same fact, along the whole edge, beside an arm that already does.
  - I withdraw it as owed.
- **What is owed is the condition written where the claim is made.** `graphs_of`'s doc states the "past the span" claim. `Along::of` checks its kind and names the certificate it trusts. That is already in place; it needs stating at the zero's naming, which is new on this route.
- **My round-25 worry about reading past the end** ("past the end the boundary turns into another edge"):
  - It does not arise here. The arm reads the carrier, which the side lies on past any end.
  - A face whose boundary does turn is `RunOn`, read by `graph_run` over the next edge's own slopes, a separate route.

## On the line past the end, inside the enclosure
- **Touching there:** no face of the pair has points past the true end, for any value of it. So the pair cannot touch there.
- **Another edge of the same pair on the same circle, past V:**
  - With a second shared edge, `near.edges` has two entries, so the `[_, _]` branch reads along one curve, through the common vertex.
  - With a gap between the two edges, each is its own pair cell.
  - Neither reading assumes the circle is free past V; both name it.
- **A third face on the circle past V** (the torus continued beyond the meridian plane): that face pairs with X or Y in its own cell. This cell's claim covers only X and Y.

## PR 9588 sentence
Changed only in its last clause. Was "its arms reading the edge over that span only". Becomes:
> *…its arms claiming only what holds wherever in that span the edge ends (currently: a separator vanishing on the side's own line or circle, which the side lies on past any end; anything else answers nothing past the edge).*

## What would falsify it
1. **The bar at `f64`:** print the graph's `piece` against the edge's span (expect 0.79 ulp wider), and `under_graph` true for both sides. If the widening came from `edge_piece` rather than from the side's parameters, my account of the zero set is wrong.
2. **The guard:** the bar's corner with the shared torus circle replaced by a spline through the same points. `under_graph` must be false past the end, and the pair must refuse, never embed. If it embeds, the `!whole` branch reads past the edge, and the arm's condition is not checked.
3. **Trust 1:** a body whose edge carrier is a circle but not the chart line's image must fail tier 3's check 8 (`ValidationError::Pcurve`). If any route builds a window from it without check 8, the kind check alone is not enough, and the arm must compare the carrier with the chart line.
