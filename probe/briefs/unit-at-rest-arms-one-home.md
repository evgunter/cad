You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/at-rest-arms-one-home`.
- **Row** (each is the spec; read in full, notes included):
  - `work/boxfinish/the-certifying-scalar-arms-of-at-rest-policy-copy-their-finish-and-census-bodies.md`
- **What:** the `f64`, `Probe`, `Interval` and `Sym` arms of `AtRestPolicy` (`crates/topo/src/props.rs`) copy the same bodies method by method, as the row lists. Give the finish and census bodies one home each (a shared function each arm delegates to, or default methods over a certifying-scalar bound), and say in the body whether the `Interval` and `Sym` capability lanes become one spelling with the tier's reason said once (do it if it reads better; say why if not). No behaviour changes.
- **Done when:** each copied body has one home; `engine-leaves`' count is unchanged or the body says why it moved; every existing row is green with no golden moved.
- **The tracker, in your PR:** set each row `status: dispatched`, `branch:` and `pr:`. The orchestrator closes them at merge.
- **Review:** orchestrator's read: a mechanical fold with no behaviour change. Hosted CI is the check. The orchestrator acts on your report.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main's slow set is red today on `certified_endpoint_census` (drift in `topo/src/injective.rs` and `geom-core/src/sym.rs`, held by an open GREEN row); a red on it alone is main's. Build one job at a time (`-j1` or `CARGO_BUILD_JOBS=1` for the large crates): parallel builds have been killed for memory in these containers.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
