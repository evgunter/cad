---
id: main-red-the-cut-cylinder-sidecar-volume-pad-at-817f348
kind: issue
title: Main red at 817f348: the cut_cylinder sidecar's KERNEL_VOLUME_PAD_MM3 reads 1405.83 where it pins 1022.37
status: open
opened: 2026-12-15
priority: P2
cost: E
---


`kernel_sidecars::kernel_sidecar_fields_match_live_kernel`, a slow-set
row (run with `--ignore-default-filter`), is red on main at the default
ε. The live kernel reads `cut_cylinder`'s volume pad wider than the
sidecar pins:

    cut_cylinder: want KERNEL_VOLUME_PAD_MM3=1405.8347308498753, sidecar has ["1022.370482199146"]

The pinned field is `crates/step-export/tests/fixtures/cut_cylinder.expect`,
asserted at `crates/step-export/tests/kernel_sidecars.rs:132`. It was
last re-synced by MEASUREDOOR (PR 6817, see
`work/measuredoor/main-red-reach-volume-backstop-rows-after-the-exact-sliver-bracket.md`).

Seen red at `817f348802c` (main, 2026-12-14) and at `d2dd804c425`.
The pad grows by 37%, so this is a widening to bisect before it is a
re-sync. The slow set runs the row only on a diff that touches what it
reads, which is how it stayed out of sight.

Found by ONEROUND (lane `frame-rotation`, PR 9006); the branch reads the
same 1405.8347308498753.
