---
id: nothing-says-which-space-a-body-stands-in
kind: issue
title: a body in another space than the world looks like one in the world, a placement is said as "Place" and not by what it copies, and the graph marks only a minted space
status: closed
opened: 2026-12-22
priority: P1
cost: M
refs: [where-a-copy-stands-and-how-to-reach-the-world-is-unseen]
branch: ux/spaces-said
pr: 9818
closed: 2026-12-23
---

## Finding

From Ev's session on 2026-12-18
(`where-a-copy-stands-and-how-to-reach-the-world-is-unseen`): a tube had
been placed into an elbow's own space, and "nothing on screen said so".
Three facts the viewer has and does not say:

- **Which space.** Only the placement editor's first row says it, and only
  while that editor is open.
- **What a placement copies.** The product fault's button read "Move Place
  into the world" (`recourse.rs`, `ProductOutsideWorld`). An unlabelled
  placement is said by its kind (`node_kind_noun`), so it does not say
  which body it is a copy of.
- **Membership in the graph.** `Cone::Space` marks a selected space's
  members only for a `new_space()` (`graph.rs`, `space_of`). A body's own
  space, which is the case Ev met, gets no mark.

## Decided (the orchestrator's call, stated on PR 9783)

Showing writes nothing to the document, is easy to change and is plain to
see, so it does not wait on that PR.

- **In words**, wherever a body or a copy is selected: "in the world", or
  "in the space of Extrude 1, not the world", with what else stands there.
  One function says it, and the editor's first row reads the same one.
- **A selected body lists its copies**, each with where it stands and a way
  to its placement. Selecting the body is what Ev did, meaning to select
  the placement.
- **In the picture**, a shown space that is not the world has one caption
  with its name. Selecting a body lights what shares its space. There is no
  colour per space: a colour would say "different" without saying which one
  is the world.
- **A placement is said by what it copies**, "the copy of HollowTube 2",
  wherever an unlabelled one is named.
- **The graph's mark** covers a construction's own space too.

## Closed

By PR 9818. The Properties pane says the space of whatever is selected and
lists a body's copies, each with where it stands; a placement with no label
is named by what it copies; the picture captions a space that is not the
world where it could be misread; and the graph marks a construction's own
space. **Not done, on purpose:** what shares a space is not lit in the
picture, since every mark of the theme already has a meaning. Left open:
`a-body-with-no-room-for-its-caption-looks-as-if-in-the-world` and
`a-caption-reads-every-triangle-of-dense-bodies-near-it`.
