---
id: subtracting-a-pattern-takes-only-the-member-clicked
kind: issue
title: the Boolean tool, given a pin of an unfused pattern as the tool, subtracts that one member and says nothing of the other three
status: dispatched
opened: 2026-12-13
priority: P1
cost: M
refs: [a-row-of-holes-lights-the-checks, the-pattern-tool-asks-nothing]
branch: ux/pattern-member-pick
---



## Finding

Driven (drive 2 follow-up, item 2, in
`a-row-of-holes-lights-the-checks`): a plate, a pin, `Pattern` of the
pin with `fused` off, then the Boolean tool with the plate as the body
kept and a pin clicked as the body removed. `Commit boolean` lands
with no refusal and subtracts **only the member clicked**: one hole,
three pins left standing in the picture. The subtract reads a new
unlabelled `Place 3e4737a94e17`, "a placed copy of "Extrude 2"" with
`source index = 1`, so the tool turned the pick of one member into a
copy of that member. Checks: 1 caution, 1 note; nothing says the other
three members were left out.

The author made a pattern to cut a row of holes and got one hole,
silently. DESIGN `[repetition]` writes the case as
`subtract(plate, holes)`, a list seat taking the family whole
(`require_list_seat`); the tool's `in_one_space` places a picked
member but not a `Combined::Family` (designer reading on the holes
fork, unverified in code).

## Question

What a click on a pattern's member seats in the Boolean tool: the
member, the pattern, or a choice offered. Weighed with the
`a-row-of-holes-lights-the-checks` fork, whose designers raised the
same seat; the answer may be a door fix rather than a fork.
