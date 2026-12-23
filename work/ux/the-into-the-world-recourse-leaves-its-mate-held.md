---
id: the-into-the-world-recourse-leaves-its-mate-held
kind: issue
title: the product fault's 'Move <copy> into the world' recourse leaves the copy's mate held, so pressing it does not fix the fault it answers
status: closed
opened: 2026-12-18
priority: P0
cost: M
design: true
branch: ux/ev-into-the-world-together
pr: 9783
closed: 2026-12-23
---


## Finding

Ev, in chat (2026-12-18): "i can't get the mate to land because it says
"the product reads a body outside the world" but if i click its button
to "Move Place into the world" then it breaks the mate", and: add a row
for "the recourse button here doesn't actually fix the problem".

The fault is `ProductErrorKind::ProductOutsideWorld`. Its offers
(`recourse.rs` `product_offers`, the `ProductOutsideWorld` arm, about
line 411) are one `SessionOp::AddToProduct` per copy that
`world::movable_into_world` (`world.rs` 1360) admits. That function's
own doc says a copy whose bundle reads the space it stands in is offered
"all the same": the door then re-targets the placement into the world
(`ProductDoor::IntoWorld`, `session.rs` about 5622), and
`target_change_held` (`session.rs` 7370) refuses
`Refusal::TargetHeld`, opening the placement editor with the target set
to the world and the rows that read the old space (here the mate whose
`to` is the body Ev mated to, still in the old space) marked to re-pick
or strike. So the press trades the product fault for a held mate, and
nothing on the button said it would.

## The question

An offer answering a fault should leave the document landed, or say
before the press what will still be owed. Possible shapes, for the
lane to weigh:

1. Offer only what lands: drop "Move <copy> into the world" where the
   copy's bundle reads its space, and offer instead the move that
   carries what it reads (the mated partner, or the whole space, into
   the world together), so the mate keeps its partner.
2. Keep the offer, and say on it what follows ("…, then re-pick mate 1"),
   so the held editor is expected.
3. Carry the mate's `to` along where its partner has a world copy.

## Is this a design question?

Partly. The held behaviour itself is Ev's: `docs/DESIGN-FORK-LOG.md`
row 261 (approved by Ev on PR 6600, 2026-11-12) says old-space mates
are kept and the change held until re-picked or struck. A fix that only
changes which offers are made, or what they say (shapes 1 and 2), does
not change that rule and needs no sign-off. A fix that changes what a
re-target does to an old-space mate (shape 3) does, and goes to Ev as
an `[ev]` PR after the designers weigh it.

Not yet driven: Ev's own document was not available to this row, so a
lane starts by reproducing it (a copy placed in a space of its own by
Add part, mated to a body in that space, then the product's fault
offer pressed).

## Closed

By PR 9783, which Ev approved. The button brings the bodies that are mated
together into the world as one group, so every mate keeps its partner; and a
button beside a fault is drawn only where one press clears that fault and
raises no other.
