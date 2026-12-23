---
id: an-unproven-finding-names-the-variable-edit-that-would-construct-it
kind: issue
title: An unproven-coincidence finding names the concrete variable edit that would make it one construction, and the viewer offers it
status: open
opened: 2026-10-30
priority: P2
cost: H
design: true
---


Ev, on `[ev]` #6086 (2026-10-30): "might be worth adding a row to have the gui suggests the variable change that would be required to silence the warning."

**Context.** #6086 lets an assertion quiet any unproven coincidence it can say. That includes a flush pair or a coaxiality that holds only "by stack-up": dimensions that happen to add up, such as a pinned cover plate whose edge lands flush with a housing wall because 100, 10, 90 and 10 add up. Ev's intended fix for such a row is a construction: define the dependent distance with the same variable, or as a formula of the others, so the door proves it at every value.

`[intent.checked]` already says the finding reports "the edit that would make it one construction". Today `Recourse` names only a kind of edit (`OneConstruction`, `Assert`, `Budget`), never the concrete edit.

**The work.**
- Given an unproven row whose residual is a function of written values, find a variable (or several) whose redefinition as a formula of the others makes the residual identically zero. For example "define `pin_x` as `width − edge`", or "read one radius variable for both".
- Report that edit in the finding.
- Have the viewer offer it as a one-click edit (CHROME/DOORS seam).

Where no such edit exists (imported geometry with fixed numbers, a value inside a part not exposed at its doors, a quantity only an operation computes), say so; the assertion is then the recourse.

**Design question.** How to search for the edit: rung two's symbolic residual, solving for one written leaf at a time, is the obvious candidate. It goes to the designer pair before a build.

## Evidence (2026-12-21, `the-door-names-its-residual`)

One case of the search is built: a residual that is a constant times
the difference of two free variables of one kind and equal value (or
its absolute value) recourses `coincide::Recourse::OneVariable { from,
to, to_named }`, "make the slot reading `from` read `to`", where `to`
is the named one of the two if exactly one is named, else the one
declared first, and is named first where it is anonymous. It is not
offered where a cylinder component is left (a revolved wall's two
ends are two values the deciding margin does not read; the component's
own words give the edit). The viewer does not yet offer it as a
one-click edit (its coincidence offer is the assertion's `Commit`
alone, `crates/viewer/src/recourse.rs`), and every other residual is
still the open question here.

Two shapes the built case says no single slot edit for, which a viewer
offer has to answer:
- both variables named, and `from` read by several slots: "the slot
  reading `from`" is each of them, and the edit that makes them one is
  every reader of `from` reading `to` (or `from` defined as `to`);
- `from` read by no slot, only through another variable's definition
  (`c = from + 0 mm`, `c` read by the slot): there is no slot reading
  `from` to edit, and the edit is to the definition.

## Evidence (2026-12-23): a plate drawn by typed corners

A plate drawn by four typed corners and mirrored across one of its side
walls leaves the two walls square to that wall unproven, recoursing the
general `OneConstruction`
(`a-mirror-across-its-own-face-reports-unproven-coincidences`). No single
variable is the edit. Measured in PR 9862's review: with one variable
for a square wall's own two corners' coordinate, both square walls stay
unproven; with all four of the rectangle's coordinates on shared
variables (`x0`, `x1`, `y0`, `y1`, each read by two corners), every row
proves. The mirror wall's two corners must share their coordinate too,
because the mirror plane is read off that wall. So the edit to
offer is several variables at once, or drawing the loop as a rectangle.
It is an everyday case: any polygon drawn by points.

## Evidence (2026-12-23): a named edit is checked first

`coincide::edit` makes an edit on a copy of the document before a
finding names it, and `Recourse::Mate` joins `Recourse::OneVariable`.
Three statements above moved with it. `OneVariable` now names only a
`from` one slot alone reads, so neither of the two shapes ("read by
several slots", "read only through a definition") is offered an edit;
each is still a wider edit nothing names. A row at rest is now read for
the pair too. And the search has a home for further cases: a candidate
is made through the edit door and the row is asked again.

A variable that carries a tolerance is never the one to leave, since its
declaration goes with it; where both carry one, no variable edit is
named.
