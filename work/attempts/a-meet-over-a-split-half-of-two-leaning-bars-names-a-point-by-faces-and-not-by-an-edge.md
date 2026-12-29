---
id: a-meet-over-a-split-half-of-two-leaning-bars-names-a-point-by-faces-and-not-by-an-edge
kind: issue
title: Over a split half of two square bars within the band, a meet can name a point by three faces through it where over flush bars it is an edge crossing a face
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the drive of documents for PR 10991, on `main` at `440e6cd3b5` and with
that PR alike. It is not that PR's fault: no edge's class is wrong here.

## What goes wrong

Two bars of a square section, `(-0.5, 0)` to `(0.4, 0.5)`, 0.5 tall, stand end
to end, the upper leaning by under ε as far as they run. They are assembled, the
lower first and the upper second or the other way, and split by the plane
`x = -0.1`. The half that keeps `x > -0.1` is met with a prism whose edge runs 30
either way through the middle of the seam. Of 121 drawn prisms, 95 build over
both the flush and the leaning bars, and two are named otherwise. A name's senses
there:

| Pose | Over flush bars | Over leaning ones |
|---|---|---|
| lean 0.6 ε about 4.195112 rad, the upper first; the edge at bearing 2.664079, tilt −0.420529, spin 5.420241 | an edge that `Leaves` | `Through` three faces |
| lean −0.3 ε about 4.141479 rad, the same; 4.902108, −0.000611, 4.457031 | four single `Enters` or `Leaves` | four points `Through` three faces each |

So a name can change its form when a part moves by less than ε. The rest of each
table is alike. The pose is `over_two_bars` in
`crates/editor-core/tests/emit_crossing_sense_at_a_tie.rs`, with a square outline
and the verb `Intersect`.

## Not looked into

Which reading chooses between the two forms. In both, the seam's own edges are cut
by the prism's faces, so a likely place is where two sides that are coplanar over
the flush bars, and stay two faces over the leaning ones, meet a cut.
