---
id: a-face-held-first-cannot-take-the-direction-of-an-axis-that-runs-along-it
kind: issue
title: A face held first cannot take the line that an axis running along it casts on it
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## What

Pick two flats first, and then the axes that run along them. The plane is held
and the axis would leave one slide, so the one mate is a flag: the plane, with
the line that the axis casts on it. Today only an edge of the face's own gives
that flag (`along_an_edge` in `crates/editor-core/src/mate/finer.rs`), and
another axis is refused (`Why::RunsAlong` in `crates/viewer/src/one_mate.rs`).

Once an axis with a direction makes a flag
(`a-pivot-and-a-flat-make-no-finer-pose`), the same two pairs join in the other
order, with the axis held and the flats' distance unsaid. This row is for the
person who meant the flats to be held.

Found by a designer of the fork on PR 12232.

## Done when

A plane and an axis along it make the flag that holds the plane whole, or the
row says why the other order is enough.

## 2026-12-29

The other order is one press in the placement editor, `hold mate 2 first`
(`Says::First` in `crates/viewer/src/one_mate.rs`). The flats' row then says
how far apart they stand.
