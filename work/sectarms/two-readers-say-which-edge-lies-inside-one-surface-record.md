---
id: two-readers-say-which-edge-lies-inside-one-surface-record
kind: issue
title: Which edge lies inside one surface record is said by its key at rest and by its values when it is described
status: open
opened: 2026-12-26
priority: P2
cost: C
---

Three readers answer it, each for some surfaces.

- `one_surface_seam` (`crates/topo/src/edge_wedge.rs`) reads the wedge at rest
  by one key and one sense, and never a spline, which its fold reads.
- `inside_one_record` (`crates/topo/src/describe.rs`) reads the description of
  an edge inside one spline: one key, one sense, and one line of the chart
  where the wall bends at a radius past the band.
- An edge inside one implicit surface is described by `must_carry_reading`,
  which reads the surface against itself. Along a fitted edge its contact class
  takes them for one where each stored value is equal *and a point*
  (`contact_held`, `crates/geom-brep/src/contact.rs`).

By reading, not run: over a parameter box a torus whose radius is an interval
is then not one surface with itself, so the union of its halves would refuse
over the box where it builds at each member. The key says that it is one, at
every scalar, which is the rule `[topo.one-record.rest]` states.

Done when one function states the geometric part (one key, and for a spline one
smooth line), each reader adds what it asks beyond that, and a row describes an
edge inside one torus of interval radius. The senses are not part of it: an
edge's description says where it lies, and a face turned the wrong way is
refused by the check of the body's sides. The wedge's reader would then answer a
spline's inner line by identity too, which changes tier 3 and wants rows of its
own.

**2026-12-29 (`splice/torus-halves`).** `contact_held` takes one record on both
sides for one surface by its address, whatever it is boxed by, so a torus of
interval radius is one with itself there. `one_sheet_on_both_sides_touches_along_an_edge_with_no_form`
holds the contact. The union of its halves builds at `Interval` on point data;
over a wide box it is not run. The three readers are still three.
