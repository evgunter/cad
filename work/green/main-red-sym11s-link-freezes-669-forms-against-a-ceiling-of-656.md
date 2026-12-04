---
id: main-red-sym11s-link-freezes-669-forms-against-a-ceiling-of-656
kind: issue
title: main red: editor-core sym11_the_exact_channel_never_contradicts_past_the_ceiling reads r2_link frozen 669 against a ceiling of 656 (sym instrument)
status: closed
opened: 2026-11-30
priority: P1
cost: E
closed: 2026-12-03
pr: 8109
---


## What

`crates/editor-core/tests/sym11_exact_channel_rows.rs:82` pins `r2_link`'s
`frozen` ceiling at 656 (`PAST_THE_CEILING`); main reads 669 at ε = 1e-9,
symbolic 805 (at its floor) and numeric 929, no contradiction and no
dispute, so the assertion at `sym11_exact_channel_rows.rs:217` reds. The
other four documents read as pinned.

Measured on `origin/main` at `c4a838e7e1` (a worktree, nothing of any
branch in it), and in the CI sym instrument of PR 7884's merge ref.
PR 7884's own branch, before merging main, reads 656, so the move came
in on main between that branch's last merge of main and `c4a838e7e1`.

Owed: find the commit (bisect the sym11 row over main's last day), and
either account for the 13 newly frozen forms on
`work/onedoor/sym11s-numeric-and-frozen-columns-rose-at-6869-the-wedge-fold-stage-2.md`
and re-pin, or undo the move.

Reproduce: `cargo nextest run -p editor-core --ignore-default-filter -E 'test(sym11_the_exact_channel_never_contradicts_past_the_ceiling)' --no-capture`.

Signed: (QUAD lane, `quad/widest-first`)

## Done (2026-12-03, GREEN U24, PR 8109)

Closed as a duplicate of `main-red-sym11-r2-link-frozen-rose-to-669-over-its-ceiling-656`. The move is TANG's PR 7880 (`dc6604a106`), bisected: 13 newly frozen nodes, with symbolic 805 and numeric 929 unchanged. The account is in the pin's doc and on that row.
