# P0: an op joins two pieces of an operand whose contact was never read

Common brief: `briefs/implementer-common.md`. Row: `work/scalar/an-op-does-not-see-an-operands-unread-contact.md` (P0), on the branch of `a-rest-whose-area-is-not-read`, on which this unit stacks. Single FULL review.

## The defect

Two bars at rest over a seat with true arcs. The `⊔` hands back its findings beside the body, and the body has no record of the seat. A union with an L that joins the bars elsewhere takes the body alone. `Held::apart` (`crates/topo/src/boolean/ops.rs`) looks for the seat's **record**, finds none, and the op returns one solid with the seat inside it as a crack, and says nothing.

## The ruling (2026-12-25): the op asks the question, and nothing new rides the body

You proposed that the finished body carry the pairs that its census could not read. **Not so**, for two reasons.

- It is ruled already: "nothing about an overlap rides the finished body" (Ev, PR 7068, in `work/embedgate/the-at-rest-gate-certifies-embedding.md`). A finding is the `⊔`'s, reported once. A list of open pairs would have to be split, merged and dropped by every op, as records are.
- The op does not need it. What makes the wrong body is not that a contact was unread. It is that the op **joins** two pieces that may lie on each other. At that moment the two faces are the op's to answer for, wherever its operand came from: a `⊔`, an import, or a body whose findings the caller threw away.

So, at the gate where `Held::apart` stands: **where a shell of the result holds faces of two solids of one operand, each pair of opposed faces between those two, on one decided carrier, is read** by the reading that you have just built (`rests_over_area`):

| The reading | The op |
|---|---|
| apart, or no area shared | goes on |
| an area shared | `TouchesItself` |
| not read | refuses, with the region door's own refusal |

A pair that has a record keeps `Held::apart`'s answer and is not decided again.

## Ask first, by reading, and send me the answer

1. **What the result still knows.** Can a result's face be led back to the solid of the operand that it came from, through the op's own lineage, where it was cut or merged? If not, can the pair be read on the operand before the op, and only the question "do these two solids end in one shell" be asked after it? The second has the simpler inputs: whole faces, one body, one census reading. It may ask of two faces that the cut then took away, and refuse a sound result: count that.
2. **What a refusal names.** `TouchesItself` carries a record's index, and here there is none. Does the variant take a pair without a record, or is an unread pair a variant of its own? The sentence for the user comes from texts that exist: no new recourse without a word to me.
3. **The cost.** The reading runs only where two solids of one operand end in one shell. Say how often that is over `sweep`'s and `editor-core`'s fast sets.
4. **The siblings.** `boolean/nary.rs`, `material.rs` and `vtxfac.rs` read face pairs' records too, and one of the three cuts leaves two faces on the seat's plane. Which of them takes the absence of a record for "these do not touch"? A cut is an op as much as a union.

## What must hold

- The three arc tools: the union refuses, with a sentence that is true. The cut that builds with faces on `z = 1`: either right, shown by volume and by `validate_pseudomanifold`, or refused.
- **Nothing sound refuses that did not**: the fast sets of `topo`, `sweep` and `editor-core`, and the demos. Two pieces that rest on each other at a **point or a line** and are joined elsewhere are sound (README, "a piece that touches itself is one"), so a pair that the reading finds to share no area goes on.
- Curved seats are not in this unit: `work/seal/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md` holds them. Add to it that a curved seat with no record is the same defect.

## Added 2026-12-25 11:15Z, after the lane's answers to questions 2 and 4

- **Two sites**: `Held::apart` (`ops.rs`), and `tool_parts` (`nary.rs`), which returns `Ok(None)` for a tool of several solids with no face-face record between two of them, so the cut takes them as they stand. `vtxfac.rs` refuses already, and `material.rs` decides nothing by absence.
- **`tool_parts` asks the tool as it is handed in**, before any pass writes: each opposed pair between two of its solids, on one decided carrier, that no record names. No area: goes on. An area, or a pair not read: refuses as `ToolSeatUnread` does ("unite the pieces first, or cut by each piece in turn"). It does **not** fuse on an area that it read itself: that would be the cut deciding a coincidence that nobody recorded. Trace the cut that leaves two faces on `z = 1` through it first, since the cause is by reading so far.
- **The refusals.** A record's index is not there, so `TouchesItself` and `ToolSeatUnread` say "its contact record N" only where there is one. Whether that is an `Option` in the variant or a second variant is yours: take the one that leaves no reader with a case that cannot happen. A pair that was *not read* must not be told as one that *touches*: the two are different facts, and the variant that says "could not be read" carries the region door's error. Both take the recourse that `TouchesItself` or `ToolSeatUnread` has today, so no new recourse is written.
- **Row**: one row covers both sites, and its title names both.

## Added 2026-12-25 13:01Z, after the lane's answers to questions 1 and 3

- **The pair is read on the result's own faces**, at `gate`. A map from each operand face to its solid is taken before `one_solid` flattens the operand, and is lowered through the op's lineage. The operand's whole faces are not read: they would ask about parts that the cut took away.
- **By solid, not by shell.** Two faces from two solids of one operand that end in **one solid** of the result are read. A tool of two solids wholly inside the target leaves two cavity shells of one solid, at rest on each other, which `Held::apart` (by shell) and `planar_face_pairs` (across solids) both pass over.
- **One site, if the gate answers every cut** (this takes back "two sites" above): three cuts by the arc tools are traced, with the seat inside the target, the tool wholly inside, and the seat outside. If the gate is right on all three, `tool_parts` stays as it is.
- **Every caller of `gate` hands over the map**, as part of what `Held::of` takes. It gives a set of solids for a merged face, and survives `merge_after_parting` and `reenter_cut_in`; the last has a row with a ball end.
- **The pairs come from `planar_face_pairs`' own enumeration**, with another filter. Undecided carriers refuse, as a pair not read does.
- The count is logged for both: ends in one shell, ends in one solid.

## Added 2026-12-25 13:18Z: the probe is in, and the lane builds

- **One site holds.** Nine cuts by the three arc tools were probed. Two return a cracked solid as `Ok`, both by the tool with round near ends: seat inside with the tool going through (one shell), and tool wholly inside (three shells, out of the *fallback* path). The three with the seat outside are right today, and `tool_parts` asking first would refuse them. The nine cells are rows.
- **Door 1 has no reading of a flat pair**: refuse, as for a pair not read. A curved pair must not come to refuse here: a row holds that.
- **Aligned pairs are not asked about.** An operand whose own solids overlap is EMBEDGATE's: evidence on a row there.
- **A dual asks its base**, by the pattern of `AtRestPolicy::claim_at_base` (`copy_out::copied_out`, then the base's own lane at `T::Value`): it refuses where its base does and never on its own. First see whether the three existing `…_at_base` doors and this one can be one.
