---
id: a-run-one-face-holds-on-its-boundary-refuses-with-no-reason
kind: issue
title: A tangent line's run that one face holds on its boundary and the other cannot read is refused with no reason in one face order and dropped as no run in the other
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by reading, in a code-quality scan (2026-12-25). Not run: no
input that reaches it was built.

## What

`line_runs::line_runs_through_faces` (`crates/topo/src/line_runs.rs:160`),
called with `all`, returns `Err(vec![])`, a refusal that names nothing,
in this state, where the face on the boundary comes first:

- one face reads a run's station on its own boundary (`OnEdge` or
  `OnVertex`), which settles the run;
- the other face's placement at that station does not read.

The other face is then placed with `place(i, p, &mut Vec::new())`, so
the refusal it pushes is dropped, and only `unknown = true` is kept. The
return under `if open_unknown || !open.is_empty() || unknown` rebuilds
`why` from the boundary reads and the open windows alone. Where `unknown`
is the only one set, `why` is empty. The function's `# Errors` section
lists the boundary refusals and the first held station's, and not this
case.

**With the faces the other way round the run is dropped and nothing
refuses.** The unread face is placed first (`at[0]` is `None`, which
settles nothing), then the second face reads `OnEdge` and settles the run.
`at.iter().all(holds)` is false because of the `None`, so neither a run is
pushed nor `unknown` set, and the `continue` drops the station's refusal.
Where no other run is found the answer is `Ok(vec![])`. The function's doc
says that with `all` "a run left unread refuses even where another
answers".

## What it costs

In the second order `touch_reach_of` reads `SharedRun::NoLength`, "they
meet along no length of it", and `contact_verify.rs`'s `table_extent` turns
that into `SecondArm::LocusOnly`, which reads no second order. The same
pair in the first order is a refusal. So the answer turns on which face is
named first. A run on a boundary is meant to be read here: where both faces
read, the same branch pushes it (`interior: false`) and the run gets an arm.
That a wrong touch is accepted this way was not shown.

In the first order:


`touch_reach_of` (`crates/topo/src/boolean/mod.rs`, the match on `runs`)
is the one caller that can reach it. It maps a refusal holding a margin
to `SharedRun::InBand(diag)`, and any other to
`SharedRun::Unread(RunUnread::Crossings)`. A station in band of the other
face's boundary is therefore reported as unread: `contact_verify.rs`
answers `Uncertified::RunUnread` where it would answer
`SecondArm::Sliver` with the margin. Both are refusals or in-band
readings, so here only the margin is lost.

The other callers cannot reach it: `line_through_both_faces` passes
`all = false`, and `census.rs`'s `runs_in_curved_face` passes one face,
which leaves no other face to place.

## Fix

Place every face at a run that a boundary holds, whichever face settled it.
Keep the refusals of the first such station in place of the `unknown`
flag, append them to `why`, and name the case in `# Errors`. A row whose
one face holds the line on an edge while the other is in band there
should then read `SharedRun::InBand`, in both face orders.
