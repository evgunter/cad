---
id: main-red-the-north-star-audit-has-no-row-for-the-clevis-tour-stop
kind: issue
title: main red: pncad's north-star audit row reds on the tour's clevis stop, which docs/guide/north-star-audit.md has no row for
status: open
opened: 2026-12-12
priority: P2
cost: E
---


Met on PR 9004 (`oneround/claim-types`), run 48912920496, job `test
(app)`: `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`
fails with "the tour builds 1 stop(s) the north-star audit has no row
for: clevis". The PR's diff is workspace-level (`clippy.toml`), so the
app suite ran; it touches no tour, demo or guide file.

On main: `demos/tour/src/clevis.rs` landed 2026-12-11 (`522d3cc07`,
"tour: the clevis — half a part authored, Node::Mirror for the rest";
`ea3e62a01`), and `origin/main`'s `docs/guide/north-star-audit.md`
(read at `f4e31c25f`) names no `clevis`. The row reads the page with
`include_str!` and compares it with the tour's stops, so it is red on
main wherever it runs; shown by reading main's two files, not run there.

The fix: grade the clevis against the bound surface, add its row to the
audit page, and re-derive the page's counts (the test's own recourse).
