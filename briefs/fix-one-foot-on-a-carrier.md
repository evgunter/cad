# Fix pass — PR 9203, three feet on a carrier are one foot and one admission (SCALAR)

Two reviews of the frozen head `d4ec31e27` are adjudicated below; every item is the orchestrator's ruling. Read `docs/prompts/implementer-discipline.md` again by path. Never arm waiters or background chains for your own builds or tests; launch anything that outlives a 600 s foreground call `setsid`-detached and poll it in the foreground. The reviewers' rows are on `scalar/review-one-foot-r1` @ `740c9c346` (with an exact Python oracle) and `scalar/review-one-foot-r2` @ `397ede59d`: merge or port them; rows red at the head by design must be green when you are done.

## 0. Bases first

The PR conflicts with main, so no gate has run on it. Merge main, then 9147's head and 9200's head as they stand (both are in their own fix passes; merge again when they move). Correct the body's "the gate runs the rest".

## 1. The f64 foot is posed before it is bracketed (both MAJORs, your own shallow-foot finding, the held end)

Both reviews show, with exact oracles, that `one_foot.rs`'s bracket and its held end at `f64` rest on the rounded sign of `g(a)·g(b)` read at `Band::least()`, posed against nothing: up to 2.0e4–2.6e4 band zeros off at shallow feet, 81 of 100 "proved" brackets with no exact sign change, 14 of 28 `On` readings handing on a reach the exact foot exceeds, 48 of 326 held ends wrong. Both also show a committed row red at ε 1e-12 on an in-box carrier (`curve_face::rows::a_vertex_in_the_band_of_a_thin_ellipse_is_on_it`), because the bracket's floor is two ulps of `1 + |t|`, not the carrier's resolution. One fix answers both.

Apply PR 9147's F1 rule to the foot (`briefs/f1-build-the-composite-places-a-shallow-root.md` on `scalar/briefs`; read it, and 9147's head when its F1 build lands, and share its shapes where the foot's residual allows):
- **Pose first.** The foot's residual is `g(t) = (C(t) − p)·C′(t)`. Its lever is `L ÷ s`, with `L` read from above as in F1 (the carrier's control-hull far distance from the origin, plus `|p|`), and `s` a lower bound over the bracket on `|g′| ÷ |C′|²`. Compare against `SESSION_BOX_EXTENT` in one named place, as F1 does.
- **Steep** (`L ÷ s ≤ box`): the adjacent-float bracket about the candidate, in the parameter's own floats (not ulps of `1 + |t|`). The pose is what makes its end signs sound.
- **Shallow:** the bracket's ends are residual signs decided past the band (an end inside the band moves outward until it decides), on opposite sides; its length is the reach.
- **The held end** is decided by the same posed sign, never the bare rounded one.
- No fallback to an unposed sign anywhere; where nothing decides inside the existing widening budget, the foot is not admitted (a typed refusal) and the reader takes its seed path as an unadmitted value.
- `Interval` is unchanged (both reviews hold it sound).

Expected: the thin-ellipse row green at 1e-12 with no re-baseline (steep; adjacent floats at t ≈ 1.3 give a reach near 4e-13 m). If it is still red, **stop and report** the measured numbers; do not move the row.

Rows: both reviews' exact-oracle rows ported and green (the bracket holds the exact foot; a held end is claimed only where the exact residual points out), including R2's shallow table at (1000, 1000) and R1's in-box ellipse at a 1e-12 band; a mutant that reads the unposed sign goes red in them.

## 2. A stalled search does not admit a farthest point

`rising` (`one_foot.rs:247`) is computed and unused: a bracket closing on a local maximum of the distance is admitted, and a foot can end worse than its seed (R1, parabola, seed 0.51). Refuse a candidate that is not a minimum (the slope's sign), and keep `on_carrier.rs`'s promise that the foot's gap is never worse than its seed's, with a row.

## 3. The guarantees get rows

Both reviews' mutant tables, union: held end without its proof; an unadmitted seed read as admitted (`Held::Seed => Some(0.0)`); the window without `along + reach` (`pair_section.rs:4031`); `foot_along` without reach; `within_span` without `along`; `gap_within_eps_along` forced to `gap_within_eps`; dropping reach from `Foot::on_carrier` (an in-box geom row, not only the out-of-box stress rows). Each goes red in a row. Rows name `curve_carrier_unadmitted`, `curve_foot_held_end`, `section_site_foot_window`, `curve_foot_lift_slope`, and reach `FootRefusal::FlatSlope`. The PR's own in-row "mutant" (`rows.rs:158`, narrowing by a band) is vacuous: replace it with an env-switched mutant of the search.

## 4. Readers and refusals

- `FlatSlope` is typed, then discarded by both generic callers (`on_carrier.rs:761`, `pair_section.rs` `polished`), and a failed admission returns the raw seed rather than the search's iterate. Carry the refusal to where a reader or a counted row sees it.
- `gap_within_eps_along` (`replace_face.rs:4745`) is a third spelling of near/far/straddle and skips `ladder::decided`'s non-finite rule. Route it through the existing funnel (`geom_core::solved::decide_reaching` / `Reach::bands`, or `ladder::decided`).
- `within_span` allows for `along` at the stop end only; make it symmetric, or say in its doc why the start side cannot need it.
- `replace_face`: a root admitted exactly at a domain end is no longer "clamped", and an undecided end becomes `ReanchorInconclusive` where it was collapse or past-end. That moves which refusal comes back: list who matches on those kinds, and keep the move only if every matcher is right under it (say so in the body), else restore it.
- `Foot::seed()` hands an admitted `T` out without its bound (`pose.rs`, `walk.rs` `polished_feet`): return it with its bound or rename it to say it is a seed.
- The reader table in the body misses `sector_face` `spline_normal`, tier3 `decide_at`, `Foot::seed()` consumers, `Foot::least`, `containment.rs:1053`, `edge_join.rs:1018`, step-import. Complete it.

## 5. Structure and prose

- The search-then-admit assembly is written three times (`on_carrier.rs:703`, `pair_section.rs` `polished`, `certify.rs:3155` `seeded_foot`), each with its own `place` / `speed_hi` / `jet` / `base` closures and failure policy. This unit exists to make three solvers one: fold them into one helper, with any per-site difference a parameter.
- `on_carrier.rs`'s module and item docs still describe the removed polish (lines 17–63, 100, 294, 599–601, 660–665; the row name `curve_foot_polish` at `:1049`). Rewrite them to the code.
- Restore the hairpin row's branch pin (`t.lo() > 0.5`), and give its `Interval` half an assertion that can go red on what changed.
- The `reach` → `along` local rename: say in the body why (what the `cover-kind-match` gate counts), or undo it if it only steps around the gate.
- The dual lift is the same dozen lines here and in `curve_face/store.rs:328`: fold if it is a small change; otherwise file a P3 row.

## 6. Rows to file (`python3 scripts/work.py new …`, in `work/scalar/`)

- P2: step-import's `spline_end_param` (`step-import/src/build.rs:1446-1465`) is a fourth stored curve foot outside the door, ordered by a bare `t1 <= t0` (`build.rs:2723`).
- P2: at `Dual<Interval>`, a foot's (and a crossing's) tangent encloses each member's `−g_p/g′` at the one stored number, not the derivative of each member's own root, which is what DUAL-DESIGN DL1 says `Dual<Interval>` carries. Owed a ruling or a hull evaluation. Cite both `one_foot.rs` and `curve_face/store.rs:188`.
- The two owed items the body lists as deviations ("owed if a reader needs uniqueness"; the readers that "could read it when a carrier this fast reaches them"), each a row with its sites.

## Not taken / no action

- The bounds ripple: keeping the least bound is right; no change.
- `curve_pair/polish.rs:97,101`: a place, owed to its own row.
- `replace_face::spline_corner::a_corner_root_inside_the_carrier_is_admitted_through_the_crossing_door` red at 1e-12: 9200's, red at your base too; the door lane is told.

## Report

Send it to the orchestrator by `send_message` to `@parent`, as its text: per item, what changed and the row that pins it; every row whose answer moved, with whether the new answer is right; the 1e-12 rows; the hosted run on the head. Post the same as a PR comment.
