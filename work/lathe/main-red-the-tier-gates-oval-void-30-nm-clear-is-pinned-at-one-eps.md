---
id: main-red-the-tier-gates-oval-void-30-nm-clear-is-pinned-at-one-eps
kind: issue
title: main red: tier_gate's oval void 30 nm clear of its post is pinned undecided at every eps, and is one touch at 1e-6 and clear at 1.37e-12
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P1
cost: E
---

`tier_gate::every_corpus_import_passes_the_shared_gate`
(`crates/step-import/tests/tier_gate.rs`, slow set) fails on main
`09253e91953` at two of the three tolerances. Run there without any other
change. The cell came with PR 10460. The table pins
`elliptic-wall/clear_by_30nm_oval.stp` as `Refused("could not decide it")` at
every ε:

| ε | what the import answers | the 30 nm gap |
| --- | --- | --- |
| 1e-9 | refuses, "could not decide it", as pinned | 30 ε |
| 1e-6 | refuses, "two faces of one part are pinched together along a line at (2.251417734778046, -1.2629244370774806, -0.0497840086687914) with material between them on both sides, and no edge lies on the line" | 0.03 ε, a touch |
| 1.37e-12 | imports, one solid | 22 000 ε |

Read, not traced: each answer is what the gap is at that ε, so the file
wants to be `EpsSensitive` with a cell for each ε in `EPS_ROWS`, and not a repair
of the import. The refusal at 1e-9 is
`two-ovals-clear-by-tens-of-eps-refuse-as-undecided`, whose `Done when` moves
it too.

Reproduce:

    CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p step-import --test all \
      --ignore-default-filter -E 'test(every_corpus_import_passes_the_shared_gate)'

## Closed

Both files of the pair have a cell for each ε. The round twin was red at 1e-6
too, unseen because the sweep stops at the first file whose answer moved.

The gap was measured apart from the kernel, by the two sections' supports at 50
digits: 30.00000001 nm in the oval file and 30.000000 nm in the round one, each
at one ruling, the one that the 1e-6 refusal names. In the code
(`elliptic_walls_locus`, `crates/geom-brep/src/locus.rs`):

- at 1e-6 the two sections meet in one point, the gap being inside the zero, so
  the walls touch along a ruling;
- at 1.37e-12 they meet nowhere;
- at 1e-9 the walls are clear too, and the oval pair's refusal is of a reading
  that is not built (`two-ovals-clear-by-tens-of-eps-refuse-as-undecided`),
  whose `Done when` moves that cell.
