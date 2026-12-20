**You are an implementer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md` (binding on you);
- `memories/refusal-text-is-not-cause.md` and `memories/output-stability-as-justification.md`;
- the Rules section of `work/README.md`;
- `docs/DESIGN.md` `[topology.tiers]` (above all "Pieces that do not meet" and "How those distances are read") and `[topology.census]`, whole;
- the unit's row, ALL of it: `work/embed/two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk.md`, with the rows it names.

## Standing rules for this lane

- **Your branch is `embed/share-nothing-parts`, from `origin/main`.** This is explicit permission to push to that branch and no other.
- **Do not open a PR**: the orchestrator does.
- Merge-only.
- No `Co-Authored-By` trailer and no model name in any commit, file or report.
- **GitHub** is reached with `gh api` REST only. If a write is refused, tell the orchestrator and do not look for another route.
- **Builds:**
  - Use `CARGO_TARGET_DIR=/home/user/share-nothing-target` and `CARGO_INCREMENTAL=0`, and run builds in the foreground only.
  - A job that outlives a 600 s call is launched `setsid`-detached and polled in the foreground. Never end your turn with work running.
  - Keep scratch in `~/.local/share/cad-work/share-nothing-parts/`. Quote every timing with its cargo profile.
- **A design fork is not yours to settle.** If you reach a choice with several viable answers that changes what a verdict promises or what `docs/DESIGN.md` says, stop on that item and say so plainly.
- **Report** to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), then end your turn.

## The unit

Two faces of a valid filleted corner share nothing and stand about 52ε apart, joined by a 5.2e-8 m arc. The cell walk never parts them: at depth 40 its cells are still about 1 mm, since depth is spread over both faces. So the body refuses `Budget { Depth }`.

The closest approach is boundary part to boundary part. Near-run's part reading (`topo::clearance::part_distance`, on main since PR 8408) clears every part of each face against the other at about 50 ms an order. It is asked only of faces that share something.

The row's remedy: ask the part reading of a pair that shares nothing, with a step that excludes an intersection curve lying inside both faces. Every part clear does not alone part two faces: a closed curve where they cross could lie wholly inside both.

## Measure first: send me this before anything is built (at most 80 lines)

1. **Reproduce** the witness on `origin/main` (both fillet orders). Is it still `Depth` at `6v1/9v1`, or does near-run now refuse or clear it elsewhere?
2. **The class.** Over the sweep rows the row lists (49 other share-nothing `Depth` pairs in 8 tests), and the tour, at ε 1e-9: for how many is every part of each face clear of the other face? How many are valid bodies, and how many are built to cross?
3. **The step that excludes an interior intersection curve.**
   - What reading could show that two faces, every boundary part of each clear of the other, do not cross in their interiors?
   - What does `[topology.tiers]` already offer: the walk's signs, a separator, the third distance's "one point decided past the band"?
   - Lay out the candidates. Say which ones the text already licenses, and which would need new text. If they differ on verdicts or need new DESIGN text, **that is a design fork: stop and say so.**
4. **When it is asked.** Before the walk, as near-run's asks are, or only once the walk ends on its depth budget? What does each order cost on the tour and the sweep rows, and does either change a verdict?
5. **Shared ground.**
   - `embed/rest-of-an-edge` builds in `part_distance.rs` and `injective/near_run.rs`, so coordinate through the orchestrator.
   - `work/embedwalk/` owns the walk's depth and budget.
   - Name anything of theirs the unit touches.

## The build phase (for orientation; not yet)

- The reading, with its refusal named.
- The witness `Embedded` in both orders.
- A crossing neighbour (two faces sharing nothing whose interiors cross) refused or `Crosses`, never `Embedded`.
- Mutants built and red by name.
- The suites at ε 1e-9, 1e-6 and 1e-12, and the tour, before and after.
- Gates: `scripts/gates/` whole (including `payload-rung-sweep.py --check`), rustfmt, `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`, the doc gate, the endpoint census, `scripts/check-fast-set-times.py`, and `check-slow-set-names`.
- Review tier: set at the build, from what item 3 finds.
