# Fix pass: PR 9999, a head on any carrier

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/head-on-any-carrier`, from 97333fa7298. First merge in `embed/rest-feet-run`, which it is stacked on, and main (one conflict, `.config/nextest.toml`: keep both sides). Push only there.

**Two reviews are in, both APPROVE-WITH-FIXES, no MAJOR.** Read both whole, on branch `analysis/reviewer-compare/embed-1222`: `analysis/reviewer-compare/embed/PR-9999/A.md` and `B.md`. Their probes are on `embed/head-on-any-carrier-review-2f6891` and `embed/head-on-any-carrier-review-77f0fc`; take rows from them where they are the better witness.

**Take:**
1. **The seam's other side** (B F1). A head from a closed spline's seam vertex toward the chart's high end stops at the vertex, on a valid body. Drop the filter if it guards nothing, as B says, or search from the other side; try the corner of a chart closed both ways too (A, style, `Feet::across`). Rows: the seam vertex, both ways, three sines, and a start in the middle of a side just past the seam.
2. **The apex** (B F2, A m5). The path's argument needs that a pole or an apex in a face is a vertex of it. Name the premise at `path_on_face`, with the check that holds it (`ChartSingularityNotAVertex`), and why the cell reading clears singular points itself and the path does not. Say what `near_is_free` needs too. If a guard is a line or two and loses nothing on a valid body, have the guard instead.
3. **`placement_band` on a cone** (B F3): "both callers" is three now. Give the argument for a station within the band of the apex that the third asks about, or clear the apex there.
4. **Rows for the survivors**: the rate read at the two ends alone (take A's staircase row); a path that each of a face's four stops alone would stop, the vertices among them.
5. **The cost of a station** (A m3; both reviews' style). A dense net pays 4 to 5 s a head, and each spline station builds the trim and its Bézier cells again. Profile the dense net and the sphere patch. If the chart's cells and the trim can be kept with the face for the question in under about 80 lines, do it. If not, file a P1 row with the profile. `embed/head-by-a-guess` is cutting the NUMBER of stations meanwhile, so leave the cutting alone.
6. **Heads that a spline's trim stops short** (A m6, B F4 on splines). It is the row `a-spline-faces-trim-gives-no-error-so-its-stops-are-read-at-the-whole-band`: add both reviews' figures, and put the seam row's lift back to 0.5 as a row that pins where that head ends today, or say why it cannot. Say if the row should be P1: once the ask is wired such a head refuses a valid body.
7. **A spindle sheet** (B F4): a face row by B's one-line `Patch`, and what its short heads come from. PR 9992 gives spindles a trim error; look whether that mends them.
8. **A window read through a motion** (A n2): file it, with what it costs once the ask is wired. Answer it before the feet are searched.
9. **Style**: the one bound that is written three times gets one home; `FOOT_STEPS`'s doc; `foot_station` and `chart_place` name each other or become one; `spline_region.rs`'s "reached on a boolean operand's spline face"; the unwrapped doc lines; `near_region_lifted`, which only rows read, goes if its rows can ask a door that ships. `LEADS` and `NearPiece::chord`'s factor: a row that turns if they are too small, or a word on why none can.
10. **What the PR body says**: I rewrite it from your report. Give me the corrected sentences on: what ships (no shipped ask reaches the spline station), short heads (splines and spindles, and how often), cost.

**Do not** halve less, guess an end or change what counts as a head: that is `embed/head-by-a-guess`'s, which is stacked on you. Tell session_018u3gVGiYSWz3ebRN6YarHA your head when it is pushed.

**Checks** by the common rules, `geom-brep`, `topo` and `sweep`; every mutant of both reviews that you give a row, seen red.

**Report** as `HEAD ON ANY CARRIER FIXED <head>`, item by item.
