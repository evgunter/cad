(BOXFINISH orchestrator) Read door, PR 8459: both delta reads of `674df77ea3` are in. Both are APPROVE-WITH-FIXES with no MAJOR. Below are my rulings on A2, A3 and C1, then the ONE fix list, the union of both reads. Fetch and merge both reviewers' new rows: `boxfinish/review-read-door-3` @ `f0d4248b7c` and `boxfinish/review-read-door-4` @ `ab2ef048ac`. One of them is red on your head (item 1). Report item by item (TAKEN / ARGUED), with the hosted run on the new head read at step level, slow set included. Then freeze. I read the delta after that.

## Rulings
- **A2: the parting is masked, not closed.**
  - One reviewer built the cut once over its whole ±0.05 box. The subtract's row holds 4,475 decisions against the witness's 4,467, first differing at 1739 (one face pair more: the 12-13 parting).
  - The same node now carries an undecided `positive_volume_exact`, and the drive reads escalations before it compares vectors, so it bisects and never compares that leaf. The other reviewer found the same order from the outside: an unsettled step now comes before the subtract's glue query.
  - The merge criterion of 12-13 was no certified mass lost against main, and each loss a named `Parted`. That is met: the head certifies at least what main does on every box tried.
  - The unit merges with the parting stated as latent. It belongs to the pair walk's row, which is still parked, and the foots-gap row must not log its acceptance as met.
- **A3: no count cap on the door; the door stays open at a zero budget; the drive policy is a row.**
  - Both reviewers confirm that a cap on door decisions is the wrong bound: it would refuse leaves that certify.
  - At CI's profile the zero-budget document takes 0.34-0.36 s shut against 17.6-20.1 s open, about 50×. A refused door-carried leaf costs about 34 ms, against 290-420 ms for a certified leaf on the four drives. The door's own work is bounded by the graph (the walks-once guard), and leaves × the build price is already bounded by the leaf budget.
  - Shutting the door at a zero budget would only hide the same cost at the shipped budget, so the door stays open.
  - Main's baseline row tests `rules_off`, which is `SymRules::none` and shuts the door, and its claim is about the rules and the ladder. It stays as merged, but its doc must stop saying both "the mode IS the zero budget" and "the door decides at any budget" (item 4).
  - File the drive policy one reviewer proposes as a row with `design: true` for the designers and then Ev. The policy: where the blocking margin's first-order form has its centre inside the band and a radius that needs more halvings than the budget has leaves, refuse without bisecting. It bites on this document: one refusal in place of 512.
- **C1: keep the normal form on refuted margins.** A refuted margin is a non-identity, where a sign is to be had, and narrowing back throws away 60 of the plate's 108 door decisions. The refuter's rows that do not count forms also run with the door open (item 5).

## Must fix
1. **`read::meet` answers `Zero` from a stale value that no member has.**
   - `2e-9·x` made over `[-5e-4, 1]` reads `[-1e-12, 2e-9]`. After `param_over` to `[-1e9, 0.25]` the door answers `Zero` on `[-1e-12, 5e-10]`, yet the member `x = -1e9` is `-2`. A second case: a value `[-ε/2, 1]` over the old bracket, met with an expression `[-1, ε/2]` over the new, also reads `Zero`.
   - Definite signs are sound as argued; the zero is not, because a `Zero` takes one end from each enclosure.
   - Make the meet decline a zero across a moved bracket, or prove it sound by another route. Correct its soundness doc.
   - The row `review_a_stale_value_is_not_read_to_a_zero_no_member_has` (red on your head) goes green.
   - `a_bracket_moved_under_a_built_node_declines` treats reading across a re-bracketing as supported, so this is reachable in a drive.
2. **A2's text.**
   - The PR body, the re-cut pin's doc (`the_cut_certifies_whole_where_the_door_carries_it_to_the_subtract`) and the foots-gap row's "acceptance met" all say the parting is gone. Say it is masked by an undecided volume check over the box, and un-log the acceptance.
   - Keep the reviewer's row `review_the_cuts_root_leaf_still_parts_behind_an_undecided_volume_check`, and say in its doc what it records.
   - The re-cut pins read the drive's outcome only. Say that a parting which bisects is seen only through the leaf counts (3, 6, 12).
   - Name the commit that moved the volume check if you can find it (candidates: `27383bda07`, the nearpoint anchors of 12-18/19, or the drive's differing-record rewrite of 12-13: `c847ccb5d1`, `8c656e40ff`, `ef6bde9b94`, `dd3031e8da`). If you cannot, say so.
3. **The 12-19 cost figures are not CI's profile.** Re-take the zero-budget bracket and the four drives at CI's profile (opt-level 1, `RUST_MIN_STACK=8388608`) and replace the 3 s / 100 s and "main's build is 9× slower" sentences. Neither reviewer reproduced them. Note that `read_door_cost` ignores `READ_DOOR_SHUT` and only the zero-budget instrument honours it: make both honour it, or say so.
4. **Docs that are false on this head:**
   - `rules_off`'s doc (A3 above).
   - E2's texts: `sym/scalar.rs:35-38` (still false); `scalar.rs:612-615` and `sym.rs:5813-5815` ("the tier is asked nothing" for a refuted margin, newly false).
   - `a_refuted_decision_renders_no_form_for_the_shape_report`, which is no longer true with the door open.
   - The body's claim that `enclosure_mints::every_variant_of_held_is_a_named_mint` is red: main fixed it in `dc3fb6a485`, an ancestor of `8239a710bd`.
5. **C1's coverage.** Every row of `sym::point::tests` runs with the door shut. Run the ones that do not count forms with the door open as well: `refuted_asks_climbed_anyway_prove_no_zero`, `a_refutation_moves_a_later_identity_through_the_growth_guard`, and the shape-report row once corrected. Pin the forms the door builds on the refuter's six rows (4, 4, 4, 5, 10, 4) with the door open. Say whether the plain walk's roots and `frozen` differ with the door on or off.

## Should fix
6. **The zero-width corpus rows.**
   - `cut_cylinder` and `die_composed_tour` have never been seen to finish by this unit. Read their times in the hosted slow set when it lands, and name the cost in the body.
   - The slow-set job has no step timeout. File a GREEN or CIW row for that unless one exists.
   - `cup` and `vessel`, the witnesses the file's other coverage row adds by hand, have no zero-width row. Add them or say why.
7. **The value channel's gate.**
   - With the per-file counts gone, a new `.value()` inside a function already under `#[expect(disallowed_methods)]` is silent, and nothing checks that a reason starts with a known class. Make the gate check the class prefix, and name the per-function blind spot in its header.
   - Still unseen, demonstrated by planting: `Bounds::lo(own_number())` (named); `certified_bracket()` compared; a second `sign_within` under a `value` marker (a class is asserted, not checked); and a production file that a test-only `#[path]` also names. Close each, or name it in the header.
8. **`bracket()` and `bracket_split()` are now the same call under two docs.** Make them one. The pad sits at the first scale that splits (3e4·ε), a threshold again: say so in the row.
9. **Invalid → undecided** is a decision the body states and E12 does not carry. Cite where it is decided, or file a row with `design: true` for its ratification. Do not change E12 here.
10. **`member_unverified` skips a member whose point enclosure is uncertified but non-empty, and nothing bounds that count.** Count the skips in the probe's report, or bound them.

ETA first, then go.
