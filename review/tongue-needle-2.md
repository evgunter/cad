# Second review: tongue-needle (PR 9512), after the fix pass

**Frozen head reviewed:** `e8b3fb980b` (`embedcorner/tongue-needle`; base main, merged
main at `09001a8c6c`). It merges cleanly onto current main `34c010ede7`.
I reviewed the whole unit, not only the fix-pass delta. I read the first review
(`review/tongue-needle.md`, at `592efe089f`) whole.

**Verdict: APPROVE-WITH-FIXES.** This review found no MAJOR. The narrowed refusal held
on every input I tried. Three MINORs remain: one hinge row is vacuous at one CI ε, the
user-facing sentence still gives the falsified reason, and the unpinned guards (already
scheduled). None of them makes a verdict wrong.

Counts: **MAJOR 0 · MINOR 3 · NOTE 5.**

## What I ran

- **Fire probes.** These are hosted `probe.yml` runs on
  `embedcorner/review-tongue-needle-2-probe-fire-{a,b,c}` at `1c6d1b3290`: the head plus
  one `panic!("PROBE-OWB-FIRE …")` at the point where `departure` returns
  `OpensWithinBand`.
  - fire-a, run 50275553530: sweep and editor-core at ε 1e-6. 6422 tests run, 6422
    passed, 0 probe panics.
  - fire-b, run 50275559240: sweep and editor-core at ε 1e-12. 6421 of 6422 passed, 0
    probe panics. The one red is
    `sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`, which
    stopped in `revolve` (rung-3 certificate) before any clearance ran. It is main's known
    red at 1e-12 (`work/green/main-red-a-thin-lemons-lune-…`, three rows). Main re-pinned
    it in #9519 after this branch's merge base. The PR does not touch `crates/sweep`.
  - fire-c, run 50275565909: pncad, mesh, step-import, step-export and verbs at the
    default ε. 1122 tests run, 1122 passed, 0 probe panics.
- **Slow set at the head.** Run 50275903866 on `…-probe-head` = `e8b3fb980b`, editor-core
  slow set filtered to the two rows the PR changed:
  `a_corner_opening_within_the_band_names_its_vertex_and_edge` and
  `a_named_scope_asks_what_a_name_denotes_before_how_many_answer`. Both PASS.
- **Hinge sweep.** This ran locally on `…-probe-local`, which is not pushed and holds
  only test and mutant switches. `probe_hinge` builds the PR's hinge (pair A,B) across:
  - phi ∈ {3, 10, 30} bands, hinge length ∈ {1, 4, 16};
  - c1 turn and length ∈ {(5°,5), (2°,5), (15°,2)};
  - c0 ∈ {90°, 150°, 60°};
  - three poses: as built, turned, and moved out.

  That gives 243 cases per scalar. I ran it at the head and with the guard off
  (`OWB=off`), at both scalars and the default ε:
  - f64: 103 Embedded, 28 Refused budget, 112 unbuilt (fixture panics).
  - Interval: 38 Embedded, 11 Refused budget, 194 unbuilt.

  **Head and guard-off agree on every case at both scalars.** `OpensWithinBand` fired on
  none of the 486 cases, and no case moved.
- **Guard mutants on the hinge rows.** Both scalars, default ε. All pass, except:
  - `w`, which drops the terms at W: the obtuse row goes red at f64 and at Interval.
  - `w,q,p`: the acute row goes red at f64 and at Interval.
  - `w,q` and `w,p`: the acute row stays green.

  `off`, `chart`, `q,p`, `clear` and `chart,clear` are all green. This matches the PR's
  mutant table and the P3 row's account.
- **Hinge rows at Interval across ε.** See MINOR 1.

## Claims

| # | Claim | Result | Evidence | Confidence |
|---|---|---|---|---|
| 1 | The refusal is never wrong-way | **HOLDS** | By inspection, each step of the argument against the code. Every sub-pair holding V has E near, so its lever is at most `extent_of` at E (the minimum of near shared edges' `edge_runs`). Every separator `first_order` can return in a cell holding V either holds V or is anchored at W. `Psi::lipschitz` ≤ 1, and `sign_on`'s rates are sines normalised by \|∇ψ\| and \|leaving\|, so the f-pieces' rates sum to at most the chord. Demonstrated as far as it goes: no fire outside the tongue family across 13,966 CI tests at three ε, and no verdict moved across the 486-case hinge sweep. | likely (see NOTE 1) |
| 2 | "Neither cell can do better" in every cell holding V | **HOLDS** | I walked every arm in order: the carrier arm, `pieces_parted` (`planes_through`, `graphs_part`, `tied_apart`), `parted_at_its_vertex`, the one-shared-vertex arm, `cusp`, `notch_apart` and `seam_parted`. `tied_apart` needs a vertex shared alone, so it is out. The sliver and curved arms are excluded by the every-edge-a-line guard. The only reading that holds V while anchored elsewhere is `present_plane`'s three-edge `corner` at W through g, and it needs g to be local. `Local::of` uses the same `Ball::clear_of_arc_as` test as the guard's clearing. | likely |
| 3 | The unpinned guards | **HOLDS as scheduled** (MINOR 3) | `near` is dead (as the first review found). `off` is the whole guard and is pinned by the needle rows. `q,p` are now pinned jointly with `w` (the acute hinge goes red under `w,q,p`). `line`, `chart`, the widening to four reaches and `τ` have no red row. The P3 row lists all six honestly and argues why q and p are unreachable on tier-3-valid bodies. I found no input that reaches any of them. | likely |
| 4 | A refusal, not a conceded width, and the right answer now | **HOLDS** | The Display and the variant doc say "a refusal, not a finding that they meet". The P2 design row (`the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge`) records that a different lever could certify these pairs. The pins say "refused at" through `opens_at`, so a later certificate will need re-pinning. The row says so, and that re-pin is the intended path. Refusing typed is strictly better than main's `Budget`. | sure |
| 5 | No verdict moves outside the witness family | **HOLDS** | Fire probes at 1e-6, default and 1e-12, listed above, gave 0 fires outside topo. The PR's own CI covers topo's `injective::`, `clearance::` and the census. The hinge sweep moved no verdict. | sure (for the crates probed) |
| 6 | The new variant is wired everywhere | **HOLDS** | It appears in the payload, `name()`, `say()`, the cavity sentence (`shell.rs`) and `NOT_YET_ENDING`. A grep found no hand-kept list of refusal names in pncad, editor-core, the Python binding or the docs. | sure |
| 7 | Territory | **HOLDS, with NOTE 4** | `work.py territory` reports 6 crossed paths: `.config/nextest.toml` (green), the editor-core test (ciw), `cell_region.rs` (charttail), `clearance.rs` (embedwalk), `shell.rs` (shell) and `injective.rs`. The changes are minimal: one `Ball::widened` helper, one variant with its arms, and one cavity sentence. `work.py lint` passes. | sure |
| 8 | MAJOR 1 is closed and the six-step argument is sound | **HOLDS** | The W bound is right: \|n̂·Ê\| ≤ 2·escalate/\|E\| gives τ = 4·escalate/\|E\| with slack. The cleared-edge step holds: an edge at W cleared of the ball widened to 4 reaches plus escalate is local in no sub-cell, because a sub-ball lies within 3 reaches and `Local` uses the same test. On the first review's hinge the refusal now never fires, and dropping the W terms (`w`) turns that row red again. I varied the hinge over the hinge sweep's 243 cases per scalar, in three poses. I found no valid body that the head refuses and main certifies. | likely |
| 9 | The fix mints no fresh instance of the defect | **HOLDS** for the engine defect | The only reading anchored off V that could certify a pair holding V is the W corner, and its terms are now in B. Siblings and cousins are covered by the 4-reach widening. Note that MINOR 1 is a fresh instance of the first review's *test* defect (a row that can pass having read nothing). | likely |
| 10 | MINOR 1–5 and NOTE 2 fixes hold | **Mostly HOLDS** | The hinge rows can go red at default ε (demonstrated under `w` and `w,q,p`). The pose row asserts that the as-built pose builds and that B,G is refused at Tb, which is what its name says. The editor-core pin pins the actual Display. The unpinned guards are scheduled (P3). **Not fully closed:** the old MINOR 2 (MINOR 2 below), and the old MINOR 5 pattern at Interval 1e-12 (MINOR 1 below). | sure |
| 11 | The rows accept either refusal for A,F at f64, and a builder refusal at Interval 1e-12 | **Partly FALSIFIED** | Accepting either refusal for A,F can still go red, but at f64 it cannot tell the head from main (NOTE 3). The hinge rows' builder-refusal skip makes the obtuse row read nothing at Interval 1e-12: both poses are unbuilt and the row passes (MINOR 1, demonstrated). | sure |
| 12 | The slow-set fix to the tied-name row (`{k}` versus `{k:?}`) | **HOLDS** | It matches dc7f7da99d's rule that keys are spelled by Display. Run 50275903866 passes the row. Current main still reads `{k:?}`, so the fix is still needed. It is in scope as an unblocker: a one-line change in ciw's file, and the PR states it. | sure |

## Findings

### MINOR 1: the obtuse hinge row reads nothing at Interval, ε = 1e-12 (DEMONSTRATED)

`the_hinge_is_embedded` (`crates/topo/src/tongue_rows/rows.rs:951`) skips a pose when
the build panics with `newell_plane_residual` or `carrier_on_surface` at Interval. It never
asserts that any pose built. Measured with
`CAD_TOLERANCE_EPS=1e-12 … --exact tongue_rows::at_interval::rows::a_thin_wedge_whose_hinge_ends_at_an_obtuse_corner_is_embedded --nocapture`:

```
the hinge with an obtuse corner, as built at Interval: unbuilt, panicked at crates/topo/src/test_support_fixtures.rs:465:80: …
the hinge with an obtuse corner, mirrored at Interval: unbuilt, panicked at crates/topo/src/test_support_fixtures.rs:465:80: …
test result: ok. 1 passed
```

CI's ε leg (`ci.yml:531`) runs the touched topo rows at 1e-12, so in that leg the row is
green while reading nothing. The acute row still reads its as-built pose there (only the
mirrored pose is unbuilt). At the default ε and at 1e-6 both rows read both poses.

The control-tongue pose row already guards against exactly this: it asserts that the
as-built pose builds. The hinge rows should do the same. Either assert that at least one
pose builds at each scalar and ε, or bend the obtuse hinge so that one pose builds at
1e-12. The skip is also wider than the doc: any pose of either row may fail with either
message, while the doc names one message for each row and pose.

This is a fresh instance of the first review's MINOR 5 pattern (Q3). Confidence: **sure**.

### MINOR 2: the user-facing sentence still gives the chord alone as the reason (BY-INSPECTION)

`EngineRefusal::say` (`clearance.rs` around line 1156) says that the edges "run on at a
chord the certificate's lever reads within the band, **so** no first-order separator
parts them in a cell holding it".

That is the inference MAJOR 1 falsified: a chord within the band does not by itself bar
a cell holding V (and W) from being parted. The fix pass updated the variant's doc
comment ("and no reading at the shared edge's far end parts them in a cell holding
`vertex` either") but not the sentence the user reads. The sentence should name both
conditions, or drop the "so".

The old MINOR 2 is therefore half-fixed (Q4/Q5). Confidence: **sure**.

### MINOR 3: four soundness guards still have no red row (BY-INSPECTION, scheduled)

`line` (the straight corner), `chart` (V in both rectangles), the widening to four reaches,
and `τ` each carry a step of the argument. None of them turns any row red when dropped:
measured for `chart` on the hinge rows, and reported by the PR for the rest. The P3 row
`the-opens-within-band-refusals-line-and-single-opening-guards-have-no-red-row` lists
them, says what fixture each needs, and argues why q and p cannot be reached on valid
bodies.

This is honest scheduling, so it is a MINOR that need not block. Confidence: **likely**.

### NOTE 1: the chord is read from 3D directions; the presentations read chart-projected ones (BY-INSPECTION)

`PlaneCorner::of` takes the legs' unit directions from the vertex positions in 3D, while
`present_plane` reads each face's corner in that plane's chart. A vertex δ off its face's
plane makes the two differ by up to about δ/|f| per face. B has no slack for that
difference at V; τ covers only the Ê component at W.

Tier 3's planarity bound keeps δ near the escalation, so the effect is at most a hair at
the band's edge. It could still in principle let a presented rate exceed B by that hair.
Either an explicit slack term or one line in the argument would close it.

Confidence: **unsure**. Not demonstrated.

### NOTE 2: the refusal pre-empts `shown_to_cross` at the same pair (carried over)

When `departure` refuses, the walk never asks `shown_to_cross` for that pair. A pair that
actually crosses at V by more than first order would be refused rather than told it
crosses. The PR records this, and it is no worse than main's `Budget`. Confidence:
**sure**.

### NOTE 3: A,F's either-refusal pin cannot tell the head from main at f64, and the pose row is looser than its doc says (BY-INSPECTION)

`opens_at_or_spends` accepts `Budget{Pairs}`, which is main's answer. At f64 the A,F
assertion therefore passes on main too. It can still go red on any other verdict, so it is
not a tautology. B,G and the whole body carry the discrimination.

The pose row's doc says A,F is treated "as in `the_control_tongue_is_never_told_it_crosses`".
But that row requires `opens_at` at Interval (`rows.rs:283`), while the pose row accepts
`Budget` at both scalars (`rows.rs:375`). Either tighten the pose row at Interval for poses
where the refusal is known to fire, or reword the doc. Confidence: **likely**.

### NOTE 4: the PR body does not name every owner it crosses (BY-INSPECTION)

The body states the coupling to embedwalk (`clearance.rs`) and shell (`shell.rs`). It does
not name charttail (`cell_region.rs`, `Ball::widened`), ciw (the editor-core test) or green
(`.config/nextest.toml`). Each change is small. Confidence: **sure**.

### NOTE 5: the new Display spells keys with Debug (BY-INSPECTION)

The new arm writes `face {a:?}`, `{vertex:?}` and `{edge:?}`, giving text such as
`FaceKey(…)`. dc7f7da99d (an ancestor of the head) made spelling keys by Display the rule,
and this PR applies that rule in the tied-name row.

`say` writes into `core::fmt::Write` rather than being a `Formatter` method, so
`scripts/gates/prose-no-debug.sh` does not see it. The older arms of `say` do the same, so
this is consistent with its neighbours but not with the rule. A follow-up row could put
`say` under the gate. Confidence: **likely**.

## Style

Questions exercised: **Q1, Q2, Q3, Q4, Q5, Q6, Q8 (partial)**. Q7 not exercised beyond
claim 4.

- **Q1 (parallel roles).** The hinge and pose rows use ad-hoc `message.contains(...)`
  skips beside the file's existing `Unbuilt` and census machinery (`rows.rs:587` maps the
  same `newell_plane_residual` message to `Unbuilt::NewellPlaneResidual`). They should
  reuse it. **likely.** Q1 also applies to the Debug keys in `say` (NOTE 5). **likely.**
- **Q2 (a comment doing the code's work).** Step 2 of the soundness argument is a
  hand-kept inventory of `present_plane`'s branches (pieces, quadrant, straight, corner,
  sectors, along). Nothing ties a new branch there to this guard. A debug assertion, or a
  list kept beside `present_plane`, would enforce it. **likely.**
- **Q3 (can this test fail?).** MINOR 1 (demonstrated vacuous at Interval 1e-12) and
  NOTE 3. **sure / likely.**
- **Q4 (invalidated premises).** MINOR 2: the user-facing sentence still cites the premise
  the fix pass withdrew. **sure.**
- **Q5 (what it promises and doesn't do).** NOTE 3: the pose row's doc promises the same
  pin as the control row. **likely.**
- **Q6 (disclosed deviations).** The pre-emption of `shown_to_cross` (NOTE 2) and the P3
  guards are disclosed. Each is an improvement on main's `Budget`. **sure.**
- **Q8 (the whole file).** Partial. `injective.rs` is about 67k lines. I read `departure`,
  `first_order`, `parts`, `extent_of`, `present_plane`, `Local::of` and the new code
  whole. I read `rows.rs` (1049 lines) nearly whole, and `clearance.rs`'s refusal enum,
  `say()` and walk (about lines 2840–3000).

## Corrections to the dispatcher's claims

- "The five unpinned guards (near, line, q, p, off)". `off` is the whole guard, and the
  needle rows pin it. After the fix, `q,p` are pinned jointly with `w` by the acute hinge
  row. The guards that are unpinned now are `near` (dead), `line`, `chart`, the 4-reach
  widening and `τ`. The fix pass added the last three, and the P3 row lists them.
- "The hinge rows' acceptance of a builder refusal at Interval 1e-12". For the obtuse
  hinge, that acceptance covers both poses, so the row reads nothing there (MINOR 1).
- The 1e-12 red in fire-b is main's known lune red, not this PR's.

## Time

- Waiting on the build slot: negligible (under 1 min).
- Building: about 2 min for a build I aborted after switching branches mid-build, then
  5 min 47 s for the probe build.
- Local test runs: about 4.5 min for the hinge sweeps, about 6 min for the mutants and ε
  runs, and about 3 min for a mutant run on the control-tongue rows that I abandoned
  because the rows are too slow in debug.
- Waiting on CI: 10:24Z to 10:40Z, about 16 min (four probe runs in parallel).
