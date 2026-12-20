# Fix pass: PR 9647, the lap fix (`embed/section-edge-point`, reviewed head `44f4ac769d`)

Two independent full reviews, both NOT-MERGEABLE-AS-IS on one MAJOR. The deck-row half (the PR's subject) held under every probe both built. What follows is the adjudicated union. Discipline: `docs/prompts/implementer-discipline.md`. Push to `embed/section-edge-point`. This is a fix pass, not a new unit. When it is done, merge the new head into your stacked branch `embed/section-edge-graph-at-join` before going on there.

The reviewers' probes are on two probe branches. Each review names its probes and re-run recipes, quoted below. Take a probe into the suite as an ordinary row where an item says so.
- `embed/lap-fix-review-0cc253` @ f83749e018: `crates/topo/src/lap_review_probes.rs`, `crates/topo/src/lap_review_through.rs`, and the ring probe in `crates/sweep/tests/germ_sphere_torus_placements.rs`.
- `embed/lap-fix-review-d402ae` @ ae993f3622: probes plus a runtime mutant switch and a lap-read recorder.

## Correctness

1. **M1 (both reviewers, demonstrated): one home for a lap's width.** For a closed conic read through its join or a lens, `through_of` cuts the pieces over `(t0 − half, t0 + half)`, 1 + 1/32 turns, so `Pieces::width` ≠ the chart's span. `lapped`'s closed-form arm moves a member by `n·(s1 − s0)` of the chart's span, while `params` moves it by `n·p.width`. Base read both at `t + n·width`. Measured:
   - 161 of 18,943 accepted runs turn back inside their parameters, all on the through span, against 0 on base;
   - committed slow rows (`a_sliver_whose_wall_closes_a_lens_at_one_vertex`, `a_curved_rim_folded_on_itself_refuses_never_certified`) make 8,026 such reads, 684 with a different `advance` and 228 with the opposite sign, and no verdict changed.

   The fix: a member's place a lap on has ONE spelling that `params`, `lapped` and every reader derive from, so the two cannot disagree on any span. The closed-form arm needed no change for the sliver (a closed form evaluates anywhere), so take it back to the pieces' width unless you find a reason it is wrong there. Say which in the body. Take both reviewers' M1 probes in as rows: the member read where `params` places it (unit circle, vertex angles, both columns, laps on), and the run read as one graph being monotone over its parameters (the through span and the edge's own span). Each must be red on `44f4ac769d` and green after.
2. **Run-level pins.** Each mutant below survives the fast sets now; each needs a row that goes red:
   - (a) `Ends::of` as `k + n·wind`: take the probe `probe_a_second_lap_crossing_the_first_is_two_runs`, a run grown back through a join of wind 1.
   - (b) `lapped` ignoring n: reddens only row (a) today. Add a run-level row that reads a moved image, with a deck that is non-zero on the other axis.
   - (c) `params` to nearest: survives everything. Make (d) below's statement true and pin it, or say why it cannot be pinned.

   Cover what the rows don't today: `prev` as well as `next`; |n| > 1; a negative deck and a two-channel deck; the closed-form arm; `Ends::of` after a backward grow; and a `Projected` net and a `Fitted` net read a lap on (only hand-made `General` nets are read now). Report the mutant table again, adding these three and the author's (d).
3. **`params`' enclosure (doc against code).** It rounds about the float `t1 − t0` and rounds twice, so it is not an outward enclosure of a member's range: member 63 a lap back on span (0.1, 0.4333…) ends at 0.09999999999999998 < s0. Its readers read only `first.lo`/`last.hi`, and both reviewers find no unsound use. Either make it what its doc says (outward, from `at(t1) − at(t0)`, rounded once) or make the doc say what it is. Prefer the first if it is cheap, because item 1's one spelling may give it for free.
4. **The sliver downstream of `narrowed` (one reviewer, demonstrated at the reader).** On the ring's span, run [62, 63, 0@1] over columns that start at the join's u: `narrowed` returns `ta = s1 − 1 ulp`, `reduced((ta, tb))` is a one-ulp part of the lap before plus the next lap, and its rate is [−16, 48], undecided. With [63, 0@1], `ta = s1` exactly and the rate is [6, 6]. That `(ta, tb)` becomes `Graph.t`, `Curved.t` and `Params.t`. Trace whether any `Curved` reader takes a rate over it, and fix it in this PR if it is this change's reach (a run starting at a join should narrow to the join exactly). Otherwise file a row, with the trace.
5. **The root, filed.** geom-brep `pcurve_cache/rate.rs`'s `net2_rate_box` over a one-ulp stretch is wider than over its superset. This PR stops one caller from making such a stretch; item 4 may be a second. File a row on geom-brep's owner (`work.py territory --files -`) naming both callers. Choose the band by `work/README.md`: P3 if nothing reaches a verdict, higher if item 4 shows one.
6. **A body through the NURBS lap is unscheduled.** No committed body reads a deck-row lap member, and the ring is a scratch probe. Schedule it on your stacked unit, `embed/section-edge-graph-at-join`: its body row (the ring, or a smaller closed spline section) must read a deck-row lap member. Say in this PR's body that it lands there. If the stacked unit cannot carry it, file a row.

## Records and docs

7. **The stuck-pair row is stale against its own PR.** It still names the ring as the repair and says to re-ask once it lands. It has landed here, and the three unions were re-asked, unchanged. Update it: what was re-asked, the result, and what repairs it now. Its "a means defect, not a design fork" rests on a premise it marks not measured (the corners are straight angles). Measure the premise, or drop the classification.
8. **The ring row.**
   - Rewrite its three dated sections ("Traced", "Why no cell…", "After the exact lap") into one present-tense account. Today the second reads as the refusal's cause, and the third shows the refusal outlived it.
   - "Unbounded by construction": the measured box is [−10.9, 19.9]. Say "wide", with the number.
   - Cite by name, not by `≈` line numbers from two different trees.
9. **Docs that carry the argument.**
   - `lapped`: state the invariant (for a row read across its join, t lies in the base span; a lap's width; why the result is `reduced`'s reading without the neighbour slivers; why dropping them is sound at a kink).
   - `Run`: it says no reading of a member re-enters a lap by a rounding, and `params` still does for positions. Make it true or make it say what holds.
   - `reaches_end`: drop "no parameter offset" and "the offset test". Correct "the edges read through a vertex, which are never closed ([`through_of`])": `through_of` does read a closed edge through its join. Its `laps == 0` arm is dead where it is called; remove it, or say in one line why it stays.
   - (c2): it claims "a cell there is never presented as one graph past the join", which is a statement about `graph_read`, while the row calls `monotone_run` on a hand-built run and restates the sign loop. It went red under no mutant. Make it test what it says, through the real reader, or narrow its claim.
   - Row (a): it pins the shape of `lapped`'s return (`parts.len() == 1`, "the part is the first piece") and reads a premise (`params(&on).lo()`) that no production reader reads. Pin the contract (the image and the rate hold the lifted curve; the rate is `reduced`'s or tighter) so a correct rewrite stays green.

## Style (one pass)

10. Do each of these, or say why not:
    - `on_lap`/`rate_lap` copy `raw`/`derivative` (the same `chart_box` closure and both frame matches). Make `on(t)` `on_lap(t, 0)` and keep one pair.
    - The free `advance(p, t)` beside `Pieces::advance(member)`: retire the free one if its remaining callers can move, and fix the docs at `advance`'s three citing sites, which link the free one for code that now calls the method.
    - `closed_row` is a third net builder in the file's tests. Use the existing `general` builder with a span. It also hands back the f64 net, which the rows can check against.
    - `SPAN` is a constant measured from the ring's edge 10v1 that nothing re-takes. Derive it from the fixture, or say why not at the definition.
    - Two new `#[allow(clippy::cast_precision_loss)]` with no reason: use `#[expect(…, reason = "…")]`, as the file's newer sites do.
    - `ChartCurve::over` (a fifth `fn over` in the file): rename if a better name is obvious; otherwise leave it.
    - **Class sweep:** where else a lap or a period is formed from two different widths: `lens_runs`, `present_wall`'s continuation, `edge_piece`'s "moved by the whole turns", and any other site your own shape-grep finds. Put the hit list and each hit's disposition in the PR body.
11. **Two slow rows red at head and under the base emulation:** `review_cleave_nurbs_lane` ×2 ("the unminted M7-8 cube is not a finished body"). Check them on a clean `origin/main`. If they are red there, tell me with the failure text: it is main's, not this PR's. If green on main and red on your head, it is this PR's: fix it.

## Report

Back to the orchestrator, in 150 lines or fewer:
- the head sha;
- each item → what you did;
- the mutant table;
- the M1 rows red on `44f4ac769d` and green at head;
- the class-sweep hit list;
- rows filed;
- the fast-set and diff-row verification;
- anything that did not go as written.

Then merge the head into `embed/section-edge-graph-at-join` and carry on there.
