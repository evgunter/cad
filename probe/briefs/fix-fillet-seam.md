# Fix list: the tangent touch carries the carrier-on-both-operands identity over a box (PR 9656), after its review

You are the implementer of PR 9656 (`boxfinish/fillet-seam-touch-hull`), frozen at `99688d9da2` for review. The review is in. Its verdict is NOT-MERGEABLE-AS-IS on one item: the PR moves two pinned receipts that its CI never ran. It found no code defect, and claim 1 (no Zero where a member is off an operand or has no real value) stood over 14 hand-built rows. This is the ONE list to act on; it is the orchestrator's adjudication of the review. `docs/prompts/implementer-discipline.md` still binds you.

**Before anything else**:
- Merge main into your branch. PR 9104 (the two doors) has landed. The reviewer's trial merge was clean, and the gate and lint passed on it. Main now reads brackets in `carrier_net` through `Reads::read_brackets`.
- Then merge `boxfinish/review-fillet-seam` @ `e11a01406f`, which holds two rows:
  - geom-brep `a_touch_identity_is_zero_only_where_every_member_is_on_both_operands` (0.01 s). It is red with operand 0 dropped, with operand 1 dropped, with a plain sum, with the identity dropped, and with the read bypassed.
  - `a_boxed_touch_against_a_torus_decides_zero_over_its_minor_radius` (1.9 s, in the slow filter).

## Must-fix

1. **Two slow-set receipts in `crates/editor-core/tests/sym_9_retry_interval.rs` move, and nothing ran them.**
   - `sym_9_the_drive_writes_the_ladders_receipt` reads 1574 against `LADDER_THEOREMS` 1566.
   - `sym_9_the_brackets_leaf_needs_no_rung` reads `[1421, 1623, 0, 4]` against `[1419, 1623, 0, 4]`. It stops at the first row, so the rest of `BRACKET_LEAF` is unread.
   - With the identity dropped on the same binary, both are back at their pins. So the move is touches that `Sym` left undecided and that the identity now decides Zero: 8 in the ladder and 2 in the leaf.
   - **The fix:**
     - Find which decisions moved, and say for each whether Zero is right: a member-wise check that each touch's members are on both operands is enough.
     - If they are right, re-pin both rows and read the whole of `BRACKET_LEAF`. Say in the body what moved and why. A pin that moves because the code got right is re-baselined, never a cost (`implementer-discipline.md` §3).
     - If any is wrong, that is a defect in the identity: stop and report.
   - **Then the class:** the body called the drives "left to the gate and the nightly", and the gate does not run a slow row your diff does not spell. Run the rest of the editor-core slow set that reads tangent touches on hosted CI through `probe.yml` (`-f package=editor-core -f slow=true`, with a filter if one fits), and report it at step level. The reviewer found the three `m10_bulge_*_split_at_the_nominal` reds identical with and without the identity, filed in `work/green`. Confirm that, and nothing more on them.

## Fixes

2. **Doc attribution (`free_residual`'s doc in `edge_nurbs.rs`, and the body).**
   - Both credit `Limb2Net` alone with refusing uncertified data, and the body says the roots row "goes red if the net stops refusing uncertified data". It does not.
   - The reviewer's mutants show three barriers: the net's refusal, the per-part `is_certified` check in `touch_enclosure`, and, last, that the margin's own number is the read's output (E12, the value side). Only bypassing the read turns the roots row red.
   - Say what holds, in the doc and in the body, and make the roots row's stated red its real red.
3. **Stale and missing text in `geom-core/src/sym.rs`, `predicate.rs` and `TouchMargin`.**
   - `discharge_checked` (sym.rs, around 4958–4965) argues from "the door's one caller (`limb2_enclosure_as`, which decides the door's margin as returned)". sym.rs around 1230 says "a limb-2 identity". `predicate.rs` says "only the limb that formed both can make it". Each was true before this PR.
   - The invariant to state is about who MINTS an identity, and the gate checks exactly that: the callers of `free_identity`. Who decides the resulting scalar afterwards is free (`certify.rs` and topo `contact_verify.rs` do). Re-word each sentence to say that.
   - Add to `TouchMargin::Scalar`'s doc that its number is not its node's value: it carries an identity about the operands, which is what a consumer has to know.
   - Sweep "one caller" and "limb 2" near every `Free` / `free_identity` mention in `geom-core/src/sym*` and in `docs/ERROR-DESIGN.md`. The reviewer found only these, so report your hit list.
4. **One spelling of the identity-carrying hull.**
   - `T::from_computed(lo).enclosure_hull(T::from_computed(hi)).free_identity(..)` is written at `edge_nurbs.rs` around 2401–2407 and 2537–2539, and again in the new test.
   - Give it one function and call that. The `work/scalar/a-bound-…` note that discloses it is not a schedule, so update the note to say it is closed.
5. **One decision of a `TouchMargin` per consumer.**
   - `certify.rs` (around 6443–6458) and `contact_verify.rs` (around 686–697) each spell one decision twice, with arms that differ only in the margin's type. A third consumer would add a third pair.
   - If one method on `TouchMargin` decides it, use it at both.
6. **`TouchMargin`'s arm is a compile-time fact carried at run time.** The arm is fixed by `T::WITNESS`, so every consumer at a known scalar matches an arm that cannot occur; that costs three `panic!`s in tests.
   - If a type-level form is clean (the arm chosen by the scalar's trait, as limb 2's `Witness` use could be), take it.
   - Otherwise file the issue on BOXFINISH's slate (P4, cost M), naming both `TouchMargin` and limb 2's `Witness` reuse.
   - Say which you did.
7. **README C7.** "joined as a sum of squares" names a means inside ratified text. Mark it as today's means, after the principle (`CLAUDE.md`, "Working style"). This re-wording follows the code change and lands with it.
8. **A Sym row for the contact path.** No row decides `contact_tangent_touch` on the `Scalar` arm at `Sym<Interval>`: the body's contact pins are not Sym rows. Add one in topo, red with the identity dropped, unless one of the merged rows already covers that call. Say which.
9. **The torus row's premise.** `work/select/a-boxed-tangent-touch-against-a-torus-…` assumes "limb 2's own identity discharges" it. The reviewer measured:
   - a boxed minor radius decides Zero by identity;
   - a boxed major radius, or both radii boxed, stays undecided, equally so with the torus residual alone and unsquared, so the squaring is not what stops it.
   - Amend the row with that evidence and correct its premise.
10. **Small.**
    - The closing test runs 7.5–9.5 s alone; check it is in the slow filter on the merged tree.
    - The doc line around `edge_nurbs.rs` 2375 is unwrapped.

## How to finish

- Push as you go. Mark nothing as done that a row does not show.
- Report ONE message to the orchestrator (`send_message`, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤120 lines:
  - each item's disposition;
  - item 1's moved decisions, each with its member check;
  - the mutant map re-run on your new head: identity dropped, operand 0 dropped, operand 1 dropped, plain sum, read bypassed;
  - the probe run's results, at step level;
  - the rows filed;
  - the new head and its hosted run, at step level.
- Then hold: the review's delta read runs on that head.
- First, within ten minutes: one line with your estimate.
- Build one job at a time if a parallel test compile is killed for memory: the reviewer's container OOM-killed two.
