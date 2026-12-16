# Review brief: PR 9472, graph corner value across a run's junction

The PR is frozen at 0f9794219c (the lane won't push). Read the PR body and all of its comments first. Read the row it closes: work/embedchart/the-graph-separators-corner-value-on-a-run-is-not-shown-across-the-junction.md. For background, read PR 9466 (merged).

Read review-common.md for the general form. Report APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES to @parent. Mark each claim HOLDS, BROKEN or UNTESTED, and say whether you DEMONSTRATED it or checked it BY INSPECTION. Push probes only to embedchart/run-junction-review-<a|b>. Don't comment on the PR, push to its branch or merge it.

## Reviewer A (soundness)
1. The hull argument (body item 3). Is `γ` really one of the two graphs on each side of some s* between s(from) and s(onto), over both a gap and an overlap? Does each side's mean-value reading hold through its own root, with extension slopes in `slope`? Does the hull then enclose ψ at every corner, wherever s* lies? Try to build a counterexample, for instance a corner whose box straddles both roots, or s(from) and s(onto) in the opposite order to `onward`.
2. Deciding the side. "Decided on the edge's side of BOTH roots" is read by sign at SELF_INTERSECTION_GRAPH. Check the direction convention against `onward`, and check that an undecided value falls to the hull.
3. Junction construction (graph_pieces, graph_run/RunReach). Is `from` the edge's carrier point at V held to the piece? Is `onto` the next edge's carrier at its end parameter, held to the parameters the running face reaches? Is `onward` right? Is RunReach::slope the same slope as before, so there is no behavior change elsewhere?
4. The body's claim that "refuse as stated is unsound over an overlap": check it.
5. Re-run the mutant table, and add any mutant you think it is missing. In particular: drop `onto` and hull with `from` only; and drop the hold/clamp on `onto`.
6. The |∇ψ| division, and whether the root reading's gradient bound is still valid when it is read off `onto`.

## Reviewer B (contract)
1. Docs: present tense, true, with no leftover run-case concession. Check rg across injective.rs and docs/predicate-dimension-audit.md (SELF_INTERSECTION_GRAPH row).
2. Census: certified_endpoint_census passes, and the pin and roster note match any new .lo/.hi reads.
3. Measurements: the topo lib door is unchanged ask by ask. Spot-check that it reproduces. Is the claim "the sweep never reaches the junction" backed by the stamp? Do the excluded slow rows matter?
4. Rows: check that each leg of the witness and the presentation row means what it says. Do the arithmetic for the 0.45ε presentation and the "presents at 0.9ε, not 1.1ε" claim.
5. Tracker: the row is closed correctly (status, closed, pr, branch), the log line is present, STATUS.md is untouched, and work.py lint passes.
6. Topo lib passes at the head; clippy and fmt are clean.
7. Reading: is there one reading of "ψ at a corner" now, or has Junction spread a second dispatch?
