---
id: python-binds-no-node-failure-site
kind: issue
title: Python's EvaluationError carries no node failure site: the site types are the binding census's B-SITE gap
status: open
opened: 2026-12-01
priority: P2
cost: M
---


Found by `vgeom/node-failure-site`. A node's refusal carries its site in
its operands' names: `NodeErrorKind::site()` and `Site::at`, with the
types `Site`, `SiteEntry`, `SiteOn`, `SiteOperand`, `SiteName`, `NotNamed`
and `NaryAt` (`crates/editor-core/src/eval/site.rs`). Python's
`EvaluationError` (`crates/pncad-py`) exposes none of them. The binding
census lists them as the gap family `B-SITE`
(`crates/pncad-py/tests/test_binding_census.py`, `FAMILIES` and
`NOT_BOUND`).

Wanted:
- a Python shape for a site entry: the body it lies in (operand read and
  place, the accumulation before step k, or built), the stable name as
  the name text `Node.fillet` already takes, or the `NotNamed` reason and
  the key's kind, and the optional point;
- `EvaluationError.site` and the judged pair or box read's member;
- one test row per `NotNamed` reason.

When it lands, the `B-SITE` entries move to `BOUND_AS` and the family
leaves `FAMILIES`. This is not a fork: the exception's words stay as they
are (`a-boolean-refusals-words-name-no-site-or-judged-pair` holds that
question).
