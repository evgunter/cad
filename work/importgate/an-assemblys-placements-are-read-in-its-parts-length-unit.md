---
id: an-assemblys-placements-are-read-in-its-parts-length-unit
kind: issue
title: step-import: a placement stated in an assembly representation's own length unit is read in its parts' unit, so an assembly in inches of parts in millimetres imports misplaced and unreported
status: closed
opened: 2026-12-25
closed: 2026-12-26
pr: 11366
priority: P0
cost: M
branch: importgate/assembly-units
---


Found by inspection in a code-quality scan; not run.

## What

`resolve_units_and_uncertainty` (`crates/step-import/src/entities.rs:2955`)
reads the units of the governing contexts only, and `content_roots`
(`entities.rs:2703`) collects those from the representations that hold a
solid or a curve set. An assembly's root, and any sub-assembly, is a
`SHAPE_REPRESENTATION` that holds placements and no solid, so its context
is never read.

The one length scale so found is then applied to every length, the
placements' included: `resolve_instances` calls
`Resolver::item_defined_transformation`, which mints both frames through
`placement_built` and `point`, whose coordinates pass through
`Resolver::as_length`. The second placement of an
`ITEM_DEFINED_TRANSFORMATION` is an item of `rep_2`, the holder, so its
coordinates are stated in the holder's context (ISO 10303-43: an item's
units are those of the context of the representation it is in).

`resolve_units_and_uncertainty`'s comment gives the reason a second
length unit refuses: it leaves every coordinate's meaning ambiguous. Two
contexts that both hold solids do refuse. A holder in another unit is the
same state, and is not looked at.

## The input that shows it

A component representation in millimetres holding the solid, placed into
a `SHAPE_REPRESENTATION` whose context states inches, by a placement at
`(1., 0., 0.)`. The part belongs 25.4 mm along x and lands 1 mm along x.
With the holder in metres it is out by 1000. Nothing is refused and
nothing is on the move ledger. An assembly whose parts still pass the
gate where they land (parts that do not overlap) ships.

`tests/inst_review_probes.rs`'s `extra_instance_into` writes such
assemblies; every representation there names one context, `#23`.

## What would close it

- The least: refuse typed where a context named by a representation that
  a placement relates (`rep_1` or `rep_2`) states a length unit other
  than the file's one scale. The units pass runs before the relationships
  are read, so the related representations have to be collected with the
  content roots.
- The whole: read each placement of the pair at the scale of its own
  representation's context.

Either way a row with the holder in another unit. A holder whose context
states no length unit at all needs a decision too: today it imports.

No committed file mixes units this way: of the repository's 145 STEP
files, 7 carry placements, and in each both ends of every relationship
name the same length unit (read off the records by a script, not by the
importer). So no fixture covers it, and how often a translator writes it
is not known.

- 2026-12-26 — Closed by PR 11366: the whole of what would close it: each placement of a pair is read in the unit of its own representation's context, and so is every other length and angle. A context that states no length unit, or two, refuses. Run first: with the holder in inches the part landed 1 mm along x and not 25.4.
