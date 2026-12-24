---
id: a-sections-twins-are-read-by-point-key-and-are-unmeasured-at-a-seam-or-an-uncut-neighbour
kind: issue
title: A section cell's twins are re-derived by point key, and the twin rule is unmeasured on a periodic seam, on a boundary section with no twin, and on several edges over one point pair
status: open
opened: 2026-11-28
priority: P2
cost: M
---


Found by the review of PR 7832 (`heldrecords/interior-minted`, the
probes on `heldrecords/review-interior-minted-3b9e71`).

## What

- **The rule.** `Incidence::chords` (`crates/topo/src/boolean/ops.rs:4447`)
  keeps a section cell in a divided face's interior only where each of
  its twins bounds only the face's fragments. `Incidence::of`
  (`ops.rs:4476`) takes as twins every clone cell of the same kind on
  the same point keys.
- **Read by point key, not from the op's records.** The op already
  records which cells are copies of which: the null-edge copy lists
  (`crate::lineage::NullEdgeCopies`, `Ledger.copies`,
  `crates/topo/src/boolean/mod.rs:2773`) and `Descendants::copies_of`
  (`ops.rs:4028`). The twin set re-derives those pairs from points
  instead, so it also takes in the operand's own uncut cells on the
  same points: 1150 of the 2546 excluding twins on ci are of that kind
  (review probe `TWINROOT`). This is the review's Q1.
- **Not measured:**
  - a section along a periodic face's seam, where the twin across the
    seam is a cell of the same face;
  - a boundary section with no twin, where the neighbouring face is
    uncut, so the twin rule keeps it interior. The review's
    `PROBE_TWIN1PANIC` never fired on ci or the slow set, so no test
    reaches it;
  - several edges over one point pair (a multi-edge), whose twin sets
    merge by points into one.

## Done when

Twins are read from the op's copy records, or each of the three cases
above has a row that pins what the rule does there.

## 2026-12-24 — the third case (`reachhold/subtract-cuts-a-line-touch`)

Several edges over one point pair no longer merge: an edge's twin also
runs the same path between the two points
(`census::edges_are_one_path`). The merge had dropped the record at the
end that a cut makes in a line touch
(`work/reachhold/a-subtract-through-a-line-touch-records-no-touch-at-the-end-it-cuts.md`),
and `sweep/tests/a_touch_beside_its_face_record_is_confirmed_on_the_line.rs`
`a_cut_across_a_touch_records_the_ends_it_makes` pins it. The first two
cases and the point-key reading stand.
