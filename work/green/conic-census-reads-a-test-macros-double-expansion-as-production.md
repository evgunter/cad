---
id: conic-census-reads-a-test-macros-double-expansion-as-production
kind: issue
title: conic_centre_census reds locally on a test-only macro's frame mint (topo region.rs fixture_turns!) and passes on the hosted lint job, same tree and scope
status: open
opened: 2026-12-04
priority: P3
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
