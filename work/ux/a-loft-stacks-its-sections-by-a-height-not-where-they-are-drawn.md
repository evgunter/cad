---
id: a-loft-stacks-its-sections-by-a-height-not-where-they-are-drawn
kind: issue
title: the loft tool stacks its later sections a height above the first, refuses one drawn on a datum where it stands ('carries kind drawn profile; the operand needs kind free profile'), and leaves a section's outline drawn where the loft does not put it
status: open
opened: 2026-12-27
priority: P2
cost: M
design: true
---


Found by the daily UX drive of 2026-12-27 (a funnel: a 5 mm circle at the base lofted to a 20 mm circle above it), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `0f3f16624b`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`, `click "Add circle loop"`.

## Finding

**Drawn where it goes, refused.** The natural way to say "a 20 mm circle
30 mm up" is a plane there and a profile on it: `click "Add"`,
`click "New plane"`, slide along z `30 mm`, `click "Close"`, then on
that datum `New profile on a face…`, `New profile on a face`,
`Add circle loop`. Then `Loft tool…` with the base profile and that one
picked in order reads:

> Profile 2 carries kind drawn profile; the operand needs kind free profile

and **Commit loft** is greyed (the words are
`crates/editor-core/src/eval/mod.rs:4038`'s, a type check's). The tool's
own line says why, in a sentence most people read past: "each later one
stands a step further up the first one's z. Only the first may be drawn
on a face; the later ones are free profiles"
(`crates/viewer/src/pane/loft.rs:32`).

**Free, it is placed by a number.** With a second free profile (a circle,
radius `20 mm`) the loft commits, with a `height = 10 mm` row: the
section stands 10 mm up whatever the person meant, and the distance is a
property of the loft, not of where anything is drawn.

**The outline is drawn where the section is not.** The free profile's
outline stays drawn at its own plane, z = 0, around the base of the
loft, while the loft's top is 10 mm above it, so the picture shows a
20 mm ring where nothing of that size is.

The sweep README's loft takes sections in planes that need not be
parallel (`crates/sweep/README.md`, the *Not yet* on `wrap`); the GUI
offers only a stack. Design: whether a loft's later section may be a
profile drawn on a datum or a face and stand where it is drawn, and, while
it may not, whether the refusal can say "draw it as a free profile and set
the loft's height".

Filed by the daily UX drive.
