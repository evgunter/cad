---
id: the-aggregation-gate-does-not-see-a-suite-no-all-rs-names
kind: issue
title: a suite file that tests/all.rs does not name is lost in silence: the aggregation gate counts targets only, and sweep's own row runs in the slow set
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: E
---
PR 10385 lost two of sweep's suites from `crates/sweep/tests/all.rs` in a
merge. A file that no `#[path]` line names is compiled by nobody, so its
rows went without a red. `scripts/gates/test-aggregation.sh` counted
`[[test]]` targets and stayed green, and so did every fast local run: the
row that reads the names, `every_suite_file_is_aggregated`, is in the slow
list for sweep (`.config/nextest.toml`). Hosted CI found it.

**Closed:** the gate now asks the reader that each crate's own row asks
(`test_utils::source::aggregation_violations`), of every suite file under
`tests/`, in a group directory as well. Its selftest plants a file that no
line names, one such in a group directory, and one that only a comment names.
With one of the two lines taken out of sweep's `all.rs` again, the gate names
the file.
