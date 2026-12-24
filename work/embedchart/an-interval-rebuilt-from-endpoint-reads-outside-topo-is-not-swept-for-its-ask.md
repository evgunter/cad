---
id: an-interval-rebuilt-from-endpoint-reads-outside-topo-is-not-swept-for-its-ask
kind: issue
title: An Interval rebuilt with from_bounds from another enclosure's endpoint reads launders its decoration, and the shape is swept nowhere outside topo's injective and clearance
status: closed
opened: 2026-12-06
priority: P3
cost: E
closed: 2026-12-22
---

Filed by PR 8539 (`embedchart/endpoint-census-repin`) at its review's request, for routing. Not fixed there.

## The class

`Interval::from_bounds(a.lo()…, b.hi()…)` rebuilt from another enclosure's endpoints returns a fresh certified (`Com`/`Dac`) interval whatever the operands' decoration was. `geom_core::Interval::from_bounds`'s own doc calls this "the laundering itself". A later `is_certified()` ask on the result, or on anything computed from it, cannot see the operands' refusal. The rebuild has to sit behind its operands' asks (`geom_core::sym::signed`'s `ring_min`/`ring_max` is the asking form), or be argued safe by construction at the site.

PR 8539 fixed three of these in `crates/topo/src/injective.rs` (`plane_reading`, `corner_extreme`'s plane reading, `curves_lean`'s shorter chord) and swept that file and `clearance.rs`. No census covers the shape elsewhere: `certified_endpoint_census` counts reads by file and function, and an ask elsewhere in the same function credits the rebuild (its blind spot 2).

## Sites the review named, as read at `origin/main` `35b4b6a28`

- `crates/editor-core/src/eval/wire.rs` (`run_op`'s clearance arm, about line 481): `payload.values.iter().map(|v| Interval::from_bounds(v.lo(), v.hi()))`, unasked at the site. A comment names the rebuild's one reader (`super::reads_the_rebuild`). Whether that reader asks the values before they are rebuilt is the question.
- `crates/geom-brep/src/pair_section/winds.rs` (`hull`'s `join`, about line 391): the asking form already, `(p.is_certified() && q.is_certified()).then(|| from_bounds(…))`. Listed for completeness; no change expected.
- `crates/geom-brep/src/ssi/residual.rs` (about line 792): inside `#[cfg(test)]` (`a_torus_reads_metres_only_as_a_ring`), a test's own hull. Not production; no change expected unless the test means to assert decoration.

## Owed

Sweep every `crates/*/src` production `from_bounds(` whose arguments are another enclosure's endpoint reads, either spelled in the call or bound just before it, and disposition each hit: asked, argued by construction, or fixed. State the sweep's blind spot (a rebuild through a helper).

## Closed 2026-12-22

`Bounds::lo`/`hi` and `certified_endpoint_census` are gone: `Bounds::ends` answers `None` for a value that does not certify, at every scalar, and the one read that does not ask (`SpanLocate::unasked_ends`) is listed in `clippy.toml`, each production use giving its reason. An interval can no longer be rebuilt from the ends of a refused one without naming the listed read; `Ends` turned back into an `Interval` is capped at `Def`.
