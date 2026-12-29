---
id: a-wall-images-search-over-a-box-refines-to-its-cap-on-the-middle-of-a-distance
kind: issue
title: A curve's image on a spline wall is refined until the middle of a distance's enclosure is under 64 ulp, which over a box it never is, so the search runs to its cap or out of memory
status: open
opened: 2026-12-27
priority: P2
cost: M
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

**A cure is written, and parked**: branch `boxfinish/a-wall-image-is-searched-at-the-boxs-middles` at `6502d7d37fe`, about 400 lines with its
rows. It reads the curve and the wall at the box's middles, and the certificate proves the image over the box as before. A refusal
(`OffWall`, `AmbiguousBranch`) is handed on only where it is decided over the box, and anything else is left open. Its own rows pass there.
The whole test suite, clippy and the gates have not been run on it, and main has moved since: a closed wall's certificate now records at
which end of the domain the image stands, so an image searched at the middles may keep the other seam line than a member does.

What each search does, at tolerance 1e-9, unoptimised:

| box | main's search | the search at the middles |
|---|---|---|
| to ±3e-11 | certifies | certifies |
| ±1e-10 | `Interval`: 16,000 to 34,000 feet, then `Spent`; `Sym<Interval>`: past 30 s or 2.6 GB | certifies in milliseconds |
| from about ±1e-9 | refuses, the foot path not followed; up to 65,000 open feet and 36 s | finds the image; the certificate over the box is undecided |

In eight shapes of wall, at widths from 0 to 1e-3, it refused no box that has a member that fits.

**No document is known to reach it.** Counted on 2026-12-27, a line for each search and the width of what it was asked over: 52 loft
documents (cut, united, spun and shelled ones among them) driven at ±1e-3 and at ±1e-7 make 1,184 searches on main (`5f1ee802d5e`), and 1,184
on the branch that deletes the sweep's leaf switch (`088126b9bcb`), every one at a point and none over a box. Seven of those 208 drives stopped
at a limit of 5 GB or 200 s, and are counted up to there. Of `editor-core`'s own tests only a first part was counted, on that branch: 48
searches, all at points.

**Taken up when a document searches for an image over a box.**

**A guess at what else the miss could be compared with:** the enclosure's upper end against the tolerance that the image needs
(`IMAGE_MISS` of the band's zero), or the enclosure's own width, stopping once a halving no longer narrows it. Neither is tried.

**Done** when the image of an edge that fits at `f64` is searched for in about as many feet over a box.

**P2**: a run that ends out of memory at ±1e-10 is worse than a refusal, but no document is known to search for an image over a box.
