

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate, by argument or by run. The fixes are doc wording only.

Head `a3ee83e051`. I ran topo's lib tests and a small `sweep` test binary of my own, with the change switched at run time. "Off" gives `None` from `one_side_edge`, which is the merge base's behaviour.

## Claims

**1. The argument holds** (sure; inspection and run).
- `sign_on` reads the rate across the side over all of `p.x × p.y` (`leaves_by`), and only after `Along::under_graph` puts the side's parameters inside the graph's piece.
- The piece is the hull of what either image box can meet, grown to both sides' parameters. Past it `γ` runs on with slopes in `slope`, so `ψ` is defined and its gradient bounded at every point of both faces.
- None of this depends on how many edges are near. The two-edge case is the one-edge proof with another edge named.

**2. Partly covered sides are no worse than with one shared edge** (sure; inspection).
- `one_side_edge` takes only `Zero::Side`. A side that runs on over an unshared edge, or is open, is `Zero::Past`, which is excluded.
- An edge a face uses twice has no parameters (`affine_line` wants one use), so a whole side on it is unsigned.

**3. Concessions do not add** (likely; inspection). Near the other edge both signs are strict. Both can hold there only if that edge lies inside the first edge's own conceded strip. See NOTE 3.

**4. Attempts to break it.** Run at the reader through `graphs_part`, at ε 1e-9, always with two shared edges near. Each certificate was compared with a dense crossing check in the profile plane.

| family | pairs drawn | crossing | certified | certified and crossing |
|---|---|---|---|---|
| coaxial torus, sphere, cone and cylinder on a shared circle; both orientations, equal and shifted spans, up to 2 rad | 40,000 | 2,229 | 28,732 | **0** |
| two cylinders on a shared ruling | 20,000 | 344 | 13,952 | **0** |

The coaxial family also gave one answer in either order. I built no crossing body for the whole question: two arcs through the same two points cannot cross again, and I did not try spline walls.

**5. The order is safe** (sure; inspection).
- The three readings exclude each other: `along` needs a `Curve`, `seam` needs two sides that each list two edges, and the new one needs two sides that each list one.
- So no cell that read a graph before reads another now.
- Nothing asked later is hidden. `graphs_part` returned `false` on these cells before. A new `false` goes on to `tied_apart` as it did.

**6. Cost.** No class got dearer in what I ran. Splits, `f64`, ε 1e-9:

| body | off | on |
|---|---|---|
| inner/outer torus 1e-2, as built / turned | 2,963 / 3,949 | 579 / 715 |
| inner/outer torus 1e-3, as built / turned | 21,587 / 40,931 | 1,283 / 1,419 |
| inner/outer torus 1e-4, as built / turned | not reached | 4,739 / 4,995 |
| upper/lower torus 1e-2 and 1e-3 | same | same (243 to 451) |
| 16 lens and crescent rings, half-chord 0.1 | same | same, times within noise |

My turn need not be the PR's, so the turned counts differ a little from its table. The as-built counts match it exactly.

**7. The rows go red** (demonstrated).
- The reader row fails under all three mutants the PR names: no graph, either face's edge, and the first face's edge.
- The turned 100° sector of 1e-6 at `Interval`, ε 1.37e-12, is `Budget(Pairs)` at 65,527 splits off, and `Embedded` in 7 on. So that re-pinned case asks what it should.

## Findings

**MINOR 1. The comment at the new arm gives the wrong condition** (sure, inspection). `crates/topo/src/injective.rs:27963-27964` says the new edge is used "where the two are no one circle". The code never asks that. Two arcs of one circle also get here whenever each side lists one arc, because `seam_of` wants both sides to list both. The same slip is in the heading "Two shared edges that are not one curve" (27868). The function's first sentence (27794), "one shared edge, or two that are arcs of one circle", is now incomplete.

**MINOR 2. The sector row's doc overstates what goes red** (likely, by the PR's own numbers). The doc of `a_narrow_sector_of_a_thin_rod_…` in `crates/sweep/tests/self_intersection_proves_injectivity.rs` says `Budget(Pairs)` "at `1e-4` and under" without the graph. The PR's table and the closed tracker row both have the *turned* 20° sector at 1e-4 `Embedded` in 53,994 splits with it off. Only the mirrored one refuses.

**NOTE 3. The soundness paragraph is stated as exact** (likely, inspection). Lines 27872-27878 say common points lie "on the edge the graph lists", and that one sign "would not be decided" if both rectangles held the other edge. Both are true up to the ε concession beside the listed edge, which the paragraph never mentions. A reader checking a body near ε in size needs that.

**NOTE 4. The re-pinned sector row puts no cost bound on posed bodies** (sure, inspection). It asks splits under 100 only when `!posed`. The gain it now records for turned rods (53,994 to 8) could be lost at 1e-4 turned with the row still green. The mirrored case would still catch a full loss.

**NOTE 5. One closure is only partly pinned** (sure, inspection). `a-thin-rod-a-hundred-units-out-…` closes on a one-off measurement, and says that which main change fixed it was not found. The sweep row pins only the 100° sector at 1e-6. The whole rod and the 170° sector at 1e-6, both refused in its table, have no row in that pose that I found.

**NOTE 6. The class is wider than thin tubes, and part of it stays dear** (run). A crescent ring (bulges 0.5 and −0.45, half-chord 0.1) shares two rims and costs 18,067 to 19,969 splits, on and off alike. That is no regression. I did not trace why the graph does not help, or look for a tracker row.

## Ratings

- **Idiom and structure: 4/5.** A small total function, one `or_else`, and the certificate untouched.
- **Test quality: 4/5.** The reader row has a real crossing (the cone), asks both orders and kills all three mutants. Posed rods lack a cost bound.
- **Honesty of docs and comments: 4/5.** The numbers I repeated agree, and "not run" is stated. MINOR 1 and 2 are the slips.

## Style

- **Q1 (likely).** `one_side_edge`'s closure is the third copy in this area of "the single key of `edges`, else `None`". The other two are `along` and `past` in `graph_pieces` (from 27965). **The one that matters most here.**
- **Q2 (likely).** The new doc paragraph on `graphs_of` is about 17 lines for one `or_else`. That comment block now runs about 95 lines before the function.
- **Q2 (sure).** In the reader row's doc (about 65661), "the graph is offered and parts nothing, so not where both rectangles reach the bottom" is hard to parse.
- **Q4 (sure).** MINOR 1 is of this kind. The separator list on `departure` is still true, and the README names no graph, so nothing there went stale.
- **Q6 (sure).** The turned torus that refuses is filed and pinned. `work.py lint` passes.
- **Q7 (unsure).** The precedence `along`, `seam`, `one_side_edge` reads as if order mattered. The three are exclusive, and nothing says so.
- **Q3, Q5, Q8** exercised, nothing further.

## Not checked

- The repo's own sweep rows as written. I ran equivalents: no mirrored pose, no turned rod or torus of 1.37e-9, and no `Interval` torus.
- With the change off: the 1e-4 inner/outer torus and anything after 1e-3, since that run hit my time limit. The lens runs stopped, on and off, before half-chord 1e-2.
- Spline shared edges, chart faces against planes, tapers, tangent edges, and edges that cross or meet at a vertex: by argument only.
- The PR's 152-body table, its third-party measurements and its suite counts.
- A merge with today's main.

