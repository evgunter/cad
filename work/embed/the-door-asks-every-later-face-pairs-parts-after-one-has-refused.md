---
id: the-door-asks-every-later-face-pairs-parts-after-one-has-refused
kind: issue
title: The embedding door asks every later face pair's parts after one has refused, and reports only the first: most of a refused thin slab's time
status: open
opened: 2026-12-22
priority: P3
cost: E
---

## Finding

From the review of PR 9814 (its NOTE 3). The sweep in
`crates/topo/src/clearance.rs` asks `part_distance::ask` of each face pair
that meets. The first refusal is kept (`held.get_or_insert`) and the loop
goes on, so every later pair is asked too, and what it refuses is dropped.

**What it costs.** The thin slab's row at `f64`
(`a_thin_slabs_end_faces_are_read_whole_in_every_pose`, alone, opt 1, 4
vCPU) spent 26.6 s in part asks: 2.4 s on the pair whose refusal the door
reports, 22.4 s on the other pairs of bodies already refused, 1.8 s on six
pairs asked alone. At `Interval`: 3.8 s, 28.0 s, 2.8 s.

**The question.** Should the door stop asking at the first pair refused,
since it reports the first?

**What else reads the later pairs** (read in the code, not run):
- **Not the verdict.** `held` alone carries an ask's answer to it, and it
  keeps the first.
- **The walk does not read an ask's answer, but it does walk the later
  pairs.** Every pair is still pushed on the frontier, because a crossing
  the walk proves outranks a held refusal (`Crossed` and `Violated` are
  matched before it). So stopping the *asks* loses no crossing; stopping
  the *walk* would.
- **The memos.** The asks and the walk share the region and local memos,
  so a cell an ask placed is not placed again. An ask not made leaves its
  cells to the walk, where it reaches them.
- **`BoundReport::decided`** counts those placed cells, and would fall.

Ev ruled on PR 7309 that the embedding ask ends at its first finding
(`a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing`);
the held refusal is a later exception to it, for a crossing's sake.
