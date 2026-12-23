# Review b — PR 9771 (second, full review), frozen head 6fd14e1f0, base 42a7c0d18

Rows and probes: branch `scalar/review-recorded-end-b` (frozen head + 3 commits, head `3fc461e68`; file `crates/geom-brep/src/curve_face/composite/review_b_rows.rs`, plus test-only arm markers in `walk.rs`, no behaviour change).

## Verdict

**NOT-MERGEABLE-AS-IS.** The headline claim ("the arc holds the model's crossing") is falsified in the arm review 1's fix added (finding 1, f64), and the filed-not-fixed row does not record that one of its two arms answers with an arc six orders short at Interval (finding 2). Everything else I tested holds, and the PR is a large net gain over base (base lost 1,107 roots and was short on 2,019 more in the same f64 census; head 0). Fixing or refusing in finding 1's case, and completing the filing for finding 2, would make this APPROVE-WITH-FIXES.

## Findings

1. **MAJOR · DEMONSTRATED — `walk::outward`'s monotone bracket is short of the exact crossing on a flat end (f64, ε=1e-12).** `walk.rs:1461–1468` (`return Some(reach * speed)`). Fixture: flattening edge `power` p=5 on a 1 km cylinder, top=1e6, flipped, c=0.75: the walk answers `End` via `[outward:monotone, past:on]` with arc 37.86 mm; the exact root lies 50.90 mm past the end. 22 of 652 end meetings in that hunt are short (all p=5, top=1e6, ε=1e-12; c=0.5 gives ≈39–40.6 mm vs 48.1 mm). At the recorded stop the f64 residual is 0.81ε and the exact form has no sign change between the stop and the exact root (400 samples), so the f64 bracket stops at a rounding sign change, not the model's. By inspection: the inward run carries K·ε headroom, the outward bracket carries none for the form's rounding (~0.1ε at 1 km), and a flat end amplifies it. Base **refuses** this case, so the PR turns a refusal into a meeting with a short arc. Row (red at head): `an_end_meetings_arc_holds_the_exact_crossing_past_a_flat_end_a_kilometre_out`. Not shown through a topo reader (`landings`); the kernel-level arc is what is short.
2. **MAJOR against the claim, pre-existing · DEMONSTRATED — the unproved-sign arm still answers with `past_the_end_reach`, short at Interval.** `walk.rs:1361` (and the same call at `:1280`). Flattening edge on the 1 km cylinder, p=3, top=1e2, c=0.003, flipped, Interval, ε=1e-9: arc 1.0e-8 m, exact root 2.19e-2 m past the end (4 such in 5,346 walks; also one on the straight family: torus sin=1e-2, len=0.05, start, off=−0.99: 1.07e-8 vs 9.9e-8). Same at base. The filed row `two-composite-end-arms-decide-on-by-a-length-along-the-crossing.md` describes the two arms' ON decision but not that their arc is short of the crossing, so adjudicated finding 4's filing is accurate but **incomplete**. Row (red at head and base): `at_interval_an_end_meetings_arc_holds_the_exact_crossing_past_a_flat_end`.
3. **MINOR · DEMONSTRATED — "an end decided off the surface is no meeting" is unpinned.** Mutant: `past_the_end`'s off arm (`walk.rs:~1419`) and settle's `(Ok(_), true) => {}` (`:1690`) answer a meeting instead. Green on the PR's rows, on 373 geom-brep tests and on 313 topo tests. Row that reds it (green at head): `an_end_decided_off_the_surface_is_no_meeting`.
4. **MINOR · DEMONSTRATED — `outward`'s weight-positivity guard is unpinned.** Dropping `positive(&beyond.carrier[3])` (`walk.rs:1449`) stays green on 373 geom-brep tests; no fixture has a rational carrier whose continuation's weight changes sign.
5. **NOTE · DEMONSTRATED — the re-pinned topo mode does not distinguish the change.** `a_crossing_bands_inside_a_refused_start_is_read_or_refused_never_dropped` (`classify.rs:1482`, `past >= 3`) is green with head's tests on base's kernel.
6. **NOTE · DEMONSTRATED — "No row reaches it" is stale for the BRACKET_SIDE arm.** `walk.rs:1273`: the census reaches it 189 times at f64 (e.g. plane, sin=1e-1, len=0.002, start, off=0, k=1, ε=1e-9); always `End`, none short there.
7. **NOTE · BY-INSPECTION — `outward` bounds the end piece's own continuation**, not the carrier's next piece when the end sits at a knot; the knot census (1,380 ends, 3 scalars) found nothing short.
8. **NOTE — the brief's "`Bracket::End`'s remaining `None`" does not exist at the frozen head**: the Option is a zero arc / `(t,t)` run in `Proposal::stated_at` (`cross.rs:608`, tests only) and in the touch's `Along::whole`.

## Adjudicated findings — fixes confirmed?

1. (`past_the_end` fallback short; fix `outward`) — **Not sound at every scalar**: finding 1 (f64, ε=1e-12). Sound in every other census cell (below). Refusal where nothing brackets stands (mutant "None→zero" red).
2. (that arm unpinned) — confirmed pinned: mutants dropping the outward term, the run term, the whole-piece term, the monotone term and the sign check are each red.
3. (`departure` read the end at a point) — confirmed; mutant red (`a_departure_from_an_end_read_on_is_read_past_its_run`).
4. (two arms filed, not fixed) — filing incomplete (finding 2).
5. (module doc) — confirmed, except `past_the_end_reach`'s own doc (Style 2).
6. (arc terms pinned; zero arm's outward term removed) — confirmed. The removal: 2,059 + 12 zero-arm meetings in the f64 censuses, none short; mutant dropping the zero arm's run is red.
7. (zero-speed end) — held by inspection only: `past_the_end_reach` is called only at `:1280`/`:1361`; my doubled-control-point probe refuses as `Touch` before any end arm, so no row drove it.
8, 9. (wording, style) — confirmed, bar the Style items below.

## Claims

1. **Arc holds the model's crossing — FALSIFIED** (findings 1, 2). Evidence that it holds elsewhere, exact-rational oracle, arc ≥ distance to nearest exact root: straight f64 18,000 walks / 6,935 ends / 0 bad; straight Interval+dual 3,600 / 1,022 / 1 bad (finding 2); knot family ×3 scalars 8,208 / 1,380 / 0; flattening-on-ground ×3 scalars 3,888 / 1,152 / 0; flattening at 1 km ×3 scalars 5,346 / 1,116 / 4 bad (finding 2); f64 hunt at ε 2e-13 and 1e-12 21,168 / 652 / 22 bad (finding 1). No lost root at head anywhere.
2. **"ON" is the model's reading — held** (by inspection: both changed arms decide ON with `spline_composite_root_on`; the continuation only chooses answer vs Tangency refusal). Not held for the two filed arms, as the body says.
3. **Nothing changed for a gap end — held.** Base-vs-head differential over the same probe: 847 (knot) + 3,013 (straight f64) + 477 (Interval/dual) + 1,152 (flattening) answers moved, every one ON→ON (window refusal → `End`); no gap or off end moved. Gap-end mutants red.
4. **Every reader decides over the arc or refuses — held with a caveat.** `Place::reach` carries the arc to leg/section readers (mutant zeroing it: green on geom-brep, red on 4 topo `ruled_region_rows`); `departure` reads `end_run`. Settle's crease check, `place_past` and the storing door read the end at a point, as at base and as joined ends do.
5. **What moved is what the body says — held.** Head's tests on base's kernel, topo (1,411 tests) at default ε and 1e-12: exactly 3 red, all named in the body. Sweep (3,060 ci-profile tests) on base's kernel: green at default ε and 1e-12; the census row `a_shallow_walls_rim…` (slow set) is red on base with `Escalated … 1.005e-9` and green at head at default ε, 1e-12 and 2e-13. Tour at head, default ε: 103/103. Tour at 1e-12: not settled (below).
6. **Rows can go red — held except findings 3 and 4.** 14 of 16 mutants red, including the author's point mutant and the existing `COMPOSITE_END_WINDOW_MUTANT` switch (5 rows each).
7. **Riding row's reading — held (likely).** `departure` and `landings`' gate ask different questions; neither holds a vertex record.
8. **The sweep's blind spot — held.** `Span::place_root`'s chord is C5's ratified end rule and 9733's follow-on reads each end once; not an unfiled defect. The body cites no row id for it.
9. **Deviations — held** (below).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8; Q7 in part.

1. Q1 · sure — `ground()` now stands in three row files, and topo's flattening row re-derives `bezier`/`power` inline beside `flattening_end_rows.rs:16–36`.
2. Q4/Q5 · sure — `past_the_end_reach`'s doc (`walk.rs:1214–1219`) still states the premise review 1 falsified, and the function still feeds two arms.
3. Q2 · sure — "No row reaches it" at `walk.rs:1273` is contradicted by a reachable case (finding 6); `:1284`, `:1356` say the same of arms I did not reach.
4. Q4 · likely — `ruled_region_rows.rs:1705` and `:1735` describe the reach as "the continuation's chord bound" / "within that of the end", which no longer matches what `outward` computes.
5. Q4 · likely — `cross.rs:283` "no other candidate stands along it" sits beside a `run` the meeting now stands for.
6. Q3 · sure — the re-pinned `past >= 3` mode is green at base (finding 5).
7. Q6 · likely — mutants are temporary edits while the same file has a compile-time mutant switch; the pins table lives only in the PR body though each row's doc says "Red where…".
8. Q7 · unsure — the zero-arc / `(t,t)` value in `stated_at` reads as a sentinel for "no arc".
9. `Meeting::End`'s arc vs `Bracket::End`: one value, passed through unchanged; no second rule found (Q8, sure).

## What I executed

- PR rows at head: geom-brep `end_window_rows` + `flattening_end_rows` 10/10; topo `end_window_rows | ruled_region_rows` 41/41 at default ε, 1e-12, 2e-13; sweep census row at the three ε.
- Exact-oracle censuses and base-vs-head differentials listed under Claims 1 and 3 (f64, Interval, dual; ε 1e-9, 1e-12, 2e-13).
- Head tests on base kernel: topo 1,411 tests ×2 ε; sweep 3,060 tests ×2 ε; the sweep census row alone.
- 16 mutants over a 71-test geom-brep filter; the two green ones re-run over 373 geom-brep and 313 topo tests.
- Tour at head, default ε: 103/103 (1,476 s).
- Hosted CI on the frozen head: kernel, lint, slow set, closure green; corrupt input and mesh budget were still running when I last looked; demos, tour-at-1e-12, interval jobs were skipped by the change filter.

**Not executed / not settled:** tour at ε=1e-12 at head (stopped by me after 40 min without a result); tour on the base kernel; the full sweep suite at head locally (hosted kernel job covers default ε); a `landings`-level demonstration of finding 1; any rational-carrier fixture; `[ev]` PR 9733's comments (not read, per the brief).

## Deviations

- Zero arm taken into scope: justified; it is the same decision and its outward term's removal tests clean.
- Point mutant as a temporary edit: acceptable, reproduced (5 rows red); see Style 7.
- Mine: I added test-only arm markers to `walk.rs` on the review branch to attribute census answers to arms; they are no-ops outside tests and the three rows do not depend on them for their verdict.
