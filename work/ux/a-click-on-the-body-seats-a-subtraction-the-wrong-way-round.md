---
id: a-click-on-the-body-seats-a-subtraction-the-wrong-way-round
kind: issue
title: the Boolean tool opens with the newest body as the one to keep, so clicking the part then removes the part
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/undo-keys
closed: 2026-12-23
pr: 10087
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

A plate, a circle drawn on its top, extruded by a negative distance into
it, then `Combine`, `Boolean tool…`, `subtract`. The extrude is still
selected, so the tool reads "body kept: Extrude 2; body removed: none
picked", with an offer under the buttons, `Pick Extrude 1 too`.

- Pressing the offer gives "body kept: Extrude 1; body removed: Extrude 2":
  right.
- Clicking the plate in the picture gives "body kept: Extrude 2; body
  removed: Extrude 1", and Commit leaves what the plate does not cover of
  the plug.

So two ways of saying "the plate too" give opposite cuts. The tool's
sentence asks for a click ("pick the body to keep, then the body to
remove"), and there is no way to swap the two but `Clear picks` and both
picks again. The words are plain and the picture shows it, so it is
noticed, after the commit.

```text
click "Combine"
click "Boolean tool…"
settle
click "subtract"
settle
clickat 300 420
settle
dump
```

## Where it comes from

The offer puts the body stood on first (`stands_on_row`,
`crates/viewer/src/pane/create.rs`, and its hover says so). A click fills
the next seat. Which of the two code paths a click takes was not traced
further.

## What would close it

A click on the body that the first pick stands on seats as the offer does,
or the two seats can be swapped with one press.

## Met by a second drive on the same day

A cylinder drawn on a box's front face, extruded, then `subtract` and a click
on the box: "body kept: Extrude 2; body removed: Extrude 1", and after the
commit the box is gone. It reads the one short row as a confirmation. The
seats are filled in order by design (`crates/viewer/src/seats.rs`), which is
right for a part selected first and wrong for a cutter just made.

## Band

P2: a hole by subtraction is the ordinary case, and the result is seen.

## Met by a drive of assemblies (2026-12-23)

Driven at 1280×800 on main `42c927aa7`. **With a row of cutters it is worse**,
since the tool has no offer to fall back on. A bar 120 × 20 × 5 mm, a circle
drawn on its top and extruded into it, `Pattern tool…`, six members 20 mm
apart. Then:

```text
click "Combine"
click "Boolean tool…"
settle
click "subtract"
settle
clickat 550 460                  # the bar
settle
click "Commit boolean"
settle
click "Each member"
settle
picture plugs.png
```

- The pattern just made is seated as the body kept, and there is no `Pick
  Extrude 1 too`, which one cutter gets. `stands_on`
  (`crates/viewer/src/world.rs`) answers for a body swept from a profile on a
  face, and a pattern is a placement of one; read from the code, not stepped
  through.
- Commit says "Place 1 is a family, not a body: "Each member" writes this
  once per member, in a binder over the family's keys". It does not say that
  the two are the wrong way round.
- `Each member`, the button that it names, leaves six plugs and no bar.

With `Clear picks`, the bar first and then the pattern, all six holes are cut
at once. A row of holes is the ordinary use of a pattern.

## Closed (2026-12-23)

PR 10087. A click on the body that the picked one stands on seats it as the offer does: kept, with the picked one removed. The tool says so before the click, and says what is cut out of what after it.
