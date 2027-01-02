---
id: the-rustdoc-gates-selftest-runs-only-in-the-nightly
kind: issue
title: The rustdoc gate's self-test runs only in the nightly, so a change to the gate merges without it
status: open
opened: 2026-12-30
priority: P3
cost: E
---


`scripts/doc-gate.sh --selftest` runs in `nightly.yml`'s rustdoc job and
nowhere else; ci.yml runs the gate plain. PR 12338 added a case that
failed in the nightly's environment (`CARGO_TERM_COLOR=always`), merged
green, and the nightly of 2026-12-30 (run 52686364831) then read no
documentation at all. The self-test takes 95 seconds on a four-core box.

ci.yml already runs the change filter's self-test when that script
changes (`run_filter_selftest`). The same rule for `doc-gate.sh` would
have caught it, at no cost to a pull request that leaves the gate alone.
