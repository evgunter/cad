---
id: gate-findings-name-no-columns-and-recoverable-has-two-aggregations
kind: issue
title: tess-lint's finding lines and its constraint-activity line name no columns, and recoverable is one name over two aggregations
status: open
opened: 2026-09-08
priority: P3
cost: M
design: true
---



## What

Unit 9 gave the report's cell totals their column names and printed
the two factors as their formulas. **It did not reach the gate's
output, and the gate is where the same quotient appears under a third
English name.**

`tools/tess-lint/src/main.rs`'s `fn line(prefix, o) -> String`
(`:237`) renders every observation, figures included:

```
Kind::Slack { face, was, now } => format!(
    "{prefix} {scene} face {face}: recoverable slack {was:.1}x -> {now:.1}x — the \
     sizing schedule got wastefuller"
)
```

and is invoked as `println!("{}", line(" ", note))` (`:456`) and
`println!("{}", line("  FINDING", f))` (`:469`) — **no figure in
either format string.** `was` and `now` come from `Row::recoverable()`,
called in `compare` (`lib.rs:1716`), which is
`grid_cells / span_opt_cells`: the identical quotient the report now
spells in its cell-total block and its per-scene legend (`main.rs:366`
and `:428`). Three names for one ratio, and the third is the one that
reddens CI.

## Finding

Two things, and the second is why this is a row rather than a
one-line edit.

**The finding line should name its columns**, as the report block now
does. It is the output a reader meets when the gate fires, which is
the worst moment to owe them a lookup.

**`recoverable` is one name over two aggregations**, and unit 9
attached the formula to the sweep-level one only. So do `span_held`
and `total_slack`: all three exist on both `impl Row` (`lib.rs:438`,
`:444`, `:461`) and `impl SceneTotals` (`:1285`, `:1292`, `:1330` —
`recoverable` first there, `span_held` second). `recoverable`
is today the only one of the three with BOTH aggregations reaching
print — the per-face one through the gate's finding lines, the
per-scene one through the report — so it is where a reader can meet
the same word meaning two different things in one run. Deciding how
the two are told apart in output is the substance here, and it is not
a wording pass.

## Next

**Every citation above names a symbol, and the line number beside it
is a hint.** They were re-taken from the branch tip at filing and
`main.rs`/`lib.rs` have not moved since; but a line number into a file
under edit is stale by however many lines the edit inserted above it,
which is how the first version of this item got eight of eleven wrong.
Search the symbol.

A `tools/tess-lint/src/main.rs` lane. `CELL_TOTALS` and
`tests/report_columns_pin.rs` are the shape to extend; note that
`line`'s output is asserted by `tests/cli_contract.rs`, so a wording
change there re-baselines those assertions and the lane should say
what moved.

## Was

disclosed by METER unit 9's style review, which found the site as a
live instance of a blind spot that unit's PR had claimed was empty —
"a figure rendered through a helper rather than a literal format
string". The claim was wrong; this is the instance.

## Moved to INSTR (2026-09-08)

Moved from `work/meter/` to `work/instr/` by `git mv` when METER's exit
walk opened the successor (`docs/METER-EXIT-WALK.md` §4, ratified by Ev on
2026-09-08 at PR #2212). Id, header and body unchanged; the directory is
the claim. This row is one of the twenty on INSTR's opening slate.

- 2026-12-23 — moved from BUDGET to INSTR by `git mv` when BUDGET merged into INSTR (`docs/doc-ledger/budget-merges-into-instr.md`), id and body unchanged.

## Merged from report-constraint-activity-line-names-no-columns

One block over in `tools/tess-lint/src/main.rs`, the constraint-activity line
prints four figures without naming their columns: `cap_bands`, `snap_bands`,
`bands` (twice) and `realized_aspect`. A reader resolves them through
`tess_meter`'s field docs. `snap_bands` goes at the next re-cut
(`snap-bands-column-reads-zero-since-the-snap-retired`).
