# Designer A — addendum: the departure stage, prototyped

**Result.** With the reach and the departure stage, klein's 4v1 / 3v3 and the other fifteen grazing pairs all reduce to the shared rim row and clear, at ε 1e-6 (4v1 / 3v3 also at 1e-9). The fixture with a real loop inside both faces is never cleared. Trusting the record that the row is the face's edge is stable under ulps; measuring the row against the cover bound is not.

## What the prototype does

For a wall against a z-axis cylinder face with cover box [−R, R]² × [z_lo, z_hi]:

1. **Identity.** A side row of the wall that lies on the cylinder is compared with each end of the face's axial range. Within ε it is the face's rim; past Kε it is not; between, the stage escalates and excuses nothing.
2. **Departure.** Beside a rim row, find the widest strip on which the interval enclosure of ∂z/∂v (`NurbsSurface<Interval>::rect_jet`, 32 pieces along u) is one-signed outward. The strip's far side must be certified past the cover by Kε, or the strip must be the whole wall.
3. **Cull.** Cells beyond the strip are dropped where their certified box (`rect_enclosure`) is outside the cover padded by Kε. If none is left, the reach is the row. Otherwise the bounding v-window of what is left is read by today's `pair_section`.

Prototype shortcuts, none of them part of the design: the shared row is found by sampling, not from the edges' record; the cover is the face's vertex z-range and radius, not `topo::cover`; only v is windowed; windows are cut by f64 knot insertion; cut sides are not exempted from the boundary pass.

## Klein: all 32 cylinder × wall pairs (ε 1e-6)

| pairs | today | with the stage |
|---|---|---|
| 16 where the wall's radius is the cylinder's and they share a rim (4v1 × 3v3, 4v1, 5v1, 6v1; 14v1 × 7v1–10v1; 8v1 × 7v1–10v1; 10v1 × 3v3–6v1) | `Pinched{ssi_boundary_crossing}`, 10–16 ms | the row alone, cleared |
| 16 where the radii differ | reaches sides, 0.4–1.6 s | a window of one cell beside the rim, read apart in 0.2–0.3 ms |

- At the neck's top (z = 3) the strip is the first knot span, v ≤ 0.125, with ∂z/∂v ≥ 4.54 to 5.89. At the inner tube's top (z = 0.6) it is v ≥ 0.5 with the inward derivative ≥ 0.84 to 0.92.
- So exactly sixteen pairs graze today, matching the brief's count, and no pair that clears today stops clearing.
- 4v1 / 3v3 at ε 1e-9: the same strip, the row alone.

## The three small-loop fixtures (both ε unless noted)

| fixture | truth | stage | verdict |
|---|---|---|---|
| folded down, loop at z ∈ [2.9928, 2.9969] | loop inside both faces | no departure (∂z/∂v < 0); window is the whole rectangle | today's read: refused on the cell budget, 4.5–5 s. Not cleared. |
| going up, loop at z ∈ [3.0031, 3.0072] | loop outside the face | strip is the whole wall, ∂z/∂v ≥ 0.008 | the row alone, cleared. Correct. |
| hooked: up 4 mm, out, back down outside the cylinder, loop at z ∈ [2.9927, 2.9962] | loop inside both faces | strip v ≤ 0.125, far side certified; cells below z = 3 not culled; window v ∈ [0.463, 1] | ε 1e-9: the window reads one closed loop with its witness at z = 2.9930, which the guard places inside both faces (R-loop or R-undec). ε 1e-6: the window's read escalates (`ssi_step_progress`). Not cleared at either. |

The hooked fixture is the case that would break an unsound rim rule: the wall does leave the rim at first order, and a real loop still sits just below the rim. The strip stops where the derivative stops being one-signed, the hook's cells stay in the window, and the loop is found.

## A cover bound known only to a few ulps or a fraction of ε

I moved the face's end by δ against the row on 4v1 / 3v3 and ran two variants. "Record" excuses the strip from the row itself once the identity is decided. "Measured" excuses only where z is certified above the cover bound.

| face's end relative to the row | record | measured |
|---|---|---|
| 0 | row alone | refuses: sliver v ≤ 1e-16 left, `CoincidentSurfaces` |
| +4 ulp (row below the end) | row alone | refuses: sliver v ≤ 3e-16 |
| −4 ulp (row above) | row alone | row alone |
| +0.3 ε | row alone | refuses: sliver v ≤ 6.6e-8 (ε 1e-6) |
| −0.3 ε | row alone | row alone |
| ±3 ε | identity in band: no stage; the window is read and refuses (cell budget, 4–6 s) | same |
| +30 ε | not a rim: no stage; the wall's first 30 ε is inside the face's range, the window is read and refuses | same |
| −30 ε | plain cull clears everything | same |

Same at ε 1e-9, with δ scaled.

- **The measured variant flips on rounding.** The row's own sampled height differs from the face's end by ±4.4e-16 here, so even at δ = 0 it leaves a sliver 1e-16 wide in v and refuses. That is the "working around rounding" form.
- **The record variant is the well-posed one.** Once the identity "this row is the face's rim" is decided, the claim uses only differences along the wall from the row, and its margin is the derivative's (4.54 m per unit v against zero), not a length compared with ε.
- **What it costs in truth, stated plainly.** When the row stands a sub-ε distance below the face's end, the wall's first sub-ε of height is inside the face's exact range and the stage excuses it. Anything there is within ε of an edge of both faces, which is the same decision that makes the two rims one edge. Past ε the identity is in band or decided apart, and nothing is excused.
- **A row above the end** by less than ε clears under either variant; by more than Kε the plain cull clears it with no stage.

## What the certified derivative costs

- 34 to 36 `rect_jet` reads per rim. The ladder halves from the whole wall until the first cell certifies, then extends by that cell.
- The going-up fixture's whole stage, where the strip is the entire wall and nothing else runs, took 30 ms for 32 reads including lifting the net to intervals.
- The klein stages took 1.2–1.9 s, and that is the cull, not the derivative: my uniform grid makes 8k–16k `rect_enclosure` reads at about 0.1 ms each. A bisection for the window's ends needs tens of reads. I did not build it.
- After the stage, a window off the rim reads apart in 0.2–0.5 ms.

## What this does not show

- The guard itself was not changed. The verdicts above are the section reads plus my statement of what the guard does with them; the hooked loop's placement inside both faces is read off its witness's height, not run through `place_witness`.
- The stage is prototyped for a rim at constant axial height on a z-axis cylinder. A rim that is not a plane section of the partner needs the general departure (the junction's, in the partner's chart), which I have not built.
- Exempting cut sides from the boundary pass is argued in the report, not exercised: in every klein pair the window was empty or read apart, and in the hooked fixture the window's cut side had no section on it.

The prototype is `demos/tour/examples/graze3.rs` in my scratch worktree. Nothing is pushed.
