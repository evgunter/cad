---
id: main-red-two-ledger-rows-are-numbered-f79
kind: issue
title: main red: two ledger rows are numbered F79, so the flagged census refuses
status: closed
opened: 2026-12-26
closed: 2026-12-26
---


Filed by LEVER, from PR 11210's CI.

`docs/predicate-dimension-audit.md` has two rows numbered F79: `:3419`
(BYPIECE's per-solid unit, PR 11074, merged 2026-12-26 06:48Z) and `:3621`
(LOFTMATCH's `wrap`, PR 10979, merged 2026-12-25 14:21Z). So
`geom-core::all flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`
fails with "F79 is 2 rows", on every PR whose slow job runs it (seen on run
51916956915). Each merged green, since neither tree had the other's row.

The cure is a free number for the later one, BYPIECE's, in the ledger and at
its sites: `crates/topo/src/solid_contain.rs:1900`, `:1908` and `:1939`, and
`crates/topo/src/solid_contain/near_rows.rs:271`. Take the number from the
highest row on main at that moment.

## Closed (2026-12-26): BYPIECE's row is F98

GREEN's round 11 PR (lane A) renumbers BYPIECE's per-solid row F98, the
next free number on main (`dc7e37f3b0d`, highest F97), with a note in the
row that it was first numbered F79, and moves its four sites
(`solid_contain.rs` three, `solid_contain/near_rows.rs` one) and its
"Carried as" line with it. LOFTMATCH's `wrap` keeps F79. The flagged census
passes.
