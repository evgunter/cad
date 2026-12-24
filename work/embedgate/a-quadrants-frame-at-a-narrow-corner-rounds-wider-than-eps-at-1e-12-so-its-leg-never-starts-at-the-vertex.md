---
id: a-quadrants-frame-at-a-narrow-corner-rounds-wider-than-eps-at-1e-12-so-its-leg-never-starts-at-the-vertex
kind: issue
title: A quadrant's frame at a narrow corner rounds wider than eps at 1e-12, so its leg never reads as starting at the vertex
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

Measured on `embedgate/merge-main-3` `afca119b75` at `CAD_TOLERANCE_EPS=1e-12`, with the vertex read one corner a visit. It stands behind `a-vertex-shared-alone-that-a-face-passes-twice-is-read-only-where-its-walls-there-are-a-planes-lines`, in both tests of `crates/sweep/tests/curved_notch_pinch.rs`.

`injective::quadrant` reads each leg in the affine frame of its two axes, each leaned a sixteenth or a quarter off a leg. `leaves_line` then asks, through `on_vertex`, that the leg start within eps of the vertex, in that frame. At a narrow corner the two axes are near one line, and the frame's coordinates round by more:

| corner | the leg's start, in the frame | axis length, m (the conics' semi-axes) |
|---|---|---|
| cylinder `6v1`, 0.76 degrees | +-1.5e-13 to +-2.3e-13 | 5.8 to 8.0 |
| plane, the corner with an ellipse | +-5.8e-13 to +-1.5e-12 | 5.8 to 7.2 |

So the enclosure is as wide as 1e-12 m or wider, and the test cannot hold at any depth. It is the only test in `leaves_line` that reads the band when no second order is asked, and the same cells pass it at 1e-9.

It only refuses. No body is known to need it that is not pinched; a narrow corner passed once has the same frame.

**At the least eps the tests run at, 1.37e-12 (`.config/least-eps`), no body is known to refuse for it.** On main at `416f49cff6` with PR 10411, the notch less the pinch, and each shell of the pinch less the notch, are embedded there: the 0.76 degree corner's start rounds by less than that. The plane's corner above can round by more, and its body refuses for another reason (it touches itself at the vertex).

## Next

The start is the vertex's own chart point less the leg's, a distance the chart gives before the frame. Read it there, or take the difference before the frame's map. Same quantity, same eps.

**Built, and not merged:** branch `embedgate/leg-start-in-the-chart` (PR 10584, closed), which reads the start in the chart, with its rows and its argument. The narrowest corner known to read without it at 1.37e-12 is the cylinder's above, 0.76 degrees. Take it up if a body at an eps the tests admit refuses for this.
