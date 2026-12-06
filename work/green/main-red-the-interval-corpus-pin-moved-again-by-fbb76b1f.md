---
id: main-red-the-interval-corpus-pin-moved-again-by-fbb76b1f
kind: issue
title: m10_p_fence's the_interval_corpus_holds_sectcones_move_unjudged is red on main at fbb76b1f (the pin from 1d912b06 moved)
status: open
opened: 2026-12-01
---


`editor-core::all m10_p_fence::the_interval_corpus_holds_sectcones_move_unjudged` (`crates/editor-core/tests/m10_p_fence.rs:402`) fails on main at `fbb76b1f18d`. That is before PR 7922 merged; it is also red after the merge (`136b18eedc6`) and at `b43f7f466`.

```
the corpus's Interval geometry moved
  left: (2203690529664445363, 7594342825753817703)
 right: (2384572849807029161, 8157855796091655613)
```

The pin was last written in `1d912b06631` (2026-11-30). It is an id-masked Interval pin that holds SECTCONE's move unjudged (see the closed `main-red-eleven-editor-core-and-sweep-rows-moved-on-main-after-c390e1f9`). So a commit between `1d912b06631` and `fbb76b1f18d` moved the corpus's Interval geometry without re-pinning. Bisect that range, then judge the move or re-pin with its cause. It runs in about 43 s locally. 7938's CI surfaced it (lane comment on that PR). It is not FORMWORDS': 7922 is after it.

Filed by the FORMWORDS orchestrator.
