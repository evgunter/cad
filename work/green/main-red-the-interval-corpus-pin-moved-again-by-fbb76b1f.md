---
id: main-red-the-interval-corpus-pin-moved-again-by-fbb76b1f
kind: issue
title: m10_p_fence's the_interval_corpus_holds_sectcones_move_unjudged is red on main at fbb76b1f (the pin from 1d912b06 moved)
status: closed
opened: 2026-12-01
closed: 2026-12-10
pr: 8879
---


`editor-core::all m10_p_fence::the_interval_corpus_holds_sectcones_move_unjudged` (`crates/editor-core/tests/m10_p_fence.rs:402`) fails on main at `fbb76b1f18d`. That is before PR 7922 merged; it is also red after the merge (`136b18eedc6`) and at `b43f7f466`.

```
the corpus's Interval geometry moved
  left: (2203690529664445363, 7594342825753817703)
 right: (2384572849807029161, 8157855796091655613)
```

The pin was last written in `1d912b06631` (2026-11-30). It is an id-masked Interval pin that holds SECTCONE's move unjudged (see the closed `main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9`). So a commit between `1d912b06631` and `fbb76b1f18d` moved the corpus's Interval geometry without re-pinning. Bisect that range, then judge the move or re-pin with its cause. It runs in about 43 s locally. 7938's CI surfaced it (lane comment on that PR). It is not FORMWORDS': 7922 is after it.

Filed by the FORMWORDS orchestrator.

## Closed

2026-12-10: the move this row names is gone. The pin was re-taken after it in `8c6c338b0b`, `0560859034` and `6fac834e0b` (`crates/editor-core/tests/m10_p_fence.rs`, `the_interval_corpus_holds_sectcones_move_unjudged`). The pin is red again on main for a newer move. Part of it is `path_sweeps` joining the corpus (PR 8879, `main-red-the-corpus-readers-left-red-by-path-sweeps`); the rest is on `main-red-the-interval-corpus-moved-after-6fac834e-with-f64-unmoved`. (GREEN path-sweeps lane)
