# Fix list: the replay switch (PR 9610), after its review

You are the implementer of PR 9610 (`boxfinish/replay-switch`), frozen at `2b53c40b38` for review. Two reviews are in. This is the ONE list to act on; it is the orchestrator's adjudication of both. `docs/prompts/implementer-discipline.md` still binds you.

**Before anything else**, merge both review branches into yours: `boxfinish/review-replay-switch-1` @ `5c468a361f` (8 rows: `crates/topo/src/over_base_review_rows.rs`, `crates/editor-core/tests/review_replay_switch_rows.rs`) and `boxfinish/review-replay-switch-2` @ `c79d5178b4` (3 rows, the same topo file name). Keep one copy of the moved-pair row (both wrote one) and every other row, then fold the topo rows into `over_base::rows` or keep the file, as reads best. A review row that a fix below turns red is the point of the row: change the code, not the row, unless the row asserted what the fix rightly changes, and then say so.

## Must-fix

1. **A dual still asks the session box of the DUAL body.** `Framed::asked_where_it_stands` (`editor-core/src/eval/framed.rs`) calls `topo::session_box_at(self.body(), ..)`, and `graft_placed` (`topo/src/boolean/combine.rs`) calls `finish::moved_and_asked(src.body(), ..)`. At a dual both get `&Body<Dual>` through the pair's `Deref`.
   - Over the node-for-node row's documents, `session_box_at` ran at a dual 115 times and `asked_after_isometry` 18 times.
   - With the base's own asks switched off at a dual, `a-copy-past-the-box` and `copies-apart-assembled` still refuse `PastSessionBox` at `Dual64`, so that verdict is decided on the dual body.
   - This is the unit's central claim (DESIGN `DUAL-DESIGN` DL3: a reading of a verdict takes the base body) and the unit's "deleted here: the session-box ask in a dual's move".
   - **Make the ask at a dual the base's by type.** A generic door asks the finished body (through `FinishedBody` / `LeafBody`, or a method of your design), and the pair answers from `base()` under the base's isometry. No door remembers to call `base()`. Sweep for every other generic caller of `session_box_at`, `moved_and_asked`, `asked_after_isometry` and the box family on a `T::Finished` / `T::Leaf` / `F: FinishedBody` body, by the wider pattern of item 7, and list the hits and their disposition in the body.
   - Add a row red under a dual-side ask (switch the base's ask off at a dual: it must part).
   - The move row's closing text (`a-move-at-a-dual-asks-the-session-box-…`, "nothing asked of it"), the node-for-node file's module doc and the body's guard list follow.
2. **The node-for-node row cannot fail on the finish gate.** All 5 of its refusing or poisoned nodes are session-box asks and a poisoning; none is a `NotFinished`. It compares a variant name cut from `Debug` (`standing()`), and `refused >= 4` is its floor.
   - These mutants are green on it and on both crates' fast sets: `skip_box` (the base's finish, from a dual's, skips the box), `skip_join` and `skip_volume` (check 11 or 7 skipped at a dual), `drop_records` / `drop_contacts` (a dual's finish hands the base no records), `drop_carried` (a `⊔` graft's carried records dropped in `copied_assembled`), `no_flush` (a dual's flush answers empty), `no_census`, `drop_rows` (the copy stores no chart row).
   - **Fix:**
     - Add documents to the comparison that refuse `NotFinished` at `f64`, one for each gate check family a document can reach (the lifted-corner brick, the inside-out wedge and two outer shells under one solid are candidates).
     - Compare refusals whole, findings included; `standing()` goes.
     - Make each mutant above red under some row, or say at the row why it cannot be.
     - Report a table: mutant → the row that is red under it.
   - The unit calls this comparison the strongest test the design will have, free only until the request unit deletes the record.

## Fixes

3. **"Finding for finding" is false where the copy refuses.** On a brick with one corner lifted, `f64` and `Interval` name 4 findings, while `Dual64` and `Dual<Interval>` name 1: the first curve slot the copy reaches, which is among the base's. State that in `NotFinished`'s doc ("every finding the gate made, none folded"), at `CopyOutError::finding`, at `over_base::copied`, and in the body.
4. **The far brick at a finish** refuses `EdgeCertification { OutsideSessionBox }` at `Dual64` against `f64`'s `OutsideSessionBox { walls }`: the copy's edge door shadows the base's box check. State that in the body. The body's "the far brick no longer builds at a dual" is also wrong: the edge door refuses that brick at every scalar, `f64` included, so it is no regression. (The review brief said `f64` builds it; that was the brief's error.)
5. **Seven of `CopyOutError::finding`'s eight arms are unpinned.** Swapping every arm but `Edge` for an unrelated finding is green on the whole topo fast set. Pin each arm. If an arm cannot be reached from a body a door builds, say so at the arm, with the reason.
6. **`r2_m10_di_probes`' census equality compares empty lists**: the corpus's `f64` census is empty. Give it a document whose `f64` census is not empty, or delete the assertion.
7. **The Deref count.**
   - `T::Finished|T::Leaf` misses `F: FinishedBody`, `Self::Finished`, `<T as AtRestPolicy>::Finished`, `F::Finished` and `impl LeafBody`.
   - One review counts 99 lines in 25 files plus 161 lines in 36 by the other spellings; the other counts 260 lines in 41 files for `::Finished\b|::Leaf\b`, and 33 src files that name the two traits.
   - Re-count with a pattern shaped at those gaps, say what it still cannot match, and put the count in the body and on the Deref row (`a-finished-body-hands-its-dual-body-to-every-reader-through-deref`).
8. **Cost.**
   - Re-takes give 1.23 (default rayon) and 1.26 (one thread) at CI's profile, best of three over the corpus, and 1.19 on an instrumented build; the body says 1.17. Per document up to 1.71 (`axis_projection`).
   - The probe's doc says `--release`; the body's command does not.
   - Give one figure, with its exact command and profile.
   - The unit says the cost is measured on the corpus and the tour; the tour was not. Measure it, or file a row.
   - At the claim site, say how the number is re-taken or why it cannot be guarded (`docs/prompts/reviewer-style-lane.md` Q6).
9. **Coverage the hosted run did not reach.**
   - The change filter skipped `demos (tour + wild)`, `interval` and python. The slow set ran only the 64 tests the diff edits. Sweep's 21 slow dual rows ran nowhere.
   - The unit asks for the list of fixtures that now refuse, over the 53 files that call doors at a dual; the body lists three, from the topo, sweep and verbs binaries.
   - Run:
     - the tour;
     - sweep's slow dual rows;
     - every test binary that calls a door at a dual.
   - Use `probe.yml` for anything long. Then list what refuses now, with its cause, or say that nothing else does.
10. **Stale prose.**
    - The PR's sweep pattern could not match these passages:
      - `editor-core/src/product.rs` (at a dual "tier 2 alone, a replay carrying no verdict");
      - `editor-core/src/stackup.rs` ("gates structurally absent at a dual");
      - `topo/src/finish.rs`: `CensusedLeaf::Finished` ("one allocation"), "a dual, whose taker finishes nothing", and `MOVE_LOGS_ITS_ASK` ("at a replay");
      - `topo/src/census.rs` ("a dual runs none"; "at a dual, tier 2 alone");
      - `topo/src/props.rs` ("the dual's replay");
      - `topo/src/copy_out.rs` module doc (its caller is the role read; "the finish that will gate the copy is the switch's");
      - `topo/src/pieces.rs` ("at a dual carries no verdict");
      - `topo/src/validate.rs` ("so the dual result gate asks it too");
      - `over_base.rs`'s "every verdict a reader takes is the base's" (true once item 1 lands; re-read it then).
    - Fix each.
    - Sweep again with a pattern shaped at the gap (dual + tier 2, replay, "no verdict", "runs none", "structurally absent"). Report the pattern and what it still cannot match.
11. **Residue to file, each as a row on the slate whose ground it is.**
    - **The nested nominal build.** A dual build of a trace-reading profile runs a whole nominal `f64` evaluation inside itself: 4 finishes against 2 on the traced boss, pinned by a review row. This is the finish-count row's unpinned second exception; pin it there too.
    - **Claim 11b.** One consumer of a refused section-pair verdict, the sphere extent scan in `boolean/ops.rs`, goes on past the refusal on its own closed-form read. This is unconfirmed: check it, and file it if it holds.
    - **Claim 11c.** The profile arm runs the trace at `f64` over the nominal, then at the dual guided by its record. Over a point box off the nominal, the dual pass traces inputs the in-node `f64` pass did not. Say in the body whether that holds, and file it if it does.
    - **The gather's double copy-out.** A gather at a dual copies its aggregate out twice (`flush_at_rest`, then `finish_assembled`), and each finish completes the copy's rows again. File a P2 cost row, or add it to the role-read row.
    - Also: the pcert row says "the switch's review" found the end-parameter defect, but the author did; fix it. And add your scratch copy-out count (3 in the union plus 1 per operand's finish, against the row's 6) to the role-read row.
12. **`hollow_island`'s `every_verb_refuses…` now calls no verb**, and the split's `Pieces(Crossing|Overlapping)` refusal is reached by no verb-level row. Rename the row to what it reads, and restore a verb-level witness of the split's refusal, or say why none can reach it now.
13. **One maker for the pair.** `OverBase::new` takes any two halves, at ten sites; `props.rs` spells `Arc::new(OverBase::new(Arc::clone(dual), base))` eight times; `finish_completed` and `leaf_completed` differ by one call. The match Ev asked for ("by construction and only produced there") is held by each caller. Give the pair one maker that takes the dual body and does the base's finish itself, so a pair cannot be formed from two unrelated halves. As a drive-by, de-duplicate `into_body`, `records` and `moved_by` across the pair's `FinishedBody`, `LeafBody` and inherent impls.
14. **The restated tier-3 premise** (`over_base.rs`, top) is true of a finished pair. At an `Interval` base, a leaf pair's base is tier 2. Say which pairs it holds of.
15. **Refusals decided on the dual body before any copy.** A dual's `finish` runs tiers 1 and 2 and row completion on the dual body first. `moved_dual` can refuse on the dual's own completion after the base's move passed. Either decide these on the base, or name each in the body's guard list as by convention, with what it can refuse.
16. **Unsure points; say what you find, no change asked unless you agree:**
    - `props.rs`: a finished leaf and its body are two `Arc`s at a dual where `f64` shares one.
    - `over_base.rs`: `any(OutsideSessionBox)` after an equality with the base may add nothing.

## How to finish

- Push as you go. Merge main before the final head. Mark nothing as done that a row does not show.
- Report ONE message to the orchestrator (`send_message`, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines:
  - each item's disposition;
  - the mutant table (item 2);
  - the sweep hit lists (items 1, 7, 10);
  - the rows filed;
  - the new head and its hosted run, at step level.
- Then hold: the review delta read runs on that head.
- First, within ten minutes: one line with your estimate.
