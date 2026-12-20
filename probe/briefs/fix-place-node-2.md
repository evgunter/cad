# Fix list 2: a place is a node of its own (PR 9653), after the delta reads

You are the implementer of PR 9653 (`boxfinish/place-node`), frozen at `81d80ebde9` for the delta reads. Both are in: APPROVE-WITH-FIXES. This is the ONE list to act on; it is the orchestrator's adjudication of both. `docs/prompts/implementer-discipline.md` still binds you.

**Both reviews found:**
- the cross-leaf wrong sign closed: every reading takes a place's number from its node;
- the gate's holes closed;
- your mutant table matching what each of them re-ran.

**Before anything else**, merge both review branches. Each holds a row that pins the place key: red where `indet_place` drops the number, and green at your head. The merged cross-leaf row does not pin it, because its second leaf never forms its own place.
- `boxfinish/review-place-node-1` @ `a23b768f24`:
  - `review_two_places_of_one_name_are_each_read_at_their_own_number_in_one_leaf`.
- `boxfinish/review-place-node-2` @ `b435c11a1e`:
  - `a_place_of_another_leaf_is_not_read_at_a_number_noted_under_its_name`, the key row;
  - `a_leaf_served_a_form_through_a_place_decides_as_the_leaf_that_built_it`, RED at your head (item 1).

The two key rows pin one thing. Keep both if they differ in what they exercise; otherwise fold one into the other and say which.

## Must-fix

1. **A leaf's answer depends on the drive's history** (DEMONSTRATED by the second row above).
   - The problem: `Session::place_numbers` is filled only where this session BUILDS a form over the place's node (`combine`). A form served from the drive memo notes nothing, so the normal form declines on it.
   - The failure: two leaves of one `DriveMemo` mint the same place (one name, one number, one node) and ask the same margin, one that only the form settles. The first leaf answers Positive. The second is left `[−0.25, 0.75]`.
   - Why it matters: the memo is documented as serving "the form this leaf would build". This is the declining direction, not a wrong answer. But which leaf certifies now depends on order.
   - It is also a fresh instance of what item 1 of the first list closed: a session-keyed side table holding what the node holds.
   - **The fix:** the form's enclosure takes a place's number from where the form itself can reach it (the node, or the indeterminate's own record), with no session map filled as a side effect of forming. Then `place_numbers` goes.
   - If you keep any session state, say why, and show the served leaf deciding as the built one.
   - The doc at `sym.rs` (around 2458–2465) that describes the decline as a property goes with it.

2. **DL5.2 contradicts itself, and the older sentence is a ruling from Ev.**
   - The two sentences:
     - Your re-worded row (`crates/geom-core/README.md`, around 180) says: "A value found by iteration (a foot, an iterate of a search) is no place, even where it is only evaluated at".
     - Around 281–283, untouched: "A solved value that is only evaluated at, to decide (a normal read at a foot, an iterate of a search), is a place, and takes the table's row."
   - The second is Ev's ruling of 2026-11-20 (commit `3b31668879`, "the door is for stored values"). It settles stored-vs-evaluated: a solved value that is only evaluated at takes the place row (an `f64` argument, no tangent, not a `T` a body holds). It says nothing about what a read over a box does with the number.
   - **The adjudication: keep Ev's sorting.**
     - A found value that is only evaluated at IS a place by the table.
     - Within the place row, only a number the code CHOSE enters the expression as a place node, read at its number. It is the same number for every member.
     - A found value enters as an unknown, because it stands in for each member's own root (E12).
   - So re-word the row so it does not say "is no place", and make the 281 paragraph say the same in one sentence. Today's means stay marked as means: `Real::from_place`, the gate's lists.
   - The paragraph after the table now admits a found value's private step as a caller of `from_computed`. Say that plainly there, since it replaces the retired `place-step` class.
   - I will put this into the `[ev]` question's body myself. Tell me the final wording in your report.

## Fixes

3. **`dihedral_side::at_place` goes to `found`.** Both reviews found the same thing:
   - Every production caller hands it "the in-trim foot `uv`": the centre of the cell a subdivision walk kept for a moving point.
   - The walk itself evaluates that number opaque, through `geom::places`, two calls earlier.
   - It stands in for each member's own foot, as `Schedule::station`'s bisection iterates do.
   - The existence-witness argument covers the on-surface decision, not the normal that leaves on the value channel and is decided on.
   - Nothing measured rests on it: the door's 214 reads through a place are all `anchor_step`. Re-take the junction counts after the change and say if anything moved.
4. **`Patch::split` decides constant-or-place by `s == 0.5`** (`spline_trim.rs`, around 228). A window ratio that equals one half at one leaf's numbers enters as a literal, which the identity test and re-valuation then read. Its twin holds the half in a type (`Fraction::Half`, `spline_incidence.rs`). Make the caller say half by type.
5. **The opaque half of the deleted rows.** Your deleted door row also asserted that the same margin over an OPAQUE value stays undecided at the door. No kept place row asserts that. Put the assertion in a kept row, unless a row elsewhere in the suite already does it; if one does, say which.
6. **Text.**
   - `SymOp::Place`'s own doc (`sym.rs`, around 1177–1184) still says:
     - the number is "carried in the payload";
     - the indeterminate is "keyed by its name, never by its bits".
     Both stopped being true with item 1 of the first list.
   - `extent.rs`'s `anchor_step` doc cites `geom::places` for a place chosen at the nominal values; that step is now the found one.
   - README row: "stays an unknown to every read (E12)" becomes "to the expression's read". The value channel still reads a found number at `[x, x]`, which E12 allows.
   - README row and `real.rs`: "a read over the box that chose it takes that number as its enclosure" must be true of the form too after item 1. Check it.
   - Rename `…each_place_is_its_own_unknown`: its step is opaque again, so it now tests an opaque value.
   - Rename `the_slides_step_is_a_place_the_door_reads`, or make it exercise the slide: it promises the slide and calls the step alone.
   - `profile::record_opaque(node.place_indet())` records a place under the opaque instrument's name. Record it as a place.
7. **`KeepsAnUnknown` with `Recourse::Assert`.** The reason given holds for an opaque value. For a place, a Zero that keeps it is a margin that moves with the place, which is the soundness condition failing, and asserting the coincidence would paper over that. Either narrow `Assert` to opaque, or give the reason it is sound for a place.
8. **KNOWN GAPS.** Check the gate's KNOWN GAPS says in words that which list a new step joins (`FROM_PLACE_STEPS` or `FROM_COMPUTED_FOUND_STEPS`) is review's to check, and no tool's.

## How to finish

- Push as you go.
- Report ONE message to the orchestrator (`send_message`, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`), ≤100 lines:
  - each item's disposition;
  - the final DL5.2 wording (item 2) quoted in full;
  - the junction re-take;
  - the mutants re-run: key by name alone, the form notes no place, served-form, `dihedral_side` back to place;
  - the new head and its hosted run, at step level.
- Then hold. Merging waits for Ev's answer to the `[ev]` question.
- First, within ten minutes: one line with your estimate.
