---
id: main-red-the-endpoint-census-reads-clearance-at-73-against-71-since-thin-torus
kind: issue
title: main red: certified_endpoint_census reads topo clearance.rs at (73, 20) where the roster pins (71, 20), since PR 8722
status: closed
opened: 2026-12-09
priority: P1
cost: E
pr: 8853
branch: embedwalk/census-reads
closed: 2026-12-09
---


## Finding

Filed from PR 8795's hosted run 48261674030 (job `test (kernel)`, step
"test (the slow-set tests this diff adds or edits)"). The census ran there
because that diff edits the census file for another reason: its `gated_to!`
gains `crates/gate-features-app/src/`, an empty crate.

`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, the assert near
line 1225) fails with "the certification endpoint-read census moved". The one
entry that differs is

- tree: `("crates/topo/src/clearance.rs", 73, 20)`
- roster (`ROSTER`, the `clearance.rs` row): `("crates/topo/src/clearance.rs", 71, 20)`

The last main merge that touched `crates/topo/src/clearance.rs` is PR 8722
(`embedwalk/thin-torus`, merge `4fc4b91ab1`, 2026-12-07). Its gate did not
select the census: the census is a slow test in a file it did not edit.
The two new reads are among the 53 that do not ask `is_certified()`.

## Fix

Find the two reads 8722 added in `clearance.rs`. Ask `is_certified()` at
each one, or argue it safe at its site. Then move the row to 73 and add the
reads to that row's prose.

## 2026-12-09: the numbers after PR 8821

PR 8821 (`embedsmooth/lift-corners`) removes `clearance::corner_or_map`
and its 6 endpoint reads, and moves the roster's `clearance.rs` row to
65 with them. Once it lands the census reads `clearance.rs` at 67
against that roster's 65: the same 2 over the pin, this row's, not
re-pinned by 8821. The fix above then moves the row to 67.

## Closed (2026-12-09, PR 8853)

The two reads were `direction`'s midpoint of a chart line's derivative
enclosure (`geom::mid_param(c.lo(), c.hi())`), added by PR 8722. They
only select the axis `split_axis` halves, so they are argued safe as a
selection at the site, with no `is_certified()` ask, and the roster row
is re-pinned at 67 with `direction`'s 2 named beside `split_axis`'s 4.
The review (Opus 5.5) recounted per function and per merge: nothing
else was missed.
