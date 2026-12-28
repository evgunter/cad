---
id: a-pick-of-an-empty-piece-reads-only-beside-another
kind: issue
title: A pick of an empty piece reads while its list holds something else, and refuses once it is alone
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by a sweep of random combines for PR 10758.

`n = b ∩ c`, two bodies that do not meet, so `n` is empty. `both = ⊔[n, c]` is copied, and `x = d − (the piece n of the copy)`. `x` is `d`. Take `c` out of `both`, so that it lists `n` alone, and `x` refuses: "names no piece at step 1 of its path: its copy's source holds none there" (`crates/editor-core/src/eval/mod.rs`). The piece is empty both times, and only what stands beside it changed.

In the viewer, `c ∪ b` with the product `[x, b]` does it: `c` gives way to the result, and the product then has no value. 7 of 2396 random presses, each with an empty intersection as the piece. The recipe does not say that the intersection is empty, so the takeover cannot foresee it.

**Closes when** a pick of an empty piece reads as ∅ whatever its list holds beside it (`docs/DESIGN.md` `[topology.conventions]`), or refuses both times.
