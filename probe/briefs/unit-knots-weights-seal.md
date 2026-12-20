You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/knots-weights-seal`.
- **Row:** `work/boxfinish/knots-and-weights-lift-cross-scalars-unchecked-outside-the-sealed-walk.md`. Read it in full; it is the spec, including its 2026-12-19 addendum. `geom_core::spline::Knots::lift` and `Weights::lift` are public. Each takes a caller's closure and re-reads held knots or weights at another scalar without checking the structure, so a closure can mint a knot vector `Knots::new` would refuse. Because the target can be a dual, one can also mint a backwards, tangent-carrying knot vector or a non-positive weight, which DUAL-DESIGN DL5.2 forbids.
- **What:** `Knots` and `Weights` cross scalars by the sealed record walk only (`MapScalar::walked`, its closure body private to `geom_core`), as PR 9104 (two-doors, merged) sealed the named doors on every geometry family. The NURBS walks in `geom` (`NurbsCurve2`/`NurbsCurve3::walk_by`, `NurbsSurface::walk_by`) go through that walk, not a closure. The test callers build their fixtures through a test-support door or through `Knots::map`, which re-validates and stays. No public door of `geom_core` crosses held knots or weights by a caller's closure after this.
- **Done when:**
  - Both `lift`s are gone from the public API, or are crate-private with no outside reach.
  - A compile-fail pin shows an outside crate cannot cross `Knots`/`Weights` by a closure, in the style of PR 9104's pins.
  - A row shows that crossing to a dual is refused or impossible.
  - Every NURBS walk reads the same values as before (rows at `f64`, `Interval` and a dual).
  - The sweep for any other `fn` taking `Fn(T) -> U` across scalars is re-run and stated in the body.
- **The tracker, in your PR:** set the row `status: dispatched`, `branch:` and `pr:`. The orchestrator closes it at merge.
- **Review:** single FULL review on Fable (it completes a seal whose shape PR 9104 settled, but it touches every NURBS walk); letter M. The orchestrator dispatches the reviewer on your report.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main's slow set is red today on `certified_endpoint_census` (drift in `topo/src/injective.rs` and `geom-core/src/sym.rs`, held by an open GREEN row); a red on it alone is main's. Build one job at a time (`-j1` or `CARGO_BUILD_JOBS=1` for the large crates): parallel builds have been killed for memory in these containers.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
