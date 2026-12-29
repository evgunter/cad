---
id: a-shell-does-not-say-how-its-walls-end
kind: unit
title: The author of an opened shell cannot say how its walls end, in the kernel, the document, Python or the GUI
status: closed
opened: 2026-12-28
priority: P0
cost: M
branch: shell/opening-mode
pr: 12068
closed: 2026-12-29
---

`crates/geom-brep/README.md` (O4, *Opened*), decided on PR 10989: an opened
shell has one *mode*, flat, square or mitred, which says how a wall ends
beside an opened face. The author gives it, and the geometry never stands in
for it. This row is the choice, all the way up. It is a row of its own so
that it can be built beside the ends themselves:
`a-wall-does-not-end-square-at-an-opening` and `a-shell-has-no-mitred-rim`.

## What the build has to do

- **The mode belongs to the opening.** A closed shell has none, and a
  shell with opened faces and no mode cannot be stated.
- **The kernel's door and Python's require it**, and neither has a default.
- **The document stores it with the opened faces.** One without it refuses
  to load, by name. The checked-in ones are written again as flat, which is
  what they are.
- **Flat stays as it is.** Its refusals where the two faces run smoothly
  together, and where the wall does not reach the opened face, name square.
- **A mode that is not built refuses by name**, before any geometry is
  read, and says which one opens today.
- **The GUI shows the choice and starts at square.** Until square is
  built it starts at flat, and `a-wall-does-not-end-square-at-an-opening`
  moves it.

## Closed (2026-12-29)

PR 12068. The kernel, the document, Python and the GUI each ask for the mode; flat is built, and square (PR 10930) and mitred (`a-shell-has-no-mitred-rim`) refuse by name.
