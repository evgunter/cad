---
id: the-conic-centre-census-reads-a-test-file-mounted-twice-as-production
kind: issue
title: The conic-centre census can count a cfg(test) file compiled twice as a production frame mint in a local incremental run
status: closed
priority: P3
cost: E
opened: 2026-12-13
closed: 2026-12-24
---


A latent hole in the instrument; hosted CI is not affected.

`scripts/conic_centre_census.py` (`census`) holds a read as production where its span is reported at least twice by a `lib` or `bin` target. A `#[cfg(test)]` module compiled twice inside one harness meets that rule whenever rustc does not dedupe the span: `crates/topo/src/revolved_notch_bodies/rows.rs` is mounted by both `at_f64.rs` and `at_interval.rs` (`mod rows;` in each), and `region.rs`'s `fixture_turns!` expands once per scalar. In a local run with incremental compilation the census reads 55 frame mints in `topo` and reds:

```
crates/topo/src/revolved_notch_bodies/rows.rs geom::Frame::new: 1 production use(s) of a frame mint, pinned at 0
ERROR: a frame mint is used in production where its pins do not hold it
```

With `CARGO_INCREMENTAL=0`, which hosted CI sets, it reads 52 and passes: PR 9150's hosted lint job (which selects `topo`) was green, as were PR 9139's at dcbf8ccece and PR 9143's (run 49080271200). Reproduced locally on `origin/main` at 3220734c9 with `cargo clippy -p topo --all-targets --all-features --message-format=json -- -D warnings --force-warn clippy::disallowed_methods | python3 scripts/conic_centre_census.py --check` (incremental). Cause traced by the reviewer of PR 9150's stacked centre lane.

The census's "two reports" proxy for "compiled by the library target" does not hold for a file compiled twice under one target. A fix keys a span by its target's `test` profile (a production read is reported by a target whose `profile.test` is false) rather than by a count of reports, or counts distinct targets rather than reports.

- 2026-12-15 (CIW, branch `census/conic-centre-counts`): `conic_centre_census.py` no longer counts the frame mints or the centre-door reads. Their pins are deleted, and each use's `#[expect(reason)]` is its marker. So the frame-mint instance above can no longer red this census. The "reported twice" proxy still decides production for the `Centre` datum doors it does count, and for `system_libm_census.py`.

## Closed (2026-12-24, tracker clean-up): merged into `conic-census-reads-a-test-macros-double-expansion-as-production`

Both are one rule in `scripts/conic_centre_census.py`: a span reported twice is read as production. That row holds both ways the rule errs.
