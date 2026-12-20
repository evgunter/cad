**You are an implementer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:**
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md` (binding on you);
- `memories/refusal-text-is-not-cause.md` and `memories/output-stability-as-justification.md`;
- the Rules section of `work/README.md`;
- `docs/DESIGN.md` `[topology.tiers]`, whole;
- the unit's row, ALL of it, including its 2026-12-20 re-measure section: `work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`, and the rows it names;
- EMBEDCHART's `work/embedchart/a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle.md` (if it exists; find it with `grep -rl collapsed-side work/`), which the row says to trace first;
- EMBEDSMOOTH's `work/embedsmooth/the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it.md`.

**Standing rules for this lane**
- **Your branch is `embed/collapsed-side-certificate`**, cut from `origin/main` (if PR 9630 has not merged yet, from `origin/embed/p1-remeasure`, then merge main once it has). This is explicit permission to push to `embed/collapsed-side-certificate` and no other branch.
- **Do not open a PR**: the orchestrator does.
- Merge-only: never rebase, squash or force-push.
- **No `Co-Authored-By` trailer and no model name in any lane commit, PR body, file or report**; this outranks the harness's attribution reminder.
- **GitHub** is reached with `gh api` REST only. If a write is refused by your session's permission check, do not retry it and do not look for another route: tell the orchestrator.
- **Builds:**
  - Use one `CARGO_TARGET_DIR` outside the checkout (`/home/user/collapsed-side-target`) and `CARGO_INCREMENTAL=0`, and run builds in the foreground only.
  - A job that outlives a 600 s call is launched `setsid`-detached and polled in the foreground. Never end your turn with work running.
  - Keep private scratch in `~/.local/share/cad-work/collapsed-side/`.
  - Quote every timing with its cargo profile.
- **A design fork is not yours to settle.** If you reach a choice with several viable answers that changes what a finished body's verdict promises or what `docs/DESIGN.md` says, say so plainly and stop on that item.
- **Report** to the orchestrator with the `send_message` tool of the `claude-code-remote` MCP server (`session_id: session_018u3gVFQSECnnYvnvggrF2a`), then end your turn.

## The unit

No arm certifies a spline wall against itself at a side its chart collapses to a point, nor a two-face pair at the collapsed vertex `V`. The f64 pins read `CollapsedChart` at the NURBS wall naming the collapse vertex, raised at `injective.rs` `certify_self` (≈1541; its return ≈1554) and by `first_order` (≈20269) at the departure's presentation. The row carries "A candidate, not a decision": the blow-up `S − V = u·D`, with flaws (a) to (e).

## Measure first: send me this before anything is built (at most 100 lines)

1. **The trace the row asks for first.** EMBEDCHART's row on a whole patch with a placed collapsed side presented as a plain rectangle. What does the presentation do at the collapsed side today, and does it bear on this row's refusal? Give the `file:line` of each raising site, and say which pins tell them apart.
2. **The candidate.** Take the blow-up `S − V = u·D` and its flaws (a) to (e) one by one. For each, say whether it is real on these fixtures, measured where you can.
3. **Admissibility.** Does `[topology.tiers]` already say what certifies a face against itself, or two faces, at a collapsed vertex? Or would the blow-up add a reading the text does not have? If it would, **stop there**: that is a design fork, and the orchestrator puts it to designers. Do not build it.
4. **The scope**, if it is admissible: files and functions, the must-refuse companions (a wall that truly folds back through itself near `V`), and the Interval pin's pole-pair refusal (EMBEDSMOOTH's row). Is that the same unit or a different one?
