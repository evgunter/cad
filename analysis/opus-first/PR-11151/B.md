# Review of PR 11151 (frozen head `84156bd10`, merge base `4851b311d`)

## Verdict: NOT-MERGEABLE-AS-IS

The shape is right: the result is a report (`AddedMaterial`) and not a refusal, and the body itself is correct. Four things stop it:
- an overlap can go unsaid;
- a certain overlap can be said that is not there;
- a piece resting in the fill still refuses;
- eight slow-set rows that are green at the merge base are red at the head.

"Rule" below means building `fillet(p) ⊔ q` in the same document and reading its findings. My probes are in `/root/.local/share/cad-work/rev-11151-d/cad/crates/editor-core/tests/review_11151_probes.rs` unless another file is named.

## Findings

### MAJOR

**M1. An added overlap goes unsaid when two bands on two pieces reach one third piece.** `crates/sweep/src/blend/reach.rs`, `note` (:3760) and `holding_whole` (:3813, `held.iter().any(|n| n.solid == solid)`). DEMONSTRATED, sure.
- Neighbours are keyed by the *other* solid alone, so the second piece's overlap with it is dropped.
- Probe `two_filled_pieces_each_say_their_overlap_with_a_third`: two L pieces, with a thin bar q through both fills. Each blend alone says 1 added overlap. Both in one request also say 1, where 2 are true.
- For chamfers the result is `added 1, undecided 0`, so the second overlap is wholly silent. `less_the_overlaps` (`crates/topo/src/census.rs:1418`) drops the census's own overlap on the premise that the door said it.
- For fillets only generic curved-pair "undecided" rows remain.
- f64 and Interval agree. A local experiment that keyed by (band, solid) said 2.
- `AddedMaterial::Reaching`'s doc ("Each other solid it certainly overlaps, once") states the same assumption.

**M2. A certain overlap is said that is not there, when the same request takes off the other piece's corner.** `reach.rs` `read_cells`/`beside` (:4136–4140, `exact = !supports_a_band && …`). DEMONSTRATED, sure.
- The guard covers only the faces that q's own band is supported on. q's end faces still have the corner that is about to go in their boundary.
- Probe `a_corner_that_the_request_rounds_off_overlaps_nothing`: with q's z span (0.25, 0.75) or (0.5, 1.5), round and chamfer, at f64 and Interval, it says `added 1` where nothing overlaps. With z (-0.5, 1.5) it correctly says 0.
- The false finding is loud, and by the PR's own filed row nothing can quiet it.

**M3. A piece that rests on the host within the fill still refuses**, against "never a refusal". DEMONSTRATED, sure (`survey_of_one_piece`).
- A block flush in the corner that holds the fill, or is taller, gives `Blend{NotFinished{TouchInterference}}`.
- A small block flush in the corner, or a block flush on one support, gives `ContactCarry{Stale}`.
- A block butted on the end cap gives `ContactCarry{Unread}` for a fillet. The chamfer builds.
- In all of these the rule builds.
- They refused `FaceClearance` at the merge base, so this is not a regression. But the PR closes `a-fillet-reaching-a-neighbouring-piece-refuses-its-face-clearance`, and neither the body, the README nor DESIGN discloses the limit. The open P3 row on shrunk cap and end faces covers only part of it.

**M4. Eight slow-set rows are green at the merge base and red at the head.** DEMONSTRATED, sure. I ran the same ten rows from one small test binary at both commits, at the default ε.

| Row in `crates/sweep/tests/` | Where it fails | What the head says instead |
|---|---|---|
| `blend_band_reach.rs` `a_circular_band_meters_a_washer_through_its_ring_round_or_square` | :416 | builds (findings not read) |
| `blend_band_reach_rows.rs` `a_concave_boss_foot_refuses_a_hovering_wall_in_its_reach` | :261 | builds, 3 undecided |
| `blend_per_shell_carry.rs` `the_sealed_island_request_builds_at_every_pose` | :406 | builds at the (1,2,3) pose, 33 undecided |
| `a_blend_names_a_line_contact_as_its_site.rs` `a_block_in_a_crescent_refuses_at_the_reach` | :385 | builds, 1 undecided |
| `band_concave_bar.rs` `shapes_the_carve_does_not_build_refuse_conservatively` | :850 | builds, 1 overlap |
| `band_mixed_corner_reach.rs` `a_feature_in_what_the_patch_leaves_as_it_was_refuses_as_a_bound` | :139 | builds, 1 undecided |
| same file, `an_island_entering_the_inset_corners_patch_refuses_and_one_clear_of_it_builds` | :139 | builds, 1 overlap |
| same file, `an_island_entering_the_inset_patch_at_a_non_right_plan_angle_refuses` | :139 | builds, 1 overlap |

- Each expects a refusal between two solids. Where I read the findings (seven of the eight), the new behaviour is right and never silent. What is wrong is the rows.
- All eight are in `.config/nextest.toml`'s slow set, so a default run skips them.
- The body says "741 of 741" and lists "the rest of the slow set" as not run. It does not say that rows there pin what the PR changes. The washer row is in a file the PR edited.
- No hosted check would have shown it: the PR is a stacked draft, and every real job on this commit was skipped.
- The pins that fall with them are held nowhere that I found: the boss foot's reach between gaps 0.06 and 0.075, the washer read through its ring, the ±3e-3 and ±1e-7 patch boundaries, and the crescent.

### MINOR

**m1. Another piece's band can still refuse a blend.** `reach.rs` `read_cells`, `exacts` (:4196–4219). DEMONSTRATED, sure.
- A face of p's solid is read against every reach's core, including those of bands on other solids.
- Probe `a_hole_that_the_request_takes_off_refuses_nothing`: q alone builds. In one request with p's band it refuses `FaceClearance`, or `WhollyInside` for the shorter slot, for round and chamfer. The README says "Another solid of the body refuses nothing".
- Restricting `exacts` to the band's own solid in a local experiment removed those refusals and uncovered a second one: `Naming(Emission "an overlap of added material is at a face its operation's table does not name")`. `added_overlap` (`crates/editor-core/src/checks/at_rest.rs:1583`) can be handed a face that the request consumed.

**m2. Many plain overlaps are only "undecided", and the documents understate it.** DEMONSTRATED, sure.
- Of 80 random boxes per class, those truly overlapping split as follows, certain / undecided: L fillet 33/26, L chamfer 48/19, three-edge corner 48/24. A thin plate or a ring crossing the fill is undecided too.
- Over the curved foot of a post it is 3/20 (30 scenes).
- `boundary_reading` needs one of nine sampled boundary places to be in the core.
- The README's table says a solid "crossing it" is an added overlap, and its *Not yet* and the filed row speak only of curved supports and round faces. These supports and pieces are plane.

**m3. A convex fillet through an overlap says new things.** DEMONSTRATED, sure (`survey_of_material_taken_off`).
- The body says the old overlap "stays the only finding". A fillet through another piece adds 2 undecided rows, one holding the bar's end adds 1, and one with the edge in the other's wall adds 3. The rule adds 0 in the first two. Chamfers add 0.
- The author's row asserts the full claim only for the chamfer. For the round it counts interferences alone, so the gap does not show.

**m4. A recorded touch is also said undecided.** DEMONSTRATED, sure. A chamfer whose fill only touches a neighbour (butted on the end cap, or resting at the trimline) gives 1 recorded touch and also 1 `REACH_UNREAD`. The rule gives the touch alone.

**m5. "Every door now states the material it added" is not true of the draft.** `crates/topo/src/draft.rs:957` ends in `T::finish` and never makes a `Made`. DEMONSTRATED, sure, that nothing goes unsaid: `a_draft_into_another_piece_says_so` shows the draft refusing `Draft{Interfere}`. That is an existing refusal which the rule does not have (the rule says 1 overlap). DESIGN's *Not yet* names only the Boolean.

**m6. Python cannot tell an added overlap from a bounded one.** `crates/pncad-py/src/py/assembly.rs`, `crates/pncad-py/pncad.pyi`. BY-INSPECTION, likely. `faces` is present and `a == b`, and no field says the overlap was added. The `.pyi` docstrings for `faces`, `a` and `b` were not updated, though the Rust docstring was. No viewer or Python test covers it.

### NOTE

- **False "undecided" for clear pieces.** Slanted boxes well clear of the fill (0.04 to 0.14 m) are sometimes undecided, because the face's whole surface is read and not its trim. The looseness is documented. DEMONSTRATED, sure.
- **The certain finding's advice is thinner than the undecided one's.** It offers "move the two apart, or combine them with a boolean". It does not offer a smaller blend, which the undecided text does. DEMONSTRATED, sure.
- **"Adds material" is spelled two ways** in `read_cells`: `reach.chains.iter().any(adds)` at :4088 and `!removes` from `reach.chain` at :4375. A mixed corner's patch could answer differently. BY-INSPECTION, unsure.
- **The band-against-band branch has no test.** The author discloses this.
- **Reds that are not this PR's.** These three fail at the merge base too: `a_rounded_cubes_blends_lean_with_their_cap`, `every_corner_patch_encodes_its_side_and_holds_no_pole_off_a_vertex`, `a_polygonal_ring_decides_at_interval`.
- **Reds not attributed.** I did not run these two at the merge base: `a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed` (it fails at a union, not a blend) and `at_rest_census_verdicts_match_f64_at_interval` (a stale stop on `loft_prism`).

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | added overlap never silent | **Falsified** (M1). For one band against one piece it held: no silent overlap in any random scene |
| 2 | no false overlap | **Falsified** (M2, m4). No false certain overlap in the random scenes |
| 3 | the body is `fillet(p) ⊔ q` | Body held: counts and volume equal in every random scene except over the post, where I skipped the comparison. **Falsified** for findings (M1) and refusals (M3). Names not compared |
| 4 | material taken off says nothing new | **Falsified** for fillets (m3), held for chamfers |
| 5 | within one solid nothing changed | **Held**: 226 blends on 120 random hosts gave identical answers, words and volumes at both commits |
| 6 | no door can leave the question out | **Held** for doors that go through `Made::of`; split and shell by inspection only. The body's wider wording is false (m5) |
| 7 | said once, nothing carried is re-read | **Falsified** in part (m4). I saw no carried pair re-read |
| 8 | scalars and ε agree | **Held where tested**: f64 and Interval identical in all 44 surveyed scenes. ε 1e-6 (38 scenes) and 1e-12 (40) show no difference; the rest had not finished |
| 9 | changed rows right, pins held elsewhere | **Falsified** (M4) |
| 10 | every reader shows it rightly | Editor checks held by run. Viewer by inspection only. Python falls short (m6) |
| 11 | no second implementation | **Held** by inspection |

## What using it showed

- For one blend beside one piece it does what a user wants: it builds, the finding is loud, and it names the faces.
- It breaks as soon as one request touches several pieces (M1, M2, m1). All three come from facts kept per body where the question is per band and per solid.
- The commonest assembly case, a part resting on its neighbour, is the one that still refuses (M3).
- Over curved supports a user mostly sees "undecided", several rows at a time. A blend of an island in a void says 32.
- Scope is right for one PR.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The findings marked ★ matter most.

- ★ **Q5, `crates/topo/src/made.rs:292` and `crates/sweep/src/blend/reach.rs:3760`.** `AddedMaterial::Reaching` promises each overlap "once", and `note` keeps one entry per other solid. The question the type answers is about a pair of solids, and half the pair is dropped at the first step. `holding_whole` repeats the mistake at :3813, so it is a class. Sure.
- ★ **Q3, `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`, the row on material taken off.** The chamfer asserts "only the old overlap", and the round asserts the interference count only. The weaker assertion sits on the case where the claim is false (m3), and no comment says why the two differ. Sure.
- ★ **Q4, the eight rows in M4.** The premise "a second solid in the band refuses" is cited by six test files, and the PR updated only some rows in three. Their headers still teach the old rule, for example `blend_band_reach_rows.rs:238` and `a_blend_names_a_line_contact_as_its_site.rs:367`. Sure.
- **Q4, `crates/topo/src/props.rs`, `AtRestPolicy::finish_made`.** Its doc still says "The door added no material … nothing is said of it". That is now false for the blend, which goes through this gate. Whoever writes the next door reads this first. Sure.
- **Q4, the phrase "every band against every face of the body".** It stands at `reach.rs:1`, `reach.rs:3835` and `crates/sweep/src/blend/mod.rs:38`. Faces of the body's other solids are now read differently, and only by bands that add. Sure.
- **Q4, `crates/editor-core/src/checks/at_rest.rs:1517` and `crates/editor-core/src/checks.rs:361`.** The interference finding is described as between "two arrivals", with one "earlier in gather order". An added overlap has neither. Sure.
- **Q1, `reach.rs:4088` against `:4375`.** Two local spellings of "this band adds material" sit in one function, one read from every chain and one from the first. Nothing says they agree. Likely.
- **Q5, `crates/sweep/README.md`, the table of what the reach says of another solid.** "Another solid of the body refuses nothing" and "crossing it → added overlap" are unconditional, and M3, m1 and m2 are exceptions. The *Not yet* beside it names only the curved cases. Sure.
- **Q2, `reach.rs`, `holding_whole`.** Its comment rests on no face of the solid meeting the band. A face skipped earlier as a support was never read, so the premise is not established there. The code falls through to "undecided", so the comment is wrong and the result is safe. Likely.
- **Q6, `crates/editor-core/src/eval/store.rs`.** Boxing `Taken::Held` is a size fix unrelated to the change. It is harmless. Sure.
- **Q7.** Making the statement a required argument of `Made::of` is how I would have done it. I would have keyed it by the pair of solids. Sure.

## Ratings

- **Idiom and structure: 4/5.** The required `AddedMaterial` argument and the reuse of the shared readings are good; the per-solid key is the one structural fault.
- **Test quality: 2/5.** The new rows are sound for one band and one piece, but eight existing rows went red unnoticed and no row has two bands on two pieces.
- **Honesty of docs and comments: 3/5.** The body discloses a good deal, including that most of the slow set was not run. But "stays the only finding", "Every door" and the README's table claim more than the code does.

## Branch and commit

- Branch `bypiece/review-11151-295fb1c4`, commit `e8e61c63fc43eafeaccb5bd7e467328e7490039c`, pushed. It adds `crates/editor-core/tests/review_11151_probes.rs`, `crates/editor-core/tests/review_11151_one_solid.rs` and their entries in `tests/all.rs`.
- **Some probes are red on purpose**: those for M1, M2 and m1. `random_boxes_are_said_as_sampled_points_say` is also red, only because it counts the false "undecided" rows of the first NOTE as failures.
- The random run: 80 scenes in each of three classes, and 30 in each of seven. No silent overlap, no refusal, no false certain overlap.
- Logs and scripts are in `/root/.local/share/cad-work/rev-11151-d/notes`. My target directory and the merge-base worktree are deleted.

## Not done

- **Slow set.** I ran about 290 of the 429 `sweep` slow rows I picked as likely to hold several solids, and 109 from `editor-core` picked by name. I skipped 132 self-intersection rows. About ten rows hit my 60 s limit and are unjudged. More rows of M4's kind may exist outside my picks.
- **Not tested:** planted faults, families, part instances carried across the seam, contact bands beyond the crescent, requests on part of an edge chain, names compared with the rule's, and the viewer and Python suites.
- **Isolation.** I read no other review of this PR. One wide search printed dual-review log rows about other PRs (4560, 5810). A process listing showed that a `/home/user/rev-11151-r-target` directory exists, with binaries named `review_11151-…` and `sweep_all_mut` running from it. I opened nothing there.

