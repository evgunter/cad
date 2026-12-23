---
id: a-touchs-links-charge-twice-their-ties-where-a-pair-stands-one-distance-apart
kind: issue
title: rest::by_round, judge and one_material charge twice a link's tie, or twice two links' sum, to every reading of a touch, where the two points a reading compares stand one distance apart
status: open
opened: 2026-12-22
---


Filed by `a-gathered-cones-tie-is-charged-per-pair-and-a-reach-re-read-at-another-apex-widens`, which took the Boolean's gathered cones off `link::metric::Reading::tied`: each of their decisions charges the distance between the two points it compares (`ConeReading::ByApexes`). The census's touch analysis stays on `tied`, its only reader outside rows, because its links' rays do not carry the point they leave.

What each charges today, and what the pair a reading compares stands apart:

| Site (`crates/topo/src/link.rs`) | Charged | The pair's own distance |
|---|---|---|
| `rest::by_round` | `2·a.tie` | a sector's apex against the round face's point `p`: at most `a.tie` |
| `rest::judge`, through `rest::reading` | `2·(a.tie + b.tie)` | an apex of `a` against one of `b`: at most `a.tie + b.tie` |
| `rest::one_material`, `one_material_tangent`, through `reading(link, link)` | `4·tie` | two apexes of one link: at most `2·tie` |

So a definite sign up to one more tie sum past the band's edge refuses than has to. It never under-charges. At the default `K = 10` that is a sign between `10·zero + g` and `10·zero + 2g` (twice that window for `one_material`), so at most 1e-9 m to 2e-9 m of a stand-off near 1e-8 m.

**What a fix has to answer first.** A link of real points (`Link<T>`, planar faces) reads a point drawn in to a ray's real point (`link::within`), and `tied`'s factor of two is derived from that: the two lines part there by up to twice the tie. One distance is shown for a cone of directions only. A tangent link (`Link<T, Dir<T>>`) could take `ConeReading::ByApexes` once `Link::of_tangent` says where each ray leaves (`Dir::leaving`); its second-order readers charge their residue on top (`Reading::charged`), and its drawn directions are drawn again, which `dir::Leaves` has no place for.
