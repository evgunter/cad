## For Ev

**1. Met.** We now hold one final state.
- **The rule for which widths count:** a width holds N up only where a wider piece gives a wrong mesh, or a refusal the lane cannot cure. A fold that the lane cures by adding a point is a first guess being corrected, as `[mesh.sizing]` treats a step.
- **The width that binds:** a walked cylinder face (`trimmed::walk_face`) needs each piece under a quarter turn. That lane refuses at the first fold and has no cure.
- **The expected value:** N = 5, and it does not move when the boundary clearance does. This is likely, pending the traces.

Their stated split ("6, then 7" against 5) was written against my round-1 reply. I withdrew 6 in round 2, so nothing remains for you to rule on between us. What remains for you is the two questions both reports already pose: (a) does a coarse mesh owe anyone a look (we both say no), and (b) the rule for which widths count (we both say yes to the cure-based rule).

**2. I would sign the other reply's README line as it stands, in preference to mine.** It names a walked *cylinder* face. Mine said "the walked lane's quarter turn", which overreaches: a walked cone can fold at other angles for some radii, so the cone is a class of faces, not a width. I also agree with their choice to put the quarter turn in `walk_face`'s doc rather than add a bullet to `[mesh.winding]`.

One precision, not an objection. The fold comes at a corner a quarter turn from the midpoint of the opposite side. "From a short side" says the same thing only because that side is short, which is the worst case the sentence means.

## For the orchestrator

**3. One reading in the other reply is slightly too strong. It does not change the value.** It says the cylinder chart arm lays no rows, so no cylinder triangle reaches "1 + `BOUNDARY_CLEARANCE` pieces". `chart_table::AnalyticRow::lattice_rows` does lay one row on a strip whose boundary lies on one meridian (`one_meridian`, the floor of one row). So a cylinder face can have lattice nodes there.

That one row does not revive 6: a triangle beside it is in the chart arm, which cures folds (`TrimmedFace::attempt`, `inside_point`, `MAX_FOLD_ROUNDS`). I found nothing else in their reply wrong by reading. `chart_table`'s "The cylinder: none" text, `inside_point`, `attempt` and `walk_face` all exist and say what they claim.

Their trace order stands. The first trace should name the function that raises the natural `FoldedTriangle` on the bored ball at N = 4: `walk_face` or `join::held`.

