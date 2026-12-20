---
id: nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door
kind: issue
title: Nothing stops a new reader from consulting a box value's bracket outside the read door: no gate counts raw bracket reads of a Sym<Interval> value
status: closed
opened: 2026-12-06
priority: P2
cost: M
rides_with: a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice
closed: 2026-12-20
pr: 8459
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

## The first form, built with the read door (2026-12-06, `boxfinish/read-door`)

It covers the DECISION. `scripts/gates/read-door.sh` holds two halves:
- **The door's own sites.** In geom-core's `sym.rs` and `sym/`, the
  production `sign_within` calls are exactly the value's own reading in
  `Sym::decide_sign` and the door's two readings of its intersection in
  `sym/read.rs`, and `decide_sign` asks the door once.
- **The value channel out, counted by clippy.** `clippy.toml` disallows
  `geom_core::Sym::value` (a box value's interval without its
  expression); `scripts/read_door_census.py` holds the production uses
  per file at `scripts/gates/read-door-value-reads.counts` (8 uses in 3
  files at landing, each with its reason at an `#[expect]`: the store's
  content key, a replayed leaf's results handed to their consumers, the
  mate solver's number, bound and `[0, 0]` reads, a bit comparison).

**Not built: the wider census of raw bracket reads.** Measured at
landing (production code, `#[cfg(test)]` blocks and test-only mounts
dropped; a line naming `Bounds::lo`/`hi`, `.lo()`/`.hi()`,
`certified_bracket`, `enclosure_probe` or `structure_bracket`): 973
lines in 121 files. By crate: geom-brep 360, topo 265, geom-core 173,
sweep 69, step-import 31, geom 31, editor-core 15, profile 12, bvh 12,
mesh 2, pncad-py 2, viewer 1. Largest files: `topo/src/injective.rs`
160, `geom-core/src/interval.rs` 57, `topo/src/clearance.rs` 39,
`geom-brep/src/pcurve_cache/speed.rs` 37, `geom-core/src/sym/read.rs`
32, `sweep/src/blend/reach.rs` 27, `geom-brep/src/curve_face/spline_face.rs`
24, `sweep/src/blend/surgery.rs` 23, `geom-brep/src/ssi/enclose.rs` 23.
The token scan over-counts (`.lo()`/`.hi()` of a cover range or a
chart cell is no box value) and was not sorted by kind. **What it would
take**: the same clippy census over `Bounds::lo`, `Bounds::hi`,
`CertifiedEnclosure::certified_bracket` and `Decide::enclosure_probe`.
They are trait methods, so the lint fires at plain `Interval` too
(interval internals, chart boxes, iteration enclosures): every one of
the ~120 files gets an `#[expect]` whose reason names its kind, a
unit of its own (cost H), best taken with the bracket unit that routes
those reads through the door. (The read door's PR first offered
`Sym::enclosure_over_the_box` for that; it had no caller and the
review's fix pass removed it, so the bracket unit builds its reader
with its first caller.)
