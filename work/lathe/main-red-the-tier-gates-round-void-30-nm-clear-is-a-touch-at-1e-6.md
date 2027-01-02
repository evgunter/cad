---
id: main-red-the-tier-gates-round-void-30-nm-clear-is-a-touch-at-1e-6
kind: issue
title: main red: tier_gate's round void 30 nm clear of its post is pinned as importing at every eps, and is one touch at 1e-6
status: closed
opened: 2026-12-27
priority: P1
cost: E
closed: 2027-01-02
---


`tier_gate::every_corpus_import_passes_the_shared_gate` pins
`elliptic-wall/clear_by_30nm_round.stp` as `Pass(1, 2, 8, 12, 8)` at every ε
(`crates/step-import/tests/tier_gate.rs`). At ε 1e-6 the file is refused: "two
faces of one part are pinched together along a line at (0.8441921202597589,
2.8787739862815442, 0.09967924884777468) with material between them on both
sides, and no edge lies on the line". It imports as pinned at 1e-9 and at
1.37e-12.

It is the round twin of
[`main-red-the-tier-gates-oval-void-30-nm-clear-is-pinned-at-one-eps`](main-red-the-tier-gates-oval-void-30-nm-clear-is-pinned-at-one-eps.md),
which stands before it in the corpus. The test stopped at its first failing
cell, so the oval hid this one. It now goes through every cell, and these two
are all that fail at the three ε.

Read, not traced: the 30 nm gap is 0.03 ε at 1e-6, a touch, so the refusal is
right and the pin is what is wrong. The file wants to be `EpsSensitive` with a
cell for each ε in `EPS_ROWS`, as its twin does, and one change can do both.

Reproduce:

    CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p step-import --test all \
      --ignore-default-filter -E 'test(every_corpus_import_passes_the_shared_gate)'

## Closed

The table of `tier_gate.rs` holds a cell for each ε for this file, as for its
twin: `Refused("pinched together")` at 1e-6, and the import at 1e-9 and 1.37e-12.
The row had been left open when the two were mended together.
