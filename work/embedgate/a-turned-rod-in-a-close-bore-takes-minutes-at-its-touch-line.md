---
id: a-turned-rod-in-a-close-bore-takes-minutes-at-its-touch-line
kind: issue
title: A rod touching a bore of nearly its own radius takes minutes at the gate once it is turned off the axes
status: open
opened: 2026-12-24
priority: P2
---

## Finding

A rod through a bore of radius 1 in a block, lying on the bore's lowest ruling and joined to its top by a key, finishes. How long that takes depends on the fit and on the pose. Measured by a reviewer of PR 10609, finishing the joined body again on its own records:

| rod's radius | barely turned (1e-3 rad) | turned (1.1 rad) |
|---|---|---|
| 0.9 | not given | 17 s |
| 0.99 | 8 s | 488 s |

## Why

The two walls part beside the line by the difference of their curvatures, 0.01 at a radius of 0.99, against 1 for a rod on a plate. `injective::touch_clears` needs one sign of that difference over the cell and back to the line. Its enclosure of a turned cylinder's second derivative is a sum over three coordinates, wider than the difference over all but a narrow arc, so the cells split until they are that narrow. Read from the code. The split counts have not been measured.

## Next

Enclose the second derivative where the two axes are parallel in the plane square to them, where it is one cosine and not a sum over coordinates. A cell's `ψ″` is then as tight turned as it is square to the axes.

## Done when

The 0.99 rod turned by 1.1 rad finishes within a few times what it takes square to the axes, and a row holds it to that.
