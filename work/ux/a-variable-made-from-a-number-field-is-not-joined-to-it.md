---
id: a-variable-made-from-a-number-field-is-not-joined-to-it
kind: issue
title: a variable created from the offer at a number field is not joined to the field, which goes on showing its name as if it were
status: closed
opened: 2026-12-23
priority: P1
cost: E
branch: ux/variable-offer
closed: 2026-12-23
pr: 10092
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

```text
window 1280 800
click "Add"
click "New profile"
settle
click "Add rectangle loop"
settle
click "0.01 m" 0
settle
type "width"
key Enter
settle
click "length"
click "Create variable"
settle
type "0.08"
key Enter
settle
dump
click "width" 0
settle
key Enter
settle
picture var.png
```

Typing a name that does not exist into a number field is refused at the
field, and the Variables pane offers `create variable width?`. The person
takes the offer and types the value. The red sentence goes, and the field
reads `width = width`. **The profile still holds the old literal.** The
rectangle stays as it was, and changing `width` moves nothing. The only
sign is that the toolbar goes from `checks: 1 note` to `checks: 2 notes`.

What a person then tries, in order:

1. Change the variable. Nothing moves.
2. Click into the field, which holds `width`, and press Enter. Nothing.
3. Type `width` over it and press Enter. Nothing.
4. Select something else and come back. The field reads the old number
   again.
5. Escape, then type `width` again. This joins it, and the field reads
   `width = width = 80 mm`.

Two smaller things on the same road. The offer asks for the variable's
dimension (length, angle, count, scalar), though the field it came from
holds a length. The new variable starts at 0, though the field holds a
number. The other door, right-click and `name…`, gets all of this right:
it asks for no dimension, starts at the field's number and joins at once.

## Where it comes from

`Drafts::offer_variable` (`crates/viewer/src/drafts.rs`) opens the form
with the name alone. The refused text stands at its field
(`Drafts::expr_target`, `expr_text`) and loses its sentence once the name
is declared, which `an_unknown_name_at_a_held_field_offers_the_variable`
(`crates/viewer/src/app.rs`) pins. Nothing then enters the text. Why a
second Enter over the same text does nothing was not traced.

## Band

P1: a dimension on a variable is one of the parts that this program was
opened for, this is the first way a person tries it, and the screen says
it worked.

## What would close it

Taking the offer declares the variable with the field's dimension and its
number, and enters the text that asked for it, as one undo step.

## Closed (2026-12-23)

PR 10092. `Create` declares the variable at the field's own dimension and number and enters the text, in one undo step.
