---
id: main-red-the-endpoint-census-reads-injective-at-331-and-105-since-square-run-poses
kind: issue
title: Main red: certified_endpoint_census reads topo injective.rs at (331, 105) where the roster pins (317, 99), since PR 8575
status: closed
closed: 2026-12-07
pr: 8716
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

The 18, by function against the roster's base (58a70e904a): `gradient_norm` +8 (ask), `present_plane` +4 (the acute quadrant's `x`, `y`, asked), `at_its_pole` +4 and `on_canonical_sheet` +4 (did not ask), `PastVertex::places_line` −2 (its exact-zero step read went with the side test). Both non-asking functions now ask: `at_its_pole`'s `apart` decides only a difference that certifies (unit row `meridians_that_do_not_certify_are_not_decided_apart`, red without the ask), and `on_canonical_sheet` grants no hull where a singular latitude does not certify. Re-pinned at (335, 117), remainder unchanged at 218. Why the gate missed it is `work/vigil/a-stored-data-change-runs-none-of-the-slow-rows-that-read-it.md`, where this instance is recorded.

## Closed (2026-12-07, PR 8716)

Re-pinned to (335, 117). Of the 18 new reads:
- 12 already asked on the read: `gradient_norm`, and `present_plane`'s acute quadrant.
- 6 are made to ask: `at_its_pole`'s choice of k and its apart test, and `on_canonical_sheet`'s latitude ends.
- `places_line`'s 2 went with the side test.

Both new asks fail toward refusal or toward no hull, and neither is reachable in production. `at_its_pole`'s is pinned by `meridians_that_do_not_certify_are_not_decided_apart`. `on_canonical_sheet`'s is unpinnable because the apex latitude always certifies (−R is strictly signed and the height is ≥ 0, so atan2 stays in the closed upper half-plane), not because a wide sheet cannot be minted. That reason was corrected in the PR body after review.

One Opus reviewer, APPROVE-WITH-FIXES. It re-counted per fn independently, and its mutant went red. Its notes are not filed as rows:
- `at_its_pole` hand-rolls a half-turn instead of `mid`/`turns`, a class also at three other seed sites;
- class (1)'s "radicand is positive" is untrue on a horn sheet, which is still sound by the upper half-plane;
- dead NaN checks after `is_certified` in `gradient_norm`.

Why per-PR CI missed it: the slow set resolves literals only in edited non-.rs files. The CIW row `a-stored-data-change-runs-none-of-the-slow-rows-that-read-it` carries this instance. Ev deferred that half on 2026-11-22, conditionally, to 12-22.
