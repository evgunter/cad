---
id: an-imported-body-that-touches-itself-has-no-record-to-be-read-by
kind: issue
title: A STEP file states no contact record, so an imported body that touches itself is finished with none, and the gate has no tie to read its touches by
status: open
opened: 2026-12-24
priority: P2
---


## Finding

The importer finishes a file's body with no records: `topo::finish(topo::Built::of(body), tol)` (`gate`, `crates/step-import/src/lib.rs`). STEP states no contact, so there are none to hand over. A body whose faces or edges touch at a point no vertex marks, a rod joined to a plate it leans on for one, is a valid body here because a record names the touch. Exported and read back, it has no record. The gate never infers a tie from where two cells lie, so it has nothing to read the touch by.

By reading only: I have not exported such a body and read it back. The demos' round trip (`step_round_trip` and the STEP lane, `demos/tour/src/lib.rs`) finishes a body with no records too, before it writes it.

Every other caller outside the tests hands the finish what it holds: the split, the shell, the blend and the n-ary union hand their operands' records carried through their lineage, and the Booleans their own beside those. None of them picks out some of the records and drops others.

## Next

Decide what an imported touch is. Either the importer runs the census that finds and records a body's contacts with itself, each cited as the file's own, or it refuses by name for a contact the file cannot state. Start by exporting a bridged rod and plate and reading them back.
