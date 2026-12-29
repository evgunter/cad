---
id: a-combine-of-a-world-copied-familys-member-leaves-the-copy-drawing-it
kind: issue
title: A combine cannot read one member of a pattern that a list shows whole, because no list can say all of a family but one member
status: closed
opened: 2026-11-09
priority: P1
cost: H
branch: doors/one-member-of-a-listed-family
closed: 2026-12-25
pr: 10573
---


## What the GUI cannot do

A person makes a pattern, and the pattern is in the product. They cannot
then union, intersect or subtract one member of it: the boolean tool
reads a pick on the member as the whole family (`world::is_seen` in
`seats::Port::at_seat`) wherever a `⊔`, the product or a copy reads that
family. The session's door takes such a combine through the API, and then
the member is drawn twice.

## What it is evidence of

A list of bodies (a `⊔`'s operands, or the product) can say "all of this
family" and "this member of it". It cannot say "all of it but this
member". The picture can (`world::Covers::AllBut`); the document cannot.

**Copies are not the problem**, though the seat's guard names them. A
copy is a body of its own, and no gesture re-points one (Ev, PR 6353), so
a copy of a family goes on showing every member when one member of the
*original* is combined. A pick on a member of a copy seats the copy's own
member. Both were probed through the door on main `0ac14118f`, on a family
copied member by member, and draw the right picture. A copy of one piece
(a pick) is a body of its own in the same way.

## What is built

By the text of DESIGN `[repetition]` (*Reading a family*), REFERENCES DM4
and DM6, and the viewer README's *Where a new body lands*:

- an entry of a body list that holds a family and the keys left out of it,
  one representation for every reader of a `Bodies`;
- the takeover described by the bodies that the operands read (`Covers`
  per node, from the picture's own reading) and applied to every entry;
- the fold back on delete (`continuation::splice`);
- `Port::at_seat`'s `is_seen` condition gone, and with it the answer of
  `lists::left` that an entry read in part stays as it is;
- blend and shell on one member by the same path, and `group::Member`
  writing the same entry, so that the order of combining and adding does
  not matter;
- a read of a piece by key and never by position among those left
  (`pick_of` in `eval/wire.rs` counts positions).

`doors/lists-keep-their-entries` builds first what is owed apart from this
form: `a-takeover-passes-over-a-family-a-list-shows-whole` and
`adding-a-body-to-the-product-widens-a-member-read-to-its-family`.

**A plural placement, found beside it.** `Doc::signature_of` gives a
placement whose source reads a family *whole* a `Bodies` output that no
binder yields, so its members have no keys and cannot be picked. DESIGN
`[repetition]` says that no reader outside a binder becomes plural. The
unit refuses it by kind, with the recourse of a placement of each member
inside the family's binder, or files it as a row of its own.

*Built (the implementer):* the doors refuse it already. A placement's
source seat admits one body, and a family read whole there is refused by
kind. What is left is a dead arm in the port's kind, on a row of its own:
`work/doctail/a-placements-output-can-never-be-a-list-of-bodies.md`.

## How it is spelled

- **Rust**: `Spell::less(family, keys)`, and `Spell::all(family)` for none
  left out. `Bodies` and `Spell` are generic over the slot form, not the
  read, so that an entry can hold keys.
- **Python**: `xs.less(k)`, one entry of a list seat. `xs.less()` leaves
  none out, which is also the first way to write a family beside a body.
- **Files**: `{"All": …, "less": [[…]]}`. A splice that leaves none out is
  written as before, so no file changes.
- **Slots**: `SlotId::LeftOut { entry, key, k }`, a structural count like a
  member read's index.

**A key named twice** is refused at the doors by what is written: one
variable twice, or two equal literals. Two variables that only come to one
value are refused at evaluation (`MemberLeftOutTwice`), since no door
reads a value.

## What the viewer does

- `lists::left` answers a family less the members an operation read, so
  `lists::Plan` puts the result beside it, in a `⊔` and in the slot alike.
- The picture reads an entry's left-out members too: a member that a list
  leaves out and nothing else reads is drawn, outside the product.
- An operation on *each* member of a family keeps out of a list the
  results of the members that list leaves out.
- At a union, an intersect and a subtract's tool a click still seats every
  member, and the row under the pick chooses one. At the body a subtract
  keeps, the click seats the member. This is as it was; what changed is
  that nothing that shows the family turns it off.

**A combine that is deleted does not give its member back.** `REFERENCES.md`
DM6 says that a union, an intersect and a cut continue nothing, for a whole
body too: its operands stand outside the product. So a delete restores the
document for a fillet, a chamfer and a shell, and for a combine only an
undo does. Putting the member back by the product's door is on
`the-product-door-and-pane-do-not-tell-a-familys-members-apart`.

**Done when** one member of a pattern in the product is combined, filleted
or shelled from the window; the picture draws the result once and every
other member where it stood; the count goes up and down with the right
members in the product; a pick of another member still resolves; and a
delete of the fillet, the chamfer or the shell gives back the document as it
was. A combine that is deleted leaves the others in the product and its
member outside it (`REFERENCES.md` DM6).
