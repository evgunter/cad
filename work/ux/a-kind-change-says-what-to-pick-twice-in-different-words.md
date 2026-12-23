---
id: a-kind-change-says-what-to-pick-twice-in-different-words
kind: issue
title: after a mate's kind changes, its row says what to pick twice, in different words
status: closed
opened: 2026-12-23
priority: P2
cost: E
refs: [9792, 9789]
pr: 9810
closed: 2026-12-23
---


Found by PR 9792's lane when it merged PR 9789. Take a mate on two flat faces
in the Place panel and choose `axis`. The row then says what to pick twice:

- each empty seat (`placement::SeatReads`, from PR 9789): "axis: pick a round
  face or an edge";
- the sentence under them (`PlacementEditor::let_go`, from PR 9792): "an axis
  mate cannot read the two flat faces it held: pick a cylindrical, conical or
  ring-shaped face, or a straight or round edge for each side".

Both read one table of which carriers have an axis
(`editor_core::pose::Carrier::has`), so neither can go stale; the two wordings
are the defect. "One fact, one place" (GUI-DESIGN G6) says which of them
speaks.

## Fix

The empty seat says what to pick. The sentence says only what was let go ("an
axis mate cannot read the two flat faces it held"). Keep the shorter words if
they are true of a cone and a torus; if "round" is not plain enough there, the
seat takes the longer ones.

## Done

An empty seat alone says what to pick (`placement::seat_asks`), in the shorter
words, which are true of a cone and a torus; the sentence under the seats says
only what was let go. The longer list stays where no seat speaks, in the refusal
`PlacementError::KindDoesNotRead`.
