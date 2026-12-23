---
id: one-stop-with-no-certified-error-puts-its-whole-faces-placement-at-the-band
kind: issue
title: One stop with no certified error puts its whole face's placement at the band, however far from the set it stands
status: open
opened: 2026-12-23
priority: P1
cost: M
---

Found while tracing the witness of `a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point`.

**What happens.** `placement_band` (`crates/topo/src/cell_region.rs`) places a set's station at the greatest error of the face's stops, and at the verdict's band where any one stop carries none. A chart or scaffold edge on the far side of a face so puts every station of it at the band, though step 1 has cleared that stop by the band. A station beside a certified corner, within `K·ε` of it, then reads on the trim, and the set is undecided.

**The witness.** The coaxial seam's `A ∪ B` turned (`crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`), with the rest ask wired. In a scratch build where a moved body's stops read their certificates, the torus face at the refused corner has nine certified stops and seven at the band, the nearest of those 0.06 away. All sixteen clear, the station's band is still `(ε, K·ε)`, and the witness is undecided. Leaving the seven out of the band, the turned and the mirrored pose are embedded.

**What would mend it.** The band wants an argument about the stops near the station, not all of them. The scratch build's reading is not that argument: the point door reads the whole region at one band, the far stops too. One way is to hand the door two bands, the boundary read at the near stops' error and the interior walk at the verdict's.
