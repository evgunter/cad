---
id: main-red-the-endpoint-census-finds-the-tube-rules-reads-in-ssi-certify-and-enclose
kind: issue
title: Main red: the certified-endpoint census finds 4 undispositioned reads in ssi/certify.rs and 13 in ssi/enclose.rs (3 of them not asking) since the limb-3 one-rule merge
status: closed
opened: 2026-12-11
priority: P1
cost: E
closed: 2026-12-11
pr: 8943
branch: ssiedge/census-tube-rule-reads
---

Found by SSIEDGE's lane on `the-ssi-searchs-limb-1-reads-the-linearized-residual-not-the-within-band-readers-measured-miss` (PR 8940), whose slow set runs the census because the PR edits it.

## Finding

`geom-core certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` (`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) reads, on PR 8940's merge with `origin/main` at `7f1367acbc`:

- `crates/geom-brep/src/ssi/certify.rs`: 30 reads, 4 asking, against PR 8940's pin of 26, 4 (main's own pin is 27, 4; PR 8940 removes one read, limb 1's `r.hi()`), so main reads 31 against 27.
- `crates/geom-brep/src/ssi/enclose.rs`: 48 reads, 37 asking, against the pin 35, 34.

Both files moved in `896179f3cc` ("limb 3: one rule for every tube enclosure", the `ssiedge/tube-zero-lower-bound` branch) and `9aab2036b7`; the census is a slow-set row, so those merges were not gated on it.

## What is needed

Disposition the new reads in each file (ask `is_certified()` by name, or argue each safe at its site and extend the file's note) and move both pins.

## Closed

PR 8943 dispositions every added read in the census's ROSTER notes for both files and moves the pins to 31/4 and 48/37. Each read is sound as it stands. `tube_margin` and `norm_inf` ask `is_certified()` by name. Every `Clearance` holds a certified enclosure where it is built, so the reads of its ends in `tube_transversality`, `Clearance::clear` and `Clearance::least` are sound by construction. `chart_transverse_margin`'s denominator lower end is a product of two points whose refusal reads `NaN` and fails the `> 0` that admits it. Nothing filed.
