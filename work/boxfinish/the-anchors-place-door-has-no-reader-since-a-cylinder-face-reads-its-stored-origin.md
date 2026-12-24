---
id: the-anchors-place-door-has-no-reader-since-a-cylinder-face-reads-its-stored-origin
kind: issue
title: The slide of a surface to its face's anchor, and the AnchorPlace door it reads a place through, have no production reader left
status: open
opened: 2026-12-24
priority: P4
cost: M
---


Filed by NEARPOINT (`nearpoint/cylinder-axis`, 2026-12-24).

## What

`geom_brep::surface_anchored_at` slid a plane's origin or a cylinder's
axis point to the foot of a face's anchor, reading a place off the
anchor through `geom_brep::AnchorPlace`. Its one production caller was
`topo`'s `props::closed_form_of`. A plane has not taken that call since
it is read through its record, and a cylinder's closed form now reads
its axis origin as stored, so the call is gone. No other kind has a
datum that the slide moves. What `[geom-brep.face-anchored.datum]` still
slides is a coincidence's datum, through `extent::anchored_at`, which
stays.

What is left with no reader outside tests:

- `extent::surface_anchored_at`, `AnchorPlace` and `anchor_step`, their
  doctests, and their rows in `extent.rs`'s tests;
- `topo::AtRestPolicy::anchor_place` and its five implementations;
- the `anchor_place` entry of the `Bounds` ledger (`geom-core`'s
  `real.rs`), the two `clippy.toml` `disallowed-methods` entries, the
  step in `scripts/gates/from-computed-sites.sh`'s `FROM_PLACE_STEPS`,
  and the row in `certified_enclosure_impl_census.rs`.

## Cure

Delete them. `Real::from_place` stays: other steps use it. Check
whether DL5.2's place row in `crates/geom-core/README.md` still has an
instance of a place read off a value inside an operation, and say which
if it does. That text is a design page, so a change to its rule waits
for Ev.
