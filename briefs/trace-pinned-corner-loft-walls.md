# Trace then fix: a pinned-corner loft's walls read as crossing at distance 0 (P1)

Row: `work/embedchart/a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero.md`. Read it whole.
Discipline: `briefs/trace-then-fix-common.md`. Trace before you fix, and report Step 1 before Step 2.

## Step 1 — trace (report it, then go on unless it shows a design fork)

- Start on main as it stands. It now includes PR 8667 (the reflex unshared-clip zero) and PR 8681 (the torus notch).
- Re-run the 11 tests the row lists, and say which still fail and how.
- Take the cheapest, `trimmed::collapsed_rows::every_collapsed_side_the_loft_builds_meshes_at_a_fine_chordal` (0.23 s), and trace the `Crosses` to the pair, the cell and the arm that returns it.
- The row's guess: the two walls share the collapsed side's vertex but no edge there, and the meeting along the strut is measured as distance. Confirm or refute it.
- Questions to answer:
  - Is the `Crosses` a false certificate of crossing, which is a soundness question: is it the distance-0 read itself, or a shared point not excluded? Or is it a correct reading of a geometry the gate should see as shared?
  - Which presentation or arm should read a collapsed side's vertex shared by two walls, and whose ground is it: EMBEDCHART, EMBEDCORNER, or EMBED's departure?
- Name any existing concession or ruling that bears on it. Standing rulings: no new concessions without Ev, and the touch is one-way.

## Step 2 — fix (only inside EMBEDCHART's ground; otherwise file it to the owner's slate and stop)

- Make the reading that turns these tests, with no new concession.
- Pin it with a fast unit row that goes red without the fix.
- Run the mutants the discipline asks for, the census door if you touch a certification path, and the tour walk.
- Run the endpoint census too (`certified_endpoint_census`). It is in the slow set, so per-PR CI does not run it, and main is currently red on it (being fixed on `embedchart/endpoint-census-injective`). Note what your change adds to injective.rs's count, and argue each new read.

Branch `embedchart/pinned-corner-loft-walls`. Open a PR with the row set to `review`. Do not merge. Report via send_message to "@parent".
