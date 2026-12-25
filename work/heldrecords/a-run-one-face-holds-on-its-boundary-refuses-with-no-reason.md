---
id: a-run-one-face-holds-on-its-boundary-refuses-with-no-reason
kind: issue
title: line_runs_through_faces refuses with an empty list where one face holds a run on its boundary and the other does not read
status: open
opened: 2026-12-25
priority: P4
cost: E
---

Found by reading, in a code-quality scan (2026-12-25). Not run: no
input that reaches it was built.

## What

`line_runs::line_runs_through_faces` (`crates/topo/src/line_runs.rs:160`),
called with `all`, returns `Err(vec![])`, a refusal that names nothing,
in this state:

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

## What it costs

`touch_reach_of` (`crates/topo/src/boolean/mod.rs`, the match on `runs`)
is the one caller that can reach it. It maps a refusal holding a margin
to `SharedRun::InBand(diag)`, and any other to
`SharedRun::Unread(RunUnread::Crossings)`. A station in band of the other
face's boundary is therefore reported as unread: `contact_verify.rs`
answers `Uncertified::RunUnread` where it would answer
`SecondArm::Sliver` with the margin. Both are refusals or in-band
readings, so no wrong acceptance was found, but the margin is lost.

The other callers cannot reach it: `line_through_both_faces` passes
`all = false`, and `census.rs`'s `runs_in_curved_face` passes one face,
which leaves no other face to place.

## Fix

Keep the refusals of the first such station in place of the `unknown`
flag, append them to `why`, and name the case in `# Errors`. A row whose
one face holds the line on an edge while the other is in band there
should then read `SharedRun::InBand`.
