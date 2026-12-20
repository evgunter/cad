You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/same-side-overlap-undecided`.
- **Row** (each is the spec; read in full, notes included):
  - `work/boxfinish/an-undecided-same-side-overlap-records-nothing-in-the-aligned-face-pair-arm.md`
- **What:** the census's aligned face-pair arm (`crates/topo/src/census.rs`, `CarrierRelation::SameOriented`, `if let Ok(true) = same_side_overlap(..)`) records nothing when the overlap reading is undecided. Trace whether the conformal arm and the backstop the arm's doc names always pick such a pair up, at every scalar, with fixtures whose `same_side_overlap` is undecided (a pair in band at `f64`; a pair over a box at `Sym<Interval>`). If they do, the arm's doc says where, and the rows pin it. If any scalar lets the pair go unreported, the arm records the undecided reading as a finding (or refuses), never as absent.
- **Done when:** the fixtures run and say which arm reports each pair; no undecided overlap is read as no overlap; a mutant that drops the `Err` case reds a row. Sweep `census.rs` once more for the same spelling (an `Err` turned into absence by `if let Ok(`, `.ok()`, `matches!`) and say in the body what the sweep found.
- **The tracker, in your PR:** set each row `status: dispatched`, `branch:` and `pr:`. The orchestrator closes them at merge.
- **Review:** single FULL review on Fable: it is a soundness trace in the census, more than reading to believe. The orchestrator acts on your report.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main's slow set is red today on `certified_endpoint_census` (drift in `topo/src/injective.rs` and `geom-core/src/sym.rs`, held by an open GREEN row); a red on it alone is main's. Build one job at a time (`-j1` or `CARGO_BUILD_JOBS=1` for the large crates): parallel builds have been killed for memory in these containers.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
