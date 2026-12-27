---
id: two-tangent-faces-that-no-direction-parts-are-glued-though-the-touch-lies-on-neither
kind: issue
title: Two faces on tangent carriers that no direction parts are glued though the carriers touch off one of them
status: open
opened: 2026-12-27
priority: P1
cost: M
---

The glue door asks of two faces whose carriers touch along a curve whether they meet
(`crates/topo/src/census/one_carrier.rs`, `stand_along`): a point of the curve placed in both faces shows that they
do, and a direction that parts them that they do not. **Where no direction parts them, and none of the five points
asked is in both, the pair is unread and is still glued.** Nothing is left open on the record, so nothing says so.

**The least pose.** A block over x in [1, 2], y in [0.25, 3], z in [0, 3], less the slot y in [1.25, 2.25], z > 1, so
its face on x = 1 is a U. A rod of radius 0.25 about (1.25, 1.75), z from 1.5 to 2.5, stands in the slot. Its wall
touches the plane x = 1 along a line that runs in the slot, 0.5 from the U. The U and each quarter wall that ends on
that line are glued: two pairs, at `f64` and over a box.

**What a reader can do wrong with it:**

- A box that holds the place where the two bodies' boxes come to meet, from a nominal where they miss, parts at the
  glue search with nothing open, and is refused as a turn. That is what
  `work/boxfinish/the-glue-door-glues-two-tangent-carriers-faces-that-stand-apart.md` was for faces that a direction
  parts. By reading, not run in this pose.
- No wrong output was found. The union above builds two shells and 16 faces, as it should. The one-sided cover
  that the glue gives is true of the two carriers, whatever the faces do.

**What would answer it:** the whole stretch read against one face's boundary. Where no edge of the face comes to the
curve and one point of it is out, all of it is out (`crate::line_runs::line_runs_through_faces` cuts a line so). It
reads interiors, and a touch along an edge of both is a meeting that has to stay glued. Two faces within the band of
each other beside the curve have to be read too: carriers that touch stay within the band for `2 sqrt(2 r eps)` across it.
