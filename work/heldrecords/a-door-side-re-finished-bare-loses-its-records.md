---
id: a-door-side-re-finished-bare-loses-its-records
kind: issue
title: About 307 test sites re-finish a door's side with its records dropped (finished(…, Body::clone(…)), halves_at_rest), which refuses once the side holds a coincidence tier 3 hands on
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Found by EMBEDCORNER's `embedcorner/coincident-tie-to-gate` (PR 8844)
and its review (R2, style 8).

**The class.** A test takes a body a door returned (a split side, a
Boolean result), clones its `Body` and finishes it again bare, to
measure a volume or count entities. The re-finish drops the side's
records.

**The grep:** `rg 'finished\([^)]*Body::clone' crates/*/tests` finds 307
sites in 181 files at PR 8844's head. `halves_at_rest`
(`crates/sweep/tests/common/bores.rs`) does the same for its callers by
returning the halves' `Body`s.

**The hazard.** Since PR 8844, tier 3 hands two edges that leave a vertex
along one carrier to the at-rest gate, and the gate refuses an
unrecorded pair. A re-finished side that holds such a pair (a slit, a
keel, a pinch) refuses `UnrecordedContact` though the door's own finish
read it recorded.

PR 8844 fixed the ten sites that moved:
- the keel tree ×2;
- the nested strut;
- the elliptic keel ring ×2;
- editor-core's keel ring;
- `review_subtract_delta` ×2;
- union member orders.

Each now measures the finished body the door returned (editor-core
`corpus::finished_of`).

**Why the rest pass today.** Their bodies hold no tied coincidence, so
the re-finish loses nothing tier 3 reads. That holds per body, not per
site: a change to a fixture that brings a slit or a pinch into one of
them turns it red, with a finding that names the gap rather than the
change.

**Owed:** measure the finished side the door returned wherever a test
re-finishes one. Then retire the pattern, or confine it to bodies no
door made (hand-built fixtures).
