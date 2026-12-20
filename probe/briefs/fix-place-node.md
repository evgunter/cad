# Fix list: a place is a node of its own (PR 9653), after its review

You are the implementer of PR 9653 (`boxfinish/place-node`), frozen at `93e1fcef07` for review. Two reviews are in, both APPROVE-WITH-FIXES, and both found no certified wrong answer in the tree. This is the ONE list to act on; it is the orchestrator's adjudication of both. `docs/prompts/implementer-discipline.md` still binds you.

The `[ev]` question on the PR (DL5.2's re-word) is still open. Ev has not answered. The orchestrator amended it after the reviews (item 3); read the PR body's top section as it now stands. Do not edit that section; edit the DL5.2 and EX2 text as items 3 and 6 say, so that the diff shows what Ev is asked about.

**Before anything else**:
- Merge main into your branch. PRs 9610 and 9104 (the two doors) have landed; 9104 removes `MapScalar::crossed_to` and seals bracket reads, so expect a port.
- Then merge both review branches:
  - `boxfinish/review-place-node-1`: `72bea253dc` (green: four rows in `sym::read::review_rows` and `dual::tests`), then `4c7f3be7fe` (RED at the head: `review_a_place_made_in_another_leaf_is_not_read_at_this_leafs_number`; item 1 turns it green). It also removes a vacuous `assert_ne!` from `review_a_decision_over_the_box_is_every_members`.
  - `boxfinish/review-place-node-2` @ `9e74263ead`: `sym/place_review_rows.rs` (seven rows) and `tests/sym_deferred_rows.rs` (one row).
- Fold duplicates, keeping the stronger: both reviewers wrote a first-order row, a normal-form row and a door-per-member row.
- A review row that a fix below turns red is the point of the row: change the code, not the row, unless the row asserted what the fix rightly changes, and then say so.

## Must-fix

1. **The two door methods read one node from two sources.** First order reads a place's number from the node's payload. The normal form reads it from `Session::places[name]`, keyed by the name alone (`sym/scalar.rs` ~315 insert, `sym/signed.rs` ~358-365 read).
   - Both reviewers DEMONSTRATED a wrong sign. Two leaves of one `DriveMemo` each mint a place under the same name, at different numbers. A margin made in one leaf is negative at every member, yet asked in the other it reads **Positive** by the form.
   - Neither reviewer found a production route that carries a node between two minting leaves. `mint.rs`'s argument was written when a name carried no number.
   - Fix: the normal form takes a place's number from the node it is enclosing, as first order does, so both read one source; `Session::places` goes. This also removes the per-ask clone of the parameter map (both reviewers) and the invariant held only by a comment at `sym.rs` ~2442-2446.
   - Re-state `mint.rs` for a name whose node carries a number. R1's red row then passes, and R2's `a_place_minted_outside_the_session_is_not_read` will need its assertion re-read against the new rule. Say what you changed.
2. **The unit's own path has no row.** The junction's margin is an INVALID value, so only the first-order read reads it (`read.rs` ~305; the normal form is asked only `if held`).
   - With first order declining a place, every PR row stays green, and likewise with the form ignoring places. Your door row is red only when both decline.
   - After the merge, run every arm mutant either reviewer named and report a table (mutant → the rows red under it). The mutants:
     - first order declines a place;
     - the form reads no place;
     - `Dual::from_place` with a unit tangent;
     - the point reading declines a place (`point.rs` ~151);
     - `keeps_an_opaque_atom` does not count a place;
     - a place's number among the identity test's decision-read brackets;
     - `Interval::from_place` widened;
     - keyed by bits;
     - the identity test reads the number;
     - `Sym::from_place` as a literal or as opaque;
     - re-valuation reads the number.

     Each is red under some row, or the body says why it cannot be.
   - Add one row ABOVE geom-core that goes red if the slide's step (`anchor_step`) is reverted to `from_computed`. Nothing in cargo pins it today; only the gate does.
3. **Values found by iteration go back to opaque.** The decision record's rule (`analysis/design-fork/junction-margin-not-a-number`, round 2): *a number the code chose is a constant of the leaf; only a number that stands in for a moving quantity is an unknown*, and "E12 already draws that line". E12 says the door reads nothing through "a value found by iteration in a box of real width".
   - `spline_wall::at_place` enters a projection run's best iterate (a foot, standing in for each member's own foot; `spline_wall.rs` ~123-130, 140, 222-223), and `Schedule::station` a bisection iterate.
   - Class each of the eight steps with evidence: **chosen** (a station of a schedule fixed in advance, a split point, the slid anchor's mid-parameter) or **found by iteration** (a foot, an iterate of a search). A found value enters opaque again, as on main, with its marker restored. The gate's step list follows.
   - Also open `dihedral_side::chart_point_normal_at` (~368). It decides `|chart(u, v) − p|` with `(u, v)` entered by `at_place`, so its margin moves with the place. If its `(u, v)` is a foot, it goes opaque by this item. If it is chosen, the body says why the decision is about that place and not each member's.
   - Then re-take the junction measurement (it rests on `anchor_step`, which is chosen) and the door-through-a-place counts (the 214 decisions: junction 152, `loop_turns` 42, `props_face_extent` 20), and report what moved.
   - DL5.2's row gains, in the re-word: a value found by iteration stays an unknown to the read, even where it is only evaluated at (E12). The amended question on the PR says this. E12 itself is not edited.

## Fixes

4. **Gate holes.** Both reviewers planted each of these, and each passed green:
   - any fn named `from_place` is exempt anywhere (a free `pub fn from_place<T: Real>(x) -> T`, or a blanket trait's default);
   - `path:fn` keying admits a second same-named fn in a listed file (another impl, a nested mod), and module-level items after a listed step inherit it (a `pub static`, a `#[macro_export] macro_rules!`);
   - `pub const fn` and `pub unsafe fn` steps read as private;
   - a listed step returning a closure over `from_place`;
   - `Sym::place` is callable anywhere in geom-core;
   - a public step prints a second, false line ("listed and calls from_place nowhere").

   Close each, and plant each in `--selftest`. KNOWN GAPS lists what stays open, with its reason. Say whether the rule means "private to its evaluator" or "crate-private": `Cell::split_at` and `Patch::split` are `pub(crate)`. One reviewer has the plant texts and can send them on request.
5. **`KeepsAnOpaqueAtom` and its recourse.** `sym/deferred.rs` ~131-135 now covers a place under a name and doc that say opaque, and `editor-core/src/coincide/replay.rs` ~456 maps it to `Recourse::Assert`. Decide whether assert is the recourse for a deferred Zero that keeps a chosen number, and say why. If a place is not an opaque atom, rename or split the variant.
6. **Standing text the code contradicts.**
   - Ratified: `crates/geom-core/README.md` EX2's list of leaves gains a place.
   - Ratified: DL5.2's row. Replace "a place is never a `T`, so it has no tangent" with what is true: a place is a `T` that moves with nothing, zero tangent at a dual. "They are the only callers of `Real::from_computed`" is the rule, not the tree (116 owed sites). "A read over the box that chose it takes that number as its enclosure" holds after item 1; check it does.

     These two are part of the re-word on the `[ev]` question and merge only with Ev's answer. Write them now so the diff shows them.
   - Code docs:
     - `sym/read.rs`'s Soundness section (~38-73): a sentence for a place, and the condition it rests on: the margin's sign must not depend on which place;
     - `sym/signed.rs`'s header (~1-50);
     - `sym/mint.rs` (item 1);
     - `extent.rs` ~225 ("the place is chosen and used here and nowhere else") and ~4989 ("the place's own unknown");
     - the test named `…each_place_is_its_own_unknown`.
7. **Places outside the eight steps** (tracker only; no conversion in this PR).
   - About 30 `from_computed` sites owed to place rows stay opaque (`places-held-at-t-re-enter-through-from-computed` 12, `a-place-read-inside-a-reading-held-at-t…` 7, `project-seed-…` 3).
   - 24 sites enter a place through `from_f64`, where the identity test proves zeros through the number.
   - `part_distance.rs` ~317…971 marks nine places `from_f64: concrete`, owed to no row.

   Give each owed row a dated note naming its destination by item 3's class: `from_place` if chosen, opaque if found. Correct the premise of `a-place-entered-through-from-f64-reads-as-a-constant-at-sym` ("whose one step to the scalar is opaque at `Sym`"). File the nine.
8. **Tracker and body.**
   - READREACH's log line "an opaque node now means only a value found by iteration": true after item 3 for the eight steps only, so say so.
   - The row's main column: 21 invalid asks, of which 17 are a replay's first stop; give a Zero count (272).
   - The ±0.05 read-invalid prototype is 14 leaves, not "—".
   - Say that 440 (all asks) and 152 (decided through a place) are different populations.
   - `eval_in_span_at` (`places.rs` ~190) belongs in the census.
   - Link `work/boxfinish/the-stated-rounding-bound-reads-the-slid-origin-back-as-a-point.md` (same class).
   - The measurement also needs the two impls' `leaf_census` override dropped; say so where the row describes it.
   - Territory: add log lines for ONEROUND (`extent.rs`), CIW (the gate), DECIDE/SYM (`sym.rs`), ISOTAIL/SELECT (`edge_nurbs.rs`) and ATTEMPTS/SCALAR/VERDICT (`k_stats.rs`), or announce the seams in the body as `work/README.md` says.
9. **The measurement's guard.** The 440/0 and 17/83-leaf figures have no guard and no register. Either a test pins them, or the row says how they are re-taken and why they cannot be a test.
10. **Drive-bys.**
    - `SymNode::opaque`/`place`, `opaque_indet`/`place_indet`, `indet_opaque`/`indet_place` and `Sym::opaque`/`place` use two slot layouts for a name; `kids[1].0 as u64` (`sym.rs` ~1396) truncates. Use one layout.
    - `Sym::place` is not recorded by the profile instrument (`scalar.rs` ~352), and `signed.rs` ~268 labels an unbracketed place "opaque".
    - `read::node`'s `Lit` and `Place` arms are one body twice (~674-677).
    - `spline_trim` enters `quartered`'s half as a place where its twin `spline_incidence` enters `Half` as a constant. Make the twins agree, by item 3's class.
    - Add a note on SCALAR's row that the step's per-scalar meaning is now written five times (`real.rs`, `places.rs`, `dihedral_side.rs`, `spline_wall.rs`, `extent.rs`).

## Left as notes

- The census lines neither reviewer opened: the body says which you verified.
- `certified_endpoint_census` is red locally on geom-core; that is main's.

## How to finish

- Push as you go. Mark nothing as done that a row does not show.
- Report ONE message to the orchestrator (`send_message`, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤150 lines:
  - each item's disposition;
  - the mutant table (item 2);
  - item 3's classification of the eight steps, with evidence, and the re-taken measurement;
  - the gate's self-test plants;
  - the rows filed;
  - the new head and its hosted run, at step level.
- Then hold: the review delta read runs on that head, and the merge waits for Ev's answer on the PR.
- First, within ten minutes: one line with your estimate.
