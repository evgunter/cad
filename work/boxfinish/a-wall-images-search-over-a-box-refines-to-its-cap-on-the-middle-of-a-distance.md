---
id: a-wall-images-search-over-a-box-refines-to-its-cap-on-the-middle-of-a-distance
kind: issue
title: A curve's image on a spline wall is refined until the middle of a distance's enclosure is under 64 ulp, which over a box it never is, so the search runs to its cap or out of memory
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
branch: boxfinish/a-wall-image-is-searched-at-the-boxs-middles
---

**What happens.** A curve's image on a spline wall is refined where it misses the path of the wall's feet. A miss under the length that
`f64` resolves there (`crates/geom-brep/src/carrier_image.rs`, `miss` and `resolution`: 64 ulp) asks for no knot. The miss is read as the
middle of the distance's enclosure. Over a box the distance between two coinciding points is an interval from zero up, so its middle is of
the order of the box and not of the miss, and no knot brings it down.

**Measured (2026-12-27, main `8ecefde7ed2`):** a bilinear wall from the side `[-1, 1]` at height 0 to the side `[-h, h]` turned by 0.3 at
height 1, `h = 0.6 ± w`, and the ruling at 0.4 of the height, stored as a line:

| `w` | `f64` | `Interval` | `Sym<Interval>` |
|---|---|---|---|
| 1e-15 to 1e-12 | fits, 84 feet | fits, 83 or 84 | fits, 83 or 84 |
| 1e-10 | | 26,844 feet, then `Spent` at 4,096 `image_knots` | past a limit of 2.5 GB |
| 1e-8 | | refuses: the foot path is not followed | refuses the same way |
| 1e-4 | | refuses the same way, after 61,980 open feet | past the limit |

Stored as a spline of degree one it does the same.

**A smaller width suffices on a quadratic wall** (the review of PR 11845): at `Sym<Interval>` ±1e-13, with the edge 1.01e-9 off the wall, the
search passes 5 GB, on main before that PR too. The pose is `Shape::Bent` in `crates/geom-brep/tests/review_11845_family.rs` on
`review/a-wall-images-feet`.

**What may cure it.** The image is a proposal and its certificate proves it, so the search could read the curve and the wall at the box's
middles, as `edge_nurbs::chart_foot` does. Its refusals (`OffWall`, `AmbiguousBranch`) are answers about every member, and would need the box still.

**A guess at what else the miss could be compared with:** the enclosure's upper end against the tolerance that the image needs
(`IMAGE_MISS` of the band's zero), or the enclosure's own width, stopping once a halving no longer narrows it. Neither is tried.

**Done** when the image of an edge that fits at `f64` is searched for in about as many feet over a box.

**P1**: a run that ends out of memory at ±1e-10 is worse than a refusal. No document is known to stop here.

## Closed (2026-12-27)

Over a box of width the whole search runs at `f64`, on the curve and the wall at the middles of their numbers
(`carrier_image::Boxed`). The row's wall comes to the same knots at ±1e-10 and ±1e-9 as at one wall. It certifies at the first; at the
second the wall moves past the band's zero, and the certificate leaves it open. A refusal at the middles is handed on only where the box decides it at the place where the search stopped.

The certificate over a box far past the band has a cost of its own, which is not this row's:
`the-certificate-of-an-edges-image-over-a-box-past-the-band-runs-long-before-it-answers-undecided`.
