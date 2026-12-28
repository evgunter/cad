---
id: sample-offset-answers-a-quantile-outside-zero-to-one
kind: issue
title: sample_offset is documented over u in [0, 1) and answers for any u: 2.0 gives an offset outside a uniform law's support, NaN gives a NaN offset
status: open
opened: 2026-12-25
priority: P4
cost: E
---


Found by inspection; not run.

`sample_offset` (`crates/editor-core/src/analysis.rs:1767`) says `u` is a draw in `[0, 1)` and checks nothing. The Monte-Carlo lane only passes such draws, but Python binds the door (`crates/pncad-py/src/py/analysis.rs`, `sample_offset`), so any float reaches it:

- `Uniform { lo, hi }` answers `lo + (hi - lo) * u`: `u = 2.0` is an offset outside the support, and `u = NaN` a `Length` holding NaN.
- `Normal` clamps `u`, so `2.0` answers the bracket's end. NaN passes `clamp`, fails every comparison and answers the same end.
- `TruncatedNormal` answers its upper limit for both.

Refuse a `u` outside the range in the kernel door, or at the Python boundary with `ValueError`.
