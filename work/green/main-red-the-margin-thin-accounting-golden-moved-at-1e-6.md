---
id: main-red-the-margin-thin-accounting-golden-moved-at-1e-6
kind: issue
title: Main red: m10_6's margin-thin accounting golden is off in the planted flip's receipt at ε = 1e-6
status: open
opened: 2026-12-23
priority: P2
cost: E
---


`crates/editor-core/tests/m10_6_ci_rows_interval.rs:668`,
`the_margin_thin_accounting_is_goldened_bit_exact`, is red at
`CAD_TOLERANCE_EPS=1e-6` and green at 1e-9 and 1e-12. Against
`crates/editor-core/tests/golden/m10_6_accounting_1e-6.txt` three lines of
`planted_flip` differ, and `terminal_sliver` agrees whole:

| line | read | golden |
| --- | --- | --- |
| `refused budget` | `3ea80000000b0000` | `3ec380000001c002` |
| `refused flip_crossing` | `3fe060c980000000` | `3fe060c620000000` |
| `unresolved` | `3fe0612e40000000` | `3fe0612e3fffffff` |

So the drive leaves less of the box to its budget (7.2e-7 against 2.3e-6)
and gives the rest to the flip; `certified` is unmoved.

Read on `scalar/a-value-on-the-allowed-side-of-its-bound` at `733b25eb836`
(main at `3a06d87f9` merged), and main's scheduled nightly of 2026-12-23
(run 51255719130, head `d35fffba5`) prints the same bytes, so it is not
that branch's. Which merge moved it is not traced.

Done when the merge that moved the split is named, and the golden is
re-cut if the new split is the better one, or the drive is put back.
