---
id: main-red-the-prose-census-reads-foot-unsettled-rendering-its-why-through-debug
kind: issue
title: Main red: the pncad-py prose census flags FootUnsettled (geom one_foot.rs) rendering its why through Debug
status: closed
opened: 2026-12-14
priority: P2
cost: E
closed: 2026-12-15
---


Found by BAND's line-contact lane on PR 8994's CI (head `c4c9291acb`, job "slow set"). The prose census runs there because the PR edits `pncad-py`; the offending code is main's and the PR does not touch `crates/geom`.

**What.** `prose_census::tests::no_display_impl_renders_a_brace_shaped_payload_through_debug` (`crates/pncad-py/src/prose_census.rs:2442`) fails: a `Display` impl renders a struct-shaped payload through `Debug`, at `crates/geom/src/curves/one_foot.rs`, `FootUnsettled`, field `why`. The census says the refusal would panic the binding at `typed_err` instead of raising. It reproduces locally (`cargo nextest run -p pncad-py --ignore-default-filter -E 'test(no_display_impl_renders_a_brace_shaped_payload_through_debug)'`).

**Fix.** Render `why` through its own `Display` (or give it one), as the census asks. The file came in with main's one-foot work (`3e3867ceb8`, `57d14da96c`).

## Closed

Fixed on branch `pickup/foot-unsettled-display`. `FootRefusal` (`crates/geom/src/curves/one_foot.rs`) has its own `Display` now: each `Unadmitted` arm names the check's row and the candidate through `Readable`, the undecided arm and the flat-slope arm render their `Indeterminate` through its `Display`, and `FootUnsettled::Refused` renders `{why}` through it. Re-checked on main 5e22e8186 before the fix: the census was still red on this one site. With the fix all 19 `prose_census` tests pass, as do `clippy -p geom --tests` and the gates.
