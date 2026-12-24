---
id: a-window-rename-decides-a-near-mark-at-its-starts-antipode
kind: issue
title: Period::above and at_or_above name a copy by near about the window's start, so a value at the start's antipode decides a near mark nothing reads
status: open
opened: 2026-12-24
priority: P3
cost: M
refs: [cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159]
---

Filed by `conic/cut-cylinder-apart-at-anchor`, from its sweep.

## What

`crates/geom-core/src/period.rs` `Period::in_window`, the body of
`Period::above` and `Period::at_or_above`, names `t`'s copy by
`Period::near` about the window's start `a`. Then it decides the copy's side
of `a` (`PeriodRow::WindowEnd`). `near` puts a half-period mark at `a`'s
antipode. The window's answer is continuous there: either copy lands on
`a + P/2`. So that mark decides a copy nothing reads. On the mark the walk
stops at once, and a rounding off it asks the next mark. Two builds a
rounding apart then take different numbers of decisions, and a revalue row
parts there.

`Period::run_from` had the same shape. It parted `cut_cylinder`'s apart
move, and its fix walks only the sides of the start, where the run jumps
(`run_from_asks_alike_about_the_antipode`). This is the window's twin.

## What is not known

No corpus row is shown to part on it. `Span::on_turn` reads through
`at_or_above`, so every curve-pair reader that names a parameter on the
turn from a span's start does too. A parameter at the start's antipode is
the middle of a half-turn span's complement. That is ordinary on circles
built from two half arcs.

## Owed

`in_window` named on the sides of `a`, as `run_from` is now. Keep
`at_or_above`'s point fold onto `a` and the tie rules. Note that a lifted
copy formed as `t + k·P` in one step rounds differently from today's
`near` copy plus `P`. Or give a reason, cited at the site, why no record
rests on the walk's length there.

