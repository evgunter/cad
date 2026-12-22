---
id: the-plane-part-reading-of-an-undecided-cell-is-reached-by-no-row-since-placement-reads-planes
kind: issue
title: The part reading's plane part of an undecided cell (clearance::part_gap) is reached by no row since placement reads plane faces: its mutant survives
status: open
opened: 2026-12-14
priority: P2
---


Found by `embed/near-run` (PR 8408) in its fix pass's mutant run
(2026-12-14, gate profile, ε 1e-9).

`crates/topo/src/clearance/part_distance.rs`, `distance_to_face`'s cell
arm reads an undecided cell of a plane face as the face's part of the
cell (`Regions::part` → `clearance::part_gap`), which raises a pair's low
end. It was built for `the_fin_crown_is_embedded_at_the_gates_budgets`,
which read `Budget { RunCuts }` without it. Since the fix pass a plane's
unbounded reach is past the band, so placement (`by_placement`) reads
plane faces, and a part past the band from the whole carrier clears
before either. The mutant that reads every plane part `Unread` now
survives the unit's rows, the revolved notch's, the part reading's and
the fin crown.

**Which way it errs.** `Unread` keeps the pair's own low end, a distance
from below: the mutant refuses more (spends cuts), never clears wrongly.

**Owed.** A row where the cell arm runs on a plane face (placement
declines: a station on the face's edge, or `L` not past the band beside
a short trim) and the plane part is what decides within the budget; or,
if none exists, the reading's removal argued against the fin crown's
cost.
