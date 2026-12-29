---
id: a-profile-that-reads-a-trace-has-no-vertex-that-bounds-a-run
kind: issue
title: The coincidence door answers that no vertex bounds a run on a profile that reads a trace
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by reading (FACELOOP's designers, 2026-12-26), and not run.

`lies_on` (`crates/editor-core/src/coincide.rs`) asks whether a vertex bounds
a run of a profile's pieces through `ProfileProgram::pieces_listed`, which
resolves the program with no traces (`resolve_with(env, None, ..)`). A
profile that reads a trace refuses there, `pieces_listed` answers `None`, and
`is_some_and` turns that into "does not bound". So a true coincidence at such
a corner goes unproven, and nothing says that the question could not be
asked.

A profile that holds a face's own loop
(`work/faceloop/a-profile-on-a-face-holds-that-faces-outline-or-a-hole.md`)
will be in the same place for every one of its corners.

Direction: read the evaluated profile's pieces (`ProfileValue::pieces`,
`ProfilePieces::bounds`), which hold the answer. First check: build an
extrude of a profile with a step that ends on a trace, and ask the door
about a corner of it.

## Read 2026-12-26 (nothing run)

The cause holds: `ProfileProgram::pieces_listed` calls
`resolve_with(env, None, members)` and `.ok()?`, and the `bounds` closure in
`lies_on` ends in `is_some_and`. `lies_on` is its only caller.

The direction is not a local change. `ProfileValue::pieces` is in an
evaluation, and `lies_on` is handed only the document: so are its callers
`on_by_construction` and `stated_by_the_mates`, and `coincide::prove` itself
takes no evaluation. The first rung is also asked of edited copies of the
document that have not been evaluated (`establishes` in `coincide/edit.rs`),
so a caller's evaluation would not answer for those.

Next step: either hand the pieces down from `prove`'s caller with a fallback
for edited copies, or ask the question where the replay's own evaluation is
in hand. Which piece bounds which run is likely readable from the written
steps alone, without the trace's values, but that was not traced.
