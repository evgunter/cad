---
id: a-new-mates-default-sense-contradicts-the-mate-before-it
kind: issue
title: a face mate added beside an axis mate opens "opposed", which contradicts the axis when both faces look the same way, and the refusal says the two repeat each other
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [an-overconstrained-mate-refusal-names-no-way-out, an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate]
branch: ux/mate-sense
closed: 2026-12-23
pr: 10093
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time.

A pin turns and slides in a hole on an axis mate. To stop it, a person adds
a mate: the pin's end face, then the bracket's face around the hole. Both
faces look the same way. The new row opens as `plane`, `opposed`, which
would turn the pin round, and the axis mate reads `same`. The two cannot
both hold.

The panel says: "the constraint is refused at the copy of Extrude 3's door:
this node's each of constraints 1, 2 fixes an equation the rest of its
bundle already fixes (the bundle pins its copy). Recourse: delete one of
the named constraints, and write what it held that the rest leave as a
value …". That is the sentence for two mates that agree. No button is
offered. Nothing says that the two face opposite ways, or that one click
on `flush` is the way through.

After that click, `replace mates 1 and 2 with one frame mate` appears, and
pressing it puts the pin's end flush with the face, as was asked. So the
offer of `an-overconstrained-mate-refusal-names-no-way-out` (closed) works,
and this default hides it.

The two files are made by the scripts in `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm`.

```text
window 1280 800
open a1/plate.pncad
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
click "Zoom to fit"
settle
click "edit placement"
settle
clickat 640 520                  # pin 2's side
settle
clickat 545 500                  # pin 1's side: an axis mate, "same"
settle
click "Into Space"
settle
click "Zoom to fit"
settle
click "0" 0
key A ctrl
type "30 mm"                     # the slide, so both ends can be clicked
key Enter
settle
click "Zoom to fit"
settle
clickat 625 345                  # pin 2's top
settle
clickat 600 520                  # pin 1's top: "plane", "opposed", refused, no offer
settle
dump
click "flush"                    # the offer appears
settle
dump
```

Seen on this pair and on a pin in a bracket's hole. It comes up for every
pin whose end is brought level with the face it goes through.

## Where it comes from

A fresh row takes its kind's default sense whatever the rows before it hold
(`Row` in `crates/viewer/src/placement.rs`, "A fresh row of `kind`, at its
default sense"; `senses`). `OneMate::find`
(`crates/viewer/src/one_mate.rs`) rightly offers nothing where the copy
cannot hold both. Read from the code: that no other place looks at the
sense was not checked.

## What would close it

A new face row beside a mate that fixes the direction opens in the sense
that agrees with it. Or, for a contradicting pair, the panel says so and
offers the other sense as a button.

## Band

P1: a pin in a hole is an ordinary first assembly, and the words send the
person away from the one click that works.

## Closed (2026-12-23)

PR 10093. A new row opens in the sense that agrees with a mate before it, read from what the solve says that mate fixes. Two mates that ask for opposite ways are said to, with the sense that would agree, and one press lands the way out.
