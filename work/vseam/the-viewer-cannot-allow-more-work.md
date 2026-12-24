---
id: the-viewer-cannot-allow-more-work
kind: issue
title: The viewer cannot follow a refusal that says to allow more work: its evaluations state no work factor
status: open
opened: 2026-12-23
---


A node whose search ran out of allowed work refuses with that as its
recourse (DESIGN `[failure]`), and the work factor that it names is
`EvalOptions::allowance`. Every evaluation the viewer asks for runs at
the default, a factor of 1: `evalseam::options`
(`crates/viewer/src/evalseam.rs:245`) states the resolver and nothing
else, and no control sets another. Python has the factor as
`evaluate(doc, work_factor=...)`.

So someone who shells a loft with a curved wall can read this, from the
offset fit (`crates/geom-brep/src/offset_fit.rs`,
`OffsetFitError::WallReached`), and the first of its two ways out is one
the viewer does not have:

> the offset surface's fit reached its limit of 2304 samples, and its
> best certified error was 0.0000000014 m against a tolerance of
> 0.000000001 m. Recourse: allow more work, with a work factor above 1,
> or split the face so each piece needs fewer samples

What is owed: a way to run again with a larger factor from the refusal.
`NodeErrorKind::capped` is what says that a node wants it, and carries
the factor in force. The document does not record the factor, so the
viewer has to say, when it reopens such a document, that a node needs it
again.
