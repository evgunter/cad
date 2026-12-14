---
id: main-red-the-prose-census-reads-foot-unsettled-rendering-its-why-through-debug
kind: issue
title: Main red: the pncad-py prose census flags FootUnsettled (geom one_foot.rs) rendering its why through Debug
status: open
opened: 2026-12-14
priority: P2
cost: E
---


Found by BAND's line-contact lane on PR 8994's CI (head `c4c9291acb`, job "slow set"). The prose census runs there because the PR edits `pncad-py`; the offending code is main's and the PR does not touch `crates/geom`.

**What.** `prose_census::tests::no_display_impl_renders_a_brace_shaped_payload_through_debug` (`crates/pncad-py/src/prose_census.rs:2442`) fails: a `Display` impl renders a struct-shaped payload through `Debug`, at `crates/geom/src/curves/one_foot.rs`, `FootUnsettled`, field `why`. The census says the refusal would panic the binding at `typed_err` instead of raising. It reproduces locally (`cargo nextest run -p pncad-py --ignore-default-filter -E 'test(no_display_impl_renders_a_brace_shaped_payload_through_debug)'`).

**Fix.** Render `why` through its own `Display` (or give it one), as the census asks. The file came in with main's one-foot work (`3e3867ceb8`, `57d14da96c`).
