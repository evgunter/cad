You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/drive-totals`.
- **Rows** (each is the spec; read in full, notes included):
  - `work/boxfinish/a-budget-refusal-drops-the-node-it-stopped-on.md`
  - `work/boxfinish/a-parts-run-is-counted-in-the-drives-total-once-per-leaf.md`
- **What:** two small holes in the drive's reports (`crates/editor-core/src/drive.rs`). (1) A `Budget` refusal keeps neither the node that left the leaf unsettled nor the unsettled kind, though `LeafVerdict::Bisect { deciding, unsettled }` carries both; the refusal names them. (2) The drive's `decisions` total counts node results once per key but a part's run once per leaf; key a part's run as a node result is keyed (content, naming, the brackets of what it reads) and count it once per key, or, if keying it is not sound or not cheap, the total states that parts' runs are counted per leaf. The PR body says which and why.
- **Done when:** a row pins each: a drive that runs out of budget names its node and kind; a part-instancing document over N leaves counts the part's run as the total says. The rows already pinning the drive's totals stay green or are re-baselined with what moved said.
- **The tracker, in your PR:** set each row `status: dispatched`, `branch:` and `pr:`. The orchestrator closes them at merge.
- **Review:** single STYLE review on Fable (`docs/prompts/reviewer-style-lane.md`): the change can be read and believed. The orchestrator acts on your report.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main's slow set is red today on `certified_endpoint_census` (drift in `topo/src/injective.rs` and `geom-core/src/sym.rs`, held by an open GREEN row); a red on it alone is main's. Build one job at a time (`-j1` or `CARGO_BUILD_JOBS=1` for the large crates): parallel builds have been killed for memory in these containers.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
