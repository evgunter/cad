# EMBED: trace the crescent tip (a SOUND union whose boundary meets itself), P0

You are an implementer lane of the EMBED program in `evgunter/cad` (a B-rep CAD kernel in Rust). The orchestrator is `session_018u3gVFQSECnnYvnvggrF2a`. Read first, in full: `CLAUDE.md`, `docs/prompts/implementer-discipline.md` (binding), `work/README.md`.

## The finding

`work/embed/a-sound-crescent-tip-body-carries-two-coincident-unshared-edges.md`. It is not on main yet: read it on `origin/embed/contact-depth` (`git show origin/embed/contact-depth:work/embed/a-sound-crescent-tip-body-carries-two-coincident-unshared-edges.md`), in full, including its 2026-12-14 re-measure. In short: the rows `short_arcs_at_a_crescents_tip` and `short_arcs_at_a_turned_tip_at_the_finest_band` (`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs`) pin `topo::union` `Built`, `SOUND`, one shell, at the closed form. Each solid holds two faces that meet along the tip's short segment through two distinct edges coincident end to end, between vertices both faces hold, with no edge shared. A records-free `clearance::embedded` re-read reads them `Crosses` (contact-depth's head) or `Refused(Budget(Pairs))` (main). Nothing refuses them today.

## This step: trace, then report. Do not fix yet.

Branch `embed/crescent-tip` off `origin/main` (do not create or edit the row file above: it lands with PR 8634; record what you find in your report and in a scratch file).

1. **Reproduce on main.** With a probe applied uncommitted (the row's own command and hook), confirm on current main which unions are `Built`/`SOUND` with two coincident unshared edges, and what the records-free re-read says.
2. **How the finish passes them.** Trace why the at-rest finish (`Bar::of_gate`, `crates/topo/src/validate.rs`, and the gate's embedding read with its records) admits these solids: a record over the tip that vouches for the pair, a pair never reached, or a read that clears it. Name the site, the record or the read, with `file:line`.
3. **Where the boolean makes two edges.** Find where the op builds the tip's segment twice instead of once (the edge merge / coincidence handling of the boolean or its splice), with `file:line`, and why the coincidence goes unjoined (a tolerance read, a key that differs, an order).
4. **The options, each with its cost.** The row names two: the boolean joins the two coincident edges into one shared edge (the tip a touch the topology states), or it refuses the op typed at the tip. Also: the finish refuses what no record backs. For each, which rows move (the `Built` pins at these rows at least), what program owns the code it touches, and whether it changes a ratified clause (`docs/DESIGN.md`, a `crates/<crate>/README.md` design page). Do not choose for a ratified decision; say what each would need.

## Report and rules

- Report to the orchestrator with `send_message`, at most 80 lines: the reproduction (counts, witnesses on main), the finish's path, the boolean's site, the options table, your recommendation and its reason. Then end your turn and hold.
- Commit only probes you want kept, on `embed/crescent-tip`; push after each coherent step. No trailer on commits. Do not open or edit PRs. Never name your model.
- Your own `CARGO_TARGET_DIR`, outside the worktree; gate-profile builds with `CARGO_BUILD_JOBS=3`. Never arm waiters or background chains for your own builds or tests; launch any job that outlives a 600 s foreground call `setsid`-detached, record its PID, and poll it in the foreground. Never end a turn with background work active.
- Gates for anything you commit: `scripts/gates/` whole (as `ci.yml`'s lint job runs it), rustfmt, `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`, `python3 scripts/work.py lint`.
