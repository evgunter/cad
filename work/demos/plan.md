# DEMOS — the plan

Two standing questions, asked of the whole tour: which features does no
scene use, and where does a scene go the long way round? What a sitting
finds is either fixed in the scene or filed with the program that would
build the missing door.

## How a unit works

- **An existing scene comes before a new one.** A new stop costs a
  render cell, a row in `docs/guide/north-star-audit.md` and a row in
  `demos/README.md`, and it slows every tour run. So a feature goes
  into the scene where a person would use it, and a new stop is for a
  feature that no scene has room for.
- **A scene is a part that somebody would make**, and not a test
  fixture for the feature.
- **A refusal met while authoring is a finding.** It is filed with the
  program whose ground it is, and the scene cites the row. The scene is
  not bent round it without saying so.
- **Units that rewrite the same scene go one after another**, and
  others in parallel.

## Review

Single tier by default: a scene can be read and believed, and its own
checks hold its numbers. A unit that only swaps a helper for a public
door is the orchestrator's own read.

## What every lane does

Beside `docs/prompts/implementer-discipline.md` and
`memories/agent-lane-operations.md`:

- **Read the scene before the row.** A row's fix comes from reading and
  was not run, so it is a hypothesis. Where it is wrong, say so on the
  row.
- **A new stop** comes with its row in `docs/guide/north-star-audit.md`
  (tallies and cross-references derived again), its row in
  `demos/README.md`, its entry in `docs/guide/examples.md`, and a Python
  row in `crates/pncad-py/tests/test_north_star.py` wherever the doors
  are bound. `docs/TESS-BUDGET.md` asks for its faces in the tess-budget
  baseline, and `cargo test` in `tools/tess-lint` prints the counts to
  move. Put it at the end of the tour's order, so that no other row is
  renumbered.
- **A scene's numbers are held to an independent closed form**, kept
  short beside the model, or in `demos/tour/tests/`.
- **Look at the picture**: `./render.sh --matplotlib` (`demos/README.md`,
  Preview mode) needs no FreeCAD. A unit that moves frames says in its
  report which.
- **The kernel is not changed.** A refusal or a friction is a row on the
  slate of the program whose ground it is, and a gap comment that cites
  it.
- **The first build of `demos/tour` is long and takes some 8 GB**, so
  one build runs at a time, and two at once run a machine of 15 GB out
  of memory. The kernel crates do not change under a demo lane, so one
  warm checkout and target directory serve every lane: copy both
  (`cp -a`, which keeps the times), and run cargo with the lane's
  checkout bind-mounted at the warm one's path in a private mount
  namespace (`unshare -m`). Cargo hashes a path dependency's absolute
  path, so at any other path the kernel builds again.
- **Warm one profile and stay on it.** `ci-tour` (`nextest run
  --cargo-profile ci-tour --profile ci`) is the gate's, and builds more
  than twice as fast as `release`.
  The tests need it on a machine of 15 GB: at `release` the kernel's
  `test-support` build is killed for memory.
- **`cargo clippy --tests` is the cheap check of a scene and its tests**:
  half a minute once warm, against 15 minutes to run one. A target
  directory for each checkout, since a shared one can pass on another
  lane's crates.
- **The least ε that the kernel admits is about 1.37e-12** at K = 10
  (`.config/least-eps`). At 1e-12 a probe stops with an error that names it.
- **Before a respelling moves a document's ids**, look for a checked-in
  copy of that document under `crates/`.
- The lane closes its row in its own PR, opens that PR as a draft, and
  neither merges it nor marks it ready.
