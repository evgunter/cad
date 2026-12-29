---
id: a-body-inside-another-cannot-be-seen-or-picked
kind: issue
title: a body created inside another body cannot be seen or picked, so subtracting it means guessing
status: open
opened: 2026-12-10
priority: P2
cost: M
design: true
---

## Finding

Driven: an 80 × 50 × 10 mm plate (rectangle profile, extrude), then a
second `New profile` → `Add circle loop` → `Extrude`. The cylinder is
on the same plane at the origin with the same height, so it lies
entirely inside the plate. `nodes` lists both bodies Ok, the viewport
shows only the plate, and the boolean tool (`Combine bodies` →
`Boolean tool…` → `subtract`, "pick the body to keep, then the body to
remove") cannot be given the cylinder because no click reaches it.
Nothing in the viewport says a second body exists.

This is the ordinary way to make a hole by subtraction, so it is the
common case.

## What would fix it

Any of: draw the bodies the active tool can pick with see-through or
hidden-line rendering while the tool is open; let the boolean tool take
a body from the recipe graph (today the blend tool's hover says "a box
picked in the graph does not say which body"); or outline every body
behind the front surface. The first is what CAD users expect; the
second is cheap and also covers bodies hidden by hiding.

Related: `New profile` always lands on the world XY plane at the
origin, with no plane choice besides `New profile on a face…`, which
is why the second body lands inside the first.

## Read 2026-12-26 (nothing run)

Is it still so that no click can give the boolean tool the inner body? No, not
by the code. Its picks go through `Tools::feed` and `on_body_pick`
(`crates/viewer/src/tools.rs`), which take `Selection::seat_node`
(`session/select.rs`): a recipe-graph click on a node counts there directly,
as a viewport pick does. The "does not say which body" refusal quoted above is
the blend tool's alone. A graph click names no output body, so a node that
makes several asks for the half or the member in the form (`half_rows`,
`member_rows`, `pane/create.rs`).
So the second of the three fixes is likely in place, and what is left is that
nothing in the viewport shows the inner body, nor says that the graph can be
used: the prompt reads "pick the body to keep, then the body to remove"
(`boolean_prompt`). Worth one drive to confirm.
