---
id: extrude-on-a-face-makes-a-separate-body
kind: issue
title: after extruding on a face, the GUI makes a person do by hand what it already knows: re-pick both bodies to join them, and find the result
status: closed
opened: 2026-12-11
priority: P1
cost: M
branch: ux/open-on-the-selection
closed: 2026-12-23
pr: 9994
---

## Finding

**Two bodies is the design, and stays.** An extrude makes its own body,
and joining is its own operation; the document has many bodies and spaces
on purpose. What the GUI owes is to make that seamless (clarified in
chat, 2026-12-23), so no change to what an extrude makes, or default
join, is on the table here.

Driven: plate → `New profile on a face…` → top face → circle →
`Extrude`. The boss is its own body; there is no add/join choice on the
extrude. `Combine bodies` → `Boolean tool…` shows "none picked" though
Extrude 2 is selected, so both bodies must be picked in the viewport.
After `Commit boolean` the selection stays on "the end cap of Extrude 2",
now "is not drawn: an operation reads it as a body"; `Union 1` is not
selected and is off the graph strip. Focus lands on `Pattern tool…`.

## The fixes

- The Boolean, Loft and Pattern tools open with the selection as their
  first pick.
- With an extrude drawn on another body's face selected, the Boolean tool
  also offers that body as the second pick: the document already says
  which one it stands on.
- A commit selects the node it made, on the graph strip and in the
  viewport.
- Focus stays with the tool the person used, not on `Pattern tool…`.

## Evidence: the loft and pattern tools do not seed either (exploratory drive 2, 2026-12-13)

`Loft tool…` with a profile selected and `Pattern tool…` with the pin
body (Extrude 2) selected both open on `none picked`; each operand had
to be clicked again (in the graph strip for the loft, in the viewport
for the pattern). After `Commit pattern` and `Commit boolean` the
selection stays on the pin's face, as after the boolean here. Steps in
`a-loft-between-a-rectangle-and-a-circle-refuses` and
`the-pattern-tool-asks-nothing`.

- 2026-12-23 — Re-titled and banded P1 on request in chat. The design question of an extrude that joins by default is withdrawn, per the note at the top.
- 2026-12-23 — The fourth fix, on focus: driven again on main, a click on
  `Commit boolean` leaves the keyboard on nothing. The outline on `Pattern
  tool…` was the hover look of the button under the resting pointer. The
  keyboard does pass to a button nobody reached for when a button is
  pressed by Enter, which is `remove-loop-keeps-the-keyboard`.

## Closed (2026-12-23)

PR 9994. An extrude on a face still makes a body of its own. The Boolean
tool opens holding it and offers the body it stands on, so joining is two
presses after `Extrude`. The union is selected, and its box is brought into
the graph strip once the pointer is off it. Every tool that takes picks
opens on the selection in the same way (`Tools::open_on`).
