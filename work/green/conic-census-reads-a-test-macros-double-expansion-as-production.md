---
id: conic-census-reads-a-test-macros-double-expansion-as-production
kind: issue
title: conic_centre_census.py reads production off how many times a diagnostic is reported, so test code compiled twice reds it and cfg(not(test)) code passes it
status: open
opened: 2026-12-04
priority: P3
cost: E
---


Filed by ONEROUND's system-libm lane on 2026-12-04.

**What differs.** On this tree (PR 8258's head `3e6f07eed`, merged
with main at `b7db460e6`), the lint job's exact sequence run locally
(`cargo clippy --workspace --exclude viewer --all-targets
--all-features -- -D warnings --force-warn clippy::disallowed_methods`,
then the same with `--message-format=json` into
`scripts/conic_centre_census.py --check`) reds:
`crates/topo/src/region.rs geom::Curve3::circle: 1 production use(s)
of a frame mint, pinned at 0`. The same red appears on the merge base
`6cd202bdd`. The hosted lint job on the same head (run 47446607335,
`TIER: all`, `SCOPE: --workspace`) prints `conic_centre_census OK: 176
production reads ... and 52 frame-mint uses at theirs (19 crates
checked)`.

**What the local red reads.** The span is inside `fixture_turns!`
(`crates/topo/src/region.rs`), a `macro_rules!` whose every expansion
is a `#[cfg(test)]` function, invoked once with two arms. Locally the
diagnostic at its `geom::Curve3::circle` call arrives twice from `lib`
targets, which the census's rule for production ("a span reported at
least twice by a `lib` or `bin` target") reads as production;
`scripts/system_libm_census.py` shares the rule.

**Not measured: why hosted differs.** Local: the pinned toolchain
(`rust-toolchain.toml`, 1.97.0), glibc 2.39. The hosted log shows
`rustc 1.100.1` installed by `dtolnay/rust-toolchain@stable` beside
the pin; which one ran clippy, and whether it reports the macro's span
once, was not read. Either way the census's answer depends on how many
times the compiler repeats a diagnostic, which is not the property it
means to read; a rule that knows which build a report came from (a
`--lib --bins` run, as its header says it measured once) would not.

## The same rule passes a production-only use (2026-12-05)

From ONEROUND's system-libm lane, on PR 8258's fix pass, at the review's
request (its M1, against the system-libm census, which shared this
rule and no longer does). Planted in `crates/mesh/src/lib.rs`:

```rust
#[cfg(not(test))]
#[must_use]
pub fn plant_mint() -> geom::Frame<f64> {
    use geom_core::{Point3, Vec3};
    geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0))
}
```

The lint job's two commands, scoped `-p mesh`: clippy exit 0; the JSON
into `scripts/conic_centre_census.py --check` prints `OK: ... 0
frame-mint uses at theirs (1 crates checked)` and exits 0. `cfg(not(test))`
code is compiled by the library target only, so its span is reported
once, and once reads as test-only. So the rule errs both ways: the
double expansion above is a false red, this is a missed production use.
What closed it in `scripts/system_libm_census.py`: production is what a
`--lib --bins` pass (default features and `--all-features`) reports,
every report held, no count of repeats.

## 2026-12-12: a second file, by a double compile (EMBED's `embed/wedge-clears`)

Main `c92f4d1355`, `cargo clippy -p topo --all-targets --all-features
--message-format=json -- -D warnings --force-warn
clippy::disallowed_methods` into `scripts/conic_centre_census.py
--check`, locally, reds on `region.rs`'s `geom::Curve3::circle` as above.
It also reds on `crates/topo/src/revolved_notch_bodies/rows.rs`:
`geom::Curve3::circle` and `geom::Frame::new`, one production use each,
pinned at 0. That file is `#[cfg(test)]`, compiled twice by `#[path]`
(`at_f64.rs`, `at_interval.rs`), so the `lib` test harness reports each
span twice, which the census's rule reads as production.
`embed/wedge-clears` merged with that main reads the same three.

- 2026-12-15 (CIW, branch `census/conic-centre-counts`): `conic_centre_census.py` no longer counts the frame mints or the centre-door reads. Their pins are deleted, and each use's `#[expect(reason)]` is its marker. So the frame-mint instance above can no longer red this census. The "reported twice" proxy still decides production for the `Centre` datum doors it does count, and for `system_libm_census.py`.

## Merged from `the-conic-centre-census-reads-a-test-file-mounted-twice-as-production` (2026-12-24, tracker clean-up)

The file mounted twice is the second section above (`revolved_notch_bodies/rows.rs`). This row adds the mechanism and a fix:

- The extra report comes from incremental compilation, where rustc does not dedupe the span. With `CARGO_INCREMENTAL=0`, as hosted CI runs, the same tree passes.
- Key a span by its target's `test` profile (a production read is reported by a target whose `profile.test` is false), or count distinct targets, and not reports.

**What is left (2026-12-24, tracker clean-up).** The census no longer counts frame mints, so the reds above cannot recur as written. `census()` still takes `times >= 2` as production for the `Centre` datum doors, and that rule errs both ways. `scripts/system_libm_census.py` already reads production off a `--lib --bins` pass, which is the shape to copy.
