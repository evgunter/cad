---
id: a-window-over-a-wide-box-is-cut-to-the-floor
kind: issue
title: A window whose middle may meet the face is still cut to the floor over a wide box, for one answer
status: closed
opened: 2026-12-27
priority: P2
cost: E
pr: 11933
branch: oneround/carrier-touch-stop
closed: 2026-12-27
---

## The finding

`boolean::carrier_touch::off_face` asks whether a window of an edge, a stretch
whose touch of a carrier is undecided, holds no point of the face. It halves
the window until each piece is shown clear of the carrier or off the face, or
is at the tangency floor. Where a piece's own middle may be a meeting on the
face, no half that keeps it can be shown either, so the walk goes on to the
floor for an answer it had at the first piece.

**Measured** on a ring and a cone side by side, united over a box of ±1e-3
(main at `e7b0488063c`). The cone's rim leaves one window on the torus, 2.6e-3
of parameter wide. The walk cuts it into 511 pieces down to 6 µm, and places a
foot on the torus for each over the symbolic scalar: 18.7 s of 19.1 s. The
first piece reaches 0.8 mm along the edge and the box is 1.7 mm wide, so
halving narrows nothing. All 511 feet are placed inside the face, clear of its
boundary, and the union is refused as `CurvedPierceEscalated`.

Before PR 11711 the same union was refused at a vertex's coincidence in
0.19 s, and the walk did not run.

## What closed it

PR 11933 ends the walk where a piece's middle is not read clear of the carrier and its
foot is placed inside the face, its ball clear of the boundary: the window may
hold a point of the face.

**Not closed by that**, and still cut to the floor: a window whose middle is
inside the face with the boundary reaching its ball, and one whose middle is
placed outside the face or not placed. Both are
`a-window-is-halved-to-its-floor-where-the-faces-boundary-reaches-its-middles-ball`.
