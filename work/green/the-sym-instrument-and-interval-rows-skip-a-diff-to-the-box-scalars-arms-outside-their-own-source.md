---
id: the-sym-instrument-and-interval-rows-skip-a-diff-to-the-box-scalars-arms-outside-their-own-source
kind: issue
title: The sym instrument and interval rows are keyed on their scalar's own source, so a diff to the box scalars' arms in topo skips them
status: open
opened: 2026-12-13
priority: P3
cost: E
---


Found by the review of BOXFINISH's gather-taker-census unit (PR 9192, NOTE-3), filed by its lane.

**What happens.** `.github/workflows/ci.yml`'s `filter` job keys these two rows on their scalar's own source only:
- `flag sym_instrument "touched '^crates/geom-core/src/sym(\.rs$|/)'"`: the symbolic tier's contradiction instrument over the measured documents (`contradiction_corpus`, `sym11_exact_channel_rows`);
- `flag interval "touched '^interval-transcendentals/'"`, plus `RUN_INTERVAL_ORACLE` (`scripts/ci-filter.py`, `_touches_oracle`).

PR 9192 changed what the `Interval` and `Sym` arms of `topo::AtRestPolicy` do at a taker (`crates/topo/src/props.rs`, `crates/topo/src/finish.rs`: a `⊔` leaf's gate runs once per value, and each take relogs its record). That moves what those lanes record and decide. Neither row ran on it (run 49136040004: `interval` and `sym instrument` skipped). So the PR gate can merge a change to those lanes' behaviour that only the nightly measures.

**Owed.** Key the two rows on the paths that decide what those lanes do, not only on the scalars' own source, or say in the filter why a lane's behaviour outside its scalar is the nightly's. At least: `crates/topo/src/props.rs` (the scalar arms) and `crates/topo/src/finish.rs` (the leaf and its taker). The `tools` flag's precedent keys `crates/topo/src/props\.rs$` already.
