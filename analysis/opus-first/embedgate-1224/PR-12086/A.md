
# Review report, PR 12086

**Verdict: APPROVE-WITH-FIXES.** I found no cell that drops face outside what a joint concedes, and no valid body lost. The fixes are to statements of what is conceded, plus one test case that does not test what it says.


## What was run

- **Clip oracle** (random iso-line polygons, corners in and beside cells, enclosures up to 0.45 ε, moved by up to two turns). It covered 900,000 cells at each of 1e-9, 1.37e-12 and 1e-6, on cylinders of radius 1 and 1000 and on a torus.
  - No face point was dropped outside a joint, and no side was read on an edge over a gap wider than 4 ε. `bounds_at` clipped about 7% of cells.
  - At 1.37e-12 and radius 1000 the base gave 4 such sides, up to 28 ε; the head gave none.
  - The oracle goes red when the cover is forced true and the later convexity check is off (43 to 61 drops in 30,000).
- **`covered` oracle** (split, short, closed, doubled and turned edges): about 400,000 covered sides per setting, 257,000 at the least ε and radius 1000. The most given at one joint was 3.24 ε.
- **The slow bodies that the PR body lists as "still to run"**: the reflex-corner module, both collar rows, the cut rod and the notched rod. All 12 rows pass at 1e-9 and 1.37e-12, on head and base.
- **Larger bodies**: rods and collars of radius 30 and 300, `f64` and `Interval`. Every one that built is Embedded on both sides. At radius 300 and 1.37e-12 the `Interval` ones did not build; radius 900 never built.
- **Other `sweep` modules**: `wedge_end_doors`, the turned sphere's cut rim and the pad on a cut donut gave the same results on both sides, except that the donut's base run at 1.37e-12 was stopped at 9 of 11. `wedge_end_doors` has one red at 1.37e-12, on the base too.
- **Mutants**: all eleven are red at the three ε.

## Findings

**MINOR 1. A joint moved by a turn is measured again only along the side, and not across it.** `injective/joint.rs:69` (`moved`), `:98-107` (`gives_up`). Sure; demonstrated on `covered`.
- `gives_up` accepts a cut that lies in the outward copy of the box (`c.possible`), and nothing measures that copy.
- For a meridian's edge at azimuth 6.2, two turns on, the copy is 7.8 ε wide at radius 1 km and 1.37e-12, and 10.7 ε at radius 1,000 km and 1e-9. `JointEnd::moved` refuses that joint along `u`, yet the side is still covered to the joint's far bound.
- `gives_up` is main's code, so this is no regression. But the body says that the joint is "measured there again as one joint", and the module docs say that the box is no larger than a joint "along both axes".
- I built no certified crossing from it.

**MINOR 2. The run-on to a pole does concede something, and the PR says "nothing".** `injective.rs:11091-11094`, `:11643`, and the body's table. Sure; demonstrated.
- `ends_on_collapse` admits an image that ends within the band of the pole. With an octant's meridian stopped 0.99 ε short, the head says that the side lies on its edge to the window's end; at 1.01 ε the cell splits. The base said `on_edges: false` for every end that was short.
- So the chart does have a place past the edge's end: a strip up to ε long. It lies on the meridian's own line and within ε of the pole's vertex, so I believe it is sound.
- "The chart has no place past the pole" is not the reason. The reason is in `ends_on_collapse`'s docs, and the module's list of concessions does not name the strip.

**MINOR 3. The case "another line behind it" does not test `Behind`.** `cover_end_rows.rs:366-377`. Sure; demonstrated.
- With `Behind` granted to every clip, `a_convex_corners_edges_bound_a_cell_inside_its_joint_together` stays green. By inspection, the strip's own line also clips the cell, which leaves no height, so the cell is refused for that.
- Six older rows do hold `Behind` in general. For a line that `bounds_at` gives, which is the split that the body asks to have read first, this row is the only claimed evidence.

**NOTE 4. "8 ulps" and "9 ulps" are not floats.** Body and closed tracker row. Sure; demonstrated.
- The base certified the strip at every count I tried at azimuth 1 (up to 13 floats), and up to 12 at 6.2, splitting at 13. The slack was `8·EPSILON·max(|x|, 1)`, which is 16 floats just below 1.
- The radii are right for that quantity: 2,252 km, 358 km and 491 m.

**NOTE 5. Cells are lost at a large radius and the least ε, but no body I could build.** Sure for cells.
- At radius 1000 and 1.37e-12, 1.6% of the random cells that the base presented are now split; elsewhere it is about 0.35%, with more gained than lost.
- This is the class that the body names, "a joint two turns away". No tracker row holds it.

**NOTE 6. The body is out of date.** Its "still to run" lines for the slow bodies can be filled in from the results above. `sweep` fast at three ε, the source gates, clippy and the doc gate on this head are still owed.

## The claims, one by one

1. **`covered`**: holds. The run it builds always covers from the low end to each member's high end, so the order of ranges does not matter. Doubled and closed edges were in the oracle.
2. **One joint, once**: holds along the side. Across it, see MINOR 1.
3. **`readings_at`**: holds by inspection. One vertex has one chart place modulo turns except at a pole, where the hull is measured in metres. The fallback to `own` is itself a joint.
4. **Pole**: see MINOR 2. A cone's apex, a spline's collapsed side and a face that reaches the pole twice were read and not run.
5. **`bounds_at`**: I found no point that falls between the three claims. If a face point is behind `d` where `d`'s edge has not begun, it is behind `c` too, and the two `Behind` proofs together rule it out.
6. **Lost bodies**: none found.
7. **Numbers**: see NOTE 4. The mutants are confirmed.
8. **Docs and tracker**: the two lines taken out of `geom-core/README.md` are right. The closed, new and changed rows are consistent with the code, apart from NOTE 4's unit. The module list lacks MINOR 2's strip.

## Ratings

- **Idiom and structure: 4.** The joins are named and read three ways. `Cover` now carries four facts in two parallel arrays, and a string of test-only constructors.
- **Test quality: 4.** Every claimed mutant is red at the three ε, and the crossing row is a true falsifier. MINOR 3 is the gap.
- **Honesty of docs and comments: 3.** The body is unusually open about what was not run, but "nothing" and "measured there again" overstate.

## Style

The first two matter most.

- **`bounds_at`'s conditions are argued as soundness, but the later checks already hold it** (`injective.rs:13021-13041`). Likely. With the half-edge count and the convexity test off, my oracle found no dropped point: the cover, `convex` in `sides_are_the_faces` and `Behind` refuse those cells. What changed was that more cells were lost. A reader cannot tell which conditions are load-bearing. (Q2, Q7)
- **Two guards go untested.** Sure for the rows run. Dropping "every end is one vertex" (`from_a_corner`, `injective.rs:11414`) or `one_end` in `bounds_at` turned no row red in the new file, nor in the older presentation rows that finished within my time limit. (Q3)
- **The run-on is assembled twice.** Sure. `run_on` and the `on_edges` closure (`injective.rs:11644`) each gather `line_ranges` and then loop over collapsed clips calling `run_onto_collapse`. They differ only in whether corners are run on, and prose alone explains the difference. (Q1)
- **`Cover`'s ends are parallel arrays indexed by hand** (`joints()[0]`, `vertices()[1]`), although `End::pick` exists. One value per end, with bound, vertex and joint, would rule out a mismatch. Likely. (Q7)
- **"No verdict rests on it"** in the new P2 row is a measurement that nothing takes again. Likely. (Q6)
- **An open row still speaks of `inward`** (`work/embedsmooth/the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again.md:69`). It reads as history. Unsure. (Q4)

**Exercised**: Q1, Q2, Q3, Q4, Q6, Q7; Q5 for the `injective` module docs only.

## Not checked

- The torus-corner module, including the lens: it timed out on both sides, with one same red on each.
- The remaining slow `sweep` modules, any body at 1e-6, `sweep` fast, clippy, the source gates and the doc gate.
- Spline walls: the disclosed loss is taken from the PR.
- Discharged-cell counts were compared for the lunes, rods and collars only. The full receipt table was not taken again.
