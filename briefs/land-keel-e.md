# Brief: land E, a shared vertex on its surfaces within ε (P1, cost M)

Ratified by Ev on PR 9439 (2026-12-16): "yes, good catch!". The DESIGN.md clause is in the lower-orders paragraph of "A side, and the order it is read at" (the "Order zero is among the lower orders" sentence). Read it on main once PR 9439 merges, or at origin/embedchart/ev-vertex-on-carrier until then.

Design notes (read both in full first): `git show origin/embedchart/design-keel-1:notes/design-keel-1.md` and `git show origin/embedchart/design-keel-2:notes/design-keel-2.md`. Both designers converged on E.

Rows:
- Ours: work/embedchart/a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces.md (P1, design: true; clear design: true on landing).
- EMBEDSMOOTH's: work/embedsmooth/the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier.md. E is expected to close it. Do not edit files under work/embedsmooth/; say in the PR body and in your report whether it closes, with evidence, and I will tell EMBEDSMOOTH.

Branch: embedchart/keel-e, from current origin/main.

## What E is
- In sign_on's Zero::Point arm, for all three callers that read a vertex (see the notes for the list): V lies on a carrier where ψ at p.corner (the corner as the proof presents it), over |∇ψ|, is decided zero at the band (ε). Not V's stored point, and not a rounding-width test.
- That retires `on_both_carriers` (PR 9408) and its few_ulps width bound, and folds in the conic-end concession the notes name.
- Coordination: lane embedchart/census-pin-injective is adding `w.is_certified()` to on_both_carriers right now, as an interim. If that lands first, merge main and retire it all the same. Whatever replaces it must ask is_certified (or decide through a reader that does), so the endpoint census in crates/geom-core/tests/certified_endpoint_census.rs stays green; re-pin injective.rs's row at what you leave, with its roster note.

## Rows to move and add
- The 3 sweep bodies (near_tangent_pierce_poses) that PR 9408 pins as refused now certify Embedded: flip the pin.
- The keel's turned pose (`a_fate_corner_inside_an_edge_of_its_faces_division_builds` turned about z) now certifies in every pose.
- Add, per the notes: far rows at ±1.5e-9 and ±3e-9 (past ε: refuse); the in-plane offset row (the corner presented off V's stored point); and the sliver negative at ε/2 (a true crossing within the concession's reach is conceded only as the clause bounds it, and one past it is read and refused).
- The two union-flush witnesses on the gate must still build.

## Measure
- Census door (TMP_GATE) on the sweep, the witnesses, and the fat bar (253/12 must not regress), with no Crosses anywhere. Before and after.
- Mutants: the band replaced by a rounding width (keel and the sweep go red); ψ read at V's stored point instead of p.corner (the in-plane offset row goes red); |∇ψ| dropped; is_certified dropped.
- topo lib under the ci profile; clippy and fmt clean; `python3 scripts/work.py lint` ok.

## Docs
Code docs at the arm state the reading in the present tense, citing the DESIGN clause. Remove the "bare-rounding: re-pose" marker the old site carried, if the gate's marker list allows it (check how markers are retired).

Open the PR, wait for gate ok, and report to @parent: the head sha, the before/after door counts, and the mutant table. Do not merge.
