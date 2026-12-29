---
id: main-red-the-mate-corpus-solve-digest-is-off-its-pin-again-on-12-27
kind: issue
title: Main red (slow set): msolve14's f64 solve digest is off its pin again
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`msolve14_run_scalar::a3_the_f64_solve_is_its_pinned_digest_on_the_mate_corpus` (slow set, `editor-core::all`) is
red on main `1c345bf4f59` at the default ε (1e-9):

> the f64 solve moved on the mate corpus at ε = 1e-9: 0x4c56197bf16dcd3a

The pin is `0x0318_eb3f_562a_0afe`. PR 11247's branch at `942e668c237`, which held that main, reads the same digest.
The other two rows of ε were not run.

The merge that moved it is not looked for. The move before this one was by rounding
(`main-red-the-mate-corpus-solve-digest-moved-by-rounding-with-pr-10790`, closed), which says nothing of this one:
whether poses moved, and by how much, is to be read before the pin is.

**PR 11250 writes a new pin, and this stays owed** (2026-12-29). An instance's
marks are fed to this digest, so that PR had to move the pin, and the value that
it measured holds this move too. Its branch, with main at `1e0d0553fc` merged,
reads `0xc8db4f56e134b441` at 1e-9, `0xc78103f85adc8633` at 1e-6 and
`0xc21a98188e85a293` at the least ε, and those are the pins now. Main at that
commit still read `0x4c56197bf16dcd3a` at 1e-9. So the row is green and says
nothing of what moved before: whether poses did is to be read between `0318…` and
`4c56…`, on main without that PR.
