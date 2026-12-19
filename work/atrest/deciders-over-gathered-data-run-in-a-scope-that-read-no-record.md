---
id: deciders-over-gathered-data-run-in-a-scope-that-read-no-record
kind: issue
title: Deciders over a gathered product run in a scope that read no record: gap assertions, a part's door rows and run_checks decide at a symbolic scalar without the registrations the product was built over
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Found by BOXFINISH's gather-records unit and its review. That unit
made the product's gather (`product::gather_sources`) read the record
of the value it gathers (ERROR-DESIGN E12). The same shape outside it:
a decider that runs over gathered data, at a symbolic scalar, in a
scope that read no record — so what it decides is decided without the
registrations the product was built over, and is counted on no record
(the scope it runs in is the root, or a scope opened over nothing).

The hits, swept by that shape (a decider reached from a product or
its evaluation after `gather_sources`' scope has closed, or inside a
scope opened by `geom_core::sym::apart` that reads nothing):

- `checks::at_rest::gap_assertions` (`decide(AT_REST_QUIET_BOUND, …)`
  and `pair_takes` over the product body), called by `product::gather`,
  `product::gather_pick` and `product::assemble_gathers` after the
  gather's scope has closed: at the product door that is the session's
  root.
- `checks::door_rows`, inside a part's run (`eval/parts.rs`,
  `evaluate_entered`, within the part's `apart` scope, which reads no
  record; the part's nodes' identities are absorbed onto its record and
  enter no registry).
- `checks::run_checks` (`checks.rs`, its `door_rows` and the checks
  after it), at the root.
- Not matched by the sweep: deciders reached through
  `topo::AtRestPolicy` (`finish_assembled`, `flush_at_rest`) or
  `T::leaf_assembled` from a root-level door; inside an op they run in
  the node's scope, which reads its inputs' records, but a drive's
  root-level doors were not traced.

Whether any of their decisions turns on a registration is unmeasured:
the gather-records probe
(`work/boxfinish/no-gather-decision-is-measured-to-need-a-registration`)
logged only `gather_sources`' scope. What done looks like: each such
decider runs in a scope that reads the record of the product it decides
over (`Product::sym`, whose `over` holds what the gather read), and
its counts land on a record the receipt sums.
