---
id: the-window-oracle-fuzz-row-is-red-on-main-at-seed-e23df1835f11f0ba
kind: issue
title: main red (fuzz): curve_pair's window oracle row is contradicted at eps 1e-12 at seed 0xe23df1835f11f0ba
status: closed
opened: 2026-12-19
priority: P2
cost: M
closed: 2026-12-24
---



Found by PR 9591's second delta read (2026-12-19), during its mutant run, and reproduced on main at `ce93c607ba` by the walk lane.

`geom-brep` `curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance` (`crates/geom-brep/src/curve_pair/pose/window/oracle.rs:300`, the assertion at line 409) fails at its ε 1e-12 leg:

```
CAD_FUZZ_SEED=0xe23df1835f11f0ba CAD_FUZZ_EFFORT=1 \
  cargo nextest run -p geom-brep --lib --ignore-default-filter \
  -E 'test(=curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance)'
```

```
ε 0.000000000001: 1 readings contradicted (reproduce with CAD_FUZZ_SEED=0xe23df1835f11f0ba CAD_FUZZ_EFFORT=1)
```

It is main's red, not PR 9591's: the PR does not touch `curve_pair/pose/window/`. A seed drawn at random will redden a hosted run that reaches the row.

`work/cpair/a-touch-window-fuzz-seed-contradicts-the-dense-distance-at-1e-12.md` (open) is the same oracle's sibling row, `…_at_a_touch`, at seeds 0x810fa45f837dd426 and 0x9ac83e19a6f5b5a3. Not root-caused here. A contradiction against the dense distance is a soundness question until shown otherwise; pin the seed as a deterministic row beside the fix.

- 2026-12-23: also red at seed `0x208ab4352b7956aa` (`CAD_FUZZ_EFFORT=1`), ε 1e-12, draw 33 at `f64`, `Recedes`. Found by the review of PR 9842 at `ef6b94220b`, whose diff changes no executable line.
- 2026-12-24: also red at seed `0xda8c29601c19b6c2` (`CAD_FUZZ_EFFORT=1`), ε 1e-12, draw 32, two `Recedes` readings. Found by the slow set of PR 10260 at `1541ba5339`, which changes nothing under `curve_pair`; not replayed on main.
- 2026-12-23: also red at seed `0x5ce812fcaa0d7cbe` (`CAD_FUZZ_EFFORT=1`), the row's 1e-12 band, draw 18 at `f64`, two `Recedes`. Found by PR 9817's local runs at `87d6e42772`, whose diff does not touch `curve_pair/pose/window/`.

**Closed 2026-12-24: fixed on main by PR 9931.** An arc that no ring bounds hands on no `Recedes`, which is what every reading here was. All four seeds above pass on main `ad742c8cc82`, replayed at effort 1. The row was also a second copy of CPAIR's `a-window-reading-at-f64-is-contradicted-by-the-dense-distance-since-7131s-squaring`, which keeps what is left: the bounds by which a piece is said to recede are what they were.
