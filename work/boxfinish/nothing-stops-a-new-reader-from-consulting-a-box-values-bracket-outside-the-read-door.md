---
id: nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door
kind: issue
title: Nothing stops a new reader from consulting a box value's bracket outside the read door: no gate counts raw bracket reads of a Sym<Interval> value
status: open
opened: 2026-12-06
priority: P2
cost: M
rides_with: a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice
---


The designers' count is that about forty sites read a box value's
interval alone before each was found. The decision of PR 7852 (Ev,
2026-12-06) holds only if a new one cannot be written unseen. Named by the three designers of the wide-support fork when Ev asked how far PR 7852 reaches (2026-12-06; `probe/briefs/fork-wide-support/A-reach.md`, `B-reach.md`, `C-reach.md` on `boxfinish/briefs`), each from the tree. The site-by-site hit list is the reach census's (`probe/reach-census.md` on `boxfinish/reach-census`), appended here when it reports.

**What holds the line**, built with the read door:
- `AxisScalar::axis` answers "cannot represent it" at plain
  `Interval` for a span of real width
  (`a-document-can-still-be-built-over-a-parameter-box-at-plain-interval`).
- A gate, as the repo's other censuses are (`from-computed-sites.sh`,
  `certified_endpoint_census`, the `Bounds` census): every raw bracket
  read (`Bounds::lo`/`hi` and what wraps them) of a value that can be a
  `Sym<Interval>` over a box is inside the read door, or on a named
  list with its reason (interval arithmetic's own internals, one real
  at a point, a chart-coordinate box, an iteration enclosure, the
  value channel); red on a site not on the list and on a listed site
  that goes away without leaving it.
- Say what shape of read the gate cannot see, and look for it by hand.

Signed: (BOXFINISH orchestrator)

## What exists today (2026-12-06), from the reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`; read at the sites unless marked swept), section D

Every gate keys on a spelling; none knows a value is over a parameter
box.
- `no-extra-real-bounds.sh`: a generic raw comparison. Cannot see a
  comparison after the value is taken out (`lo()`, `told_reading()`,
  a lift to `Interval`).
- `bounds-allowlist.sh`, `evalscalar-allowlist.sh`: a new site (one
  with no `// bounds:` marker) or a new file that both decides and holds
  a bracket door. Blind inside a marked statement or an allowlisted
  file (most of the census's hits), to a sole `T: Bounds` door and to
  concrete `Interval` code.
- `geom-core/tests/bounds_census.rs`: the sole-`Bounds` roster; every
  disposition argues soundness at a dual, none over a box.
- `raw-sign-within.sh`, `MarginDiag` with the reporting-margin door,
  `certification-doors`, `dual-doors-only-through-the-record`.
- **Nothing sees**: a new `AxisScalar::axis` caller at `Interval` or
  `Dual<Interval>`; a lift of a box value to `Interval`
  (`tier-3s-lanes-lift-a-box-value-to-plain-interval-before-reading-it`);
  a reported bracket; a selection's hull.
The existing sites the gate is pinned at:
`bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand`.
