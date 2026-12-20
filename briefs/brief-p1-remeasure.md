**You are a measurement lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md` (binding on you);
- `memories/refusal-text-is-not-cause.md`;
- the Rules section of `work/README.md`;
- `docs/DESIGN.md` `[topology.tiers]`, whole.

## Standing rules for this lane

- **Your branch is `embed/p1-remeasure`, from `origin/main` at `a2e32723fa` or later.** This is explicit permission to push to that branch and no other.
- **Commit only `work/` row edits and test-free probe notes.** Probes stay in private scratch, `~/.local/share/cad-work/p1-remeasure/`. Do not open a PR: the orchestrator does.
- Merge-only.
- No `Co-Authored-By` trailer and no model name in any commit, file or report.
- **GitHub** is reached with `gh api` REST only. If a write is refused, tell the orchestrator and do not look for another route.
- **Builds:**
  - Use `CARGO_TARGET_DIR=/home/user/p1-remeasure-target` and `CARGO_INCREMENTAL=0`, and run builds in the foreground only.
  - A job that outlives a 600 s call is launched `setsid`-detached and polled in the foreground. Never end your turn with work running.
  - Quote every timing with its cargo profile.
- **You fix nothing in the kernel.** Where a cause needs a design choice, say so and move on.
- **Report** to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), then end your turn.

## The task

Main gained near-run (PR 8408) on 2026-12-20: the part ask and the wholeness ask beside what two faces share, run before the walk, with their refusals held. The open P1 rows below were filed onto EMBED's slate, mostly by other programs, and most were never traced. For each row, on `origin/main`:

1. **Reproduce** its witness exactly as the row names it (test, fixture or instrument), at the ε and scalar the row gives, and at ε 1e-9 if that differs. Give the verdict and the refusing pair, with its faces, shared cells and refusal.
2. **Say what moved** since the row was filed. Name the commit if it is cheap to find (`git log` on the files the trace touches).
3. **Trace the cause** far enough to name the reading that refuses or misreads, with `file:line`. Stop at about 45 minutes a row, and say where you stopped.
4. **Classify it**, with your evidence:
   - (a) closed by what landed: show the row's witness passing;
   - (b) waits on an in-flight EMBED unit: no-run-gate (PR 8537, which removes the certificate's lever gate), the rest of an edge (`[ev]` PR 9619), contact-depth (PR 8634), or tier-3-keeps-no-run. Name which, and why;
   - (c) a unit of its own, dispatchable now: what it would build;
   - (d) a design question: state it as a problem, not as candidate answers;
   - (e) not EMBED's: say whose.
5. **Edit each row** with a dated section, `## Re-measured (2026-12-20, EMBED measurement lane)`, holding (1) to (4). Do not change `status` or `priority`: the orchestrator does that. Run `python3 scripts/work.py lint`, commit and push.

The rows, all in `work/embed/`:
- `a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners`
- `a-clear-plane-tongue-whose-faces-leave-a-shared-edge-at-a-sine-of-5e-5-is-refused-at-depth`
- `a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided`
- `a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge`
- `a-mirrored-revolved-notch-spends-the-pair-budget-between-its-plate-and-its-flat-cone`
- `a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided`
- `a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`
- `a-turned-flat-cone-on-its-base-is-refused-by-budget-where-as-built-it-holds`
- `the-census-reads-within-one-solid-the-number-the-question-reads-beside-a-shared-cell`

Work them in the order that shares builds best. Send a short progress message after the first four, and the full table (one line a row: verdict now, cause, class, evidence pointer) at the end, at most 60 lines.

**Shared ground.** `embed/rest-of-an-edge` (a lane building in `clearance/part_distance.rs` and `injective/near_run.rs`), `embed/no-run-gate`, `embed/contact-depth`; `work/embedcorner/`, `work/embedwalk/`, `work/embedchart/`. Read their branches where a row touches them; edit nothing of theirs.
