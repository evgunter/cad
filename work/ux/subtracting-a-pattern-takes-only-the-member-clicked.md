---
id: subtracting-a-pattern-takes-only-the-member-clicked
kind: issue
title: the Boolean tool, given a pin of an unfused pattern as the tool, subtracts that one member and says nothing of the other three
status: closed
opened: 2026-12-13
priority: P1
cost: M
refs: [a-row-of-holes-lights-the-checks, the-pattern-tool-asks-nothing]
branch: ux/pattern-member-pick
pr: 9212
closed: 2026-12-14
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

## Design

Answered by the holes fork's designers (`[ev]` PR 9153, decision 4),
as a fix given for information rather than a question: **at a union's
member and a subtract's tool, a click on a drawn pattern member reads
the family whole**, as a graph pick already does, until the panel's
member row chooses one member (or every member again). Reading the one
member clicked there cut one hole of a row and left the rest standing,
with nothing said. An intersect's member and every one-body seat (a
subtract's kept body, a split's target, a mirror's body) keep reading
the member clicked: an intersect over a row read whole is empty
wherever its members stand apart, so it would fail as silently the
other way (the UX orchestrator's call in PR 9212's review; 9153's item
4 is built for the union and the subtract's tool only). A change of
operation decides a click again for its new seat and keeps the row's
choice. The held-picks line says which read it holds (`Pattern 1,
every member` against `Pattern 1[1]`). Built in
`seats::Members::picked`, the one place a pick's members are decided;
the rule is stated in `crates/viewer/README.md`, "Each operand is the
body read the pick reached".

In the finding's own scenario the pin is drawn on a free profile, so
the pattern stands in the pin's space and the plate in its own: the
commit is now refused `SpaceMismatch` in the two spaces' names instead
of cutting one hole silently. The three holes land there once the
combine re-targets the pattern's placement into the plate's space
(PR 9153 decision 3, on `a-row-of-holes-lights-the-checks`); in one
space they land today.
