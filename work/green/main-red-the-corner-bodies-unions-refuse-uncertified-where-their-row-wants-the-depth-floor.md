---
id: main-red-the-corner-bodies-unions-refuse-uncertified-where-their-row-wants-the-depth-floor
kind: issue
title: Main red: the corner bodies' two unions refuse Uncertified at a departure where topo's slow row wants the depth floor
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---


Found by BOXFINISH's PR 9853's slow rows. Red on plain main `8247333d98`
(2026-12-23), and on that branch's base before its change, with one text.

`topo`'s
`a_thin_faces_middle_is_read_as_its_strip::the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`
(slow set) pins each ask's verdict at `8.9991e-12`. The four asks on the
intersection and the differences read as pinned (`Embedded`). The two unions
do not:

| ask | pinned | read |
|---|---|---|
| `A ∪ B` | `Depth 1v1/7v7` | `Refused(Uncertified)`, `1v1` and `7v7` at the vertex `21v1`, arm `Departure` |
| `B ∪ A` | `Depth 2v1/9v5` | `Refused(Uncertified)`, `2v1` and `9v5` at the vertex `21v1`, arm `Departure` |

Both are refusals of the same face pairs, so no body is newly called
embedded. Which merge moved it was not traced.

Related: EMBEDCORNER's
`a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget`
(closed), whose bodies this row reads.

**What done is.** The new reading shown right and the row re-pinned, with
the merge that moved it named, or the depth floor restored.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-the-thin-faces-corners-rows-read-departure-uncertified-since-pr-8333`

ONEROUND's open row holds the same test, the same two unions and the same payloads, and names the merge (PR 8333).
