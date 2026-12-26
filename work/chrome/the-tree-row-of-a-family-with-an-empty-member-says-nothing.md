---
id: the-tree-row-of-a-family-with-an-empty-member-says-nothing
kind: issue
title: The tree row of a family of bodies with an empty member says nothing of the empty member
status: open
opened: 2026-11-06
priority: P3
cost: E
design: true
---


Found by the REFS lane that unified a family of bodies onto one payload (`work/refs/a-family-of-bodies-has-two-payloads.md`, 2026-11-06), from reading. It is a question of what the row shows, so it is left for a ruling rather than picked.

**The state.** A family of bodies is `ValuePayload::Instances(Vec<Option<Framed>>)`, `None` at a member that is a boolean's empty result (`F[k] − F[1]` over a row: member 1 is empty). The tree's readout (`crates/viewer/src/nodes.rs` `readout_of`) answers `None` for every `Instances`, so the row of such a family says nothing. Every seat that reads the family whole refuses it `EmptyMember`, naming the member.

The neighbouring rows do say so. A boolean's empty result reads `Readout::Empty(Emptiness::Whole)` ("empty"), and a split with an empty side reads `Emptiness::Half` ("above half empty"). `Readout::Empty`'s doc gives the reason: an empty value is "the one a consumer refuses as its input, so the row it came from says so". That reason covers an empty member, but the tree does not settle how such a row would spell it.

**The options.**

1. **No readout**, as today. The refusal at the reading seat names the member.
2. **`Emptiness::Member`, naming the empty members by their index values**, spelled as `EmptyMember`'s refusal spells them (`k = 1`), e.g. "k = 1 empty". If every member is empty, the readout is `Emptiness::Whole`, as for a split with neither side. This needs `Display` to reach the document's spoken names for the indices, which `Emptiness`'s `Display` does not do today.
3. **A count**, e.g. "1 member empty". It needs nothing from the document, but it does not name which member.

A pin for any of them can reuse the empty-member document in `crates/editor-core/tests/g_family_of_booleans.rs`.

## What today's code says (2026-12-26, read only)

The question is still open and still wants a ruling, but the facts above have moved. A family is now `Stand::Family`, one value per member, and `readout_of` says "empty" of one whose members are all empty. One with some members empty still says nothing: its doc and the comment on that arm say so on purpose. `EmptyMember` is gone, and an empty member no longer refuses the product: it contributes no body to it (Ev, PR 7938, `an_empty_member_contributes_nothing_and_each_member_keeps_its_carry` in `crates/editor-core/tests/g_family_of_booleans.rs`). So option 1 no longer has a refusal that names the member, and option 2 no longer has that refusal's spelling to copy. The nearest wording is a requirement asked of each member, "broken on 2 of 3 members" (`Asserted::found`, `crates/viewer/src/nodes.rs`). That would make option 3 "empty on 1 of 3 members", but it was written for verdicts and does not settle whether this row should speak, or whether it should name the member. What to rule on is silence, the count, or the name.
