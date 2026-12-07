# PR 8617 (the fold read): adjudicated fix list

From the TESSLANE orchestrator to the fold-read implementer lane. The review of `c8d0b607be4` came back APPROVE-WITH-FIXES, no MAJOR: one read, nothing that meshed refuses (1,929 probe rows through the public doors), no folded triangle shipped, and the flat-foot read is shown to have SHIPPED triangles facing away at a corner on needle funnels (to −0.46 normalized), which the head cures. The fixes below are one change to the read at a tie, one home for a fact, rows, and text. Everything is TAKEN unless it says otherwise. `docs/prompts/implementer-discipline.md` binds as before; same rules on pushing, polling the gate in the foreground, and the report.

## 1. The tie is read by rule, not by rounding (MINOR, demonstrated) — RULED

The reviewer traced `a_pole_triangle_through_the_axis_is_a_fold_the_cure_meshes` at the shipped budgets: on the ball at x = 1.4 the through-the-axis pole triangle has dots exactly 0 (a fold); the SAME triangle on the ball at the origin has corners at x = −3.58e-17 / +1.19e-17 and dots +6.2e-16 at all three corners, and passes the read, at both poles. So "zero is a fold, now by rule" was true of the translated ball only, and the 1656 pin rests on cos(π/2)'s rounding. With "dot ≤ 1e-12·|n|" the pin moves to 1660.

Ruling (the orchestrator's, unilateral, logged): **a triangle is folded at a corner where its normal's dot with the face's outward unit normal does not exceed the rounding of the normal itself**: `n · N ≤ cert::rounding_allowance(cert::coordinate_scale(tri)) × (the triangle's longest side)`, the very bound `validate::resolved_normal` holds `|n|` to. That is `[mesh.winding]`'s own sentence applied to this read (a winding that "would not flip if each coordinate moved by its evaluation rounding"): moving each corner by its rounding moves `n` by about that bound, so a dot inside it is a winding against the face that rounding decides. One home: `resolved_normal` and `folded` take the bound from one function, not two spellings; no new constant, no ε, no δ. `N` is the unit normal `implicit_outward_normal` returns; if it is not unit there, say so and normalise in the one place.

Conditions, as before: the whole mesh suite with its slow set and sweep's meshing modules under it, per triangle, what moves against `c8d0b607be4`; **any body that meshes on `c8d0b607be4` and refuses under the allowance comes to me before you push**; the count of triangles the allowance flags that strict zero did not, with their dots and bounds (I expect only ties; anything with a dot visibly above rounding is a finding).

Rows: the tie row reads the tie as a fold on BOTH balls (origin and x = 1.4), asserted on the read itself with the dots and the bound in the message. And S5: drop the pinned 1656. The row's subject is the refusal with no fold budget and the cure at the shipped budgets, so assert those and what the cure owes: the final mesh is closed (`check_mesh`), holds no triangle with a corner dot inside the bound, and no triangle through the axis. A count that moves with the correction's schedule is not this row's contract.

`a_face_takes_both_cures…` and `an_over_delta_first_guess…`: re-measure under the allowance; say what moved.

## 2. Which singular points have no normal has one home (MINOR + S2, S4)

"A sphere's pole is read" is not behaviour: on a sphere the three corner dots are one number (the plane's signed distance from the centre), so skipping the pole survives every row. And `validate::folded` decides which flagged corners lack a normal with its own `matches!(Cone | Spindle)`, a per-kind table outside `chart_table`, which owns the singular rows; the row's `no_normal` closure copies the same match.

Fix: `chart_table` says, per singular row, whether the surface has a normal there (beside what `AnalyticRow::is_singular` / `singular_points` already say); the callers hand `folded` the corners that have NO normal (that, and not "singular", is what the flag means: name it so); `folded` matches on no surface kind. The test's expectation comes from geometry (is the gradient zero there), not from a copy of the table. The docs then say what is true: a corner with no normal is not read; a sphere's pole has one, and on a sphere all three corners give one number. Drop "a sphere's pole is read" as a claim of behaviour, from the doc, the item and the PR text.

Not taken here, S3 (the flag is decided by two predicates, trimmed's band and the curved lane's walk `radial > eps` through the join's notes): the second goes with the curved lane in unit 6, whose lane I am telling to check `held`'s source after the retirement.

## 3. Rows

- **A public-door row for the defect** (NOTE): the reviewer reproduced the thin-torus refusal through public booleans: torus 10/0.05 (two-arc revolve) minus `brick(x ∈ (0.196, 50))` at δ 3 is `FoldedTriangle` on main's read and 92 triangles on the head. Add it beside the `Routes::with_trimmed` row (I am asking the reviewer for the construction verbatim; it follows as `briefs/PR-8617-fix-list-addendum.md`).
- **S13**: `a_tube_thinner_than_its_sag_meshes_on_the_chart_lane` asserts counts only. It also asserts the mesh is closed and that no triangle is inside the bound at a corner; and it runs to δ 0.09 (280), the figure the item states and the row stopped short of at 0.18.
- **S6**: `a_fold_reads_at_each_corner…` has only triangles whose corners agree, so "any" and "all" are not told apart there; add a triangle folded at one corner only.
- **S7**: the over-δ row's own-budget check discards its round count, so it stays green if 1.25× ever sizes within δ. Assert the round count (the reviewer measured 1) and fix the label that still says "steps doubled".
- **S1**: `crates/mesh/tests/reach_probes.rs`'s `geometry` / `outward` still judge "winds outward" at the foot of the flat centroid, the retired premise, as the suite's oracle. Move it to the corners (computed its own way if it has the carrier's formulas, so it stays an oracle and not a second call of the code under test). The class: look at `sweep`'s `common::differential::assert_meshed_geometry` and its battery's `outward` for the same premise; fix what a thin tube can reach if it is small, file on the owning slate what is not, and say which.

## 4. Text

- **S8**, stale phrases: `trimmed.rs` near line 1058 ("corners at chart points `uv`": no such parameter); `lib.rs` near 140 and `trimmed.rs` near 6399 ("on its own patch"); `validate::wound_against` ("at a point of its patch"); `join.rs` near 1217 ("across most of its tube": the new side spans 1.73 rad); the item's 0.09 / 280 against the row (fixed by S13).
- **S10**: `validate::folded`'s second paragraph narrates the rejected chart-centroid read. The doc states the invariant: a condition at the vertices that bounds nothing between them, with the sliver as witness. Why the centre was dropped is the PR text's, where it already is.
- **S11**: at the spline arm `false` now means "not read" as well as "not folded". If any caller on main told those apart, restore the distinction in the type; if none did, one sentence at the arm saying a spline face's triangles are not read here and what does hold their winding.
- **S12**: no `Vec` per triangle in `folded`.
- **Claim 6's correction**, in the PR text: the funnel's triangles are edge-on slivers within 9° of square to the surface and past square at one end (−0.019 to −0.154); "plainly faces away" fits −0.154 and overstates −0.019. Say they are folded by the rule and that the worst corner after the cure is +0.29; and add the reviewer's larger fact, that the flat read shipped triangles facing away at a corner (to −0.46) on needle funnels.
- **The PR text's tie paragraph** is rewritten to item 1.

## 5. To file (yours, in this PR)

`python3 scripts/work.py new <name> --kind issue --title "..." --program tesslane`: a torus 10/0.5 minus a corner brick refuses `FoldedTriangle` on the torus face at δ 30 and 3, on main's read and on the head's alike, undiagnosed (construction in the addendum). P3, cost M: a valid body refusing typed at a δ six times its tube radius and more; first step is to measure which triangle and why the cure does not end.

## Report

As before: frozen head after `gate ok`, what moved under the allowance with the counts, each item above done or its state, rows filed, and the PR description revised and ready to paste. Push nothing after the head you name.
