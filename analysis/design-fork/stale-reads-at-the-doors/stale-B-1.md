# Reads that stop making sense: one state, asked at evaluation, never at save

Everything here is from reading; I ran nothing.

## Recommendation

**1. A read that no longer makes sense is *unresolved*. That is a legal state of the document, derived each time from the document and never stored. The edit that causes it lands and reports it, save and load accept it, and evaluation refuses at the reader, saying why. (sure)**

An edit is refused only for a fault in what it writes itself. Save and load refuse only what no sequence of edits could have left.

The reason: whether a read makes sense is a relation between the reader and *another* variable's current definition. An edit to that other variable can break it without touching the reader, so no door that judges what is written can keep it as an invariant. The load door asks it as if it were one.

**2. A member read should store which index each of its values is for (`xs[k = 2]`), not a bare position. (likely)**

Without this, rule 1 is unsafe for lists. After an index is nested, a positional key can resolve to something else instead of becoming unresolved.

## Premise check

- **The rows' "either the door refuses or the check admits" is already decided in ratified text.**
  - DESIGN `[recipe.doors]`: "the edit door and the load door admit the same documents … no edit is refused for a fault it did not write." Ev approved the proposal in their own words on PR 7075 ("yes this is good", "sounds good!"). The sentence itself landed with the build, PR 7116.
  - VARIABLES VR7: deleting a named variable leaves its readers unresolved. This looks agent-written: PR 4002, which settled VR1–VR9, has no issue comment by Ev, and I did not check its review threads.
  - REFERENCES DM6: `DeleteNode` leaves its readers unresolved. Ev: "sounds good!" on PR 4221.
  - Together these leave one coherent answer: the load check is what is wrong. An `[ev]` PR is still worthwhile, because the general rule and decision 2 are new text.
- **The flaw is wider than the five cases.** Nothing represents "does this read make sense". About ten separate checks each decide it, and the doors treat them three ways.
  - `door()` in `edit.rs` runs a series of checks "on EVERY arm", which compare the document before and after:

| An edit elsewhere leaves a reader… | Edit door | Load |
|---|---|---|
| in two spaces (`StrandedSpace`) | reports | accepts |
| of a deleted body | reports | accepts |
| of a deleted variable, in a formula | lands, **no report** | accepts |
| at the wrong rank | lands, no report | **refuses** |
| with a mate side's index now a formula | lands, no report | **refuses** |
| holding a pick whose copy is gone | reports the read only | **refuses** |
| leaving out a key of the wrong rank (`check_left_out`) | **refuses** | refuses |
| of a source redefined to another kind or rank (`check_source_readers`) | **refuses** | refuses |
| of two binders' indices | **refuses** | not found in the load walks I read |
| of a measured value (`observed_read_fault`) | **refuses** | refuses |
| with a mate side now reversed (`MateFault::Reversed`) | **refuses** | accepts |

- **Correction to case 5.** The left-out key itself is already checked on every arm, and the edit is *refused* (`check_left_out`). What still lands is an ordinary member read elsewhere. So case 5 is a fault-not-written refusal, the opposite defect from cases 1–4.
- **Case 3 in `inline` and `flatten` is a different defect.** A refactoring must preserve meaning, so it may not *create* an unresolved read. It should carry the pick's name to the pick it writes afresh, as the row says. No ruling is needed.

## Decision 1 as a final state

**The test, for present and future checks:** *can an edit that does not write this thing make it false?*
- **No: an invariant.** The writing door refuses it, and load refuses it as a corrupt file. Today: ids are minted, a variable's kind is fixed, floats are finite, names are unique, an unnamed variable has one reader, there are no cycles (whoever closes one writes the closing edge), and a node's own shape.
- **Yes: a resolution.** The door writing the reader refuses it, any other edit reports it, and load does not ask. Today: the thing read is live; the index set matches; a mate side's index is a written count; a pick's path still names a piece; the seat admits what is read (one body or a family); a k-reader is read only inside its binder; a construction reads nothing measured; an index's outer index is live; one space.

**Mechanism (today's means):**
- One reading, `resolve(read) → Resolved | Unresolved(why)`, exhaustive over definitions and seats (`[one-way.readings]`). `Doc::unresolved_read` is the seed: it answers only "gone" today.
- One enumeration of every read in the document, as `Doc::name_carriers` is for names. A new kind of reader is then covered without being remembered at each door.
- Evaluation takes only a `Resolved` read, which only that function mints. A builder cannot skip the question. This is the split Ev accepted on PR 10075: the steps as written are data, and the checked outline is a separate type.
- The edit door compares unresolved reads before and after, and reports the new ones in `Applied.maintenance`, generalising `StrandedRead`. `DeleteVar` and `DefineVar` report nothing about their readers today.
- What needs a value (index 7 of a count of 5) stays evaluation's alone, with the same standing.

**What goes:** the resolution half of `validate_document` (rank, side index, pick path, dead `After` index, source rank, family kinds), and the refusals about other readers in `door()` and `check_source_readers`. The last of these runs the whole load check inside an edit.

**What it makes true:**
- A document the edit doors made always saves, so a save refusal from `validate_document` is always a kernel bug. That is also what autosave needs.
- Two-step changes work in either order.
- An unresolved read heals by itself if the definition comes back, as an undrawn profile piece does under DM7.

**Worked example.** `f = fillet(xs[2])`, with `xs` over `k`. The person redefines `k` as nested within `j`.
- *Today:* it lands silently. The fillet fails with "no member at [2], which is outside its indices' range", which is the wrong reason. Save then refuses.
- *Proposed:* it lands and reports "`f` reads `xs[2]`, but `xs` is now indexed by `j` and `k`". The document saves and reopens, the fillet row carries that sentence, and writing `xs[0, 2]` repairs it.
- *If the door refused instead:* `xs[0, 2]` cannot be written before the nesting, and the nesting would be refused until `xs[2]` goes. The person would have to point the fillet at something else, nest, and point it back.

**What it gives up:** some mistakes refused at the edit today (redefining a source as a family, making a definition read a measurement) become a report plus a red node. Ev accepted the same trade on PR 7075.

**Consumers that are not evaluation** (split, inline, take-over) ask the same reading. On an unresolved read they carry it unchanged, or refuse naming it. Split's existing rule, that only a mate whose sides resolve crosses the cut (ASSEMBLY, AQ8), already fits.

**Person-facing:**
- *Viewer:* `SessionOp::DeleteVar` commits the plain edit. `left_reading` in `session.rs` recognises only the space and product rows, so the new report rows must be shown.
- *Python:* `last_maintenance` already carries the rows, and `save` stops refusing.

**Reversible?** Yes, by adding a refusal, though files saved meanwhile would then stop loading.

## Decision 2: store the index with its value

`check_left_out`'s own comment names the hazard: "what was member 0 is not row 0". In a list seat a shorter key legally means a row. If `…xs less xs[0]` over `k` is nested as `(j, k)`, the stored key `[0]` now reads as "leave out row `j = 0`". That is well-formed and is a different set.

- The document cannot show that anything changed, so neither load nor evaluation can catch it. That is why this one check compares old with new, and why it must refuse.
- Reordering a binder has the same effect at equal rank. By my reading only the two-binders refusal blocks that today, and decision 1 removes it.
- That is a silent re-point, which DM6 forbids.

**Proposed:** store `[(k, 0)]` and still show and type it as `xs[0]`, resolved to index ids when written. Names already do this (`Member { (k, 2), … }`), and VR1 says identity is "never positional". A key resolves when its index set is the family's, or, at a seat that takes rows, an outermost prefix of it.
- Nest `k` inside `j`: `{k}` is not a prefix of `(j, k)`, so it is unresolved.
- Nest a new `m` inside `k`: `{k}` is a prefix, so it still leaves out exactly the copies it did.

**Cost:** if a source `u` is redefined from a family over `k` to one over `m`, then `u[2]` becomes unresolved, where a position would have followed. VR4 already says a re-point comes with the rebinds of its readers in one action, so the gesture writes them.

**If Ev declines this,** keep `check_left_out`'s refusal and the two-binders one as named exceptions to decision 1. That is coherent but weaker: a two-rule door.

## Alternatives, and why each lost

- **The door refuses whatever load would refuse.** It breaks `[recipe.doors]` and VR7 and makes some repairs impossible in either order. Every edit would also need a whole-document check, since readers are of every kind. `check_source_readers` already ended up there, "as each review round found" another kind.
- **The door repairs or cascades** (writes `xs[0, 2]`, or deletes the reader). DM6: no edit infers a re-point. A *gesture* may still offer it.
- **Store a "broken" mark on the reader.** The same fact is held twice, goes stale when the definition returns, and still needs the reading that sets it.
- **Save accepts and load refuses, or save only warns.** The person keeps a file they cannot open.
- **Relax only the five load checks and leave the door's refusals.** This fixes the reported symptom and could land first. It leaves refuse, report and silence side by side with no rule, and the next kind of reader repeats the defect.
- **Leave as is.** Not coherent: the two doors disagree.

## Text to change

- **DESIGN `[recipe.doors]`:** add the test above. "What it writes" currently lists "a kind, a read" without saying *whose* read.
- **DESIGN `[repetition]`, containment:** keep "refused when written, and on load is unresolved and typed", and add that a redefinition elsewhere leaves it unresolved.
- **REFERENCES DM7:** extend it from names to every read ("a read that an edit leaves unresolved is reported by that edit"). DM3's index rules follow, plus decision 2 if taken.
- **VARIABLES VR9:** loading checks the invariants only. Its "slots of their kinds, a source's included" needs splitting, since one body or a family is derived.
- **DESIGN `[engineering]` 2 (one validator for save and load):** unchanged.
- I found no ruling by Ev behind the every-arm refusals or `check_source_readers`. The checkout is shallow and I did not trace each one, so check before treating them as unratified.

## For the build

- **Tests that flip:** the two `the_load_door_holds_a_side_read_through_a_…pose` tests in `select_member_read.rs`. `review_10254_unread.rs` should assert zero save refusals over random edits, with `DefineVar` nesting, `SetMembers` and picks among the edits. That is the property that pins this class.
- **Evaluation must be total on newly admitted states.** Check that measured reads in constructions, a family at a one-body seat, and an index whose outer index is deleted each refuse typed and never panic. Mismatched rank, two binders, two spaces and a missing piece already have arms.
- **Evaluation's sentence for a wrong rank is wrong today.** `member_at` folds rank into `MemberOutOfRange`, whose recourse ("read a member each index's count holds") does not help. It needs its own reason. This can be fixed on its own.
- **The three rows are one unit** plus the refactoring fix. Decision 2 must land with or before the removal of `check_left_out`.

## Confidence

- Decision 1's rule: **sure**.
- Retiring the door's refusals about other readers along with it: **likely**. It follows from the rule, but it is the part Ev has not seen.
- Decision 2: **likely**. The row hazard is stated in the code; the reorder hazard is my reading, unrun.
- The table: read from `door()` and the load walks. The two-binders load cell is the least certain.
- PR 6555 bears only on how a member read is spelled, and PR 4691 only on what a stranded *name* reports. PR 6353 supports gestures, not edits, writing repairs.
