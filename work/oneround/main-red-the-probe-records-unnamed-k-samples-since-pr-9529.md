---
id: main-red-the-probe-records-unnamed-k-samples-since-pr-9529
kind: issue
title: Main red (k-lint dev-probe): the tour's k_probe_brackets and k_report record unnamed samples at Probe since PR 9529
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P2
cost: E
---


## Finding

Found by ONEROUND main-reds (`oneround/main-reds`), sweeping nightly run 50980679397 (main `3787c9bca9`, 2026-12-22). Nightlies compared: d15 `659e1a5898` (before every ONEROUND merge), d16 `065417abc3`, d19 `819bd42a26`, d20 `3cee88e99a`; d17 and d18 built no suite.

Rows in the k-lint dev-probe job, red from d20 on:
- demo-tour's three `k_probe_brackets_*` rows record 757 `<unnamed>`
  samples where 104 are pinned;
- sweep's `k_report::dump_k_samples` records 51 where 0 are pinned.

## The merge

**PR 9529**, medium confidence, not probed (`k_report` is `#[ignore]`).
9529 added a production `first_by_coordinates`
(`crates/topo/src/props.rs`) that calls `sign_within` under
NO-DECISION. That records `<unnamed>` at Probe, the mechanism of
`work/onecopy/the-pair-section-placement-records-unnamed-samples-at-probe.md`,
which holds only the old 104. The window's other new `sign_within`
callers are a test module (PR 9083) and the Sym scalar (PR 8459).

## Reproduce

The k-lint dev-probe job of `.github/workflows/nightly.yml`.

## Closed (2026-12-24, tracker clean-up): merged into `the-pair-section-placement-records-unnamed-samples-at-probe`

One cause: at `Probe`, `sign_within` records a sample under a `NO-DECISION` marker. PR 9529 added a second such read, and the survivor's fix covers both.
