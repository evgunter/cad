# Which work no question holds: how it was read

Scratch, never merged. The answers are in `work/scalar/which-searches-does-no-question-hold.md` on main; this page says how the numbers were made. The recorder is `REPORT-2.md`'s, its patch and doors now applied to the tree, on main `02e2b622d81`.

**The sampler** (`steplog.rs` `stacks`, `STEP_STACK=<units>`): in a build with `--cfg step_ops`, one stack in so many units, one an interval operation and two a margin, walked by frame pointers, with the outermost question, the innermost one and the operation. It counts work and not time, so a busy machine changes nothing. `sym.py <binary> <dir>` names the frames.

```
. env: RUSTFLAGS="--cfg step_ops -C force-frame-pointers=yes" CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
r.sh <dir> <eps> <units a sample> <seconds> <test> [VAR=value]
split.py, srch.py <stacks.txt>      the work under no question: fixed or searched, by where and by loop
callers.py <stacks.txt> <regex> <depth>   who calls it
kinds.py, outq.py, big.sh           shares by kind; the outermost questions; the dearest of a directory
fitgdb*.py, fitrun*.sh, live.sh     the count at each start of a wall's fit, or now, read under gdb
```

- `CAD_TOLERANCE_EPS` below about 1.37e-12 falls back to 1e-9 without a word. A first batch asked for 1e-12 and was 1e-9; it is used as 1e-9 (`sw9`, 216 of `sweep`'s 390 rows) and nowhere as 1e-12. `scripts/admitted-eps.py` says what is admitted.
- The operation counts of `fitgdb*.py` and `live.sh` are interval operations alone, without margins.
- `raw3/` holds the printed output.
