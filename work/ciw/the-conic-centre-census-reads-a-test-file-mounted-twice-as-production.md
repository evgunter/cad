---
id: the-conic-centre-census-reads-a-test-file-mounted-twice-as-production
kind: issue
title: The conic-centre census counts a cfg(test) file mounted twice as a production frame mint
status: open
opened: 2026-12-13
---


`scripts/conic_centre_census.py` (`census`) holds a read as production where its span is reported at least twice by a `lib` or `bin` target. `crates/topo/src/revolved_notch_bodies/rows.rs` is a `#[cfg(test)]` file (`lib.rs` mounts `revolved_notch_bodies` under `cfg(test)`) that is mounted twice, by `revolved_notch_bodies/at_f64.rs` and `at_interval.rs` (`mod rows;` in each), so the lib test harness alone reports its one `geom::Frame::new` (line 357, `let frame = |origin, axis, u| geom::Frame::new(...)`) twice, and the census reads it as a production frame mint pinned at 0:

```
crates/topo/src/revolved_notch_bodies/rows.rs geom::Frame::new: 1 production use(s) of a frame mint, pinned at 0
ERROR: a frame mint is used in production where its pins do not hold it
```

Reproduced on a clean `origin/main` at 3220734c9 with `cargo clippy -p topo --all-targets --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods | python3 scripts/conic_centre_census.py --check`. Every PR whose diff selects `topo` for the lint job's clippy scope reds on it (found by PR 9150, `conic/polynomial`, which edits `crates/topo/src/boolean/slit.rs`).

The census's "two reports" proxy for "compiled by the library target" does not hold for a file mounted twice under one target. A fix keys a span by the target's `test` profile (a production read is reported by a target whose `profile.test` is false) rather than by a count, or counts distinct targets rather than reports.
