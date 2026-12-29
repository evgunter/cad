---
id: a-divided-corners-copy-may-keep-the-corners-name
kind: issue
title: A corner that a body holds as several copies: whether one copy can keep the name that another edit gave it, in silence, is not known
status: open
opened: 2026-12-29
priority: P2
---

**A question, not a finding: nothing was run.** An operand's corner that the
result holds as several vertices is a piece of that corner, told by `Borders` at
a boolean and by `Keeps` at a split (names README, N2, Vertices). Pieces of a
face are told the same way, and there one piece can keep, in silence, the name
that the whole had
(`work/borders/a-divided-face-or-edge-leaves-its-name-on-one-piece.md`): the
walls that the pieces cite are compared for being equal, and one piece's can
hold the other's.

**To do first**: a probe. Take a corner that an earlier operation left as
several vertices, select one copy, and divide the material at that copy again by
an edit. If the selection stays on one of the new copies without a word, this is
a wrong answer of the same kind, and takes that row's priority. It is P2 until
then, since no wrong name is known.
