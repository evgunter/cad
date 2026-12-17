---
id: msolve6-part-reach-double-evaluation
kind: issue
title: A caller that solves and then evaluates resolves each mated part twice: PartReach's own cache beside the evaluation's
status: closed
opened: 2026-09-12
priority: P1
cost: D
branch: msolve/solve-off-the-evaluation
closed: 2026-12-09
pr: 8796
---


## Finding

Disclosed by `crates/editor-core/src/eval/mod.rs`'s `PartReach` doc
(MSOLVE-6, PR 2116): a reach built outside an evaluation
(`mate_reach(&opts, tol)` / `PartReach::with_resolver`) owns its own
`PartCache`, so a caller that solves a document through it and then
evaluates the document resolves and evaluates each mated part once in
the reach's cache and once in the evaluation's. The evaluation's own
solve shares its run's cache (`CacheReach`) and pays once; the sites
that solve first and evaluate after pay twice.

The sites, as of the PR:

- `crates/viewer/src/placement.rs` — `PlacementEditor::proposal` builds
  `mate_reach(opts, tol)` and calls `solve_document`, then the session
  evaluates the committed document through the seam.
- `crates/pncad-py/src/py/mate.rs` — `solve_document(doc, resolver=)`
  builds its reach over the workspace; a Python caller that then
  `evaluate(doc, resolver=)`s pays again.
- `demos/tour/src/assembly.rs` — `stand_scene`, `refusals`,
  `update_door` solve through `PartReach::with_resolver(Some(&store))`
  beside `run(doc, &with_store(ws), tol)`.
- The edit door itself (`apply` through a `PartReach`) followed by an
  evaluation of the accepted document: the maintenance solve's part
  evaluation is not the run's.

Correct today — the reach is a pure function of the part's body, and
each cache answers the same bits — so this is cost, not a defect, and
it is unscheduled. A fix that keeps the shape would let a run's
`Evaluation` hand out its `CacheReach` (or let `PartReach` be seeded
from a prior evaluation's part cache the way `evaluate` takes a
`prior`), so a caller with an evaluation in hand solves through it.
Not memoisation inside one maintenance solve (ruled harmless — one
evaluation through the cache per part) and not the reach per
`preview_gesture` tick (construction only; its comment says so).

Moved from `work/issues/` to `work/msolve/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

## Re-cut (2026-12-09, MSOLVE orchestrator)

`PartReach`, `mate_reach` and `MateReach` were retired in INTENT's
`fefb320a43` ("the edit door takes no reach"), so the finding no
longer reads as written. The class it names likely survives in a new
form. `mate::solve_document` is now `eval::solve_document_at`: a whole
nominal `evaluate` of the document followed by `SolvedPoses::of(doc,
&evaluation)`. A caller that calls `solve_document` and then evaluates
the same document under the same options therefore pays a **whole
evaluation** twice, and the old cost was only a part's reach. A caller
with an `Evaluation` in hand can read its poses with
`SolvedPoses::of`, which `refactor.rs` and `mate/seat.rs` already do.

**The unit.** Sweep every caller of `solve_document`,
`solve_document_at` and their façade re-exports, in editor-core, the
viewer, pncad-py and demos/tour. Give each hit one of three
dispositions:

- (a) it evaluates the same document under the same options nearby,
  so it reads `SolvedPoses::of` off that one evaluation;
- (b) it needs only the poses, so one evaluation is all it pays and
  it stays;
- (c) the second evaluation differs (other options, other document,
  other scalar), so it stays, with the reason.

Each disposition is a line in the PR body. No new API unless a site
cannot reach its evaluation. If the sweep finds no hit of kind (a),
the row closes on the sweep alone.

Tier: single STYLE review on Fable 5.2. The change is call-site
plumbing, and each hit can be read and believed.

## Closed (2026-12-09)

PR 8796. Every non-test (a) hit was in `demos/tour/src/assembly.rs`,
and each now reads `SolvedPoses::of` off the evaluation it already
ran. The rows above the re-cut describe the retired reach and are kept
only as history. The test callers, the Python door and the edit door's
trial solve are rows of their own:
`test-callers-solve-beside-their-own-evaluation`,
`python-cannot-read-the-solve-off-an-evaluation` and
`the-edit-doors-trial-solve-is-evaluated-again-by-its-caller`.
