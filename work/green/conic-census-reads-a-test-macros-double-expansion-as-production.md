---
id: conic-census-reads-a-test-macros-double-expansion-as-production
kind: issue
title: conic_centre_census reads a test-only macro_rules! expanded twice at one span as a production frame-mint use (topo region.rs fixture_turns!)
status: open
opened: 2026-12-04
priority: P2
---


Filed by ONEROUND's system-libm lane on 2026-12-04, from a local run of
the lint job's census on the merge base `6cd202bdd` and again on main
at `b7db460e6`.

**What reds.** `cargo clippy --workspace --exclude viewer --all-targets
--all-features --message-format=json -- -D warnings --force-warn
clippy::disallowed_methods | python3 scripts/conic_centre_census.py
--check` prints `crates/topo/src/region.rs geom::Curve3::circle: 1
production use(s) of a frame mint, pinned at 0` and exits 1.

**Why it is not a production use.** The span is inside
`fixture_turns!` (`crates/topo/src/region.rs`), a `macro_rules!` whose
every expansion is a `#[cfg(test)]` function; it is invoked once with
two arms, so the test harness reports the one span twice. The census's
rule for production (`scripts/conic_centre_census.py`, "a span reported
at least twice by a `lib` or `bin` target", the target as itself and as
its harness) cannot tell the two apart: both reports carry the same
target kind and span.

**What would fix it.** A rule that knows which build a report came
from: the census reading a `--lib --bins` run (the second build its
header measured as equal), or keying the harness's reports apart from
the library's. `scripts/system_libm_census.py` shares the rule and
says so in its header; one such false red there
(`crates/topo/src/clearance.rs`'s `#[test]`
`a_cylinder_window_holds_its_face_and_ends_where_it_does_across_the_seam`)
was respelled rather than fixed in the tool.

**Whether hosted sees it.** Main's recent CI runs skipped the lint job;
a PR whose lint scope includes topo should red on it.
