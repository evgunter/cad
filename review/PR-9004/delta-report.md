# Delta read of PR 9004 after its fix pass

Frozen head `7a06d9b81eb3b1c35068bcdab04feb184d165eb8`, read detached in its own worktree. First report: `report.md` beside this, on `ff9177a077`.
Beside this report: `delta_probes.rs` (public items only), `delta_mutants.py` and `delta_mutants.out`, `tally_cmp.py`.

The head differs from the main commit it merged (`e31ee4e3021`) by the unit's 30 files and nothing else (`git diff --stat e31ee4e30 7a06d9b81`), so main against the head is the unit. I used that pair for the reds and for the tallies.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. All four MAJORs of my first report are fixed on the head, three by removal of what carried them and one by a one-line removal. Every red on the hosted run is red on main at the commit this head merged, by main's own record. No decision moves in four crates at two ε. What is left is five MINORs: one number a claim holds that is not what its doc says, four survivors among what the fix pass added, and three places the new fence does not reach.

## 1. My first report's findings on the head

| Finding | On the head | How I know |
| --- | --- | --- |
| M1 a caller's numbers make a claim through `Tilt` | **fixed** (D1) | `Tilt`, `DatumAt`, `Bound`, `bounded`, `Proved` are gone (grep over `claim.rs`, `rows.rs`, `extent.rs`); `all_as` takes a reach, a carrier, two names and a band. My P1 and P2 no longer compile. |
| M2 `over` passes a part off the extent through the tilt bound | **fixed** (D1) | `over` is one check, the part's own range inside the claim's held range. My P3 no longer compiles. |
| M3 three reds in the roster census | **fixed** | `PART_WITHIN` and `FARTHEST` are gone; the doors are `all_as` / `some_as`, declared in `CARRIERS`. The hosted slow job prints `PASS geom-brep::all recourse_roster::every_decided_name_is_read`. |
| M4 the rows skipped on a `claim.rs`-only diff | **fixed** | no marker in `rows.rs`; `ci-filter.py --files -` on `claim.rs` alone leaves `claim::rows` in the filter and writes no skip notice. |
| m1 any point is a known point; the gate | **fixed in part**, by decision D4 | D-P4 still makes a `SomeNonzero` at a point no geometry holds. The fence is now clippy's; what it reaches is MINOR 3 below. |
| m2 containment not monotone, on the rounding band | **fixed** | D-P5: every part with its low edge at or inside the floor passes, every one outside is refused, at 1e-15 and 3e-16 either side. One subnormal: NOTE 1. |
| m3 an empty meet decided | **fixed** (gone with the tilt) | one bound, no meet. |
| m4 `AllNonzero::margin` the far row's | **fixed** | D-P10: stand-offs 1 to 3, floor 1, margin `Value(1.0)`. Mutant F3 red. |
| m5 `Reach::of_closed_face` | **fixed** (removed) | grep. |
| m6 eight survivors | **fixed** for the two that still apply (O5, O7 red); six went with what they planted | the mutant table below. Four new survivors: MINOR 2. |
| m7 `Against::Line` | **fixed** (removed) | the doors take `&Surface<T>`. |
| m8 a filed row citing absent items | **fixed** | the row names `Cover::stand_off_range`, `Surface::distance_floor`, `some_as`. |
| N1 compile-fail codes unchecked | **filed** (`work/ciw/a-compile-fail-rows-error-code-is-not-compared-on-stable.md`) | read. The five snippets recompiled apart on the head: section 5. |
| N2 a claim does not hold its band | **fixed** (D2) | D-P11: a claim decided at `Band::rounding()` reads that band back. |
| N3 `over` is a re-proof, not containment | **fixed** (the doc says so) | read. |
| N4, N8 | not taken; gone | |
| N5 the closure job's timing red | **gone** | "closure tests (outside the gate)" is green on this head. |
| N6 the count table | **fixed** | `known-point-doors.{sh,counts}` deleted. |
| Style 1 the least `|x|` written four times | **fixed in part** | NOTE 3. |
| Style 5, 6, 7, 8, 9, 11, 12, 15, 17, 18, 19, 20 | **fixed** or gone with the tilt | read. |
| Style 10 whether the search draws `AllZero` | **answered**: it does not, and it now prints its counts | read; no floor on a count, by the fix list's decision. |
| Style 13, 14, 16, 21, 22 | filed, disclosed as the lane's call, timed, corrected, swept | read. |

**My probe file against the head.** `review_probes.rs` does not compile on the head: it imports `Against`, `Tilt`, `DatumAt`, `claim::all` and `claim::some`. P1, P2, P3 and P6 drove the tilt, P7 the line form and P8 `of_closed_face`: each asserted a behaviour D1 or an item removed, and there is nothing left for it to be red on. P4, P5, P9, P10 and P11 I lifted onto the head's names in `delta_probes.rs`. None is red. P4 shows what D4 decided to keep (it asserts no contract; a caller's vertex is known). P5, P10 and P11 assert the contract and pass.

## 2. The fix pass, read for what it introduced

### MINOR

**1. `AllNonzero::floor` is above the low end of the range the claim was proved by, in about one segment in fourteen.**
`crates/geom-brep/src/claim.rs`, `all_as` (208, 225, 237). Confidence: sure. Executed (D-P13).
The door is handed the range as a middle and a half-width, and the floor is read back as `nearest_to_zero(datum − swing, datum + swing)`. `mid − (mid − lo)` is not `lo` at `f64`.
Over 20,000 random segments above a plane, the floor exceeds the cover's own low end in 1,393, by up to 4.4e-16.
So "a bound from below on every point's distance" is above some point's distance by a rounding, and the claim holds two numbers for one end: `range.0` (what `over` compares) and `floor` (what `at` hands on). A part reaching exactly `range.0` passes `over`, and the claim then states a floor above that part's own low end.
The size is rounding, which the design computes as if exact; the finding is that the type holds the round trip's number where it has the exact one in hand. The lane's row (`assert_eq!(apart.floor(), 1.0)`) uses ends where the round trip is exact.

```
D-P13 floor above the range's low end in 1393 of 20000 segments, by at most 4.440892098500626e-16
```

**2. Four of my eight new mutants survive: what D2 added is half pinned.**
`crates/geom-brep/src/claim/rows.rs`. Confidence: sure. Executed.
`band()` and `against()` are asserted on an `AllZero` and on a `SomeNonzero` from the Some door, and nowhere else.
An `AllNonzero` holding another band (D1), `AllNonzero::at` handing on another band (D2), `AllNonzero::over` keeping the old reach instead of the part (D3), and `of_face_region` placing no edge point at all (D5) are each green.
D3 matters most for what comes next: a claim moved onto a part would still answer `at` for the old reach's points.
`delta_probes.rs`, `d_p10_margin_and_p11_band`, has the four assertions as a row; it passes on the head and I did not re-run it under the mutants.

**3. The known-point fence: what it reaches.**
`clippy.toml` (the two entries), `crates/step-import/src/build.rs` (575). Confidence: sure. Executed (five plants in `topo/src/replace_face.rs` and `extent.rs`, `cargo clippy -p topo --lib -- -D warnings`).
It is the census rule's first form, as D4 asks. A production call with no attribute is an error, and so is the constructor taken as a value (`let f = Reach::of_span;`), and so is `of_face_region` with a caller's point.
Three things pass:
- an `#[expect(clippy::disallowed_methods, reason = "because")]`. Nothing reads the `known-point:` prefix (grep over `scripts` and `.github`: only the conic census's comment);
- a third point-placing constructor added in `extent.rs` and called from topo. The list is two names; a new constructor is in it only if its author puts it there. This is my first report's gate plant again, with the same result;
- test code, integration tests and the `test_support_*` modules, which carry no reason. That is stated in the PR body ("each production caller"), and is the tree's rule for every entry in the list.
One lint carries four families of hazard, so a reason written for one licenses the others inside its scope: the `#[expect]` on step-import's `let` would also pass a conic centre read or a system-libm call in that statement. The fix pass met this twice and patched each by name: `scripts/conic_centre_census.py` now skips the two constructors by a message regex, and `scripts/gates/system-libm-scopes.counts` went from 1 to 2 for `build.rs`, a per-file count table of the kind D4 retired, moved by a site that calls no libm.

```
error: use of a disallowed method `geom_brep::extent::Reach::of_span`      (no attribute)
error: use of a disallowed method `geom_brep::extent::Reach::of_span`      (taken as a value)
error: use of a disallowed method `geom_brep::extent::Reach::of_face_region`
(reason = "because": no diagnostic)   (Reach::of_points_known, planted: no diagnostic)
```

**4. A non-finite point is listed as known.**
`crates/geom-brep/src/extent.rs`, `Reach::of_face_region`, `Region::holding`. Confidence: sure. Executed (D-P4, D-P14).
`Cover::points` refuses a non-finite point, so `holding` skips the hull and keeps the point in `known` all the same. The lane's row for `SomeRefused::NoDistance` is built on exactly this: a NaN vertex. So the one way a signed carrier reaches `NoDistance` is a known point that is not a number, which a fail-loud constructor would not have placed. The sentence "the cover holds … every point known on it" is false for that reach.

**5. The floor's margin is a second read of the floor, beside the door's.**
`crates/geom-brep/src/claim.rs`, `all_as` (225–230). Confidence: sure. Read.
To hold the floor's margin the claim recomputes the door's `near` (the same expression as `k_stats.rs:1480`, written a second time) and reads it again with `sign_within(band)`, under a `NO-DECISION` marker. The `Err` arm cannot be reached if the two lines agree, and if they ever stop agreeing it silently takes an in-band margin for a claim that says past the band.
Item 15 asked for one home and for the claim to hold the decided number; the helper has one home, and its call is now written twice so that the claim can re-derive what the door decided and did not return. This is the fix minting a copy of the thing it closed.

### NOTE

**N1. "Exactly" is exact to one subnormal.** `at_least` (97). Confidence: sure. Executed (D-P12). `Band::least()` reads a difference of 4.9e-324 as Zero, so a part outside the claim's range by one subnormal passes; two subnormals are refused. D3 said "no band, no name": there is no name, and there is a band, the tree's idiom for an exact order on a `Decide` scalar (41 production uses). Nothing follows from it.

**N2. The tilt row says what both demonstrations showed.** `work/oneround/a-tilt-over-an-extent-is-a-value-a-door-mints-from-two-carriers.md`. Confidence: sure. Read. A caller's numbers making either claim, the first-order reading at a tangent point (0.118), the meet read backwards, and `over` through a ball are all there, with what the door must be. It quotes the other review's bodies for the last two; mine (a segment through a cylinder wall, read Positive at a point standing at −0.5) is the same class.

**N3. Item 15, as it is.** Confidence: sure. Read. `geom_core::nearest_to_zero` is read by `decide_across_reported`, the cone arm and the All door, each bit for bit what it replaced (I compared the three expressions). `cover.rs`'s `outside(x, lo, hi)` is left, disclosed. See MINOR 5 for the call written twice.

**N4. Item 16.** Confidence: likely. Read, and the hosted record. The lane's four alternating runs (4.52 s against 4.53 s) I did not repeat: the box was running the tallies. On this head the closure job is green and the row is not among the kernel job's timing reds.

**N5. No row at an enclosure scalar** (item 10). Confidence: sure. Read. Disclosed with its reason, which I accept for a unit that converts no site. `at_least`, the one place the module's behaviour differs by scalar, has never run off `f64`.

**N6. The search prints its counts and asserts none.** Confidence: sure. Read. If a change made it draw no `AllNonzero`, it would pass having checked nothing but ranges. The fix list decided against a floor.

**N7. The merges brought nothing back.** Confidence: sure. Executed (`git diff --name-status e31ee4e30 7a06d9b81`: 30 paths, all the unit's or the base's two). The consumed-extent bullet of `crates/geom-core/README.md` is the base's text with PR 8315's sentence appended and nothing else (`diff` of that bullet, base against head: three added lines). On main the sentence sits at the end of a paragraph the base rewrites, so its place is the base PR's to settle; PR 8972 has since moved that bullet on main and I did not read it.

**N8. The tally in the PR body is not of this head.** Confidence: sure. Read. It compares `779531e25` with `43992f9f8`, before either merge. Mine, below, is of the frozen head.

## 3. The decisions, answered

- **D1.** The tilt is gone from every path. "No caller hands it a length" is true of the head: the door is handed a reach, a carrier, two names and a band. The filed row is right (N2).
- **D2.** Each of the three claims holds and reads back its carrier and its band. Fields are private, there is no setter, no `Default`, no `From`; the five compile-fail rows hold (section 5). What moves a claim is `over` (onto a reach that passes the range check) and `at`, both doors. The range an All claim was proved by is held and not readable, which a consumer wanting the far end would miss. Half of what D2 added is unpinned (MINOR 2).
- **D3.** Containment is exact at `f64` to one subnormal (N1) and monotone (D-P5); at an enclosure it answers only where certain, by reading and not by a row (N5). `farthest` is gone. `PART_WITHIN` and `FARTHEST` are gone from the tree and the roster passes.
- **D4.** It is the rule's first form. A caller in production code cannot place a known point without an attribute at its site; it can with any reason, and a new constructor is outside the list (MINOR 3).

## 4. The run, red by red

Run 49476449457 on the frozen head. `lint (fmt, clippy, gates)` is green, with its `gates` and `clippy (--all-features)` steps. Main's record is its nightly of 2026-12-15, run 49471364971 on `659e1a58982`, the commit under `e31ee4e30`.

| Job, step | Red | Whose |
| --- | --- | --- |
| test (app), default ε | timing bar: `mesh::all m5_pr11_trimmed::a_wide_tilted_cylinder_meshes_at_every_delta`, 0.276 s against the 0.25 s bar for "added or edited in this diff" | **main's content under a bar that applies because the base lags main.** The unit touches no mesh file. All 5,482 rows passed. Confidence: likely. |
| test (kernel), default ε | timing bars: `sweep::all band_mixed_corner::…` 0.258 s and `conic_edge_curved_face::a_rod_held_inside_the_drum_clears_the_rim` 0.253 s, same 0.25 s bar | the same. All 14,987 rows passed, the 8 `claim::rows` among them. Confidence: likely; I did not time them on main. |
| test (kernel), ε 1e-12 | `sweep::all the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` | **red on main**: in the nightly's ε 1e-12 shards, and it fails in my own run of `e31ee4e30` at ε 1e-12 (section 6). Confidence: sure. |
| slow set | 20 FAIL | **red on main**: each of the twenty is in the nightly's default-ε shards by name. None of their messages names a file of the unit. Confidence: sure. |
| slow set | 3 SIGABRT, `editor-core::all dual_slots_counts::{a_prior_under_…, five_parameters_…, slot_i_of_an_eight_slot_build_…}`, stack overflow | **red on main at the PR job's settings, by main's own row; green in main's nightly.** The nightly passes all three (it builds at opt 2). `work/pickup/main-red-the-dual-interval-corpus-row-overflows-the-stack-again.md` on main records the same three overflowing on `e31ee4e30` in a fresh worktree at opt 0, and closes with the stack raised to 8 MiB (PR 9396). I read that row; I did not reproduce the overflow. Confidence: likely. |
| slow set | the roster's `WALL_FRAME` | **not red on this head**: the row passes (the unit declares it). |

So the orchestrator's attribution holds, with two corrections to its wording: `WALL_FRAME` is not a red of this run, and the three overflows are not in main's nightly, only in main's row about them. Nothing is the unit's or the base's.

Doc-tests ran in the kernel job with the five `claim` compile-fail rows `ok`. The slow set ran 1,591 rows, 1,568 passing.

## 5. Mutants and compile-fail rows

One run each against `claim::rows` on the head.

| Mutant | Result |
| --- | --- |
| R2, R3, R4, R5 (mine, re-planted) | red |
| O2, O3a, O3b, O5, O7, O10, O12, O14, O15 (mine, re-planted) | red |
| F1, F2, F3, F4, F5 (the lane's) | red |
| R1, O1, O4, O9, O11 (the tilt), O6 (`farthest`), O8 (`of_closed_face`) | nothing left to plant in |
| D1 an `AllNonzero` holds another band | **survives** |
| D2 `AllNonzero::at` hands on another band | **survives** |
| D3 `AllNonzero::over` keeps the old reach | **survives** |
| D4 containment strict at the ends | red |
| D5 `of_face_region` places no edge point | **survives** |
| D6 `AllZero::over` reads the claim's own reach, not the part | red |
| D7 the Some door holds another band | red |
| D8 an `AllZero` holds its range reversed | red |

Compile-fail rows, each compiled apart as an example on the head: `AllZero` literal E0451 (alone); `SomeNonzero` literal naming every field E0451 (alone); `AllNonzero` moved by a literal E0451 (alone); `AllZero`'s reach reassigned E0616 (alone); `KnownPoint` made outside `extent.rs` E0423 (alone). Each fails for the one error it names. The codes are still not compared by the runner (row filed).

## 6. The tallies

**No decision moves.** Main `e31ee4e3021` against the frozen head `7a06d9b81eb`, the lane's committed meter (`analysis/oneround/claim-types/apply_meter.py`, applied to a worktree of each; `run.sh`, so `--profile ci`, `CAD_FUZZ_SEED=0x5eed0c1a11`), each side in its own target dir, compared per (predicate, outcome) in aggregate and test by test with `tally_cmp.py`; its whole output is `tally_cmp.out`.

| Crate | ε = 1e-9 | ε = 1e-12 |
| --- | --- | --- |
| geom-brep | 18,032,147 decisions in 2,217 tests, 735 names: identical test by test. Head adds the 8 `claim::rows` (2,807 decisions). | 19,502,372 in 2,213 tests: identical test by test. Head adds the same 8. |
| step-import | 4,312,367 in 377 tests, 690 names: identical test by test | 4,259,113 in 376 tests: identical test by test |
| sweep | 95,821,772 in 2,904 tests, 1,344 names: identical test by test | 97,987,017 in 2,897 tests: identical test by test |
| topo | 4,389 of 4,393 tests identical; 4 differ | 4,375 of 4,379 tests identical; the same 4 differ |

topo's four are `validate::tests::{ngon_pillows_validate_cleanly, prisms_validate_cleanly, random_op_sequences_stay_tier1_valid_at_every_step, random_sequences_then_teardown_validate_vacuously}`, each inside a `proptest!` block. Control: I ran the four again on main alone at ε 1e-9, and all four differ from main's own first run (14,521 → 15,119; 51,129 → 48,906; 25,336 → 22,759; 21,649 → 19,612 decisions). They draw their own seed per run; they say nothing either way about the unit.

Every suite passed on both sides except sweep at ε 1e-12, where `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row` fails on main and on the head alike: the kernel job's one red row, reproduced on main here.

What the meter cannot see: a raw `sign_within` (it hooks `classify_quoting`; the claim module's two `NO-DECISION` reads are not counted, on either side); a margin whose value moved under an unchanged sign; two decisions of one name trading outcomes inside one test. The counts above differ from the PR body's because the pair differs (main and the frozen head here; `779531e25` and `43992f9f8` there).

## Style, on what the fix pass added

Questions exercised: Q1 (the helper's callers compared expression by expression; the two names the conic census now skips), Q2 (the two `NO-DECISION` markers, both written with their code), Q3 (the mutants; the search's printed counts), Q4 (who cited the tilt, the gate and `Against`: the unit row, the module header, the two filed rows), Q5 (each doc the fix list called false, against the head), Q6 (each choice under "Your call, as chosen"), Q7. Q8 not exercised again: `claim.rs` (449 lines) and `rows.rs` read whole, `extent.rs` only in the diff.

1. `crates/geom-brep/src/claim.rs:225` and `crates/geom-core/src/k_stats.rs:1480` (Q1). One expression, `nearest_to_zero(datum − swing, datum + swing)`, at two sites that must agree for the claim's floor and margin to be the door's. No sentence at either says so. sure.
2. `crates/geom-brep/src/claim.rs:226` (Q2). The marker says the read's "sign is that door's", which is an invariant between two functions in two crates that nothing checks; the `Err` arm beside it is the place it would show. sure.
3. `crates/geom-brep/src/claim.rs:208` (Q7). The door has the range's two ends and hands the deciding door a middle and a half-width, which is what makes MINOR 1. I would have decided the two ends. likely.
4. `clippy.toml` (Q1, and the stance's last bullet). One lint name now fences conic centre reads, frame mints, system libm, anchor places and known points; each family's census has to subtract the others by a regex on the diagnostic's text. The fix closed a count table and bumped another one two files away. sure.
5. `crates/step-import/src/build.rs:575` (Q2). The reason ("the edge's own printed carrier over its own interval") is true and is the whole fence at that site; nothing would notice it going stale if `spec.carrier` stopped being the edge's. That is what a reason at a site is, and it is worth saying once. likely.
6. `crates/geom-brep/src/claim/rows.rs:21` and `:30` (Q7). Two local wrappers named `all` and `some` exist so the rows can hand literal names to the roster's reader; `some` shadows nothing but reads like `Option`'s. unsure.
7. `crates/geom-brep/src/claim/rows.rs`, `an_unsigned_read_is_below_the_distance_and_has_no_side` (Q3). The spline floor is pinned at one point directly above a flat patch, where the control net's box and the surface coincide; a floor wrong on a curved patch would pass. likely.
8. `crates/geom-brep/src/claim/rows.rs`, `a_claim_is_used_only_where_it_holds` (Q7). Ninety lines and eleven separate facts in one row, so a red names the row and not the fact. The lane's own mutant table shows it: seven mutants all red "`a_claim_is_used_only_where_it_holds`". likely.
9. `analysis/oneround/claim-types/apply_meter.py` (Q5). It hooks `classify_quoting`. The PR body calls that "every named decision"; a raw `sign_within` (the claim module's own two, and every `NO-DECISION` site in the tree) is not counted, and the README beside the tool does not say what it cannot see. sure.
10. `analysis/oneround/claim-types/tally.py` (Q3). It drops every cell whose name starts `claim_rows` from the head before comparing, so a moved decision under such a name on the base side would be hidden too. There is none today. unsure.
11. `crates/geom-brep/src/extent.rs`, `KnownPoint`'s doc (Q5). It now says what the fence is, honestly, and at more length than the type: nine lines for a one-field struct, most of them about `clippy.toml`. Mild. likely.
12. `crates/geom-brep/src/claim.rs:142` (Q7). `SomeNonzero` clones a whole `Surface` per claim, and `AllNonzero::at` clones it again per point. For a spline carrier that is whatever a `Surface` clone costs, per known point. Nothing reads these yet. unsure.
13. Class (Q3): "a field D2 added, read back by a row on every type that holds it". Three types hold `against` and `band`, and `at` and `over` each rebuild a claim; rows read them on two of the five places. The same sweep the lane ran for enum arms, one level down. likely.

## Rubric

- **Idiom and structure: 4.** The module is half its former size and says one thing. The floor's round trip and the margin's second read are the two places it works around its own door.
- **Test quality: 4.** Every mutant of the first round that still applies is red, each refusal arm is reached through a public door, and the rows run when the module changes. What D2 added is half pinned.
- **Doc and comment honesty: 4.** Every sentence my first report called false is corrected or gone, and the PR body says what the fence is. `floor`'s doc and "holds every point known on it" are the two that are not true of the head.

## What I executed, and what I only read

Executed: the 8 claim rows on the head; 26 mutants (18 of the lane's list, 13 of them mine from the first round, and 8 new), one run each; 6 probe functions; 5 clippy plants; the CI filter on a `claim.rs`-only diff; the hosted run's three red jobs read from their logs and compared by name with main's nightly (eight shard logs); the tallies of section 6; the five compile-fail snippets compiled apart.

Read only: item 16's timing; the stack overflow's reproduction on main (main's row); the two timing bars' attribution; the interval scalar's behaviour; PR 8972. The tallies are 16 metered suite runs and one control, about two hours of this box.

Isolation: I read `briefs/claim-types-fix-1.md` as asked. It and the filed tilt row name the other review's probe file and summarise two of its bodies (a cone's ruling and a stick; a floor of 1000), and the fix list attributes some items to "one review" or "both". I did not open `briefs/claim-types-review/`, any other review branch, or any PR comment. The job named "closure red reported on the PR" I know by name and conclusion only.
