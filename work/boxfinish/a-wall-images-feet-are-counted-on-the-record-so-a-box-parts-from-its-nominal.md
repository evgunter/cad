---
id: a-wall-images-feet-are-counted-on-the-record-so-a-box-parts-from-its-nominal
kind: issue
title: The feet a carrier's image on a spline wall is fitted at are counted on the record, so a box that fits at more of them parts from its nominal
status: closed
opened: 2026-12-27
closed: 2026-12-27
pr: 11845
priority: P1
cost: M
---

**What happens.** Where an edge has no closed image on a spline wall, `geom-brep`'s `carrier_image.rs` fits one through feet on the wall, and
each foot leaves its reading on the record (`WallFoot::Image`, a decided zero). How many feet are read is the search's route. Over a box
it can be more than at the nominal, and the leaf is then refused for good as `Parted`, with every answer the same.

**Measured (2026-12-27, throwaway trees on main `86874631adc` with PR 11433):**

- the curved loft flush on a block, with a trial that reads the plane's section as the wall's own row: 7,998 steps at `f64` and 8,624 over the
  box, nothing open. The 626 more are 612 `WallFoot::Image` and 14 `ChartClosure::VClosed` ahead of them;
- a loft of three slabs whose middle corner moves: one to three feet more at `f64`, beside a critical value that reads otherwise. It
  certifies on main without PR 11433.

**On main alone no document is known to stop here.** Both need a change that has not landed.

**What may cure it.** The image's answer is its certificate, which stands on the record by itself. The feet place what is then proved, so
their readings are a route. Not checked: whether any reader rests on a foot where no certificate follows.

**Done** when an image fitted at more feet leaves the same record.

**P1**: it stands between PR 11433, which opens six of the cut frustums, and a document that main certifies (the loft of three slabs).

**Closed.** The feet leave the record where the image's certificate holds, and stand where it or the search refuses
(`carrier_image::Proposed`, ledger row F100). Whether the wall closes, which the search asks too, chooses the image's lap and stands: the
certificate asks it once, at every member. Two rows hold what is left:
`a-wall-images-search-over-a-box-refines-to-its-cap-on-the-middle-of-a-distance`, a search that reads far more feet over a box, and
`an-edge-on-a-spline-walls-side-is-named-in-the-domain-only-where-an-enclosure-leaves-it`, an edge on a closed wall's seam.
