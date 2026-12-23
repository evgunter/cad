---
id: where-a-copy-stands-and-how-to-reach-the-world-is-unseen
kind: issue
title: nothing shows which space a body or copy stands in, that a graph selection does not place it, or the order of steps that brings two mated bodies into the world
status: closed
opened: 2026-12-18
priority: P1
cost: H
branch: ux/ev-into-the-world-together
refs: [a-copy-moved-into-a-bodys-space-lands-inside-it, the-into-the-world-recourse-leaves-its-mate-held]
pr: 9783
closed: 2026-12-23
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). Ev was "still not succeeding at moving it into the world", and on
being told to select the placement: "i thought that's what i was doing,
because i had selected HollowTube by clicking on it in the graph, but i
guess not?". The editor said "into: the space of HollowTube 1": the
straight tube had been placed into the elbow's own space, not the
world, and nothing in the picture says so. Selecting a body in the
graph does not place it, and "Add to the product" then refused because
the product read the tube in the elbow's space ("only a placement
relates two spaces"). Switching "into" to the world held the mate
(`the-into-the-world-recourse-leaves-its-mate-held`). The order of
steps that ends with both bodies mated in the world was not
discoverable.

## Fix

Draw which space each body stands in (a tint or a badge per space, and
the world's own), and say on a placement which space it lands in before
it is committed. design: whether a new placement lands in the world
by default, and what one step takes two mated bodies into the world
together, are choices (the README, "A new body lands unplaced", and
`docs/DESIGN-FORK-LOG.md` row 261, Ev's approval on PR 6600, set
today's rule, so a change to that rule is an `[ev]` PR). Related:
`a-copy-moved-into-a-bodys-space-lands-inside-it`.

## Design

Weighed by two designers in two rounds, and they agree. The rules are
three paragraphs of the viewer README: a placement's target, "Bodies
mated together in one space enter another together", and "A button that
answers a fault clears it". The decision document is PR 9783's body.

**The cause.** "These two stand together, there" is DESIGN's sub-assembly
(`[placement.spaces]`: a body written with `⊔` in its space, placed as
many times as it is wanted), and no gesture in the viewer writes one.
Every offer moves one placement, so it separates the pair it should
move.

**Rejected.**
- The flat form: the partner placed into the world, the copy moved there,
  and each mate re-seated onto the partner's world copy. The picture is
  the same, but the values are then measured from the world's axes and
  not the partner's, so moving the partner leaves the copy behind in
  whatever its mates leave free. It is undefined where a later feature
  consumed the mated edge, and it has to follow every chain of mates.
  It stays available while the mate is a draft ("place that body here"),
  when nothing written changes.
- A new placement landing in the world by default. It reverses PR 6269,
  and it would not have helped: the partner would still be in its own
  space.
- A mate that changes a target by itself (Ev, 2026-11-01).
- A colour per space. It says "different" without saying which is the
  world, and it runs out.

**The orchestrator's calls.** How the picture tells spaces apart: one
caption with the space's name on a shown space that is not the world,
its bodies lit together when one is selected, and fading only inside the
placement editor. A placement is said by what it copies ("the copy of
HollowTube 2"), never "Place".

**Two conditions the group depends on.** Without them it is worse to use
than what Ev met.
- A pick on a piece of a placed `⊔` reaches that member's own placement,
  with its space shown while its editor is open. `placement::door_on`
  opens the group's placement today.
- Adding to and taking from the product act on the group's member list.

**Build notes.** Read from the code by the designers, not driven.
- `ux/into-the-world` takes the narrow half first: no "Move into the
  world" on a copy whose own bundle reads its space
  (`the-into-the-world-recourse-leaves-its-mate-held`).
- Members are read as the drawn body each has become: a fillet of the
  elbow, not the elbow.
- `stranded_pick` refuses to re-point a placement while a pick names a
  piece of its copy. A `⊔` that holds the old source whole could carry
  the pick over, as a split's halves do (`intact`). Until it does, that
  state has no button.
- `Cone::Space` marks a space's members in the graph only for a
  `new_space()`. It should mark a construction's own space too.
- `a-copy-moved-into-a-bodys-space-lands-inside-it` is not fixed by this.

## Closed

By PRs 9818 and 9783. The Properties pane and the picture say which space a
body stands in, a copy is named by what it copies, and one press on either
body takes both into the world. Ev's session of 2026-12-18 is a test, driven
through the app (`into_the_world_together`): from the tube and the elbow to
both in the world with the mate landed. Not done, on purpose: what shares a
space is not lit in the picture (`nothing-says-which-space-a-body-stands-in`).
