---
id: one-stop-with-no-certified-error-puts-its-whole-faces-placement-at-the-band
kind: issue
title: One stop with no certified error puts its whole face's placement at the band, however far from the set it stands
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found while tracing the witness of `a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point`.

**What happens.** `placement_band` (`crates/topo/src/cell_region.rs`) places a set's station at the greatest error of the face's stops, and at the verdict's band where any one stop carries none. A chart or scaffold edge on the far side of a face so puts every station of it at the band, though step 1 has cleared that stop by the band. A station beside a certified corner, within `K·ε` of it, then reads on the trim, and the set is undecided.

**The witness.** The coaxial seam's `A ∪ B` turned (`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`), with the rest ask wired. In a scratch build where a moved body's stops read their certificates, the torus face at the refused corner has ten certified stops and six at the band, the nearest of those 0.06 away. All sixteen clear, the station's band is still `(ε, K·ε)`, and the witness is undecided. Leaving the six out of the band, the turned and the mirrored pose are embedded.

**What would mend it.** The band wants an argument about the stops near the station, not all of them. The scratch build's reading is not that argument: the point door reads the whole region at one band, the far stops too. One way is to hand the door two bands, the boundary read at the near stops' error and the interior walk at the verdict's.

## Not built: no curved face keeps a banded stop (2026-12-23)

`embed/trim-error-without-locus` derives an error for every edge that has no locus certificate. Measured on it (`b878a1c1ac`, which holds `embed/moved-trim-bound`) with main and `embed/rest-ask-wired` merged, f64, ε 1e-9, opt level 1:
- **The coaxial seam is embedded** in `A ∪ B` and `B − A`, each turned and mirrored. None of its faces has a banded stop.
- **754 `sweep::all` rows** of the suites that hold the ask's red rows, and of others by name, each capped at 60 s. 56 did not finish; what they had lifted by then is counted. 180 rows lift a face:

| Face | Lifts | With a banded stop |
|---|---|---|
| cylinder | 1086 | 0 |
| cone | 447 | 0 |
| torus | 306 | 0 |
| sphere | 230 | 0 |
| spindle | 30 | 0 |
| plane | 8596 | 44 |
| spline | 63 | 63 |

- **The planes' 44** hold an edge decided off its own face, by 0.002 to 0.5. They are bodies made wrong on purpose, four rows of `self_intersection_proves_injectivity` that must never hold (a base tipped through a wall, three flaps through one).
- **The splines' 63**: the reader of an edge's distance reads an analytic face only.

It stays the answer if a banded stop comes back on a curved face. **The design, probed and not built:**
1. The door reads each decision about one edge at that edge's band, `(m/2, m)`, `m` the greatest of its own error and its two end vertices'; at the verdict's band where any of the three has none.
2. What is about no single edge stays at the verdict's band: the carrier, a leg's own construction, an apex, the order of two crossings, the side at the closest.
3. The side is right because step 1 clears each stop by its own error, so moving an edge from where it is stored to where it is never crosses the station.
4. The end vertices are in `m` because consecutive edges may leave a gap at a vertex. A path through a gap wider than the band misses both and names the wrong side.
5. A finer boundary pass with the walk left at the band does not do: on the seam every path crosses a near edge within `K·ε` of its end.
6. It touches `region::offer`, `Region::on_boundary`, the three regions' `contains`, and the curved placement in `contain.rs`. Planar faces are left as they are. Letter H.
