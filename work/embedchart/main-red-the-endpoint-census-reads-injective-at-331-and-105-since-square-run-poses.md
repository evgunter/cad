---
id: main-red-the-endpoint-census-reads-injective-at-331-and-105-since-square-run-poses
kind: issue
title: Main red: certified_endpoint_census reads topo injective.rs at (331, 105) where the roster pins (317, 99), since PR 8575
status: review
branch: embedchart/endpoint-census-injective
opened: 2026-12-06
priority: P0
cost: M
---


Filed from PR 8623's hosted run 47701378672 (job `test (kernel)`, step "test (the slow-set tests this diff adds or edits)"). The census is in the slow set, and it ran there because that diff edits the census file for another reason: `gated_to!` gains `crates/gate-features/src/`.

## What

`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` fails with "the certification endpoint-read census moved". The assert compares `left` (what the tree has) with `right` (the roster in `crates/geom-core/tests/certified_endpoint_census.rs`, `ROSTER`). Exactly one entry differs:

```
tree:   ("crates/topo/src/injective.rs", 331, 105)   roster: (317, 99)
```

PR 8623 touches no production code. The last commits on main to `crates/topo/src/injective.rs` are PR 8575's (`embedchart/square-run-poses`: 3eaca84ef1, 7d37af6024, "the graph's gradient norm meets its per-component reading…"). The roster was not re-pinned with them. So main is red on this row whenever the slow set runs.

## Owed

Of the 14 new reads in `injective.rs`, 6 ask `is_certified()` and 8 do not. Each of the 8 is to be argued safe at its site, with the file's remainder note extended, or made to ask. Then re-pin the row. The test's message says the count is "not a number to silence", so PR 8623 does not re-pin it.

## Re-measured (2026-12-07, main after PR 8681)

Still red, and wider: the tree reads `("crates/topo/src/injective.rs", 335, 109)` against the roster's `(317, 99)`, so 18 new reads, of which 8 do not ask. PRs 8636, 8667 and 8681 added to the drift since filing. Banded P0, because main is red whenever the slow set runs. The brief also asks why a PR adding reads to injective.rs does not run this census.

## Resolved (2026-12-07, `embedchart/endpoint-census-injective`)

The 18, by function against the roster's base (58a70e904a): `gradient_norm` +8 (ask), `present_plane` +4 (the acute quadrant's `x`, `y`, asked), `at_its_pole` +4 and `on_canonical_sheet` +4 (did not ask), `PastVertex::places_line` −2 (its exact-zero step read went with the side test). Both non-asking functions now ask: `at_its_pole`'s `apart` decides only a difference that certifies (unit row `meridians_that_do_not_certify_are_not_decided_apart`, red without the ask), and `on_canonical_sheet` grants no hull where a singular latitude does not certify. Re-pinned at (335, 117), remainder unchanged at 218. Why the gate missed it is `work/ciw/a-stored-data-change-runs-none-of-the-slow-rows-that-read-it.md`, where this instance is recorded.
