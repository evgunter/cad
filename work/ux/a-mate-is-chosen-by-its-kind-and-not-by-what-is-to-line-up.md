---
id: a-mate-is-chosen-by-its-kind-and-not-by-what-is-to-line-up
kind: issue
title: A mate is made by choosing its kind, where a person knows what should line up: picks alone should make the mate, and never more than it can hold
status: open
opened: 2026-12-29
priority: P1
cost: H
design: true

---

## What Ev met

Ev, in chat, 2026-12-29: "i made a sweep to a diamond shape, then a loft from
that diamond shape to something else. i wanted to align the diamond shapes, but
i'm not sure how to do a mate like that. probably i could figure it out, but
it'd be worth considering if there'd be a way to do a 'freeform' mate where
instead of picking the kind of mate up front the user instead chooses things
they want to align and it picks the mate type appropriately in a way that makes
it not overconstrained".

## What there is

- **One mate says it**, a `frame`: a straight edge of the end and a corner off
  that edge, picked on each part. A `flag` (the end face and an edge of it)
  leaves a slide along the edge. Nothing leads a person with two diamonds to
  either word. Read from the code, not driven.
- **The first pick already chooses a kind.** With no row yet, a new row takes
  the kind last chosen where that kind reads the pick, otherwise the pick's own
  (`work/ux/a-coaxial-mate-has-no-visible-path.md`, PR 9810).
- **Two mates that repeat an equation are refused, and a button offers the one
  that says both** (`crates/viewer/src/one_mate.rs`, by the kernel's
  `finer_mate`): a flag for two planes that cross, a pivot for an axis and a
  plane, a frame for a flag and a plane or for an axis and a point off it.

So the kernel has the joining step. What a person meets is a list of seven
kinds, then a refusal, then a button.

## What is asked

A way to mate by saying what lines up: this face to that face, this edge to
that edge, this corner to that corner, one pair after another. The editor finds
the kind, and makes it finer with each pair, so that the mate never repeats an
equation. The kinds stay for whoever wants them.

## What is decided already

- **Repeating mates stay refused, even where they agree** (Ev, PR 10787), and
  the second pair of picks makes the one mate finer. This row is that step
  taken without the refusal in between.
- "Offering mate kinds by what was picked is not built" (`work/ux/log.md`) was
  the UX orchestrator's own ruling and not Ev's. This asks for it again.

## To settle

- **Pairs in an order the kernel has no step for.** `finer_pose` joins a few
  kinds, in an order. For the diamonds: face, then edge, then corner. List the
  sequences a person would try, and for each either the step, or what the editor
  says.
- **A pair that adds nothing** (a second corner once all is fixed): say so, and
  keep the mate. Where the pair doesn't agree at today's sizes, say by how much.
- **Which way round.** Faces picked to meet open opposed. An edge's stored
  direction means nothing to a person, so the sense should come from the faces
  and corners picked.
- **What the row shows**: the pairs as picked, with the kind they make as a word
  beside them, and what is still free
  (`work/ux/the-freedoms-each-mate-row-fixes-are-not-drawn-on-the-copy.md`).
- **Taking one pair away** leaves the mate the others make.

**Done when** two parts with matching diamond ends are put together by picking
only faces, edges and corners, with no kind chosen and no refusal met, in a
driven test; and the same for a face and two sides of a box, and for two tubes.

**Band.** P1: Ev met it in use and didn't see how to say it. Design first.
