# Reviewer A, second round — PR 10814 (`atrest/corner-in-a-touchs-arc`)

## Verdict: APPROVE-WITH-FIXES

One fix is needed before merge: finding 1, a wrong "shared" answer from the new `ray_order`, with red rows. Everything else I tried to break held.

**Heads.** The brief named `029e32609de`; the branch moved twice while I worked. Most of the work (surveys, mutants, the 2a–2e probes) ran on `029e32609de`. The red rows, the sixty-degree family, one survey and one short-edge batch were rerun on `9e9046a68c0` as you told me to keep to. `e91abdc8244` (the main merge) I did not build; I only read its diff of `ray_order.rs` (a row's grid size) and `Leaving::of` (a closed edge's two ends).

## Findings

**1. MAJOR, demonstrated, red rows at `9e9046a68c0` at all three ε — the order of rays is contradictory where a far ray is read beside a ray that stands just short of the first.**
`crates/topo/src/ray_order.rs:132-136` (`places` → `order`).
- A `Beside` sign between a ray in sector 2 (`Round` from ray 0) and one in sector 1 or 3 (`Beside` ray 0) is taken as their order along the cut at ray 0. Those two can stand either side of that cut. This happens when ray 0 and the near ray touch, so their directions' order is the reverse of their material order, and the third ray is within sixty degrees of one and not of the other.
- **Unit level:** `Pairs::<3>` with (0,1)=`Beside(−)`, (0,2)=`Round(Some(+))`, (1,2)=`Beside(+)` answers `holds() == Some(false)`. The rays stand 1, 0, 2 round the point, so the corner 0→1 is all but the whole turn and holds ray 2.
- **Model:** `Pairs` against the true order of random clustered rays, readings as `Leaving::of` would give them (run on `029e32609de`):

  | Test | Cases | Answered | Wrong |
  |---|---|---|---|
  | `corners_share` | 300k | 182,284 | 481 |
  | `holds` | 200k | 136,601 | 463 |
  | chained ties | 300k | 144,373 | 360 |

  The model spreads a cluster's directions by ±10°, far wider than a real arc's ~1e-4 rad, so the real window is narrow. All four order rows are still red at `9e9046a68c0`.
- **Kernel:** face A is the wedge from line `a` (+x) to line `b` sixty degrees clockwise. Face B is all the rest about the point, from `b` round to a unit circle that kisses `a` from above at `(√ε, 0)` and passes ε/2 over the point. They share line `b` and kiss along `a`, so they share nothing.
  - At `9e9046a68c0`, ε 1e-9, 1e-6 and 1.37e-12: `cones_meet` says `[Ok(true), Ok(false)]` by the order of the two faces, and `in_overlap_closure` says `[Some(true), Some(false)]`.
  - The pairs it read: `(0,1)=Wide(+) (0,2)=Round(Some(+)) (0,3)=Beside(−) (1,2)=Along (1,3)=Beside(−) (2,3)=Beside(−)`.
  - With `b` at 61° both orders say apart.
  - Family `sixty.txt` (212 poses, truth apart in all): `coness`/`meets`/`clos` wrong in 18 readings each at ε 1e-9 (on both `029e32609de` and `9e9046a68c0`), 16 at 1e-6, 17 at 1.37e-12 (those two on `029e32609de`). All are the mirrored full-complement variant, with the corner from exactly 60° to about the circle's lean past it, at radius 1 and 0.01. `face_interiors_meet` says shared too; the overlap door says apart.
- **Not a regression:** the tangent reading (`tangs`, a stand-in for main's rule; I did not build main) says shared on the same poses. But it is a kiss read as shared, in the P0's own class, in the new code, order-dependent, and it contradicts the module's claim that no order is admitted that a pair denies.
- **Fix direction:** in `order`, a `Beside` between sector 2 and sector 1/3 must take the sectors' order (or refuse), as `across` already does for sectors 1 and 3.
- **Rows:** `crates/topo/src/review_10814_y_order.rs::review_10814_y_a_ray_far_round_is_before_one_just_short_of_the_first` and `crates/topo/src/census/arc_interiors/review_10814_y_rows.rs::a_kiss_beside_a_corner_of_sixty_degrees_shares_nothing`.
- A second symptom on `029e32609de`: 91 model cases answered `Some(true)` for a corner whose own bounds read `Along`. The new row `a_corner_of_no_turn_says_nothing` at `9e9046a68c0` looks aimed at this; I did not recount.

**2. MINOR, demonstrated on `029e32609de` — parts of the new code are held by no row.**
- Survived the narrowed set (`census::arc_interiors ray_order:: boolean::overlap rim_wedge`) and the wide one (`census:: validate:: tier3 boolean::overlap`, 688 rows):
  - M6: `over` skips the `Along` trial.
  - M7: `Open` treated as `Unread`.
  - M8: the own-bounds-together check off.
  - M16: `inside_first_by` check dropped (the author discloses this one).
  - M25: `reads` skips `holding(met)`.
  - M34: the `alike` check in `Leaving::of` dropped.
  - M35: a touch with edges running opposite ways → `round()`.
  - M36: `Undecided && !near` → `round()` (the author discloses its like).
- Survived geom-brep `curve_pair:: half_angle` (562 rows) and the narrowed topo set:
  - M32: only `k=0` in `off_arc`. The author has since made this the code, so it is moot.
  - M33: `found.whole` guards in `pose::subdivided` dropped. My `meet` probe (12,000 readings) also shows no difference under M33.
- The other 28 mutants turn a row red.
- `9e9046a68c0` adds "rows for the faults the review planted" (`an_open_pair_refuses`, `a_corner_of_no_turn_says_nothing`, `far_pass_rows.rs`). These plausibly cover M7, M8 and M33, but I did not rerun the mutants on that head, since the merge took them out of the tree.
- `touch_arc.rs` has no unit rows of its own; it is held only through census rows.

**3. MINOR, demonstrated — a refusal class the body does not list.** Osculating and near-osculating circle–ellipse pairs (relative curvature difference ≤ 1e-3): about half the corner readings are unread (`Undecided`) where the tangents answered, 356 of 1,032 in my `osc` family. No wrong answer.

**4. NOTE, demonstrated — an edge 12–20 ε long read by direction.** `round()` reads a pair ≥ 60° apart by direction with no lever. For hooks of radius 12–20 ε the shared material is within the band (12 readings "in the band on a second look", 0 wrong). The tangent reading says the same. "A gap in both corners has depth" is not literally true there.

**5. NOTE, by inspection — stale module header.** `crates/geom-brep/src/curve_pair/whole.rs:8-11` still says the reader "places the end in its arc by `Parting::ends`". The corner reader now reads one distance in `touch_arc::parts`.

**6. NOTE — the rate rows agree with my reruns.** Tangents right, head unread: 4.3% at ε 1e-9 (18,348 readings), 1.6% at 1e-6, 2.3% at 1.37e-12. The body says 4.1 / 1.8 / 2.6. Tangents wrong, head right: 13.2 / 15.8 / 10.9% (body 13.1 / 16.0 / 11.5). The three filed `work/cpair/*` rows describe what I saw and do not understate it.

## First-round findings

| # | Finding | Status |
|---|---|---|
| 1 | Abut within a touch's arc reads shared | **Closed.** 62 poses: edges 0.1–0.6 reach say apart, 3 reaches unread, 30 reaches shared. Old red row green at `9e9046a68c0`. |
| 2 | Horn crossing twice | **Closed.** 264 poses: 502 right, 0 wrong, 14 unread. |
| 3 | A far near-miss unreads a corner | **Closed** for the d30 cases; d15/d20 secants still refuse, filed as the cpair row. M27 (window → whole turn) is killed by `a_near_miss_across_the_carriers_leaves_a_touch_read`. |
| 4 | Refusals unlisted | **Closed** (finding 6), except the osculating class (finding 3). |
| 5 | Unheld parts | **Moved**: the old code is gone; the new survivors are finding 2. |
| 6–8 | Notes | Not rechecked. |

## The brief's five claims

- **2a, a piece refused off the asked arc — holds.** `meet` on random arc–conic pairs passing in the band off the asked span, with and without the fallback (M30), on `029e32609de`: 12,000 readings at 1e-9, 6,000 each at 1e-6 and 1.37e-12. The fallback turns 2,440 / 770 / 1,374 refusals into answers. Against a sampled reference, none is a missed crossing, a bogus meeting or a missed in-band pass (after dropping poses whose offsets exceed a turn, a probe artifact at 1e-6).
- **2b, the first end's distance — holds.** 3,600 short-edge poses at 1e-9 (touch, ±0.5ε, ±0.85ε, lengths 0.3–300 reaches, unequal, both bends, lines and ovals): 6,096 right, 0 wrong, 452 unread per same-side reader. For the opposite-side reader, every first-look "wrong" was right, in band or had no room on a second look. The same held at 1e-6 and 1.37e-12 (700 poses each), and for 900 poses at `9e9046a68c0`.
- **2c, the order is never contradictory — fails.** Finding 1.
- **2d, `bend_slowly` — no wrong answer found.** 840 tight-hook poses (348 panic in the builder at r ≤ 6ε, as expected); see finding 4. M20 and M21 are both killed.
- **2e, `Interval` over a box — holds for what I ran.** 8,400 `about`+`beside` cases × box widths 1e-13…1e-9, each checked against 8 members: 0 denied in 33,600. `Leaving`/`Pairs` over `Body<Interval>` not run.

## The survey claim ("zero wrong after adjudication")

It stands on my poses apart from finding 1, which no random survey of mine reached.
- Fresh surveys: 5,000 poses at 1e-9, 1,200 at 1e-6, 1,200 at 1.37e-12 on `029e32609de`; 2,500 at 1e-9 again on `9e9046a68c0`.
- Corner readers (`coness`, `coneso`, `meets`, `clos`): 0 wrong at 1e-9 and 1.37e-12.
- At 1e-6, 2 flagged (`s31n576`, a line–ellipse touch 0.85ε deep). The kernel is not wrong: the shared depth is in the band on a second look.
- `faces`/`arcs` flag 2–6 per survey (e.g. `s21n629`, `s41n256`). I did not adjudicate these one by one; they are the in-band crescent class the author cites as main's.

## What I ran, and what I did not

- **Baselines on `029e32609de`, mutants off:** topo `census:: ray_order:: touch_arc boolean::overlap rim_wedge` 510 passed; geom-brep `curve_pair:: half_angle` 562 passed.
- **Probes:** pushed to `origin/review/10814-Y` (tip `8fe8eeeab62`, old tip merged in, no force). Commit `02cc420bc4a` carries the 38 mutants on `029e32609de`; the tip is the probes on `9e9046a68c0` with the kernel sources as the head's. `/root/.local/share/cad-work/review-10814-Y/cad/scripts/review/y_10814_cases/README.md` explains how to run each.
- **One caveat on the tip:** the last two commits are rustfmt only and were not rebuilt.
- **Not checked:**
  - main was not built this round; "as main" rests on `Angles::Decided`.
  - `e91abdc8244` was not built.
  - The mutants were not rerun on `9e9046a68c0`.
  - Clippy, the doc gate and run-gates.
  - Sweep and editor-core.
  - Corners over `Body<Interval>`, and the author's new `Leave::Wide` logic beyond the red rows and the reruns above.
  - The nextest slow-list changes and row timings; the PR's touched rows at the three ε on the new head.
  - First-round notes 6–8.
  - What the other reader already gave the author.

## Style

Questions exercised: Q1 (duplication), Q2 (prose against code), Q3 (do the rows test the claim), Q5 (stale docs), Q7 (naming).

- **S1 (Q1, sure) — matters most.** There are now three machineries for the order of rays round a point: `ray_order::Leave/Pairs`, `validate::RayPair/TiedPairs/wedge_holds_tied` (55 mentions, still live for tier 3), and `star::corner::Leaving/Holds` behind `boolean/overlap.rs::corners_meet`. The overlap door does not use `ray_order`, which is why it says apart on finding 1's pose where the census says shared.
- **S2 (Q3, sure) — matters most.** `corners_share_what_their_sweeps_do` feeds only readings derived from exact angles, so tangent order always equals material order. The case the PR exists for, where they differ, has no model-level row. That is how finding 1 passed. A brute-force row like `review_10814_y_order.rs` belongs in `ray_order.rs`.
- **S3 (Q2, likely).** Soundness is argued in long doc prose ("a gap in both corners has depth", "one distance is enough") that the code does not enforce by type or assert. Finding 4 is where the first sentence is loose.
- **S4 (Q7, sure).** Two types are both named `Leaving` (`census::Leaving`, `star::corner::Leaving`).
- **S5 (Q5, sure).** Finding 5's header.
- **S6 (Q1, unsure).** The `Angles::Decided/Asked` knob keeps the old tangent rule reachable inside `Leaving::of`. I did not check whether it is test-only.
- **S7 (Q3, likely).** The `rim_wedge` fallback lost its only row. The author discloses it.

## Ratings (PR as it stands)

| | Rating |
|---|---|
| Idiom and structure | 3 / 5 |
| Test quality | 3 / 5 |
| Honesty of docs and comments | 4 / 5 |
