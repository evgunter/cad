---
id: a-loft-cut-level-over-a-box-runs-out-of-memory
kind: issue
title: A loft cut by a level plane over a box runs past 6.5 GB, where f64 cuts it
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: boxfinish/a-search-over-a-box-holds-no-more-than-it-reads
closed: 2026-12-26
pr: 11731
---

Row 5 of `a-loft-certifies-as-it-stands-and-nothing-cut-from-it-or-joined-to-it-does`, which has the harness.

**The document.** A 2 m square, lofted straight up 1 m to a square of 1.2 m whose size is the variable,
split by the plane `z = 0.4`. The same with a unit square whose far corner is drawn out to 1.3 m.

**Measured.** At ±0.05, ±1e-3 and ±1e-7 the drive runs out of a 5 GB limit. One evaluation at
`Sym<Interval>` over the leaf that holds the nominal, at ±1e-3 / 16, runs out of 6.5 GB. The allocation
that fails in the drive is of 679,477,264 bytes, the same at every width and for both documents. At
6e-11 the drive answers: one leaf, refused, since the `f64` cut leaves readings open. At `f64` the cut
succeeds.

**Not traced:** what holds the memory. A cut across the same walls on a slant refuses instead, in under
a minute.

**Done** when the cut answers over a box, or refuses, in a bounded memory.

## Read 2026-12-26 (nothing run)

**What holds the memory is likely a table of expression nodes, by the size of the allocation that fails.** The
symbolic tier keeps `nodes: IdMap<SymNode>` (`crates/geom-core/src/sym/memo.rs`, in `DriveMemo`'s `Inner` and again in
each leaf's `Warm`). A `SymId` is a `u128` and a `SymNode` an op, a `u64` and three ids, so an entry is likely 80
bytes, and 81 with the map's control byte. 679,477,264 is exactly 2^23 × 81 + 16: that map growing to 2^23 slots,
which it does past about 3.67 million nodes.

The same arithmetic fits a trace already made. In
`after-two-arcs-are-left-unread-over-a-box-a-search-spends-seconds-and-settles-nothing` the failing allocation is
2,717,909,008 bytes, exactly 2^25 × 81 + 16, and its stack names `DriveMemo::record_node`.

So what is likely growing is a search that writes its arithmetic as new expressions, and one size at every width
fits that. **Not known:** which search it is. Nothing here shows that it is the one of that row.

**Next step:** a stack at the failing allocation, as that row has, to name the search.

## Traced (2026-12-26, main `e3c2872b30`)

Both documents still run out of 4 GB, in 12 s. The stack, at every sample taken that could be placed: `split` → `insert_crossings` →
`certify::row_certificate` → `pcurve_cache::spline_incidence::read_samples_as`, the wall edge just cut read against its spline wall.

**What holds the memory.** Each sample of the edge is read against one chart point, at a foot found in `f64`. Where that is not decided,
the chart's cells are walked, up to 4,096 visits, every cell's net new expressions. On a wall and edge alone, four or five such
samples take 3 GB, and an edge has at least 65.

**Why the foot does not decide.** `NurbsSurface::eval_at` enters the foot as an opaque number (`geom::places::at_place`), on which the
tier's read over a box declines, so the sample's motion and the chart point's do not cancel and the miss reads as wide as the box.
Entered as a place, two of the four edges tried read on in 0.04 s, up to ±5e-2. The two whose direction is divided by its length do not.

**That read only words a refusal.** On a spline wall it is taken where the row's certificate has refused (`pcurve_cache::incidence_ended`).
With it left out, both documents, and a loft whose four walls are all twisted, refuse typed in half a second, under 90 MB.

## What the certificate refuses (2026-12-26)

`EnvelopeRead::Envelope`, `[0, 2.8e-3]` over ±1e-3, on the corner edge that the plane has just cut: a spline that is its wall's own boundary
column. `pcurve_cache::seam_envelope` answers a sum of two terms that are zero for different reasons:

- the edge's control points against the column's are the same expressions, so zero by form, and as wide as the box by value;
- how far the span leaves the column's domain holds the cut's parameter, a root that a search found and so an unknown to the symbolic
  tier. It is zero by value and not by form.

The sum is shown zero by neither. The whole edge passes, since its ends are 0 and 1.

**Tried**, in a throwaway tree: where the span is shown to lie in the domain, no such term is added. All three lofts then pass the edge
at ±1e-3 and ±1e-5 in under a second and 130 MB, and refuse next on `NoMarch`: a plane is not marched against a spline wall over a box
(`a-lofts-flat-wall-is-a-spline-so-no-plane-cuts-it-over-a-box`, `a-plane-does-not-march-against-a-curved-spline-wall-over-a-box`).
So that cure ends the memory and certifies no cut by itself.

The frustum's walls are all flat, and two of the other document's are.

## Closed (PR 11731)

How far a span leaves its column's domain is added only where the span is not shown to lie in the domain, by one rule for each end
(`pcurve_cache::escape`). The certificate then holds over the box, and the walk is not reached. Split at `z = 0.4` over ±1e-3, under a
limit of 4 GB; ±1e-5 gives the same within 0.3 s and 1 MB, and the memory before within 100 MB:

| the loft | before | after | what stops it now |
| --- | --- | --- | --- |
| square to a smaller square, all walls flat | out of memory in 19 s | 0.7 s, 126 MB | `WallSection`, `NoMarch`: the flat wall is stored as a spline (`a-lofts-flat-wall-is-a-spline-so-no-plane-cuts-it-over-a-box`) |
| one corner drawn out, two walls flat and two twisted | out of memory in 23 s | 0.6 s, 119 MB | the same, and then `a-plane-does-not-march-against-a-curved-spline-wall-over-a-box` |
| square to a turned square, all twisted | out of memory in 20 s | 1.0 s, 129 MB | `a-plane-does-not-march-against-a-curved-spline-wall-over-a-box` |
| the last with its height the variable | refused in 0.9 s, 84 MB | as before | `a-spline-edges-crossing-that-moves-with-the-box-is-read-off-the-face` |

No cut of a loft certifies yet. An edge that a spline wall refuses still reaches the walk
(`an-edge-refused-on-its-spline-wall-is-then-walked-for-gigabytes-over-a-box`).
