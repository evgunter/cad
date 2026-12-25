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
