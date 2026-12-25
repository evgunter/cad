# Review of PR 11151 at head `84156bd10` against merge base `4851b311d`

## Verdict: NOT-MERGEABLE-AS-IS

The ratified rule is implemented and works for one band beside one other piece. Three things block the merge:

- Nine rows of `sweep`'s own suite are red at this head and green at the base.
- A second overlap in the same request can go wholly unsaid.
- A certain overlap is reported where there is none.

No hosted test job ran on this head: all 22 check-runs are skipped except `gate ok`, `change filter` and `merge ref`. The PR is a draft against `bypiece/made-cells`.

Line numbers below are at the frozen head.

## Findings

### MAJOR

**M1. Nine existing `sweep` rows are red at head and green at base.** DEMONSTRATED, confidence: sure.
- I ran them on a clean head build of `-p sweep --test all` and on a merge-base build of the same binary; all nine pass at base.
- Each pins a refusal beside another solid that this change turns into a build. Each is on the nightly-only slow list in `.config/nextest.toml`, and the PR does not edit their files, so neither the per-PR filter nor the PR body's local run reached them.
- The rows:
  - `blend_band_reach::a_circular_band_meters_a_washer_through_its_ring_round_or_square` (`blend_band_reach.rs:416`)
  - `blend_band_reach_rows::a_concave_boss_foot_refuses_a_hovering_wall_in_its_reach` (`:261`)
  - `blend_per_shell_carry::the_sealed_island_request_builds_at_every_pose` (`:406`)
  - `a_blend_names_a_line_contact_as_its_site::a_block_in_a_crescent_refuses_at_the_reach` (`:385`)
  - `a_line_contact_fuses_its_caps_whatever_rings_they_hold::two_rods_in_one_bore_build_their_bore_contacts_in_either_order` (`:259`)
  - `band_concave_bar::shapes_the_carve_does_not_build_refuse_conservatively` (`:850`)
  - `band_mixed_corner_reach::a_feature_in_what_the_patch_leaves_as_it_was_refuses_as_a_bound`
  - `band_mixed_corner_reach::an_island_entering_the_inset_corners_patch_refuses_and_one_clear_of_it_builds`
  - `band_mixed_corner_reach::an_island_entering_the_inset_patch_at_a_non_right_plan_angle_refuses` (all three at `:139`)
- I searched only about 235 of the 5,224 sweep rows (blend, band and reach modules), so there may be more. The editor, verbs, viewer and Python slow sets were not searched.
- In the crescent and two-rods rows (contact fillets that fuse two solids with a third in the horn), the head builds with empty `overlaps` and one "was not decided" line. The base read the block wholly inside the horn as a definite refusal, so a certain reading became an undecided one.

**M2. Two bands on different solids reaching the same other piece: only the first overlap is said.** `crates/sweep/src/blend/reach.rs`, `note` (3760) and `holding_whole` (3813, `held.iter().any(|n| n.solid == solid)`). DEMONSTRATED, confidence: sure. Falsifies claim 1.
- Probe: `review_two_pieces_fills_reach_one_bar`. Two Ls and one bar crossing both fills.
- Each crease alone gives one `Added` overlap. Both in one request give one, at f64 and at Interval. The reference `blend(p1) ⊔ blend(p2) ⊔ q` gives two.
- With chamfer the second overlap is wholly silent: one own finding, zero undecided lines.
- Cause: neighbours are keyed by the other solid only, not by the pair (band's own solid, other solid).

**M3. A false certain overlap when the same request blends the other piece's corner out of the fill.** `reach.rs`, `beside` (4488) with `exact` (4140). DEMONSTRATED, confidence: sure. Falsifies claim 2.
- Probe: `review_a_corner_the_request_rounds_off_is_no_overlap`, the "short block" row.
- An L crease filleted at 0.2 and, in the same request, the other block's vertical edge rounded at 0.2, which takes its corner out of the fill.
- `fillet(p ⊔ q)` reports one `Added` overlap ("meets the end cap of …") at f64 and Interval. The two fillets done separately and then assembled report zero overlaps and zero undecided.
- Cause: the block's end cap is not a support, so it is read exactly, on the pre-blend boundary that the co-requested band removes.
- Variants: the through-block row gives zero own and one undecided line (reference zero); the past-both-caps row gives zero own.

### MINOR

**m1. A piece flush on an L leg inside the band's strip refuses `ContactCarry { refusal: Stale { record: 0 } }`.** DEMONSTRATED (`review_pieces_flush_on_the_legs`, three rows, and random scene seed 4 #27), confidence: sure.
- The reference `fillet(p) ⊔ q` builds. The base refused `FaceClearance`, so this is a changed refusal on a case the rule says builds.
- The open row `work/band/a-blends-shrunk-cap-and-end-faces-are-unnamed-so-a-touch-there-refuses-stale.md` covers cap and end faces, not a support's strip. The PR body and its *Not yet* notes do not mention it.

**m2. Pins given up and not held elsewhere (claim 9).** BY-INSPECTION, confidence: likely.
- `band_reads_three_ways.rs:320`: the concave `WhollyInside` pins (chain Concave, the text "the material its band adds", the named face) are now held by no test.
- `blend_band_reach_oracle.rs:67`: four oracle rows moved from `judge` to `judge_beside`, which accepts undecided. Only the convex row still stands on the in-solid reading.

**m3. Branches no test reaches.** DEMONSTRATED by planted faults, confidence: sure. I ran 14 faults against the PR's editor suite (20 rows) and 12 of those against 55 sweep blend rows.
- Survived everything, my probes included:
  - band–band note skipped (`reach.rs:4447` branch);
  - `OnBoundary`/`Err` of the boundary reading silently dropped;
  - a blended-face `In` said certain;
  - `of_member` made a no-op (`at_rest.rs:1566`);
  - family overlaps emptied (`eval/mod.rs:1466`).
- Caught only by sweep rows, not by the editor suite: surgery dropping the undecided line; the co-request excusal turned off.
- Caught: `holding_whole` off; `beside` never exact; old wire condition (`wire.rs:213`); `corner_in_added` off; convex reading other solids; uncertified said clear; overlaps duplicated.

**m4. The new finding's text and its surfaces are unpinned.** BY-INSPECTION, confidence: sure.
- "adds to one piece overlaps another" appears only in `src`. `refusal_concision_chains.rs` `check_findings` (7909) has no `Added` row.
- Only `ops_over_an_overlapping_assemble.rs` names `Overlap::Added`. The viewer and Python arms have no test, and the PR says those suites were not run.
- `pncad.pyi` (8205–8237) still documents `faces`/`unlocalized` without the new arm, and its "quiet only under…" paragraph does not say an added overlap is never quiet. The `checks.rs:440` `never_refuses` doc omits `Added`.

### NOTE

- **Census noise.** Every fillet near another piece now gives 4–12 identical "could not look … a curved face of one is within reach of the other" lines, and the reference `⊔` gives none in several of those scenes. The blend's own undecided line says "the second"/"the first" with no names. DEMONSTRATED.
- **Records differ from the reference in convex cases** (`review_convex_blends_beside_touching_pieces`, `REVIEW_RECORDS=1`). `blend(p ⊔ q)` holds two rows (the carried face–face row plus an edge–face row citing it). The chamfer reference holds one decided row; the fillet reference holds none and an "unrecorded Rest contact" line. Findings and volumes agree. DEMONSTRATED.
- **Claim 6 is narrower than stated.** The Boolean and Draft doors pass `topo::MadeRead::default()` without `Made::of` (`verbs/src/run.rs:368`, `:601`). `validate_made` returns early, dropping `made.added`, at `validate.rs:13795`. A draft leaning a wall into a neighbour refuses `Draft { error: Interfere }` — loud, and outside this diff. BY-INSPECTION plus one probe.
- **Coarseness.** `holding_whole` reads only the first link's mid-crease point, and a corner-patch overlap names the first link's band face. BY-INSPECTION, unsure whether reachable.
- **Tracker.** `work.py lint` passes. `work/STATUS.md:3669` still shows the fixed issue as dispatched, which is expected since it is generated on main.

## Claims

1. **Never silent — falsified** (M2). Otherwise held: over 2,000 random prism scenes (seeds 1–8 × 250, plus seed 21 × 60 at Interval) against my sampled-point oracle, no silent overlap.
2. **No false overlap — falsified** (M3). No false certain overlap in the random scenes; a touch-only piece on the arc gives zero own.
3. **As `fillet(p) ⊔ q` — held for body, volume, cell counts and finding count** in the catalogue. Not held for records (note above), for the flush case (m1), or where the head says undecided and the reference is certain.
4. **A material-removing blend says nothing new — held.** Eight convex scenes, fillet and chamfer: zero own, interference as before. The base refused all of them.
5. **Within one solid nothing changed — held by inspection.** Not separately run beyond the 46 sweep blend rows that pass.
6. **`AddedMaterial` makes silent addition impossible — held for blend, shell and split by inspection; overstated for Boolean and Draft** (note above).
7. **Recorded or said exactly once — held where tested** (the duplicated-overlaps fault is caught; no doubles in random scenes). Carried-pair re-reading not tested directly.
8. **f64 / Interval / several ε — held for f64 against Interval** in every probe and 60 random scenes. **Several ε not tested**: the 1e-6 and 1e-12 runs did not finish.
9. **Changed rows changed rightly — falsified** (M1: nine unchanged rows now red; m2: pins lost).
10. **Surfaces show it rightly — held by inspection** for the `Overlap` matches (`checks.rs:1059`, `:1092`, viewer `frame.rs`, pncad-py `assembly.rs`). Not tested by running the viewer or Python.
11. **No second implementation — not held in two places** (see Style).

## Scope and ergonomics

- The common case works well: one fill reaching one block gives a body equal to the reference and one finding naming the blend face and the reached face.
- Decisiveness: of 1,300 clear-or-deep random scenes in seeds 1–6, about 16% of true overlaps (87 of 558) and 7% of clear ones (54 of 827) are said "not decided". Every undecided clear scene was a turned block, up to 0.13 from the fill.
- The undecided line is hard to act on. It names no faces and sits among the identical curved-census lines.
- The finding's recourse ("move the two apart, or combine them with a boolean") cannot be quieted, by design. The open row `an-overlap-of-material-an-operation-added-cannot-be-quieted` covers that.

## Style

Exercised Q1–Q8.

- **(matters most) Q3/Q5, second implementation.** `reach.rs:4488` `beside` is a near-parallel of the in-solid reading, differing in the sheet clip and the final boundary reading. `surgery.rs:1223` `corner_in_added` is a second definition of "inside the added material" next to the reach's own. This is the class behind M3: two readers of the same band that can disagree. Confidence: likely.
- **(matters most) Q4, an invariant held by callers.** `reach.rs:3988` `Reached` returns neighbours that are incomplete until `holding_whole` (3782) is called. There are two call sites, `surgery.rs:870` and `reach.rs:4667`, and nothing in the type says so. Confidence: sure.
- **Q2, key too coarse.** `Neighbour` carries the other solid but not the band's own, and `surgery.rs:1217` re-derives the own solid the reach already knew. This is the class behind M2. Confidence: sure.
- **Q6, stringly reason.** `surgery.rs:1204` `REACH_UNREAD` is a prose constant carried under the reused reason `MayOverlap`. The test `blend_band_reach_oracle.rs:72` matches its prefix with `starts_with`, and my own probes had to do the same to tell the blend's line from the census's. Confidence: sure.
- **Q7, repeated work.** `FaceBoxes::of(body, band)` is built at `reach.rs:3804` and again at `:3974` for the same band. Confidence: sure.
- **Q1, naming.** `Overlap::Added` findings set `a == b` (the blend's output copy), so "two copies" in the Python stub and the `a`/`b` docs no longer describe every finding. Confidence: likely.
- **Q8, tests.** `ops_over_an_overlapping_assemble.rs:1183` asserts `undecided > 0 == unread`, which checks presence, not which pair or how many. Confidence: likely.

## Ratings

- **Idiom and structure: 3.** The typed `AddedMaterial` argument and the single `MadeRead` path are clean, but the reach keys by the wrong thing and leaves completion to callers.
- **Test quality: 2.** The new rows catch 7 of 14 planted faults, nine old rows were left red, and the finding text and the family, viewer and Python arms are unpinned.
- **Honesty of docs and comments: 3.** The *Not yet* rows for curved supports and quieting are candid. The "suites ran" claim holds only for the default filter, and the flush refusal and the lost pins are not said.

## Branch, commit, and what I did not get to

- Branch `bypiece/review-11151-kx7q`, commit `491050b4f26107f01f8db4d813eb4c02678f3809`.
- Probes: `crates/editor-core/review-11151/probes.rs` and `root.rs`, test target `review_11151`.
- Final clean run: 5 probes pass; 3 fail, which are M2, M3 and m1. The last commit only prepends doc-comment lines listing the nine red rows and was not rebuilt.
- The planted-fault toggles were never committed; the patch is at `/root/.local/share/cad-work/rev-11151-r/notes/mutants.patch`. The target directory is deleted and the base worktree removed.
- Not reached:
  - the viewer and Python suites;
  - the full sweep and editor `all` suites (so "741 of 741" is unverified beyond the subset above);
  - random scenes with curved supports or curved pieces;
  - family/part and carried paths in the editor;
  - multi-ε comparison;
  - `blend_carries_contacts` (its module chain did not fit my test target);
  - kernel-level probes below the editor API.
- Isolation: I read nothing another reviewer wrote. The build-slot status line showed another agent's process command line and nothing more.
