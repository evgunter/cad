---
id: an-occurrence-that-the-file-does-not-place-is-passed-over-unsaid
kind: issue
title: step-import: an assembly usage with no placement makes no copy and no refusal, so a part used twice and placed once imports once
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11529
priority: P0
cost: E
branch: importgate/assembly-said
---

## What

A `NEXT_ASSEMBLY_USAGE_OCCURRENCE` says that an assembly uses a part once
more. `resolve_instances` (`crates/step-import/src/entities.rs`) makes its
copies from the relationships that carry a transform, and reads an
occurrence only to name the one that a placement belongs to. An occurrence
that no placement names is never looked at.

Run on 2026-12-26, on the cube of `freecad/twobody_importexport.step` with
two occurrences of its product added:

- one placed 5 mm along x and the other not placed: one cube, at 5..6;
- neither placed: one cube, where its own representation states it.

Both import with nothing refused and nothing on the ledger. The first is a
part missing from the assembly.

No real file is known to do this: in every committed fixture that has
occurrences, there are as many placements as occurrences.

## What would close it

Refuse, typed and naming the occurrence, where no
`CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` ties it to a relationship with a
transform and its part has content. `resolve_instances` says why that link
is not required today: it is descriptive, and a file that omits it should
still import. So the check has to tell an occurrence that is not placed from
one whose placement is only not linked. Counting settles the plain cases:
each occurrence of a part needs a placement of that part.

## Resolution

By matching (`crates/step-import/src/entities/said/uses.rs`). A placement
answers for one use, of the part that it places by the product that it
places it into: the use that it is linked to, or, linked to none, any that
lacks one. A use that none answers for refuses
(`StepImportError::UsesUnplaced`), except where it is the part's one use and
nothing moves the part, which is reported. A use of a part that has no shape
in the file is reported too.
