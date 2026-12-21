You are an IMPLEMENTER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust), dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding on every implementer lane); `work/README.md` (the tracker's rules).

## The unit
- **Branch:** `boxfinish/opposed-pair-thin-over-a-box`, off `origin/main` (PR 9693, which named the census's unread aligned pairs and gave them their cause, has merged).
- **Row** (the spec; read it in full, notes included):
  - `work/boxfinish/an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band.md`
- **What:** `in_band_reading` (`crates/topo/src/census.rs`) reads every Door 1 `CarrierEqError::Undecided { coincidence: Undecided(..), relation: SameOpposite }` as "in band" and records the pair `ThinInBand`. Over a box wider than the band, that is false: the members of the box overlap by the box's width.
  - PR 9693's review measured it on main. A unit cube and a brick `[1 - d, 2 - d] × [¼, ¾]²` at `Sym<Interval>`, with `d ∈ [-1e-2, 1e-2]`, give a census whose whole output is one `ThinInBand` pair. That pair switches arm 2's material probe off at the brick's vertices (`answered_in_band`, `probe_vertices`), while members sink the brick 1e-2 into the cube.
  - Tell apart "undecided because the margin is in the band" from "undecided because the box is wide" (the diag's margin against the band, or the scalar's own split, whichever the reading already carries), and give the box case `MayOverlap`.
  - The row notes that `in_band_reading`'s aligned branch reads a decided empty area as `ThinInBand` on the same in-band premise, so it closes with this one. Check that against the code after PR 9693, and fix it too if it is the same premise.
  - Then trace who else reads `ThinInBand` as a certificate (arm 2's exemption, `at_rest`'s consumers, the flush door), and say in the body that each one now sees `MayOverlap` for the box case.
- **Done when:**
  - Un-ignore `census::same_side_review_rows::opposed_walls_over_a_box_wider_than_the_band_may_overlap` (its `Sym` half is red today); it passes.
  - A row at the review's 1e-2 brick: the census names the pair `MayOverlap`, and arm 2's probe is not switched off at its vertices.
  - The `f64` pair in band still reads `ThinInBand`, and so does a `Sym` box narrower than the band (`[-eps, eps]`; PR 9693's review read that as the honest reading).
  - A mutant that reads every undecided opposed pair as in band again reds a row, and so does one that reads every such pair as `MayOverlap` (the honest thin pair must stay `ThinInBand`).
  - Re-take the census over the slices PR 9693 used (census, validate, clearance, tier3, containment, solid_contain, link, `boolean::`) and the `editor-core` gather rows. List what moved, and why each move is a box wider than the band.
- **The tracker, in your PR:** set the row `status: dispatched`, `branch:` and `pr:`. The orchestrator closes it at merge.
- **Review:** single FULL review on Fable. It is a soundness fix in the census, more than reading to believe. The orchestrator acts on your report.

## Rules of the lane
- Work on the branch named above, off `origin/main`. Commit and push after every coherent step. Merge-only: never rebase, never force-push any ref, scratch refs included.
- Never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end your turn with a job running.
- `CARGO_TARGET_DIR` outside the checkout. Private scratch under `/home/user/<branch-leaf>-scratch/`, never the session scratchpad.
- Hosted CI is the verification of record. Open the PR with `gh api repos/evgunter/cad/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>`; `gh` porcelain does not work here. Poll the run's jobs in the foreground until it concludes. Main's slow set is red today on `certified_endpoint_census` (drift in `topo/src/injective.rs` and `geom-core/src/sym.rs`, held by an open GREEN row); a red on it alone is main's. Build one job at a time (`-j1` or `CARGO_BUILD_JOBS=1` for the large crates): parallel builds have been killed for memory in these containers.
- File what you find outside your fence on the owning program's slate, in your PR (`python3 scripts/work.py territory --files -` says who owns a path). `python3 scripts/work.py lint` must pass.
- Do NOT merge. Report to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if needed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, in at most 80 lines: what changed, the PR, its head, the hosted run, what you could not do, and the rows you filed.
