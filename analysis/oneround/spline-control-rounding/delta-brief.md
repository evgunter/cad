# Delta read: PR 7652 (`oneround/spline-control-rounding`), the fix pass W1 to W11

You reviewed this unit on `3f6705a424` (APPROVE-WITH-FIXES, one MAJOR, six MINOR; your report at `4c720727b7` on `oneround/spline-control-rounding-review`). Its fix pass is in. Read it on the FROZEN head `2b423481fd7db953f207c22112056946133cfab2` (whatever is pushed later); it holds `origin/main` merged three times, and the PR's body has one section per W item. A short read: the fixes and the one merge that carried code, not the unit again. The same rules hold: your branch `oneround/spline-control-rounding-review`, pushed as you go; never push to the unit's branch; your own `CARGO_TARGET_DIR` outside the checkout; no waiters or background chains, a long job `setsid`-detached and polled in the foreground; no trailer in your commits and no model named anywhere; do not look at any other session; no helper subagent on a model other than your own, and any helper named in your report. At 05:17Z on 2026-12-01 no hosted job had concluded on the frozen head but the change filter (the kernel tests in progress, the rest queued); your own runs are the evidence. One red you will meet is main's and fixed since the head's last merge: `topo` `solid_contain::partial_rows::a_trimmable_cones_generator_rung_is_levered_over_its_balls_run` (fixed on main by PR 7968 at 05:06Z; the head merged main at 04:57Z).

## What you are asked

Section A is how your findings were ruled. Section B is the implementer's report of the pass. Both are claims. For each of W1 to W11: is it carried out on the tree as section B says; did the fix mint a fresh instance of what it closes (`docs/prompts/reviewer-style-lane.md`, the stance's last bullet); does anything you raised remain open. Report a ruling you think wrong as a finding.

Falsify by execution, these above all:

D1. **The merge `d6acec874` carried code in the unit's own ground after your review; read it whole, as code you have not reviewed.** Main factored `spline_incidence`'s cut as `Cut::of` / `Cell::split_at(Fraction)` and added two splice readers (`curve_face/line_patch.rs`, `composite/walk.rs`). The lane's resolution, each a claim: `Control = [Tracked<T>; 4]`, `pub(crate)`; `Cut::of` and `refined` lose main's `track` flag ("`Tracked` charges by witness": is anything main tracked under that flag now uncharged, or anything main left untracked now charged twice); `Fraction::At` holds a `Rounded<f64>` and `Half` / `ThreeEighths` are exact literals where main had charged 3/8 as a ratio (which is right, and does every reader of a `Fraction` charge the blend it makes with it); both new readers read `.value()` and main's `point_rounding` is dropped (what did main's readers charge with it, and who charges it now: a reader that reads values and never a bound is the shape your review's class named); `mutants.rs` `SITES = 57` (main's 59 less the unit's 2: which two, and are they gone or unlisted); the bare-rounding pins re-taken with a re-pose row for `walk.rs`. Diff the merged result against both parents for the files the merge conflicted in, and say for each resolution whether it is main's behaviour, the unit's, or new.
D2. **W1, the rosters.** geom-core's recourse roster lists `dehomogenized` as FORWARDS with its CARRIER_CALL and passes on the head; geom-brep and topo declare `Call("dehomogenized")` and the const handed to it, and "are red on main's lines only … no red line names a weight guard or `dehomogenized`; same picture on base". Run the three rosters and `predicate_name_coverage` on the head and on `origin/main`'s tip and compare the red lines as sets. Is "a name forwarded across the crate boundary is read at the call, in the caller's crate" what the roster's own doc says, or a new convention this pass made (if new: is it stated where the roster's rules live). topo adds `spline_trim_weight` to EXCEPTIONS: is an exception the right home, by what the list's doc says an exception is.
D3. **W2, exactness by provenance.** `Patch::split` takes a `Rounded<f64>` from its caller and there is "no `== 0.5` test". Re-run your knot-triple probe (the 120 thousand triples whose ratio rounds to exactly 0.5): the cut's drift now within its bound at each. Sweep for the class you named, a charge decided by a value's equality with a literal, over the files the unit and the merge touch, with a pattern shaped differently from the lane's. `Tracked::placed` "pairs a value the caller placed with its f64's rounding": is `placed` a door through which a caller can state a rounding it did not earn (who may call it, what it takes, whether a wrong argument is representable); the lane moved the place step back to the splits to satisfy main's `from-computed-sites` gate: is that the gate's intent or a way round it.
D4. **W3 and W4.** `at_middle` = rounding + the larger reach to either end, each charged by `Sub`: re-run your ulp-wide-enclosure probe and one at a bracket that straddles a binade. Box sides round outward (`Rounded::outward_ends`), with a row at a bound of 1.25·2⁻⁵³ where nearest lands inward: can the row go red on the nearest-rounding mutant at every ε, and is `outward_ends` a second spelling of an outward rounding the home already had. **"Floors' gap−read−cut and the root sum: argued not a rounding to carry (the read charge covers u·|gap|; the root's own rounding is second order)":** judge the argument where it is acted on. A second-order term dropped beside a first-order bound is fine only if the bound it sits in is first order by its own statement; find the reader of each and say.
D5. **W6, the differential by decision.** Every `k_stats` decision logged at the classification funnel, head against base, geom-brep and topo `ci` at the default ε and 1e-12, compared as multisets per test and name. Claims: 11 tests differ; 4 are noise (topo `validate` proptests with unpinned seeds: shown by two runs of one tree differing, or assumed?); 7 moved, all topo spline rows, no test verdict changed; `spline_trim_clear`'s first moved decision is Positive→Indeterminate (toward refusing) in four tests and `clearance_windows`×2 "read more Zero"; `far_rational_sheet`'s carrier floor Zero→Indeterminate twice. For each moved decision: which way (toward refusing, toward accepting, or neither), what moved it, and whether the head's reading is the true one by a bound you compute. "Read more Zero": is that Zero acted on anywhere, and is a Zero that appears where a Positive stood a move toward accepting something. "An exact pow2 product no longer charged": is the product exact at that site for every input it can meet (normal range, underflow, a weight that is a power of two only by value). Nothing moved toward accepting, by the lane's account: break that or confirm it from the multiset diff itself, not the summary.
D6. **W8, one set of doors.** `Tracked { value, shadow: Rounded<f64> }`, one private constructor, "every door is the shadow's door", `Rounded::ratio` the one ratio. Does `Tracked` still spell any arithmetic on a bound itself (grep its impl for `+`, `*`, `abs`, `EPSILON`, `ulp` outside calls on the shadow); is the row that hand-spelled the ratio's twin gone; "bits unchanged (the chain row asserts bit-equality with the `Rounded` chain); the only bound that changes is `at_middle`'s": confirm on your 200-thousand-step and chain probes that the bounds are the same bits as on `3f6705a424` except there.
D7. **The fix pass's mutants and its one survivor.** Restrict-exact-half, `at_middle` as (hi−lo)/2, widening to nearest, positivity dropped: each red on its row, by the lane. "geom-brep restricted-exact-half survives: equivalent, since its only reader (line×patch) reads values, never a bound." A bound no reader reads is either dead data or a reader that should read it: say which, and whether a row or a type should hold that.
D8. **W5, W9, W10 and the body.** The row `a_piece_with_a_weight_not_positive_has_no_box` can go red (name the runtime value). The docs W9 names say what the code does (normal pow2 and underflow; first order and where it shows, with your N1/N2 probes as rows; `ratio`'s assumption; the module doc names `Tracked`; `dehomogenized` guards the magnitude). The filed row `work/oneround/rounded-error-fields-are-read-by-hand-outside-the-home.md` says what you measured. The body's per-W sections are true of the tree, and it says which decisions moved and why (W6).
D9. **What ran.** By the lane: the lint job step by step on `5aa077099` and on the final head; the `ci` profile over geom-core, geom-brep and topo on `5aa077099` at the default ε, 1e-6 and 1e-12 (8,360 of 8,360 each) and on the final head at the default ε only (8,397 of 8,398, the one red main's, above); sweep, step-import and editor-core `ci` at the default ε; mesh `--features budget` lib only (the integration binary stopped after 2.5 h, main's known slowness); the slow set on `d6acec874` under a 5-minute cap, the base side only on the head's reds and capped rows (the orchestrator's cut), 38 reds all red on base, 8 capped on head and passing alone. NOT run on the final head: 1e-6 and 1e-12 (two merges of main since `5aa077099`), the demos (a public signature changed? check `demos/tour` and `demos/wild` build), python. Run the three-crate `ci` set at 1e-6 and 1e-12 on the frozen head, the rosters (D2), and whichever of the others your reading says the diff can move.

Verdict on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT; findings MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION with `sure` / `likely` / `unsure`; a short `## Style` section naming the questions exercised; the three ratings 1 to 5 with a line of evidence each, for the unit as it now stands; what you EXECUTED and what you ONLY READ, and for every count what it is judged against. Commit the report as `analysis/oneround/spline-control-rounding/delta-report.md` on your branch, push, and send the orchestrator its text (the verdict, every MAJOR and MINOR in full, the rest in brief, with the commit sha). Then stop.

---

# Section A: the rulings on your review

- **W1 (your MAJOR, taken):** geom-core's recourse roster is red on the head and green on the base: the two `dehomogenized` funnels forward a caller's decision name and are not listed. List them; and topo's roster cannot see `spline_trim_weight` at all, since the decision is made in geom-core under a forwarded name: say how a forwarded name is read and make each roster read it.
- **W2 (taken):** `Patch::split` treats a fraction as exact whenever it equals 0.5, and `Patch::restricted` hands it a ratio that rounds to exactly 0.5 while the true ratio is off it. Whether a number is exact is a fact about how it was made, not about its value: the caller says, by type. The site row is judged against the true ratio. Your probe becomes a row.
- **W3 (taken):** `Tracked::at_middle` does not bound every member of its bracket. Fix; your probe becomes a row.
- **W4 (taken):** a piece box's widening is rounded to nearest and can land inward: round outward, with a row; the other hand sums you listed (reach, the floors' gap−read−cut, the root sum) go through the doors or the site says why no rounding is carried.
- **W5 (taken):** the explicit positive-weight test is pinned by no row: a row.
- **W6 (taken):** two decisions moved that the body did not report, because the differential aligned bounds by index. Re-take it by decision, and report every decision that moves, which way, and why.
- **W7 (asked beyond your report):** the guard is now a logged decision per control point read, so the workspace's slow set once on head and base, for pinned decision counts and receipts that move. (Cut down later by the orchestrator: the base side runs only the head's reds and capped rows.)
- **W8 (taken, your style lane's trap):** `Tracked<T>` is a second `Rounded` with parallel doors, `ratio` on it alone so that a row hand-spells its twin. The lane's case against a `T`-typed bound stands; the f64 bound is held as a `Rounded<f64>` shadow and every door is that shadow's, if every bound stays the same bits.
- **W9 (taken):** your doc and comment findings.
- **W10 (taken as a row):** your N5, hand arithmetic on a `Rounded`'s error field outside the home at six geom-brep sites the sweep could not match: filed as a class, named in the body as the sweep's blind spot.
- **W11:** merge `origin/main` and run the lint job's steps one by one on the merged tree; the `ci` profile at three ε; the rosters.

The bare-rounding gate's rise is the instrument counting each door use, as designed, by your read; no change was asked.

---

# Section B: the implementer's report of the pass

Fix pass W1–W11 done. PR #7652, head 2b423481fd7db953f207c22112056946133cfab2 (main merged three times: d6acec874, 6e95025f3, 2b423481f). The PR body has one section per W item.

CONFLICTS (merge d6acec874, the only one that carried code):
- Main factored spline_incidence's cut as Cut::of / Cell::split_at(Fraction), with two new splice readers: curve_face/line_patch.rs and composite/walk.rs.
- Settled: Control = [Tracked<T>;4] pub(crate); Cut::of and refined lose main's `track` flag (Tracked charges by witness); Fraction::At holds a Rounded<f64> (restricted hands Rounded::ratio); Half and ThreeEighths are exact literals (main had charged 3/8 as a ratio).
- Both readers read values via .value(); main's point_rounding dropped; mutants.rs SITES = 57 (main's 59 less my 2); bare-rounding tsv re-pinned plus a re-pose row for walk.rs; the cell-walk row keeps both notes.
- Conic-centre census re-taken on the merged tree: green.

W1 rosters:
- geom-core: lists dehomogenized as FORWARDS plus its CARRIER_CALL. PASS on head (red on 3f6705a42).
- geom-brep and topo: declare Call("dehomogenized") and the const handed to it (WEIGHT, SPLINE_TRIM_WEIGHT). That's how a name forwarded across the crate boundary is read: at the call, in the caller's crate. topo adds spline_trim_weight to EXCEPTIONS (BOOLEAN); topo no longer calls it stale.
- geom-brep, topo and predicate_name_coverage are red on main's lines only (line_patch, walk, props/curved, tangent consts; edge_join_far_a_turn_on; quantity and step-import have no roster; k_stats_doors). No red line names a weight guard or dehomogenized. Same picture on base.

W2:
- Patch::split takes Rounded<f64> from its caller (quartered: exact ½; restricted: ratio), with no ==0.5 test.
- The place step stays at the split (from-computed-sites); Tracked::placed pairs the placed value with its f64's rounding. geom-brep split_at does the same.
- The reviewer's probe is now a row. The site drift row now restricts at a ratio of the range and is judged at the TRUE ratio.

W3: at_middle = rounding + max reach to either end, each charged by Sub. Probe is a row.

W4:
- bbox sides round outward (Rounded::outward_ends), with a new row: a 0.75 point at bound 1.25·2⁻⁵³, where round-to-nearest lands inward.
- reach goes through the doors.
- Floors' gap−read−cut and the root sum: argued not a rounding to carry (the read charge covers u·|gap|; the root's own rounding is second order).

W5: row a_piece_with_a_weight_not_positive_has_no_box.

W6, by decision: every k_stats decision logged at the classification funnel, head vs base, geom-brep+topo ci at default and 1e-12, seed pinned, compared as multisets per test and name. The weight guards add 1.30M records.
- Leaving them out, 11 tests differ (the same 11 at both ε). 4 are noise: topo validate proptests with unpinned seeds.
- 7 moved, all topo spline rows, and no test verdict changed:
  - spline_trim_clear: the first moved decision is Positive→Ind (toward refusing) in hairpin×2, far_trim_curve_along_v and wide_interval_trim_image; clearance_windows×2 read more Zero. Cause: the box now holds its exact widening (W4 outward rounding, W3 reach at Interval). A clear taken on an inward-rounded side is no longer taken; the bound supports the head's.
  - far_rational_sheet: bool_spline_region_carrier Zero→Ind at decision 939 and once more (Ind 2→4). The floor is max(gap−read−cut, 0). With the old, larger cut it fell inside the band's zero (Zero, saying nothing). With the smaller cut (an exact pow2 product no longer charged) it stands between zero and escalation (Ind). Both keep the cell; Ind records a pending cause. Toward the truth.

W7, slow set:
- Head d6acec874: 2,806 rows at default ε, 5-min cap and no retries (the same config for base). 2,611 pass, 38 fail, 95 capped.
- Base 812374b83, only those 133 rows: all 38 reds are red on base too (main's). 86 capped on both, plus step-export periodic_loop_edge capped on both.
- 8 capped on head but passed on base. All 8 pass on head rerun alone (contention from the W6 builds), including corpus_finish_count::the_corpus_runs_its_pinned_count_of_finishes.
- So no pinned count or receipt moved; nothing re-pinned.
- Main's 38 each have a row under work/ except three, now filed on green: main-red-the-shallow-arc-grid-census-reads-54-6-0-0-against-its-pin (same values head and base) and main-red-the-unminted-m7-8-cube-is-not-a-finished-body (review_cleave_nurbs_lane ×2).

W8: Tracked { value, shadow: Rounded<f64> } with one private constructor; every door is the shadow's door; Rounded::ratio. Bits unchanged (the chain row asserts bit-equality with the Rounded chain); the only bound that changes is at_middle's, by W3.

W9: docs fixed (normal pow2 and underflow; first order and where it shows, with the N1/N2 probes as rows; ratio's assumption; module doc names Tracked; dehomogenized guards the magnitude).

W10: filed work/oneround/rounded-error-fields-are-read-by-hand-outside-the-home.md (P1, M); the body's sweep section names it as my sweep's blind spot.

Mutants for the fix pass's rows: restrict-exact-half → restriction row red; at_middle (hi−lo)/2 → at_middle row red; widening to nearest → box-sides row red; positivity dropped → weight-sign row red. geom-brep restricted-exact-half survives: equivalent, since its only reader (line×patch) reads values, never a bound.

W11 ran:
- Lint job, step by step, on 5aa077099 and again on the final head: work lint ok; run-gates + payload sweep exit 0 (red once in between on main's new from-computed-sites gate, fixed by moving the place step back to the splits); fmt ok; both clippy lines with --force-warn and the conic census exit 0; doc gate exit 0.
- ci profile geom-core+geom-brep+topo on 5aa077099: 8,360/8,360 at default, 1e-6 and 1e-12. On the final head at default: 8,397/8,398. The one red (solid_contain::partial_rows::a_trimmable_cones_generator_rung…) is red on clean origin/main 85c1878f5 and already filed by main.
- sweep+step-import+editor-core ci at default: 6,634/6,634.
- mesh --features budget: lib 254/254. I stopped the integration binary after 2.5h at 9GB (main's known mesh-budget slowness, filed by inside); its slow rows are in W7 under the cap.
- Demos lock files: main already carries quantity, nothing to commit.

No helpers. Deviations: W7's base side ran only the head's reds and capped rows (your cut); every slow row ran under a 5-min cap.
