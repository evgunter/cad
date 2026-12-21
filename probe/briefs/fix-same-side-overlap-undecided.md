# Fix list: an aligned pair whose area does not read is named (PR 9693), after its review

You are the implementer of PR 9693 (`boxfinish/same-side-overlap-undecided`). One FULL review read `b27eb98244` and returned NOT-MERGEABLE-AS-IS, narrowly. The code is a sound, strict improvement on main: every moved finding is explained, nothing honest is newly refused, and the hosted gate is green. What cannot merge is the claim that the row is closed. This is the ONE list to act on, the orchestrator's adjudication of the review. `docs/prompts/implementer-discipline.md` still binds you, including the foreground rule: never arm waiters or background chains for your own builds or tests, and launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground.

**Before anything else**, merge main into your branch. Then merge the review's rows: `boxfinish/review-ssov-weights-seal` @ `42717c96a7` (`crates/topo/src/census/same_side_review_rows.rs`, five rows):
- Two are red on the head: `a_brick_clear_in_a_hole_reads_no_overlap_or_is_named` and `a_plug_filling_a_hole_reads_no_overlap_or_is_named`. They are M1.
- One is red in its `Sym` half: `opposed_walls_over_a_box_wider_than_the_band_may_overlap`. It is the filed opposed-pair row's pin (item 6). It stays `#[ignore]`d with a pointer to that row, unless item 6 is done here.

A review row that a fix below turns red is the point of the row: change the code, not the row, unless the row asserted what the fix rightly changes, and then say so.

## Must-fix

1. **Name an unread aligned pair whether or not a touch escalates, and do not refuse a disjoint one.**
   - The defect: `found.unread` has one reader, `Declared::absorb`, which pushes `unread_finding` only where a sweep lane escalates on the two faces' cells. An unread pair with no escalating touch leaves no finding, on the head exactly as on main. The review shows three cases:
     - a brick clear in a through hole, tops coplanar: `Err(Region(Escalated(.. margin -0.25 ..)))`, recorded `(Area, MayOverlap)`, census `[]`, and `validate_pseudomanifold` is `Ok`;
     - a plug filling the hole exactly: two pairs, margin 0.0, neither named;
     - your cubes at scale 400, `d = eps`: two `(Area, ThinInBand)` pairs, unnamed.
   - The unit's done-when, "no undecided overlap is read as no overlap", is unmet. So are the arm's doc ("the pair's own one finding … never 'no overlap'"), the PR title and the test doc.
   - Fix: every aligned pair whose area does not read is named.
   - Naming it unconditionally must not refuse an honest body that today reads clean. The brick clear in its hole is one: its faces are a quarter clear of each other, and the reading escalates only because it asks for an area that is exactly zero. A pair whose faces are apart by more than the band reads no overlap, decided by separation and not by area. Decide that first, through the census's existing separation reading if one serves; say which you used.
   - The plug filling the hole exactly is in band and already loud on other findings; naming it is right.
   - Re-take the measurement: for your fixtures, the reviewer's, and the census and validate slices, report which bodies gain a finding and which lose one. Any honest body that newly gains a finding goes in your report by name.
   - Make the arm's doc, the test doc and the PR title say what is true after the fix.
2. **The texts name the cause the arm read, through one classifier.**
   - The defect: every `SameSideUnread` says "…cannot be read. Recourse: move one of them clear of the other's boundary by more than the band, or onto it". That holds whatever the `Err` was. A plug shifted mid-band, a plug set exactly, and a brick a quarter clear give the same `chart_region_area` rejection, and neither recourse cures it. Over a `Sym` box 1e-3 wide, "by more than the band" is not the recourse either.
   - `flush_pairs` reads the same `Err` by cause (`FLUSH_MEETING_UNDECIDED`, `FLUSH_UNREAD`, `FLUSH_NORMAL_FAULT`, and a kernel fault as `CensusUnsupported{ChartRegion}`). The census arm folds all five into the band text, `NormalFault` included, so whose fault it is is not plain (`[loud-failure]`).
   - Fix: one reading of `same_side_overlap`'s `Err` by cause, used by both the aligned arm and `flush_pairs`. `aligned_unread`'s doc already calls itself "the one reading both … give it". The finding carries the cause. A kernel fault is a kernel fault, not a band text.
   - `UnreadPair.read` / `UnreadOf` then carries or is replaced by the cause, not a text-picker beside it. `UnreadOf::Carrier`'s doc ("Door 1 read the two carriers in band") is narrower than its use (Door 1 escalated or read `Distinct` is `Carrier` too). Make it true.

## Fixes

3. **The gather drops only what it says.** `crates/editor-core/src/product.rs` `gather_into`'s retain drops every census `CensusUndecidable{Face, Face}` on a pair the flush door names, not only the arm's area finding. Arm 1's `CurvedWithinReach` / `LoneLoop` / `NoSoundReach` on that pair goes too. Where the flush finding is `CensusUnsupported`, the pair loses its only `MayOverlap` `CensusUndecidable`, which `checks/at_rest.rs` `undecided_pair` reads as evidence.
   - Drop only the arm's area finding, on a pair the flush door names for the same reading. After item 2, the same cause.
   - Key it through `named_face_pair`, not an inline `min`/`max` forty lines above it.
   - Build a fixture for the case the comment did not cover, if one can be built; else say why not.
4. **The second concatenation site.** `crates/step-import/src/lib.rs` `gate3_findings` does `findings.extend(flush.findings)` over the same census, so a pair both doors name is two findings in `TierInvalid.errors`. Use one de-duplicating helper for both sites, with a row at step-import.
5. **Rows that tell one finding from none.**
   - `asm_r2b_assembly.rs` `row4_b…` asserts no pair twice, one thin pair, and kinds, never which pairs. Two mutants pass all 202 rows of the slice: one that drops both doors' findings for a pair, and an order-sensitive key. Assert the pairs expected.
   - `row4_b`'s doc ("the cube's vertical edges … escalate … so it stands") is false on the head: the row holds 0 `CensusEscalated`, 60 before. That half of its `CensusUndecidable | CensusEscalated` assertion is dead. Fix the doc and the assertion.
   - The `(Area, ThinInBand)` branch is pinned now by the review's row. Also say which of main's rows read it: `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug` now turns 100 escalations into 4 `ThinInBand` findings.
   - Fixtures are one family (cubes): the brief's "fixtures say which arm reports each pair" wants more than the family where the sweeps escalate. The review's hole fixtures count.
6. **The opposed pair thin over a box: raise it to P1.** `work/boxfinish/an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band.md`: set `priority: P1`. The review's claim 7 demonstrates it on main and the head alike:
   - Setup: a unit cube and a brick `[1−d, 2−d] × [¼,¾]²`, `d ∈ [−1e-2, 1e-2]` at `Sym<Interval>`.
   - The census's whole output is one `CensusUndecidable{Face, Face, ThinInBand}` ("hides no overlap thicker than the band"). That switches arm 2's probe off while members sink the brick 1e-2, a million bands.
   - It is a false certificate over a box. Record the numbers in the row.
   - Fix the row's sibling sentence about `thin_overlap`: an `Err` there reads "not thin" → `MayOverlap`, as your own sweep says. `drop_shadows`' `near` is right.
   - Do not fix it in this PR unless it falls out of items 1–2. The orchestrator dispatches it next, stacked on this branch.
7. **The README page.** `crates/topo/README.md` "Unread pairs." defines an unread pair as one "whose carriers Door 1 reads in band". A decided-carrier pair whose area does not read is now one too. Re-word it to the code: this is a clause that follows an approved code change, and it lands with it. The PR body says what moved in that page and why it is not a new decision, citing its provenance (`git log -S`).
8. **Small.**
   - `.config/nextest.toml` is GREEN's: add the timing comment line its neighbours have, name it in the body's Territory section, and add a dated note on `work/green/log.md`.
   - The row's body cites `census.rs:6554`; the arm is at ~7459. Cite by name, not by line.
   - `same_side_undecided.rs` `read()` copies the arm's closure. Call one shared function, so a change to the arm's call is followed.
   - `assert_reported` requires arm 2's solid refusal, which is this fixture's, not the change's (the `[−eps, eps]` box has none, correctly). Say so at the helper.
   - The product comment's "says less, as the flush door carries the cause it read" goes with item 2.
9. **Look for the class.** "A list recorded for one conditional reader" is how M1 escaped a sweep shaped for `Err`-as-absence. Look at `FacePairs.apart` and `pass.held` for the same shape. File a row for any hit; say in the body what you found.
10. **Two slow rows the review met red.** `coincidence_door::a_bushing_stacked_on_its_own_axis_glues_its_walls` and `…::two_copies_on_one_axis_glue_their_walls_on_one_axis` are red at the head with the PR's two changes switched off: proof classes `Assert`/`Budget` where `OneConstruction` is expected. Run them on main. If they are red there, check whether a row names them (grep `work/`), and file one under `work/green/` if none does. If they are red only on this branch, they are this PR's.

## Left as notes (no change asked)

- `PairUnread` after Door 1 (`_ => continue`): no silent route was found, and the builders refuse outside the session box first.
- Cost: none measurable (0.99–1.05×).
- The two `boolean::` reds are on the merge base too.

When done: push, then report the head SHA, the measurement of item 1 (bodies gaining or losing a finding), a mutant table (each mutant → the rows red under it, including the review's five), and what you filed. The reviewer then reads the delta.
