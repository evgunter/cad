# Fix list: the replay switch (PR 9610), after the delta read

You are the implementer of PR 9610 (`boxfinish/replay-switch`), at `4e15dd6914`. Both delta reviews are in: each approves with fixes, and neither found a code defect in what the fix pass changed. This is the ONE list to act on; it is the orchestrator's adjudication of both. `docs/prompts/implementer-discipline.md` still binds you. There is no further review round: the orchestrator reads what you push.

**Before anything else**, merge `boxfinish/review-replay-switch-2` @ `b7fb4db705` into your branch. It adds `crates/topo/src/over_base_delta_rows.rs` with two rows (items 3 and 2 below); fold them into `over_base::rows` or keep the file, as reads best. The other review pushed no rows.

**Never force-push, on any ref, scratch refs included** (CLAUDE.md, merge-only). The last pass force-pushed `boxfinish/replay-switch-probe-{a,b}`. Point `probe.yml` at a new branch name instead.

## Must-fix

1. **Whose ask it is rests on convention, and the body says a row holds it.**
   - **The body's claim is false.** It says the three rows go red "under a dual-side ask". Take the mutant `no_ask`, as the last brief worded it: the pair's `asked_at` and `placed_image` call `session_box_at` and `moved_and_asked` on the pair's own DUAL body. Under it, every one of these stays green:
     - `over_base::rows::a_placement_and_a_graft_at_a_dual_ask_the_box_of_the_base`;
     - the node-for-node row;
     - all eight of `review_replay_switch_rows`.
   - Only `ask_off`, where the pair asks nothing at all, turns them red. Both decide alike on the value channel, so no row tells the base's ask from the dual's.
   - **Hold it by type.** Today the trait holds it only where a caller goes through it:
     - The trait's DEFAULT bodies of `asked_at` and `placed_image` ask the body itself, so a third impl that forgets the override asks its own body. Give them no default, or a default that cannot reach a dual body.
     - `topo::session_box_at`, `finish::moved_and_asked` and `topo::graft_placed` are `pub` and accept `&Body<Dual>` off the pair's `Deref`. Bound them, or narrow them, so a dual body cannot be passed.
     - Where no bound can say it, state at the site why not. Then add the site to the module doc's guard list.
   - **The edge door decides the box on dual numbers.**
     - Where: `geom-brep/src/session_box.rs`, `past_the_box_as` (about lines 126 and 136).
     - How often: 6,082 calls at a dual over the corpus.
     - Why it matters now: no verdict rests on it, only because the copy's edge door repeats the check at the base. The guard list does not name it.
     - Make that decision the base's. Failing that, name it in the guard list with the reason.
   - **Correct the sentence** in the body, in the row's doc and on the move row. Add a row that parts a dual-side ask from the base's only if some fixture makes the two decide differently. If none does, say at the row that the type is what holds it.

2. **`CopyOutError::finding`'s pin restates the match** (item 5 of the last list, half-fixed).
   - **The pin.** `each_refused_copy_reads_as_its_bases_finding` goes red if an arm is edited. It says nothing about what the base's validator makes of the same defect. Only the `Edge` arm is held against the base, by the lifted corner.
   - **Where a fixture builds the defect**, hold each arm against the base's verdict on the same body, as `Edge` is held. The second review's `an_approximating_face_stops_a_copy_to_interval_as_unfitted` is one such row: it stops the copy at `Dual<Interval>`, and at `Dual64` it does not.
   - **Uncovered arms.** `Row`, `Approx` and `RowCarrier` are reachable and have no body-level row.
   - **Check every "unreached" reason before you keep it.** `ApproxUnfitted`'s is false. `copy_out.rs` (about line 183) says every base scalar holds the offset fit, but `Interval`'s `offset_fit_lane` is `None` (`props.rs`, "derived at `f64` only"). Find whether a door builds an approximating face at `Dual<Interval>`, and say what you find.
   - **The table pin.** Once the arms are held against the base, delete it if it adds nothing beyond the match.

## Fixes

3. **`skip_box` has a red row.**
   - The second review's `an_apex_past_the_box_refuses_at_a_duals_finish_by_its_bases_box_check` uses `cone_cap_in::<T>`, which builds at every scalar. It is green at the head and red under `skip_box`.
   - The sentence at `a_far_body_at_a_duals_finish_…`, "no fixture at every scalar builds one", is false; correct it.
   - Correct the body's mutant table the same way.
4. **The engine-names gate is met by hiding the name.**
   - What was added: `From<MoveError>`, `From<BooleanError>` and `TryFrom<PlacedGraftError>`, so that `finish.rs` does not name `PlacedGraftError`'s variants.
   - What did not change: the dependency. Only the gate no longer sees it. The `TryFrom` has one caller, a test.
   - Remove whatever conversions exist only to keep the count down. Let the gate count the dependency, and say in the body what moved.
   - Keep a conversion only if you would write it with no gate, and say why in the body.
5. **`topo::graft_placed` is `pub` with no production caller**, and its doc is stale (`combine.rs`, about line 378). Narrow it or delete it, and correct the doc.
6. **`placed_dual` maps twice.** It builds the base's whole placed image only to ask it, drops it, then maps the dual body: two maps per placed graft at a dual. Ask only what the decision needs, or put the cost on the double-copy row with a measurement.
7. **`Pieces(Overlapping)` is reachable.**
   - The false sentence: "No verb reaches the split's `Pieces(Crossing|Overlapping)` refusal at any scalar".
   - The counterexample: `editor-core/tests/ops_over_an_overlapping_assemble.rs` (about lines 327 to 334) asserts `Split(Pieces(Overlapping…` from a document's split, at `f64` and `Interval`.
   - Correct the sentence in `hollow_island.rs` and in the body. The rename itself is right.
8. **The sphere extent scan drops a section verdict.**
   - `sphere_faces_apart` (`ops.rs`) runs `walk_pairs` and collects each pair's `verdict.err()`.
   - `sphere_extent_scan` takes the first of them as `held`. Where its own circle read answers `FaceContainment::Out`, it goes on with that refusal dropped.
   - This happens at every scalar and is not this PR's defect.
   - File it as an issue on the slate of the program that owns `ops.rs` (`python3 scripts/work.py territory --files -`). Correct the body's account of it ("consumes no section verdict").
9. **`r2_m10_di_probes::own_document_…`.** Its tight-ε arm compares no gate refusal. Either make it compare one at 1e-12, or make its comment say what it does compare.
10. **"Only by `over_copy` or `stepped`" is not exact.**
    - Five struct literals also build a pair: `finish_assembled_completed`, `leaf_assembled_completed` (twice), `leaf_census` and `moved_pair`. Route them through the makers, or state the claim as it is: no pair is formed outside `over_base.rs`.
    - `records`, `moved_by`, `asked_at` and `placed_image` are written twice, once per trait. Give them one home, or say at the second copy why there are two.
11. **Cost.**
    - The ratio has read 1.17, 1.18, 1.19 and 1.18 on four boxes and loads.
    - Per document it ran 0.79 to 1.83 beside a compile. The body's 1.02 to 1.45 is one box's reading.
    - State the ratio as measured over those reads. "No bar could hold" is true of the milliseconds and overstated for the ratio: guard the ratio, or say at the claim site why it cannot be guarded (`docs/prompts/reviewer-style-lane.md` Q6).
12. **The Deref count** does not reproduce:
    - one review counts 279 lines in 44 files;
    - the other counts 232 lines in 45 files, and 290 in 57 by a wider pattern;
    - the body says 207 in 33, or 259 in 56.

    Give the exact pattern, and what it cannot match, beside the number, so anyone can re-take it.
13. **Rewrite the PR body in place; do not append to it.** It must stand alone, telling someone who reads only the body what the PR does now. Stale today:
    - "finding for finding";
    - "a refusal of the same kind";
    - 1.17 with its old command;
    - "121 lines in 30 files";
    - "This holds by type" with the old guard list;
    - the old `hollow_island` names;
    - "the tour was not measured".

    Also stale:
    - In the tracker, the unit's `## Closed` section (`…builds-own-finish-refuses.md`, about lines 470 to 487) and the move row (about line 31). Both say the far brick "no longer builds at a dual" and give 1.17, and neither says anything of the placement and graft ask.
    - `over_base.rs`, the rows' module doc (about line 543): "finding for finding".
    - `census.rs` (about line 8575): "(at a dual, tier 2 alone)".

    These are what the last pass corrected in one place and left standing in another. Sweep for each corrected claim's old wording across the diff, the body and the tracker, not only at the reported site.

## Not for this PR

- The sweep row `pi_seam_and_kiss_through_the_boolean::a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders` is red on main `b7d49949f8` as well, so it is main's. The orchestrator tracks it.

## Verification and report

- Hosted CI is the verification of record. Mark the PR ready if it is a draft, and poll the run's jobs in the foreground until it concludes.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground.
- Do NOT merge. Report to the orchestrator in at most 80 lines:
  - each item TAKEN, with its commit, or ARGUED, with the reason;
  - the mutant → red-row table for items 1 to 3;
  - the head, and the hosted run.
