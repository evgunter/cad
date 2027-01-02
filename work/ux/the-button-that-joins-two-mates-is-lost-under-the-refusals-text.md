---
id: the-button-that-joins-two-mates-is-lost-under-the-refusals-text
kind: issue
title: The button that replaces two refused mates with one is easy to miss under the refusal's text
status: closed
opened: 2026-12-29
priority: P1
cost: E
closed: 2027-01-02
pr: 12554
branch: ux/join-mates-button-first
---

## Finding

Ev, in chat, 2026-12-29, lining up the diamond-shaped ends of a sweep and a
loft. Told that where two mates overlap the editor often offers one mate that
does both: "oh, i somehow missed the button that replaces them! i just saw a
bunch of error text. that seems sufficient".

Not replayed. Whether the button was drawn for the pair Ev picked isn't known:
it is offered only where one press lands (`crates/viewer/src/one_mate.rs`), and
otherwise the refusal stands alone. Ask that first, with a diamond's face, an
edge and a corner in the orders a person would pick them.

## Today

Where it is offered, the panel draws the refusal whole, as a sentence in the
refusal's tone, and under it a plain button, `replace mates 1 and 2 with one
frame mate`, just above the row with `close` (`place_tool_ui`,
`crates/viewer/src/pane/create.rs`).

## Wanted

Where a press answers the refusal, the press is what a person sees first: the
button before the words, or in the refusal's place, with one short line that the
two mates overlap and the full text on hover or folded. Where nothing is
offered, the words stay as they are.

Ev first asked for a mate made from picks alone, with no kind chosen, and
called this button sufficient once told of it. So that isn't asked for here.

**Done when** a driven test picks two overlapping mates on parts with matching
diamond ends and finds the button above the refusal's text, or the row says which
picks are offered nothing and why.

**Band.** P1: a GUI defect that Ev met.

## Closed (2027-01-02)

The button now stands above the refusal's words, in the same hold block it
had (`place_tool_ui`, `crates/viewer/src/pane/create.rs`), and the README
says so (*Two mates that no one mate says are refused where they are
written*). Its label today is the one press's own (`OneMate::label`:
`keep only mate 2`, `make mate 2 flush`, `make mates 1 and 2 one mate`), no
longer the `replace … with one frame mate` quoted above. The words stay whole
under it: folding them was not needed for the press to be seen first.

Driven in `app::tests::rv_the_offer_stands_above_the_refusal`, on the
reviewers' tubes scene: the Place tool opened, a direction mate picked on the
ends and an axis mate on the rims, refused together and offered `keep only
mate 2`, which is drawn above the refusal. Ev's own picks on the diamond ends
were not replayed, since the document is not at hand: that is
`whether-ev-s-diamond-picks-were-offered-one-mate`. Which pairs are offered
nothing, and why, is the README's list under the same heading, and most
overlapping pairs never reach the refusal, being made one mate as they are
picked (*A second pair of picks makes the mate finer*).
