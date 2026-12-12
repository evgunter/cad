---
id: tube-enclosure-decisions-are-hand-written-per-site
kind: issue
title: An enclosure's two-end decision is hand-written at each site; k_stats has no door that decides an enclosure
status: open
opened: 2026-12-10
priority: P3
cost: M
---

## Finding

Deciding an enclosure `[lo, hi]` against a band takes one rule: the
lower end past the band clears, the whole enclosure inside the zero
band is a decided zero, anything else escalates carrying the
enclosure. `geom_core::k_stats` offers `straddle(name, lower, upper,
band)` only for two decided ends of opposite sign, so every site
writes the rest by hand, each with its own
`(Err(e), _) | (_, Err(e)) => e` arm, and none can carry the
enclosure when an end is itself undecided (the escalation names one
end's value):

- `crates/geom-brep/src/ssi/certify.rs:2919` `tube_transversality`
  (PR 8922: an end in the escalation band escalates under
  `TUBE_STRADDLE_END` with that end's value, not the enclosure);
- `crates/geom-brep/src/pcurve_cache.rs:11844` `unshown`;
- `crates/geom-brep/src/pcurve_cache/spline_incidence.rs:615`;
- `crates/geom-brep/src/curve_pair/pose.rs:2234`;
- `crates/geom-brep/src/pair_section/ruling.rs:1975`;
- `crates/geom-brep/src/pair_section/gap.rs:651`.

## Fix

One k_stats door that decides an enclosure by the rule above and mints
the enclosure escalation itself when an end is undecided; port the
sites onto it.

