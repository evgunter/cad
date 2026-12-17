# Merge addendum, PR 8408 @ `2910fc0200` (merge `dd74f2d819` of main `cf50f8350f`, then `df018f986d`, `2910fc0200`)

**Verdict on the addendum: APPROVE-WITH-FIXES.** The merge changes nothing this pass decided and drops nothing of main's. One fix: the re-pinned slit-ring row now says less than main's about main's own reading (m1).

## What I checked
- **Nothing dropped, nothing extra.** `git diff --name-only cf50f8350f dd74f2d819` is exactly the unit's file set less `escalation-question-marks-callee.counts`, which main deleted. No file outside the unit differs from main after the merge.
- **Each of the author's nine points, against both parents (`git show --cc dd74f2d819`):**
  1. `part_distance.rs` differs from `e921a69dc6` by three `// question-mark: not-a-search` comments only. True as worded: each `?` hands the part to the cell reading.
  2. `clearance.rs`: `EngineRefusal` keeps `Sliver{near}` and main's `BandGap` and `BracketBudget`, in the enum, in `payload` and in Display. Both sides whole.
  3. `shell.rs` `cavity_refusal_said`: both sliver arms and main's `BandGap` arm kept.
  4. Census pin 61/19 = main's 60/18 plus `part_gap`'s one read that asks; the note lists both. **Run: the census passes on `2910fc0200`.**
  5, 6. Sweep's gap row and `nextest.toml`: not in conflict on the unit's side beyond the filter keeping both blocks; read, fine.
  7. `narrow_faces_rows.rs`: `df018f986d` is doc only; it says the dip's part is found before the walk and that the walk's bracket also refuses.
  8. `revolved_notch_bodies/rows.rs`: `P` against `T` alone now expects main's `BandGap`; the whole body expects the unit's named part. Main's `Reads::InBand(f, at_budget)` arm is kept in the enum, and main's `at_budget(pose)` helper is gone with its one use.
  9. The slit ring: below.
- **Ruling B on the merged tree.** `held.or(lower_refusal)` still sits behind `violation`, so a proved crossing outranks a held ask refusal and a held ask refusal outranks main's bracket refusals. Both are refusals; no certification is involved.
- **Run on `2910fc0200`** (one gate-profile build), at ε 1e-9, 1e-6 and 1e-12: `share_nothing_rows` (all), `narrow_faces_rows`, `a_proved_crossing_outranks_a_refusal_the_asks_hold` at both scalars, `the_engine_names_a_part_in_the_band_of_the_ls_pair` at both scalars: 9 of 9 pass at each ε. So the slit ring 2K·ε wide is `Embedded` on the merged tree as on main, the hold still convicts, and the turned slab still reads main's `BandGap`.

## Findings
- **m1 (MINOR; row; rewrites another program's row to assert less).** Main's `a_slit_ring_reads_its_slit_by_one_bracket_per_pair` pinned main's reading: the slit faces, which share nothing, refuse `BandGap` with the bracket's lower end in the band at K·ε/2, and with the bracket across the band's edge at K·ε. `2910fc0200` renames it `a_slit_ring_is_refused_by_the_caps_edge_across_its_slit` and asserts the unit's named part instead. After it, no row asserts the bracket on a ring's slit at all: the held ask refusal masks it on the whole body. The re-pin is sound (the body refuses on both trees, the split-count bound is kept, 2K·ε still embeds), but main's subject loses its pin on this body. The row's own helper takes a face subset (`asked!(…, only_caps)`): asking the two slit faces alone would keep main's `BandGap` assertions beside the new whole-body one, as the notch row does with `P` against `T` alone.
- **m2 (MINOR; row).** The K·ε arm accepts a named part with no upper bound on its length, or any `Budget{RunCuts}`, in every pose and scalar; the doc says which pose reads which ("as built at `f64`" named, "otherwise" `RunCuts`) but the assertion does not hold each to its own. A refusal at a cut budget exactly at the band's edge is expected; the pin is loose.
- **NOTE.** `share_nothing_rows.rs`'s module doc still frames the file as the share-nothing bracket's rows; the slit rows are now part-ask rows living in it.
- **NOTE.** The author's claim "no body main certifies refuses on the merged tree" is supported here only by the rows above (2K·ε slit, the hold row, the engine row). I ran no whole suite and no main tree on this head.

## Answers to your four questions
- Does any resolution change what this pass decided, or drop anything of main's? No, on both counts; m1 is the one place main's assertion is lost, in a commit on top, not in the merge.
- Does any body main certifies now refuse, or any crossing now certify? None in what I ran; the order of precedence is unchanged by inspection.
- Is the slit-ring re-pin sound? Sound as a verdict; it says less than main's row said (m1, m2).
- The census at 61/19: correct, and it passes.

## Executed vs read
Executed: one build of `2910fc0200`; the census; nine rows at three ε. Read: the combined diff of the merge in all six conflicted files, both commits on top, the file-set comparison against main. Not done: gates and clippy on the merged head, the suites, the hosted run.
Wall clock: about 45 minutes, most of it the build. Tokens: not shown.
