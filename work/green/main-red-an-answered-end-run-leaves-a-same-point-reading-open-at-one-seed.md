---
id: main-red-an-answered-end-run-leaves-a-same-point-reading-open-at-one-seed
kind: issue
title: An end's run is answered over a box and leaves its MeetRead::Same reading open, at one fuzz seed
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

From EMBEDGATE, 2026-12-29. `curve_pair::end_run_rows::a_drawn_run_about_an_end_is_answered_as_every_members`
(`crates/geom-brep/src/curve_pair/end_run_rows.rs`) is red at
`CAD_FUZZ_SEED=0x2c1dca6e366f5ef6` and the default ε, on main at `6e0648b330`
with PR 12091 (which does not touch `curve_pair`). At the pinned seed it is
green in CI. One of its 2,500 draws parts:

```
Pair {
    long: Arc(0.5),
    depth: 1.6898430437226485e-10,
    arc: (-1.090472703001823e-5, -1.0896605995996436e-5),
    moves: Short(0.0, 7.731394773762758e-15),
    short_first: true,
} leaves ["geom_brep::MeetRead::Same"] open
```

A short arc, 8.1e-9 long, in the zero of an arc of radius 0.5, the short one
sliding by 7.7e-15 across. The box is answered, and one reading stays open on
the record behind the answer. No answer is wrong here: what breaks is that an
answered box leaves nothing open, which the three rows above it in that file pin
at poses of their own.

By reading, not traced: the fault is `MeetRead::Same`'s and not the test's,
since the test states the rule the file's other rows hold.

## What closes it

The pose as a row of its own beside `a_member_that_halves_an_ends_run_leaves_nothing_open`,
and the reading settled or withdrawn where the box is answered.
