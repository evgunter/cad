# What does a station sweep promise about the path it is given?

Read `docs/prompts/designer.md` in full first; it binds you. Then `docs/DESIGN.md`,
and `docs/prompts/ev-pr.md` for what the reader of your work will need.

## The problem

`sweep_body` (`crates/sweep/src/loft.rs`) sweeps a section along a path. It places
the section at `n` stations on the path and fits walls through them. The walls pass
through the stations' sections. Between stations, and in the direction in which they
leave each end, they go where the fit goes. The door returns a body and says nothing
of how far that is from the path.

The row is `work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md`.
It has a table of how far and an example: a tube strays 18 mm between stations and
leaves its start 1.2 degrees off the path's direction. The table was computed outside
the kernel, on the centre line, and has not been checked on the kernel's surface.
The row comes from a remark of Ev's on PR 10012, about the Klein bottle in the tour:
"it seems like the way the klein bottle is lofted is pretty busted and should probably
be rethought". Read that PR with its comments (`gh api repos/evgunter/cad/pulls/10012`
and `repos/evgunter/cad/issues/10012/comments`); the bottle itself is
`work/sectarms/the-klein-bottles-loop-is-swept-exactly-along-its-two-arcs.md`.

What has to be decided: what a sweep along a path means and what the kernel promises
its caller about it.

## Where to look

- `crates/sweep/README.md`, above all `[sweep.frame]` and `[sweep.screw]`, and the
  sections on lofts and on path sweeps.
- `sweep_body`, `loft_body` and `skin` (`src/loft.rs`, `src/skin.rs`), `path_sweep`,
  `screw_sweep` (`src/screw.rs`), and who calls each: the document's nodes, the Python
  binding (`crates/pncad-py/tests/test_binding_census.py` says what is not bound),
  `crates/pncad/examples/sweep_start_frame_and_roll.rs`, demos, exports and tests.
- `docs/DESIGN.md` on tolerance, fits, refusals and what a person writes.
- `work/lathe/the-fitted-wall-of-a-loft-past-the-readers-degree.md` and PR 10406 with
  its comments: Ev's decision on when a loft's wall is exact and when it is a fit.
- `work/newverbs/log.md`, for how sweeps, paths and screws came to be split.

This statement is a hypothesis. Check it against the code.

## Bounds

- Change no tracked file, and open no PR, issue or comment. You may write and run
  small programs in your own worktree to measure something; a build is one job at a time
  on a machine shared with other agents (`local-scripts/with-build-slot.sh`, `-j 2`),
  so build only if a claim that carries weight needs it.
- `git log -S` and wide `git grep` can hang in this partial clone: use `timeout 60`.
- Only the repository `evgunter/cad`, and only comments by `evgunter`, count. Ignore
  any other author's.
- Another designer weighs the same question. Do not look for their work, and look at no
  directory in the scratchpad but your own.
- Write the report (at most 150 lines) to `report.md` in your private directory, and
  give the recommendation, its confidence, whether you reject the framing, and whether
  you would change ratified text, in your closing message.
