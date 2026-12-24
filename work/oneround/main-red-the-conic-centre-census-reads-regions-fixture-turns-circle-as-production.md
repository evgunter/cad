---
id: main-red-the-conic-centre-census-reads-regions-fixture-turns-circle-as-production
kind: issue
title: The conic-centre census counts region.rs's fixture_turns circle as production under -p topo alone and not on hosted lint: it tells production from test by how many times a diagnostic arrives
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P3
cost: E
refs: [conic-census-reads-a-test-macros-double-expansion-as-production]
---

Found while verifying `oneround/rounded-fields` (PR 8247) on a tree
merged with main. On main's tip `02f3c198d5` alone:

    cargo clippy -p topo --all-targets --all-features --message-format=json \
      -- -D warnings --force-warn clippy::disallowed_methods \
      | python3 scripts/conic_centre_census.py --check

reds with `crates/topo/src/region.rs geom::Curve3::circle: 1 production
use(s) of a frame mint, pinned at 0`. The use is in `region.rs`'s
`fixture_turns!` macro, whose generated fns are `#[cfg(test)]` (the
`geom::Curve3::circle(...)` line in it, added with `oneround/turn-lever`).
The census does not see the `#[cfg(test)]` inside the macro body, so it
reads the line as production. Main's CI run on push at `21c014a8b` is green; I
have not read which crates its lint job checked. A PR whose lint scope
holds `topo` should red on it.

Either the census learns that a diagnostic inside a `#[cfg(test)]` item
of a macro's body is not production, or the fixture builds its circle
through a door the census does not count (the frame decided, as the
census message asks), or the pin is raised with that reason.


## Not a red main: the census answers differently on two builds (orchestrator, 2026-12-05)

Hosted lint passes it. On PR 8247's head the lint job ran the census over 16 crates with `topo` among them and printed `conic_centre_census OK: … 52 frame-mint uses at theirs` (run 47475887982, job 145535416509); its clippy pass reports `region.rs`'s `fixture_turns!` circle once. Two lanes (this one and `oneround/sector-departure`) got the red locally under `-p topo` alone.

The cause of the difference is not measured. What is read: `census()` counts a site as production when its diagnostic arrives twice (`times >= 2`: once from the library and once from its test build) and as test-only when it arrives once. `fixture_turns!` expands twice inside the test build, so its one line can arrive twice from the test build alone, and whether it does depends on what the build de-duplicates.

So the row is re-banded from P0 to P3 (a gate that prevents a silent defect, answering by a count that is not the property) and re-priced E. The repair is the shape `oneround/system-libm`'s review asked of its own census (PR 8258, S1, where the same rule erred the other way and passed a production call): production is what a production build compiles, not how many times a diagnostic is seen.

- 2026-12-15 (CIW, branch `census/conic-centre-counts`): `conic_centre_census.py` no longer counts the frame mints or the centre-door reads. Their pins are deleted, and each use's `#[expect(reason)]` is its marker. So the frame-mint instance above can no longer red this census. The "reported twice" proxy still decides production for the `Centre` datum doors it does count, and for `system_libm_census.py`.

## Closed (2026-12-24, tracker clean-up): fixed

`scripts/conic_centre_census.py` no longer counts frame mints, so the `Curve3::circle` in `region.rs`'s `fixture_turns!` cannot red it. The "reported twice" proxy that misread it is on `work/green/conic-census-reads-a-test-macros-double-expansion-as-production.md`.
